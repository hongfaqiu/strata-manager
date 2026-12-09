//! Local CPU power telemetry and whole-system (GPU + CPU) power aggregation.
//!
//! The inference engine's `/metrics` reports GPU power (`hardware.gpu_power`), CPU utilization
//! (`hardware.cpu`) and RAM usage (`hardware.ram_used` / `ram_total`), but never reports CPU
//! power. When the service runs on this machine, the manager reads unprivileged CPU package
//! energy counters where the OS provides them:
//!
//! - Linux: RAPL energy counters (`/sys/class/powercap/intel-rapl:*/energy_uj`, microjoules),
//!   computing watts from two samples (`ΔJ / Δt`) with `max_energy_range_uj` wrap-around
//!   handling. On kernels hardened for CVE-2020-8694 where `energy_uj` is root-only, the reader
//!   reports `Unavailable` without escalating privileges or loading drivers.
//! - Windows / macOS / other platforms: no unprivileged CPU power API exists → `Unavailable`.
//!
//! Whole-system power (`hardware.total_power`) is written ONLY when both GPU power and CPU power
//! are present and finite. When either is missing, `total_power` stays absent and
//! `hardware.total_power_note` records the human-readable reason. Engine-supplied values are never
//! overwritten.

use serde_json::{json, Map, Value};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

#[cfg(any(target_os = "linux", test))]
use std::io;
#[cfg(any(target_os = "linux", test))]
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", test))]
use std::time::{Duration, Instant};

pub const REASON_UNSUPPORTED_PLATFORM: &str = "此平台无免权限 CPU 功耗接口";
pub const REASON_PERMISSION_DENIED: &str = "CPU 功耗不可读（Linux 需放行 RAPL 计数器）";
pub const REASON_NO_RAPL: &str = "未检测到 Linux RAPL CPU 功耗计数器";
pub const REASON_WARMING_UP: &str = "CPU 功耗采样中（等待下一次采样）";
pub const REASON_INVALID_READING: &str = "CPU 功耗计数器读数无效";
pub const REASON_MISSING_GPU_POWER: &str = "缺少 GPU 功耗，无法计算整机功率";
pub const NOTE_TOTAL_POWER_RAPL: &str = "整机功率 = GPU + CPU（Linux RAPL）";
pub const NOTE_TOTAL_POWER: &str = "整机功率 = GPU + CPU";

const HISTORY_CAPACITY: usize = 240;

#[cfg(any(target_os = "linux", test))]
const SAMPLE_INTERVAL: Duration = Duration::from_millis(900);
#[cfg(any(target_os = "linux", test))]
const MIN_DELTA_INTERVAL: Duration = Duration::from_millis(100);

/// Result of reading local CPU package power.
#[derive(Clone, Debug, PartialEq)]
pub enum CpuPowerReading {
    Supported(f64),
    Unavailable(&'static str),
}

/// One top-level Linux RAPL package energy counter snapshot.
#[cfg(any(target_os = "linux", test))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RaplZoneSample {
    pub id: String,
    pub energy_uj: u64,
    pub max_energy_range_uj: Option<u64>,
}

#[cfg(any(target_os = "linux", test))]
fn read_trimmed(path: &Path) -> io::Result<String> {
    std::fs::read_to_string(path).map(|s| s.trim().to_owned())
}

#[cfg(any(target_os = "linux", test))]
fn parse_u64_file(path: &Path) -> Result<u64, &'static str> {
    let text = match read_trimmed(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(REASON_PERMISSION_DENIED);
        }
        Err(_) => return Err(REASON_NO_RAPL),
    };
    text.parse::<u64>().map_err(|_| REASON_INVALID_READING)
}

/// Read top-level Linux RAPL package zones under `root` (normally `/sys/class/powercap`).
///
/// Only top-level `intel-rapl:<N>` directories are inspected; sub-zones (`intel-rapl:0:0`) and
/// MMIO mirrors (`intel-rapl-mmio:0`) are ignored to avoid double counting. When `name` files are
/// present and at least one starts with `package`, only `package*` domains are summed (excluding
/// platform-wide `psys` domains from being added on top of package domains).
#[cfg(any(target_os = "linux", test))]
pub fn read_rapl_zones(root: &Path) -> Result<Vec<RaplZoneSample>, &'static str> {
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(REASON_PERMISSION_DENIED);
        }
        Err(_) => return Err(REASON_NO_RAPL),
    };

    let mut candidates: Vec<(u32, PathBuf, Option<String>)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let suffix = name.strip_prefix("intel-rapl:")?;
            // Reject sub-zones like `intel-rapl:0:0`: only top-level `intel-rapl:<N>`.
            let index = suffix.parse::<u32>().ok()?;
            let path = entry.path();
            if !path.is_dir() {
                return None;
            }
            let zone_name = read_trimmed(&path.join("name"))
                .ok()
                .map(|s| s.to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            Some((index, path, zone_name))
        })
        .collect();

    if candidates.is_empty() {
        return Err(REASON_NO_RAPL);
    }
    candidates.sort_by_key(|(index, _, _)| *index);

    let has_package = candidates
        .iter()
        .any(|(_, _, name)| name.as_deref().is_some_and(|n| n.starts_with("package")));
    if has_package {
        candidates.retain(|(_, _, name)| name.as_deref().is_some_and(|n| n.starts_with("package")));
    } else if candidates
        .iter()
        .any(|(_, _, name)| name.as_deref() != Some("psys"))
    {
        candidates.retain(|(_, _, name)| name.as_deref() != Some("psys"));
    }

    let mut samples = Vec::with_capacity(candidates.len());
    for (index, path, _) in candidates {
        let energy_uj = parse_u64_file(&path.join("energy_uj"))?;
        let max_energy_range_uj = read_trimmed(&path.join("max_energy_range_uj"))
            .ok()
            .and_then(|text| text.parse::<u64>().ok())
            .filter(|v| *v > 0);
        samples.push(RaplZoneSample {
            id: format!("intel-rapl:{index}"),
            energy_uj,
            max_energy_range_uj,
        });
    }

    if samples.is_empty() {
        Err(REASON_NO_RAPL)
    } else {
        Ok(samples)
    }
}

/// Pure ΔJ / Δt wattage computation from two RAPL snapshots, including counter wrap-around.
#[cfg(any(target_os = "linux", test))]
pub fn compute_watts(
    prev: &[RaplZoneSample],
    curr: &[RaplZoneSample],
    elapsed: Duration,
) -> CpuPowerReading {
    if prev.is_empty() || curr.is_empty() {
        return CpuPowerReading::Unavailable(REASON_NO_RAPL);
    }
    let dt = elapsed.as_secs_f64();
    if !dt.is_finite() || dt <= 0.0 {
        return CpuPowerReading::Unavailable(REASON_INVALID_READING);
    }
    if prev.len() != curr.len() || prev.iter().zip(curr.iter()).any(|(p, c)| p.id != c.id) {
        return CpuPowerReading::Unavailable(REASON_WARMING_UP);
    }

    let mut total_delta_uj: u128 = 0;
    for (p, c) in prev.iter().zip(curr.iter()) {
        let delta_uj = if c.energy_uj >= p.energy_uj {
            u128::from(c.energy_uj - p.energy_uj)
        } else {
            let Some(max_range) = c.max_energy_range_uj.or(p.max_energy_range_uj) else {
                return CpuPowerReading::Unavailable(REASON_INVALID_READING);
            };
            if max_range == 0 || p.energy_uj > max_range || c.energy_uj > max_range {
                return CpuPowerReading::Unavailable(REASON_INVALID_READING);
            }
            u128::from(max_range - p.energy_uj) + u128::from(c.energy_uj)
        };
        total_delta_uj = total_delta_uj.saturating_add(delta_uj);
    }

    let watts = (total_delta_uj as f64) / 1_000_000.0 / dt;
    if !watts.is_finite() {
        return CpuPowerReading::Unavailable(REASON_INVALID_READING);
    }
    CpuPowerReading::Supported(watts.max(0.0))
}

/// Stateful Linux RAPL sampler that turns successive energy counter reads into watts.
#[cfg(any(target_os = "linux", test))]
pub struct RaplSampler {
    last_sample: Option<(Instant, Vec<RaplZoneSample>)>,
    last_reading: Option<(Instant, CpuPowerReading)>,
    sample_interval: Duration,
    min_delta: Duration,
}

#[cfg(any(target_os = "linux", test))]
impl RaplSampler {
    pub const fn new() -> Self {
        Self {
            last_sample: None,
            last_reading: None,
            sample_interval: SAMPLE_INTERVAL,
            min_delta: MIN_DELTA_INTERVAL,
        }
    }

    pub fn sample_at(&mut self, root: &Path, now: Instant) -> CpuPowerReading {
        if let Some((taken, reading)) = &self.last_reading {
            if matches!(reading, CpuPowerReading::Supported(_))
                && now >= *taken
                && now.duration_since(*taken) < self.sample_interval
            {
                return reading.clone();
            }
        }

        let zones = match read_rapl_zones(root) {
            Ok(zones) => zones,
            Err(reason) => {
                self.last_sample = None;
                let reading = CpuPowerReading::Unavailable(reason);
                self.last_reading = Some((now, reading.clone()));
                return reading;
            }
        };

        let reading = match &self.last_sample {
            Some((prev_time, prev_zones)) => {
                if now <= *prev_time {
                    return self
                        .last_reading
                        .as_ref()
                        .map(|(_, r)| r.clone())
                        .unwrap_or(CpuPowerReading::Unavailable(REASON_WARMING_UP));
                }
                let elapsed = now.duration_since(*prev_time);
                if elapsed < self.min_delta {
                    return self
                        .last_reading
                        .as_ref()
                        .map(|(_, r)| r.clone())
                        .unwrap_or(CpuPowerReading::Unavailable(REASON_WARMING_UP));
                }
                compute_watts(prev_zones, &zones, elapsed)
            }
            None => CpuPowerReading::Unavailable(REASON_WARMING_UP),
        };

        self.last_sample = Some((now, zones));
        self.last_reading = Some((now, reading.clone()));
        reading
    }
}

#[cfg(any(target_os = "linux", test))]
impl Default for RaplSampler {
    fn default() -> Self {
        Self::new()
    }
}

/// Sample local CPU package power for the current platform.
pub fn current() -> CpuPowerReading {
    #[cfg(target_os = "linux")]
    {
        static SAMPLER: Mutex<RaplSampler> = Mutex::new(RaplSampler::new());
        match SAMPLER.lock() {
            Ok(mut sampler) => sampler.sample_at(Path::new("/sys/class/powercap"), Instant::now()),
            Err(_) => CpuPowerReading::Unavailable(REASON_INVALID_READING),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        CpuPowerReading::Unavailable(REASON_UNSUPPORTED_PLATFORM)
    }
}

fn non_negative_f64(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0)
}

fn non_empty_str(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .is_some_and(|s| !s.trim().is_empty())
}

/// Read aggregate GPU power from `hardware.gpu_power`, falling back to summing default per-card
/// `hardware.gpus[*].power` (matching `packages/core/src/metrics.ts`).
fn effective_gpu_power(hw: &Map<String, Value>) -> Option<f64> {
    if let Some(direct) = non_negative_f64(hw.get("gpu_power")) {
        return Some(direct);
    }
    let cards = hw.get("gpus").and_then(Value::as_array)?;
    if cards.is_empty() {
        return None;
    }
    let facts: Vec<_> = cards
        .iter()
        .map(|gpu| {
            crate::igpu::GpuFacts::new(
                gpu.get("name").and_then(Value::as_str).unwrap_or(""),
                non_negative_f64(gpu.get("mem_total")),
            )
        })
        .collect();
    let flagged: Vec<bool> = cards
        .iter()
        .map(|gpu| gpu.get("integrated") == Some(&Value::Bool(true)))
        .collect();
    let all_flagged = flagged.iter().all(|f| *f);
    let mask = crate::igpu::default_gpu_mask(&facts);
    let mut sum = 0.0;
    let mut count = 0usize;
    for ((gpu, keep), is_integrated) in cards.iter().zip(mask).zip(flagged) {
        if !(keep && (all_flagged || !is_integrated)) {
            continue;
        }
        if let Some(power) = non_negative_f64(gpu.get("power")) {
            sum += power;
            count += 1;
        }
    }
    (count > 0 && sum.is_finite()).then_some(sum)
}

/// Pure merge (unit tested): adds `hardware.cpu_power`, `hardware.total_power` (ONLY when both
/// GPU and CPU power are available) and `hardware.total_power_note` without overwriting existing
/// engine values.
pub fn merge_into_metrics(metrics: &mut Value, cpu_power: &CpuPowerReading) {
    let Some(root) = metrics.as_object_mut() else {
        return;
    };
    let hw = root
        .entry("hardware")
        .or_insert_with(|| Value::Object(Map::new()));
    if !hw.is_object() {
        *hw = Value::Object(Map::new());
    }
    let hw = hw.as_object_mut().expect("object");

    let existing_cpu = non_negative_f64(hw.get("cpu_power"));
    let sampled_cpu = match cpu_power {
        CpuPowerReading::Supported(w) if w.is_finite() && *w >= 0.0 => Some(*w),
        _ => None,
    };
    if existing_cpu.is_none() {
        if let Some(cpu_w) = sampled_cpu {
            hw.insert("cpu_power".into(), json!(cpu_w));
        }
    }
    let effective_cpu = existing_cpu.or(sampled_cpu);
    let effective_gpu = effective_gpu_power(hw);

    // Keep any engine-provided total_power intact.
    if non_negative_f64(hw.get("total_power")).is_some() {
        return;
    }

    match (effective_gpu, effective_cpu) {
        (Some(gpu_w), Some(cpu_w)) => {
            let total = gpu_w + cpu_w;
            if total.is_finite() && total >= 0.0 {
                hw.insert("total_power".into(), json!(total));
                if !non_empty_str(hw.get("total_power_note")) {
                    let note = if existing_cpu.is_some() {
                        NOTE_TOTAL_POWER
                    } else {
                        NOTE_TOTAL_POWER_RAPL
                    };
                    hw.insert("total_power_note".into(), json!(note));
                }
            }
        }
        (Some(_), None) => {
            if !non_empty_str(hw.get("total_power_note")) {
                let reason = match cpu_power {
                    CpuPowerReading::Unavailable(reason) => *reason,
                    CpuPowerReading::Supported(_) => REASON_INVALID_READING,
                };
                hw.insert("total_power_note".into(), json!(reason));
            }
        }
        (None, Some(_)) => {
            if !non_empty_str(hw.get("total_power_note")) {
                hw.insert("total_power_note".into(), json!(REASON_MISSING_GPU_POWER));
            }
        }
        (None, None) => {
            if !non_empty_str(hw.get("total_power_note")) {
                let reason = match cpu_power {
                    CpuPowerReading::Unavailable(reason) => *reason,
                    CpuPowerReading::Supported(_) => REASON_INVALID_READING,
                };
                hw.insert(
                    "total_power_note".into(),
                    json!(format!("缺少 GPU 功耗，且{reason}")),
                );
            }
        }
    }
}

fn record_and_merge_history(base_url: &str, metrics: &mut Value) {
    static HISTORY: Mutex<Option<HashMap<String, VecDeque<Option<f64>>>>> = Mutex::new(None);
    let total = metrics
        .get("hardware")
        .and_then(Value::as_object)
        .and_then(|hw| non_negative_f64(hw.get("total_power")));

    let snapshot: Vec<Option<f64>> = {
        let Ok(mut guard) = HISTORY.lock() else {
            return;
        };
        let map = guard.get_or_insert_with(HashMap::new);
        let series = map.entry(base_url.to_owned()).or_default();
        if total.is_none() && series.is_empty() {
            return;
        }
        series.push_back(total);
        while series.len() > HISTORY_CAPACITY {
            series.pop_front();
        }
        series.iter().copied().collect()
    };

    if snapshot.iter().all(Option::is_none) {
        return;
    }
    let Some(root) = metrics.as_object_mut() else {
        return;
    };
    let series = root
        .entry("history")
        .or_insert_with(|| Value::Object(Map::new()));
    if !series.is_object() {
        *series = Value::Object(Map::new());
    }
    let series = series.as_object_mut().expect("object");
    let empty = series
        .get("total_power")
        .and_then(Value::as_array)
        .is_none_or(|values| values.iter().all(|v| non_negative_f64(Some(v)).is_none()));
    if !empty {
        return;
    }
    let length = ["gpu_power", "cpu", "tok_s", "ram_used"]
        .iter()
        .find_map(|k| series.get(*k).and_then(Value::as_array).map(Vec::len))
        .filter(|n| *n > 0)
        .unwrap_or(snapshot.len());
    let tail = &snapshot[snapshot.len().saturating_sub(length)..];
    let mut values: Vec<Value> = vec![Value::Null; length - tail.len()];
    values.extend(tail.iter().map(|v| v.map_or(Value::Null, |n| json!(n))));
    series.insert("total_power".into(), Value::Array(values));
}

/// Augment a local service's `/metrics` response with CPU power and whole-system power.
pub async fn augment_local_metrics(base_url: &str, metrics: &mut Value) {
    if !crate::amd_gpu::is_local_base_url(base_url) || !metrics.is_object() {
        return;
    }
    #[cfg(target_os = "linux")]
    let reading = match tokio::task::spawn_blocking(current).await {
        Ok(reading) => reading,
        Err(_) => CpuPowerReading::Unavailable(REASON_INVALID_READING),
    };
    #[cfg(not(target_os = "linux"))]
    let reading = current();

    merge_into_metrics(metrics, &reading);
    record_and_merge_history(base_url, metrics);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_files(root: &Path, files: &[(&str, &str)]) {
        for (rel, content) in files {
            let path = root.join(rel);
            // `rel` may point at the root itself (empty parent), which Windows
            // rejects with NotADirectory; only create a parent when there is one.
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)
                    .unwrap_or_else(|e| panic!("create_dir_all({}) failed: {e}", parent.display()));
            }
            fs::write(&path, content)
                .unwrap_or_else(|e| panic!("write({}) failed: {e}", path.display()));
        }
    }

    #[test]
    fn reads_top_level_rapl_packages_and_ignores_subzones_mmio_and_psys() {
        let dir = tempfile::tempdir().unwrap();
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/name", "package-0\n"),
                ("intel-rapl:0/energy_uj", "100000000\n"),
                ("intel-rapl:0/max_energy_range_uj", "262143328850\n"),
                // Sub-zone inside package-0 must NOT be double counted.
                ("intel-rapl:0:0/name", "core\n"),
                ("intel-rapl:0:0/energy_uj", "50000000\n"),
                // Second socket package.
                ("intel-rapl:1/name", "package-1\n"),
                ("intel-rapl:1/energy_uj", "200000000\n"),
                ("intel-rapl:1/max_energy_range_uj", "262143328850\n"),
                // Platform psys domain beside package-* must NOT be double counted.
                ("intel-rapl:2/name", "psys\n"),
                ("intel-rapl:2/energy_uj", "999999999\n"),
                // MMIO mirror must be ignored.
                ("intel-rapl-mmio:0/name", "package-0\n"),
                ("intel-rapl-mmio:0/energy_uj", "100000000\n"),
            ],
        );

        let zones = read_rapl_zones(dir.path()).unwrap();
        assert_eq!(zones.len(), 2);
        assert_eq!(zones[0].id, "intel-rapl:0");
        assert_eq!(zones[0].energy_uj, 100_000_000);
        assert_eq!(zones[0].max_energy_range_uj, Some(262_143_328_850));
        assert_eq!(zones[1].id, "intel-rapl:1");
        assert_eq!(zones[1].energy_uj, 200_000_000);
    }

    #[test]
    fn computes_watts_from_delta_energy_over_delta_time() {
        let dir = tempfile::tempdir().unwrap();
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/name", "package-0\n"),
                ("intel-rapl:0/energy_uj", "100000000\n"),
                ("intel-rapl:0/max_energy_range_uj", "262143328850\n"),
            ],
        );
        let mut sampler = RaplSampler::new();
        let t0 = Instant::now();
        // First read establishes baseline.
        assert_eq!(
            sampler.sample_at(dir.path(), t0),
            CpuPowerReading::Unavailable(REASON_WARMING_UP)
        );
        // 65 J over 1 s = 65 W.
        write_files(dir.path(), &[("intel-rapl:0/energy_uj", "165000000\n")]);
        let reading = sampler.sample_at(dir.path(), t0 + Duration::from_secs(1));
        match reading {
            CpuPowerReading::Supported(w) => assert!((w - 65.0).abs() < 1e-6, "got {w}"),
            other => panic!("expected Supported(65.0), got {other:?}"),
        }
    }

    #[test]
    fn handles_rapl_counter_wrap_around_with_max_energy_range() {
        let max = 1_000_000_000_u64; // 1000 J counter range
        let prev = vec![RaplZoneSample {
            id: "intel-rapl:0".into(),
            energy_uj: 950_000_000,
            max_energy_range_uj: Some(max),
        }];
        let curr = vec![RaplZoneSample {
            id: "intel-rapl:0".into(),
            energy_uj: 70_000_000,
            max_energy_range_uj: Some(max),
        }];
        // (1_000_000_000 - 950_000_000) + 70_000_000 = 120_000_000 uJ = 120 J over 2 s = 60 W.
        let reading = compute_watts(&prev, &curr, Duration::from_secs(2));
        match reading {
            CpuPowerReading::Supported(w) => assert!((w - 60.0).abs() < 1e-6, "got {w}"),
            other => panic!("expected Supported(60.0), got {other:?}"),
        }

        // Wrapped without max_energy_range_uj cannot be computed reliably.
        let no_max_prev = vec![RaplZoneSample {
            id: "intel-rapl:0".into(),
            energy_uj: 950_000_000,
            max_energy_range_uj: None,
        }];
        let no_max_curr = vec![RaplZoneSample {
            id: "intel-rapl:0".into(),
            energy_uj: 70_000_000,
            max_energy_range_uj: None,
        }];
        assert_eq!(
            compute_watts(&no_max_prev, &no_max_curr, Duration::from_secs(2)),
            CpuPowerReading::Unavailable(REASON_INVALID_READING)
        );
    }

    #[test]
    fn rejects_zero_dt_and_missing_rapl_directory() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            read_rapl_zones(&dir.path().join("missing")),
            Err(REASON_NO_RAPL)
        );
        assert_eq!(read_rapl_zones(dir.path()), Err(REASON_NO_RAPL));

        let sample = vec![RaplZoneSample {
            id: "intel-rapl:0".into(),
            energy_uj: 100,
            max_energy_range_uj: Some(1000),
        }];
        assert_eq!(
            compute_watts(&sample, &sample, Duration::ZERO),
            CpuPowerReading::Unavailable(REASON_INVALID_READING)
        );
        assert_eq!(
            compute_watts(&sample, &sample, Duration::from_secs(1)),
            CpuPowerReading::Supported(0.0)
        );
    }

    #[cfg(unix)]
    #[test]
    fn reports_permission_denied_when_rapl_energy_uj_is_unreadable() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/name", "package-0\n"),
                ("intel-rapl:0/energy_uj", "100000000\n"),
            ],
        );
        let energy = dir.path().join("intel-rapl:0/energy_uj");
        fs::set_permissions(&energy, fs::Permissions::from_mode(0o000)).unwrap();
        let readable_when_zero = fs::read_to_string(&energy).is_ok();
        let result = read_rapl_zones(dir.path());
        // Restore permissions so tempdir cleanup always succeeds.
        fs::set_permissions(&energy, fs::Permissions::from_mode(0o644)).unwrap();

        if !readable_when_zero {
            assert_eq!(result, Err(REASON_PERMISSION_DENIED));
        }
    }

    #[test]
    fn sampler_sums_multi_socket_packages_and_caches_within_interval() {
        let dir = tempfile::tempdir().unwrap();
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/name", "package-0\n"),
                ("intel-rapl:0/energy_uj", "10000000\n"),
                ("intel-rapl:0/max_energy_range_uj", "1000000000\n"),
                ("intel-rapl:1/name", "package-1\n"),
                ("intel-rapl:1/energy_uj", "20000000\n"),
                ("intel-rapl:1/max_energy_range_uj", "1000000000\n"),
            ],
        );
        let mut sampler = RaplSampler::new();
        let t0 = Instant::now();
        assert_eq!(
            sampler.sample_at(dir.path(), t0),
            CpuPowerReading::Unavailable(REASON_WARMING_UP)
        );
        // Socket 0: +40 J, Socket 1: +50 J over 1 s => 90 W total CPU package power.
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/energy_uj", "50000000\n"),
                ("intel-rapl:1/energy_uj", "70000000\n"),
            ],
        );
        let t1 = t0 + Duration::from_secs(1);
        match sampler.sample_at(dir.path(), t1) {
            CpuPowerReading::Supported(w) => assert!((w - 90.0).abs() < 1e-6, "got {w}"),
            other => panic!("expected Supported(90.0), got {other:?}"),
        }
        // Within SAMPLE_INTERVAL (900ms), cached reading is reused even if counter changes.
        write_files(
            dir.path(),
            &[
                ("intel-rapl:0/energy_uj", "999000000\n"),
                ("intel-rapl:1/energy_uj", "999000000\n"),
            ],
        );
        match sampler.sample_at(dir.path(), t1 + Duration::from_millis(200)) {
            CpuPowerReading::Supported(w) => assert!((w - 90.0).abs() < 1e-6, "got {w}"),
            other => panic!("expected cached Supported(90.0), got {other:?}"),
        }
    }

    #[test]
    fn merge_writes_total_power_only_when_both_gpu_and_cpu_are_present() {
        let mut metrics = json!({
            "hardware": { "gpu_power": 240.5, "cpu": 32.0 }
        });
        merge_into_metrics(&mut metrics, &CpuPowerReading::Supported(64.5));
        assert_eq!(metrics["hardware"]["cpu_power"], 64.5);
        assert_eq!(metrics["hardware"]["total_power"], 305.0);
        assert_eq!(
            metrics["hardware"]["total_power_note"],
            NOTE_TOTAL_POWER_RAPL
        );
        assert_eq!(metrics["hardware"]["gpu_power"], 240.5);
    }

    #[test]
    fn merge_never_presents_gpu_power_as_total_power_when_cpu_is_unavailable() {
        let mut metrics = json!({
            "hardware": { "gpu_power": 250.0 }
        });
        merge_into_metrics(
            &mut metrics,
            &CpuPowerReading::Unavailable(REASON_PERMISSION_DENIED),
        );
        assert!(metrics["hardware"].get("cpu_power").is_none());
        assert!(metrics["hardware"].get("total_power").is_none());
        assert_eq!(
            metrics["hardware"]["total_power_note"],
            REASON_PERMISSION_DENIED
        );
        assert_eq!(metrics["hardware"]["gpu_power"], 250.0);
    }

    #[test]
    fn merge_reports_missing_gpu_power_when_only_cpu_power_is_available() {
        let mut metrics = json!({
            "hardware": { "gpu_power": null }
        });
        merge_into_metrics(&mut metrics, &CpuPowerReading::Supported(55.0));
        assert_eq!(metrics["hardware"]["cpu_power"], 55.0);
        assert!(metrics["hardware"].get("total_power").is_none());
        assert_eq!(
            metrics["hardware"]["total_power_note"],
            REASON_MISSING_GPU_POWER
        );
    }

    #[test]
    fn merge_reports_combined_note_when_both_gpu_and_cpu_are_missing() {
        let mut metrics = json!({
            "hardware": { "gpu_power": null }
        });
        merge_into_metrics(
            &mut metrics,
            &CpuPowerReading::Unavailable(REASON_UNSUPPORTED_PLATFORM),
        );
        assert!(metrics["hardware"].get("cpu_power").is_none());
        assert!(metrics["hardware"].get("total_power").is_none());
        let note = metrics["hardware"]["total_power_note"].as_str().unwrap();
        assert!(note.contains("GPU"));
        assert!(note.contains(REASON_UNSUPPORTED_PLATFORM));
    }

    #[test]
    fn merge_preserves_existing_engine_values_and_rejects_non_finite_cpu() {
        let mut with_engine = json!({
            "hardware": {
                "gpu_power": 200.0,
                "cpu_power": 80.0,
                "total_power": 300.0,
                "total_power_note": "engine measured"
            }
        });
        merge_into_metrics(&mut with_engine, &CpuPowerReading::Supported(50.0));
        assert_eq!(with_engine["hardware"]["cpu_power"], 80.0);
        assert_eq!(with_engine["hardware"]["total_power"], 300.0);
        assert_eq!(
            with_engine["hardware"]["total_power_note"],
            "engine measured"
        );

        let mut bad_cpu = json!({ "hardware": { "gpu_power": 200.0 } });
        merge_into_metrics(&mut bad_cpu, &CpuPowerReading::Supported(f64::NAN));
        assert!(bad_cpu["hardware"].get("cpu_power").is_none());
        assert!(bad_cpu["hardware"].get("total_power").is_none());
        assert_eq!(
            bad_cpu["hardware"]["total_power_note"],
            REASON_INVALID_READING
        );
    }

    #[test]
    fn merge_falls_back_to_per_card_gpu_power_sum() {
        let mut metrics = json!({
            "hardware": {
                "gpu_power": null,
                "gpus": [
                    { "index": 0, "name": "NVIDIA RTX 4090", "mem_total": 25769803776.0, "power": 210.0 },
                    { "index": 1, "name": "NVIDIA RTX 4090", "mem_total": 25769803776.0, "power": 190.0 }
                ]
            }
        });
        merge_into_metrics(&mut metrics, &CpuPowerReading::Supported(75.0));
        assert_eq!(metrics["hardware"]["cpu_power"], 75.0);
        assert_eq!(metrics["hardware"]["total_power"], 475.0);
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn non_linux_platforms_report_unsupported_without_privileges() {
        assert_eq!(
            current(),
            CpuPowerReading::Unavailable(REASON_UNSUPPORTED_PLATFORM)
        );
    }

    #[tokio::test]
    async fn augment_local_metrics_ignores_remote_urls() {
        let mut remote = json!({ "hardware": { "gpu_power": 180.0 } });
        augment_local_metrics("http://192.168.1.50:8080", &mut remote).await;
        assert!(remote["hardware"].get("cpu_power").is_none());
        assert!(remote["hardware"].get("total_power").is_none());
        assert!(remote["hardware"].get("total_power_note").is_none());
    }
}
