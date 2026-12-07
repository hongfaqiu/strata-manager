//! inclusionAI Ling-3.2-Air (upstream Strata 0.2.25+ `--family ling-3.2-air`, checked against
//! v0.2.27 `terminal/strata_control/ling32_family.py` and `data/ling32-sources.json` `released: true`):
//! single `.strata` build `SQ-96` (104B total / 7.4B active MoE) plus companion MTP draft file.
//!
//! Where setup puts them: `<data>/models/ling-3.2-air/`.
//! On Hugging Face (`strata-engine/Ling-3.2-Air-Strata`, ref sha
//! `d19a803a0d8edcc790151d26cad558a73b6dc556`), `Ling-3.2-Air-SQ-96.strata` is split into two
//! parts (`.part-aa` / `.part-ab`, stored locally as `.part-01` / `.part-02`) and joined into
//! `<name>.joining` before being renamed to `<name>`. During the join phase, disk space must
//! hold the joined file plus the active split part (`ling32_parts_room_gb`).
//!
//! Companion MTP (`Ling-3.2-Air-MTP.strata`) is in the default download set; upstream skips it
//! on discrete GPUs <= 12 GB, but Manager does not know the GPU choice during disk preflight and
//! counts the full default set. Vision (`Ling-3.2-Air-Vision.strata`, 869,351,424 B) is excluded
//! because Manager keeps `images=false` for Ling-3.2-Air.

use std::path::{Path, PathBuf};

use super::{exists, file_len, Plan, GB, SOURCE};
use crate::types::{SetupDiskPreflight, SetupDiskVolume};

/// Manager internal family id.
pub(crate) const FAMILY: &str = "ling32";
/// Upstream `setup.py --family` value and `<data>/models/<folder>` name (`ling32_family.FAMILY`).
pub(crate) const UPSTREAM_FAMILY: &str = "ling-3.2-air";
/// Upstream `ling32_family.TAG`: run config is `strata-ling-3.2-air-<quant lower>.json`.
pub(crate) const TAG_PREFIX: &str = "ling-3.2-air-";
/// First Strata release shipping Ling-3.2-Air (`data/ling32-sources.json` `released: true`).
pub(crate) const MIN_RELEASE: [u32; 3] = [0, 2, 25];

/// Primary model file and exact split-part byte lengths (`ling32_family.py` / HF `part-aa`, `part-ab`).
/// Local resume files are 2-digit numbered: `<name>.part-01`, `<name>.part-02`.
pub(crate) const MODEL_FILE: &str = "Ling-3.2-Air-SQ-96.strata";
pub(crate) const MODEL_PARTS: [u64; 2] = [45_097_156_608, 41_748_299_776];
pub(crate) const MODEL_BYTES: u64 = 86_845_456_384;

/// Companion MTP draft file (included in Manager's default download estimate).
pub(crate) const MTP_FILE: (&str, u64) = ("Ling-3.2-Air-MTP.strata", 990_724_096);
/// Companion Vision file (recorded from upstream for reference; excluded while Manager images=false).
#[allow(dead_code)]
pub(crate) const VISION_FILE: (&str, u64) = ("Ling-3.2-Air-Vision.strata", 869_351_424);

#[derive(Debug)]
pub(crate) struct Ling32Set {
    /// `--model` value for `setup.py`.
    pub model: &'static str,
    pub primary_file: &'static str,
    pub primary_bytes: u64,
    pub parts: &'static [u64],
    /// Upstream `setup.py LING32_FAMILIES` `models.SQ-96.ram_gb`.
    pub ram_gb: f64,
}

pub(crate) const SETS: [Ling32Set; 1] = [Ling32Set {
    model: "SQ-96",
    primary_file: MODEL_FILE,
    primary_bytes: MODEL_BYTES,
    parts: &MODEL_PARTS,
    ram_gb: 16.0,
}];

impl Ling32Set {
    /// Upstream run tag: `ling-3.2-air-<quant lower>`.
    pub(crate) fn tag(&self) -> String {
        format!("{TAG_PREFIX}{}", self.model.to_ascii_lowercase())
    }

    /// Required download files for Manager's default set (model + MTP; no Vision while images=false).
    pub(crate) fn required_files(&self) -> Vec<(&'static str, u64)> {
        vec![(self.primary_file, self.primary_bytes), MTP_FILE]
    }

    pub(crate) fn file_names(&self) -> Vec<String> {
        self.required_files()
            .into_iter()
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// Total download bytes (model + MTP).
    pub(crate) fn download_bytes(&self) -> u64 {
        self.primary_bytes + MTP_FILE.1
    }
}

pub(crate) fn set(model: &str) -> Option<&'static Ling32Set> {
    SETS.iter().find(|set| set.model == model)
}

#[derive(Debug, PartialEq, Eq)]
struct SplitModelDisk {
    reusable_bytes: u64,
    download_left_bytes: u64,
    peak_room_bytes: u64,
}

/// Pure `ling32_parts_room_gb` formula: given the length of `<name>.joining` and the existing
/// byte length of each local `<name>.part-NN` (1-based), compute reusable bytes, remaining
/// download bytes, and peak additional folder bytes (`sum(rest) + max(rest) - current_part_have`).
fn split_join_room(parts: &[u64], joining_len: u64, part_lens: &[u64]) -> SplitModelDisk {
    let mut joined_bytes = 0_u64;
    let mut joined_count = 0_usize;
    for &part_size in parts {
        if joining_len >= joined_bytes.saturating_add(part_size) {
            joined_bytes = joined_bytes.saturating_add(part_size);
            joined_count += 1;
        } else {
            break;
        }
    }
    let rest = &parts[joined_count..];
    if rest.is_empty() {
        return SplitModelDisk {
            reusable_bytes: joined_bytes,
            download_left_bytes: 0,
            peak_room_bytes: 0,
        };
    }
    let rest_sum: u64 = rest.iter().copied().sum();
    let rest_max: u64 = rest.iter().copied().max().unwrap_or(0);
    let cur_have = part_lens
        .get(joined_count)
        .copied()
        .unwrap_or(0)
        .min(rest[0]);
    let download_left = rest_sum.saturating_sub(cur_have);
    let peak_room = rest_sum.saturating_add(rest_max).saturating_sub(cur_have);
    SplitModelDisk {
        reusable_bytes: joined_bytes.saturating_add(cur_have),
        download_left_bytes: download_left,
        peak_room_bytes: peak_room,
    }
}

fn check_no_symlink(path: &Path) -> Result<(), String> {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("断点下载文件指向另一个目录；请核验该文件位置后重试".into());
    }
    Ok(())
}

/// Inspect `<folder>/<primary_file>` along with `<name>.joining` and `<name>.part-01`..`.part-NN`.
fn split_model_state(folder: &Path, set: &Ling32Set) -> Result<SplitModelDisk, String> {
    let final_path = folder.join(set.primary_file);
    let joining_path = folder.join(format!("{}.joining", set.primary_file));
    let legacy_part = folder.join(format!("{}.part", set.primary_file));
    check_no_symlink(&joining_path)?;
    check_no_symlink(&legacy_part)?;

    let mut part_paths = Vec::with_capacity(set.parts.len());
    let mut any_part_exists = exists(&legacy_part)?;
    for index in 1..=set.parts.len() {
        let path = folder.join(format!("{}.part-{index:02}", set.primary_file));
        check_no_symlink(&path)?;
        if exists(&path)? {
            any_part_exists = true;
        }
        part_paths.push(path);
    }

    let final_len = file_len(&final_path)?;
    let has_joining = exists(&joining_path)?;
    if final_len == set.primary_bytes && !has_joining && !any_part_exists {
        return Ok(SplitModelDisk {
            reusable_bytes: set.primary_bytes,
            download_left_bytes: 0,
            peak_room_bytes: 0,
        });
    }

    let joining_len = file_len(&joining_path)?;
    let mut part_lens = Vec::with_capacity(part_paths.len());
    for path in &part_paths {
        part_lens.push(file_len(path)?);
    }
    Ok(split_join_room(set.parts, joining_len, &part_lens))
}

/// Bytes already present vs still to fetch for a single companion file (MTP) in `folder`.
/// Matches `disk_qwen4::have` resume semantics (`<name>.part` / `<name>.done`).
fn have(path: &Path, size: u64) -> Result<(u64, u64), String> {
    let len = file_len(path)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let part = path.with_file_name(format!("{name}.part"));
    check_no_symlink(&part)?;
    if len == size && (exists(&path.with_file_name(format!("{name}.done")))? || !part.exists()) {
        return Ok((size, 0));
    }
    let partial = file_len(&part)?.min(size);
    Ok((partial, size - partial))
}

/// Preparation-space plan for inclusionAI Ling-3.2-Air under `<data>/models/ling-3.2-air/`.
/// Counts split-download join peak (`sum(rest) + max(rest) - current_part_have`), remaining MTP
/// bytes, and the 2 GB runtime margin.
pub(crate) fn plan(root: &Path, data: PathBuf, model: &str) -> Result<Plan, String> {
    let set = set(model).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
    let folder = data.join("models").join(UPSTREAM_FAMILY);
    let model_state = split_model_state(&folder, set)?;
    let (mtp_here, mtp_left) = have(&folder.join(MTP_FILE.0), MTP_FILE.1)?;

    let download = model_state.download_left_bytes.saturating_add(mtp_left);
    let reusable = model_state.reusable_bytes.saturating_add(mtp_here);
    let folder_need = model_state.peak_room_bytes.saturating_add(mtp_left);
    let runtime = 2 * GB;
    let requirements = vec![(folder.clone(), folder_need), (root.to_owned(), runtime)];
    let additional = requirements.iter().map(|(_, bytes)| *bytes).sum();

    Ok(Plan {
        report: SetupDiskPreflight {
            status: "unknown".into(),
            data_directory: data.to_string_lossy().into(),
            model_directory: folder.to_string_lossy().into(),
            model_download_bytes_estimate: Some(download),
            reusable_model_bytes: reusable,
            additional_bytes_estimate: Some(additional),
            estimate: true,
            volumes: requirements
                .into_iter()
                .filter(|(_, b)| *b > 0)
                .map(|(directory, bytes)| SetupDiskVolume {
                    directory: directory.to_string_lossy().into(),
                    mount_point: None,
                    available_bytes: None,
                    required_additional_bytes_estimate: bytes,
                })
                .collect(),
            reason: String::new(),
            reason_codes: vec![],
            reason_details: vec![],
            source: SOURCE.into(),
        },
        data_directory: data,
        gguf_directory: None,
        renamed: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn ling32_set_matches_upstream_exact_sizes_and_tag() {
        let s = set("SQ-96").unwrap();
        assert_eq!(s.tag(), "ling-3.2-air-sq-96");
        assert_eq!(MODEL_PARTS.iter().sum::<u64>(), MODEL_BYTES);
        assert_eq!(s.primary_bytes, 86_845_456_384);
        assert_eq!(MTP_FILE.1, 990_724_096);
        assert_eq!(VISION_FILE.1, 869_351_424);
        assert_eq!(s.download_bytes(), 86_845_456_384 + 990_724_096);
        assert_eq!(
            s.file_names(),
            vec![
                "Ling-3.2-Air-SQ-96.strata".to_owned(),
                "Ling-3.2-Air-MTP.strata".to_owned(),
            ]
        );
        assert_eq!(s.ram_gb, 16.0);
        assert!(set("Compact").is_none());
        assert!(set("IQ3_S").is_none());
    }

    #[test]
    fn ling32_peak_room_formula_covers_empty_partial_and_joining_states() {
        // Empty folder: sum(parts) + max(parts) = 86,845,456,384 + 45,097,156,608 = 131,942,612,992 B.
        assert_eq!(
            split_join_room(&MODEL_PARTS, 0, &[0, 0]),
            SplitModelDisk {
                reusable_bytes: 0,
                download_left_bytes: 86_845_456_384,
                peak_room_bytes: 131_942_612_992,
            }
        );

        // Partial .part-01 already downloaded: subtracts existing bytes of current part.
        assert_eq!(
            split_join_room(&MODEL_PARTS, 0, &[10_000_000_000, 0]),
            SplitModelDisk {
                reusable_bytes: 10_000_000_000,
                download_left_bytes: 86_845_456_384 - 10_000_000_000,
                peak_room_bytes: 131_942_612_992 - 10_000_000_000,
            }
        );

        // .joining has part 1 complete (45,097,156,608 B), part 2 not started yet.
        assert_eq!(
            split_join_room(&MODEL_PARTS, MODEL_PARTS[0], &[0, 0]),
            SplitModelDisk {
                reusable_bytes: 45_097_156_608,
                download_left_bytes: 41_748_299_776,
                peak_room_bytes: 41_748_299_776 * 2,
            }
        );

        // .joining has part 1 complete + .part-02 partially downloaded (15 GB).
        assert_eq!(
            split_join_room(&MODEL_PARTS, MODEL_PARTS[0], &[0, 15_000_000_000]),
            SplitModelDisk {
                reusable_bytes: 45_097_156_608 + 15_000_000_000,
                download_left_bytes: 41_748_299_776 - 15_000_000_000,
                peak_room_bytes: 41_748_299_776 * 2 - 15_000_000_000,
            }
        );

        // Truncated .joining (< part 1 size): 0 full parts joined, rest = both parts.
        assert_eq!(
            split_join_room(&MODEL_PARTS, 20_000_000_000, &[0, 0]),
            SplitModelDisk {
                reusable_bytes: 0,
                download_left_bytes: 86_845_456_384,
                peak_room_bytes: 131_942_612_992,
            }
        );
    }

    #[test]
    fn ling32_disk_plan_empty_directory_uses_join_peak_plus_mtp_and_runtime_margin() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        fs::create_dir_all(&root).unwrap();

        let p = plan(&root, data, "SQ-96").unwrap();
        assert_eq!(
            p.report.model_download_bytes_estimate,
            Some(86_845_456_384 + 990_724_096)
        );
        assert_eq!(p.report.reusable_model_bytes, 0);
        assert_eq!(
            p.report.volumes[0].required_additional_bytes_estimate,
            131_942_612_992 + 990_724_096
        );
        assert_eq!(
            p.report.additional_bytes_estimate,
            Some(131_942_612_992 + 990_724_096 + 2 * GB)
        );
    }

    // NTFS allocates every byte of a `set_len` file, so sparse multi-GB fixture files skip Windows.
    #[cfg(not(windows))]
    #[test]
    fn ling32_disk_plan_handles_complete_model_and_joining_leftover() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        let folder = data.join("models").join(UPSTREAM_FAMILY);
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&folder).unwrap();

        let sparse = |path: PathBuf, size: u64| {
            fs::File::create(path).unwrap().set_len(size).unwrap();
        };

        // 1. Complete model file already on disk (no .part/.joining): only MTP + 2 GB runtime margin needed.
        let model_path = folder.join(MODEL_FILE);
        sparse(model_path.clone(), MODEL_BYTES);
        let with_model = plan(&root, data.clone(), "SQ-96").unwrap();
        assert_eq!(
            with_model.report.model_download_bytes_estimate,
            Some(MTP_FILE.1)
        );
        assert_eq!(with_model.report.reusable_model_bytes, MODEL_BYTES);
        assert_eq!(
            with_model.report.volumes[0].required_additional_bytes_estimate,
            MTP_FILE.1
        );
        assert_eq!(
            with_model.report.additional_bytes_estimate,
            Some(MTP_FILE.1 + 2 * GB)
        );

        // 2. Leftover .joining beside a same-size file is NOT treated as complete.
        let joining_path = folder.join(format!("{MODEL_FILE}.joining"));
        sparse(joining_path.clone(), MODEL_PARTS[0]);
        let part2_path = folder.join(format!("{MODEL_FILE}.part-02"));
        sparse(part2_path.clone(), 12_000_000_000);
        // Also provide complete MTP so only the remaining split-join peak is counted.
        sparse(folder.join(MTP_FILE.0), MTP_FILE.1);

        let with_joining = plan(&root, data, "SQ-96").unwrap();
        let expected_download = MODEL_PARTS[1] - 12_000_000_000;
        let expected_peak = MODEL_PARTS[1] * 2 - 12_000_000_000;
        assert_eq!(
            with_joining.report.model_download_bytes_estimate,
            Some(expected_download)
        );
        assert_eq!(
            with_joining.report.reusable_model_bytes,
            MODEL_PARTS[0] + 12_000_000_000 + MTP_FILE.1
        );
        assert_eq!(
            with_joining.report.volumes[0].required_additional_bytes_estimate,
            expected_peak
        );
        assert_eq!(
            with_joining.report.additional_bytes_estimate,
            Some(expected_peak + 2 * GB)
        );
    }
}
