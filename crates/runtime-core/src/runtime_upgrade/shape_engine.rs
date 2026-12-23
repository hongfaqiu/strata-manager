//! Upstream Qwen4 shape engine (`strata-q4-lite`) discovery, verification, and installation.
//!
//! Packages come from the signed release feed's `shape_engines.packages` (`shape == "q4_lite"`).
//! Every download is checked against the feed's exact byte length and SHA-256, extracted flat via
//! [`release_zip::extract_package_files`] with [`release_zip::q4_lite_file_allowed`], verified
//! against the package's Ed25519-signed `engine-component.json` (`id == "strata-q4-lite"`,
//! `shape == "q4_lite"`) and every listed file's SHA-256, then atomically moved into:
//!
//! `<components_dir()>/shapes/q4_lite/engine/<version>-<platform>-<backend>[-<variant>]/`
//!
//! Existing rollback pins in `<components_dir()>/shapes/q4_lite/.updates/state.json` are respected
//! and never overwritten (no auto-pinning). Manager's own `<root>/engine` and the Mac 0.1.47 Metal
//! engine pin are untouched.

use super::{engine_package, gpu_select, release_zip, RuntimeReleaseAsset};
use crate::{
    component_engine::{self, SHAPE_Q4_LITE_ID, SHAPE_Q4_LITE_NAME},
    installation,
    processes::{self, TaskRecord},
    types::{now, TaskStatus},
    RuntimeState,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc},
};

const TASK_KIND: &str = "install-shape-engine";
const STORE_KEY: &str = "shapeQ4LiteInstallation";
const MAX_FOLDER_LEN: usize = 128;

/// One selectable `strata-q4-lite` package variant offered by the signed feed for this platform.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeEngineVariant {
    pub asset_name: String,
    pub version: String,
    pub platform: String,
    pub backend: String,
    pub variant: String,
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nvidia_min_driver: Option<String>,
    /// Oldest Strata runtime this variant needs (signed feed `min_runtime`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_runtime: Option<String>,
    pub recommended: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatible: Option<bool>,
}

/// Discovery and installation status of `strata-q4-lite` on this computer.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeEngineStatus {
    pub shape: String,
    pub component_id: String,
    pub platform: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_backend: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_exe: Option<String>,
    pub available: bool,
    #[serde(default)]
    pub variants: Vec<ShapeEngineVariant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskStatus>,
}

/// Outcome of [`install_archive`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShapeInstallOutcome {
    Installed {
        folder: String,
        version: String,
        exe: PathBuf,
    },
    AlreadyInstalled {
        folder: String,
        version: String,
        exe: PathBuf,
    },
}

/// Validate a final `<version>-<platform>-<backend>[-<variant>]` folder name.
/// Only `[A-Za-z0-9._-]`, no `..`, no leading `.`, no slashes, bounded length.
pub fn validate_folder_name(name: &str) -> Result<&str, String> {
    if name.is_empty()
        || name.len() > MAX_FOLDER_LEN
        || name.starts_with('.')
        || name.contains("..")
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(format!(
            "形状引擎目录名不安全：{name} / Unsafe shape engine folder name: {name}"
        ));
    }
    Ok(name)
}

/// Build and validate `<version>-<platform>-<backend>[-<variant>]` from raw parts.
pub fn folder_name_from_parts(
    version: &str,
    platform: &str,
    backend: &str,
    variant: &str,
) -> Result<String, String> {
    for part in [version, platform, backend] {
        if part.is_empty()
            || part.contains(['/', '\\', '\0'])
            || part.contains("..")
            || !part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(format!(
                "形状引擎目录字段无效：{part} / Invalid shape engine folder component: {part}"
            ));
        }
    }
    if !variant.is_empty()
        && (variant.contains(['/', '\\', '\0'])
            || variant.contains("..")
            || !variant
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-')))
    {
        return Err(format!(
            "形状引擎变体名无效：{variant} / Invalid shape engine variant: {variant}"
        ));
    }
    let mut name = format!("{version}-{platform}-{backend}");
    if !variant.is_empty() {
        name.push('-');
        name.push_str(variant);
    }
    validate_folder_name(&name)?;
    Ok(name)
}

/// `<version>-<platform>-<backend>[-<variant>]` for a verified `strata-q4-lite` asset.
pub fn folder_name(asset: &RuntimeReleaseAsset) -> Result<String, String> {
    let parsed = engine_package::parse_q4_lite_package_name(&asset.name)
        .ok_or("不是 strata-q4-lite 形状引擎包 / Not a strata-q4-lite shape engine package")?;
    folder_name_from_parts(
        &parsed.version,
        parsed.platform,
        &parsed.backend,
        &parsed.variant,
    )
}

/// Whether `installed` is at least `wanted` using upstream SemVer ordering.
pub fn version_at_least(installed: &str, wanted: &str) -> bool {
    match (
        engine_package::version_key(installed),
        engine_package::version_key(wanted),
    ) {
        (Some(a), Some(b)) => a >= b,
        _ => false,
    }
}

/// Whether an installed `strata-q4-lite` version is strictly older than `candidate`.
/// Returns `false` when nothing is installed, when versions are equal or newer (never downgrade),
/// or when either version string cannot be parsed.
fn installed_is_outdated(installed: Option<&str>, candidate: &str) -> bool {
    let Some(installed) = installed else {
        return false;
    };
    engine_package::version_key(installed).is_some()
        && engine_package::version_key(candidate).is_some()
        && !version_at_least(installed, candidate)
}

fn cuda_covers(archs: &[String], (major, minor): (u32, u32)) -> bool {
    let cap = major * 10 + minor;
    archs.iter().any(|arch| {
        if let Some(sm) = arch.strip_prefix("sm_") {
            sm.parse::<u32>().is_ok_and(|sm| sm == cap)
        } else if let Some(ptx) = arch.strip_prefix("compute_") {
            ptx.parse::<u32>().is_ok_and(|ptx| ptx <= cap)
        } else {
            false
        }
    })
}

/// Intel Arc SKU families a reference `archs` entry stands for. Upstream tags SYCL packages with
/// exact chip ids (`bmg-g31` = Arc Pro B70/B65), so a package that only lists chip ids cannot be
/// matched from a generic "an Intel discrete GPU is present" probe.
const INTEL_GENERIC_ARCHS: &[&str] = &["intel-arc", "spir64"];

/// Whether the reference `archs` can be satisfied on this host. Only chip ids for Intel are
/// considered: `intel-arc`/`spir64` are generic family tags, everything else is an exact chip id
/// (`bmg-g31`, `acm-g10`, ...) that the host probe cannot currently confirm.
fn intel_sku_matches(archs: &[String], probe: &gpu_select::GpuProbe) -> bool {
    if !(probe.intel_discrete || probe.intel_only) {
        return false;
    }
    if probe.intel_arch_verified() {
        return archs
            .iter()
            .any(|arch| probe.intel_archs.iter().any(|chip| chip == arch));
    }
    // Without a verified chip id, only generic family tags are safe to accept.
    archs
        .iter()
        .any(|arch| INTEL_GENERIC_ARCHS.contains(&arch.as_str()))
}

/// Reject a variant the running Strata is too old for (`min_runtime`, e.g. 0.1.78).
fn runtime_too_old(asset: &RuntimeReleaseAsset, runtime_version: Option<&str>) -> bool {
    match (asset.min_runtime.as_deref(), runtime_version) {
        (Some(required), Some(current)) => !version_at_least(current, required),
        // Unknown runtime version: do not claim a package the runtime may not load.
        (Some(_), None) => true,
        (None, _) => false,
    }
}

fn variant_compatibility(
    parsed: &engine_package::PackageName,
    asset: &RuntimeReleaseAsset,
    probe: &gpu_select::GpuProbe,
    runtime_version: Option<&str>,
) -> Option<bool> {
    if parsed.platform == "macos-arm64" && parsed.backend == "metal" {
        return Some(true);
    }
    if runtime_too_old(asset, runtime_version) {
        return Some(false);
    }
    let has_nvidia = probe.nvidia_driver.is_some() || !probe.nvidia_caps.is_empty();
    let has_amd = !probe.amd_gfx.is_empty();
    let has_intel = probe.intel_discrete || probe.intel_only;
    if !has_nvidia && !has_amd && !has_intel {
        return None;
    }
    match parsed.backend.as_str() {
        "cuda" => {
            if !has_nvidia {
                return Some(false);
            }
            let driver_ok = probe.nvidia_driver.as_deref().is_none_or(|driver| {
                gpu_select::driver_ok(driver, asset.nvidia_min_driver.as_deref())
            });
            let caps_ok = probe.nvidia_caps.is_empty()
                || asset.archs.is_empty()
                || probe
                    .nvidia_caps
                    .iter()
                    .any(|cap| cuda_covers(&asset.archs, *cap));
            Some(driver_ok && caps_ok)
        }
        "hip" => {
            if !has_amd {
                return Some(false);
            }
            let matches_gfx = asset.archs.is_empty()
                || asset
                    .archs
                    .iter()
                    .any(|arch| probe.amd_gfx.iter().any(|gfx| gfx == arch));
            Some(matches_gfx)
        }
        "sycl" => {
            if !has_intel {
                return Some(false);
            }
            // A SYCL package aimed only at a specific Arc chip (e.g. `bmg-g31` for Arc Pro
            // B70/B65) must not be offered to every Intel host.
            Some(intel_sku_matches(&asset.archs, probe))
        }
        _ => None,
    }
}

/// Build the UI-facing `strata-q4-lite` status from local components and verified feed assets.
pub fn status_from(
    components: Option<&Path>,
    platform: &str,
    assets: &[RuntimeReleaseAsset],
    probe: &gpu_select::GpuProbe,
    feed_error: Option<&str>,
    task: Option<TaskStatus>,
) -> ShapeEngineStatus {
    status_from_with_runtime(components, platform, assets, probe, feed_error, task, None)
}

/// [`status_from`] that also applies signed `min_runtime` gates for the running Strata.
pub fn status_from_with_runtime(
    components: Option<&Path>,
    platform: &str,
    assets: &[RuntimeReleaseAsset],
    probe: &gpu_select::GpuProbe,
    feed_error: Option<&str>,
    task: Option<TaskStatus>,
    runtime_version: Option<&str>,
) -> ShapeEngineStatus {
    let installed = components.and_then(|dir| {
        component_engine::resolve_shape_in(
            dir,
            SHAPE_Q4_LITE_ID,
            SHAPE_Q4_LITE_NAME,
            None,
            None,
            platform,
        )
        .ok()
    });
    let mut variants: Vec<ShapeEngineVariant> = assets
        .iter()
        .filter_map(|asset| {
            let parsed = engine_package::parse_q4_lite_package_name(&asset.name)?;
            if parsed.platform != platform {
                return None;
            }
            let compatible = variant_compatibility(&parsed, asset, probe, runtime_version);
            Some(ShapeEngineVariant {
                asset_name: asset.name.clone(),
                version: parsed.version,
                platform: parsed.platform.to_owned(),
                backend: parsed.backend,
                variant: parsed.variant,
                size: asset.size,
                installed_bytes: asset.installed_bytes,
                archs: asset.archs.clone(),
                nvidia_min_driver: asset.nvidia_min_driver.clone(),
                min_runtime: asset.min_runtime.clone(),
                recommended: false,
                compatible,
            })
        })
        .collect();

    // Pick at most one recommended variant among compatible ones (cuda13 > cuda12, newest version first).
    let best_idx = variants
        .iter()
        .enumerate()
        .filter(|(_, v)| v.compatible == Some(true))
        .max_by(|(_, a), (_, b)| {
            let rank = |v: &ShapeEngineVariant| {
                let cuda_pref = match (v.backend.as_str(), v.variant.as_str()) {
                    ("cuda", "cuda13") => 2u8,
                    ("cuda", "cuda12") => 1u8,
                    _ => 0u8,
                };
                (
                    engine_package::version_key(&v.version),
                    cuda_pref,
                    !v.variant.is_empty(),
                    v.asset_name.clone(),
                )
            };
            rank(a).cmp(&rank(b))
        })
        .map(|(idx, _)| idx);
    if let Some(idx) = best_idx {
        variants[idx].recommended = true;
    }
    variants.sort_by(|a, b| {
        let compat_rank = |c: Option<bool>| match c {
            Some(true) => 0u8,
            None => 1u8,
            Some(false) => 2u8,
        };
        (!a.recommended)
            .cmp(&!b.recommended)
            .then_with(|| compat_rank(a.compatible).cmp(&compat_rank(b.compatible)))
            .then_with(|| {
                engine_package::version_key(&b.version)
                    .cmp(&engine_package::version_key(&a.version))
            })
            .then_with(|| a.backend.cmp(&b.backend))
            .then_with(|| a.variant.cmp(&b.variant))
    });

    let available = !variants.is_empty();
    let unavailable_reason = if available {
        None
    } else if let Some(err) = feed_error.filter(|e| !e.trim().is_empty()) {
        Some(err.to_owned())
    } else {
        Some(format!(
            "此平台（{platform}）暂无 strata-q4-lite 官方包 / No official strata-q4-lite package for this platform ({platform})"
        ))
    };

    ShapeEngineStatus {
        shape: SHAPE_Q4_LITE_NAME.to_owned(),
        component_id: SHAPE_Q4_LITE_ID.to_owned(),
        platform: platform.to_owned(),
        installed_version: installed.as_ref().map(|e| e.version.clone()),
        installed_backend: installed.as_ref().map(|e| e.backend.clone()),
        installed_exe: installed
            .as_ref()
            .map(|e| e.exe.to_string_lossy().into_owned()),
        available,
        variants,
        unavailable_reason,
        task,
    }
}

const MAX_BUILD_JSON_BYTES: u64 = 4 * 1024 * 1024;

fn read_build_json_version(path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > MAX_BUILD_JSON_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let build = serde_json::from_slice::<Value>(bytes).ok()?;
    build
        .get("version")?
        .as_str()
        .map(str::trim)
        .filter(|v| engine_package::valid_version(v))
        .map(str::to_owned)
}

/// Engine version of a single runtime root, scanning the same `BUILD.json` candidate folders
/// as [`crate::discovery::runtime_version`] plus `<root>/components/engine/BUILD.json`, and
/// falling back to the component-folder engine for upstream Control roots.
fn runtime_engine_version(root: &Path) -> Option<String> {
    let mut candidates = crate::discovery::engine_build_json_candidates(root, None);
    candidates.push(root.join("components").join("engine").join("BUILD.json"));
    candidates
        .into_iter()
        .find_map(|path| read_build_json_version(&path))
        .or_else(|| {
            component_engine::control_engine(root)
                .map(|engine| engine.version.trim().to_owned())
                .filter(|version| engine_package::valid_version(version))
        })
}

/// Lowest Strata engine version among the runtimes registered on this computer, read from each
/// installation's `BUILD.json`. A `min_runtime` gate is applied against this, so with several
/// runtimes a package only counts as installable when *every* registered runtime can load it.
fn conservative_runtime_version(state: &RuntimeState) -> Option<String> {
    let profiles = state.registered_profiles().ok()?;
    let mut lowest: Option<String> = None;
    for profile in profiles {
        let Some(version) = runtime_engine_version(Path::new(&profile.install_dir)) else {
            // A registered runtime whose engine version is unknown makes `min_runtime` unsafe to
            // satisfy, so return `None` (conservative) rather than skipping it.
            return None;
        };
        lowest = Some(match lowest {
            Some(current) if version_at_least(&current, &version) => version,
            Some(current) => current,
            None => version,
        });
    }
    lowest
}

fn remembered_task(state: &RuntimeState) -> Option<TaskStatus> {
    let task_id = crate::store_get(state, STORE_KEY.into())
        .ok()?
        .get("taskId")
        .and_then(Value::as_str)
        .map(str::to_owned)?;
    state
        .tasks
        .lock()
        .ok()?
        .get(&task_id)
        .map(|record| record.status.clone())
}

/// Read current `strata-q4-lite` status (installed version + feed packages for this host).
pub async fn status(state: &RuntimeState, force: bool) -> Result<ShapeEngineStatus, String> {
    let platform = component_engine::host_platform();
    let components = component_engine::components_dir();
    let task = remembered_task(state);
    let mut info = super::update_info(state, force).await;
    // Refresh once if a cached feed predates shape_q4_lite_assets on a supported platform.
    if !force
        && engine_package::host_platform(std::env::consts::OS, std::env::consts::ARCH).is_some()
        && info.as_ref().is_ok_and(|cached| {
            cached.shape_q4_lite_assets.is_empty()
                && now().saturating_sub(cached.checked_at) > 60_000
        })
    {
        info = super::update_info(state, true).await;
    }
    let (assets, feed_error) = match info {
        Ok(info) => {
            // Note: on macOS `info.error` explains why main engine updates are not offered;
            // only surface a feed error when shape_q4_lite_assets is empty and no release was fetched.
            let err = if info.shape_q4_lite_assets.is_empty() && info.latest_version.is_none() {
                info.error
            } else {
                None
            };
            (info.shape_q4_lite_assets, err)
        }
        Err(error) => (Vec::new(), Some(error)),
    };
    let probe = tokio::task::spawn_blocking(gpu_select::probe_host)
        .await
        .unwrap_or_default();
    let runtime_version = conservative_runtime_version(state);
    Ok(status_from_with_runtime(
        components.as_deref(),
        &platform,
        &assets,
        &probe,
        feed_error.as_deref(),
        task,
        runtime_version.as_deref(),
    ))
}

fn clear(path: &Path) {
    if fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

fn ensure_real_dir(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(format!(
                    "形状引擎目录 {} 是符号链接，已拒绝写入 / Shape engine directory {} is a symlink, refusing to write",
                    path.display(),
                    path.display()
                ));
            }
            if !meta.is_dir() {
                return Err(format!(
                    "形状引擎路径 {} 不是目录 / Shape engine path {} is not a directory",
                    path.display(),
                    path.display()
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(path).map_err(|e| {
                format!(
                    "无法创建形状引擎目录 {}：{e} / Could not create shape engine directory {}: {e}",
                    path.display(),
                    path.display()
                )
            })?;
            let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(format!(
                    "形状引擎目录 {} 无效 / Invalid shape engine directory {}",
                    path.display(),
                    path.display()
                ));
            }
            Ok(())
        }
        Err(err) => Err(err.to_string()),
    }
}

fn plain_relative_entrypoint(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\0')
        && !path.starts_with(['/', '\\'])
        && !path.contains(':')
        && !path.split(['/', '\\']).any(|part| part == "..")
}

/// Check whether `target` already contains a valid, complete `strata-q4-lite` package for
/// `(version, platform, backend)` (idempotent same-version skip).
fn existing_valid_package(
    target: &Path,
    expected_version: &str,
    platform: &str,
    expected_backend: &str,
) -> Option<PathBuf> {
    let meta = fs::symlink_metadata(target).ok()?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return None;
    }
    let manifest_path = target.join(engine_package::MANIFEST_NAME);
    let manifest_meta = fs::symlink_metadata(&manifest_path).ok()?;
    if manifest_meta.file_type().is_symlink() || !manifest_meta.is_file() {
        return None;
    }
    let build_meta = fs::symlink_metadata(target.join("BUILD.json")).ok()?;
    if build_meta.file_type().is_symlink() || !build_meta.is_file() {
        return None;
    }
    let manifest: Value = serde_json::from_slice(&fs::read(&manifest_path).ok()?).ok()?;
    if manifest["id"].as_str() != Some(SHAPE_Q4_LITE_ID)
        || manifest["shape"].as_str() != Some(SHAPE_Q4_LITE_NAME)
        || manifest["version"].as_str() != Some(expected_version)
        || manifest["platform"].as_str() != Some(platform)
        || manifest["backend"].as_str() != Some(expected_backend)
    {
        return None;
    }
    let entrypoint = manifest["entrypoint"].as_str()?;
    if !plain_relative_entrypoint(entrypoint) {
        return None;
    }
    let exe = target.join(entrypoint);
    let exe_meta = fs::symlink_metadata(&exe).ok()?;
    if exe_meta.file_type().is_symlink() || !exe_meta.is_file() {
        return None;
    }
    Some(exe)
}

/// Callback that verifies an extracted shape package directory against its signed manifest.
pub type ExtractVerifier<'a> = &'a dyn Fn(&Path, &[String]) -> Result<(), String>;
/// Cancellation check invoked while a shape package is installed.
pub type InstallCheck<'a> = &'a dyn Fn() -> Result<(), String>;

/// Extract, verify, and atomically install a downloaded `strata-q4-lite` archive into
/// `<components>/shapes/q4_lite/engine/<version>-<platform>-<backend>[-<variant>]/`.
///
/// - If that exact destination folder is already validly installed, skips extraction and returns
///   [`ShapeInstallOutcome::AlreadyInstalled`].
/// - On any verification or I/O failure, removes the staging directory so no partial folder remains.
/// - Never writes or alters `<components>/shapes/q4_lite/.updates/state.json`.
pub fn install_archive(
    components: &Path,
    archive: &Path,
    asset: &RuntimeReleaseAsset,
    platform: &str,
    verify: ExtractVerifier<'_>,
    check: InstallCheck<'_>,
) -> Result<ShapeInstallOutcome, String> {
    check()?;
    let folder = folder_name(asset)?;
    let parsed = engine_package::parse_q4_lite_package_name(&asset.name)
        .ok_or("不是 strata-q4-lite 形状引擎包 / Not a strata-q4-lite shape engine package")?;
    if parsed.platform != platform {
        return Err(
            "strata-q4-lite 形状引擎包不适用于本机平台 / The strata-q4-lite shape engine package is for another platform"
                .into(),
        );
    }
    let shapes_dir = components.join("shapes");
    let shape_root = shapes_dir.join(SHAPE_Q4_LITE_NAME);
    let engine_dir = shape_root.join("engine");
    for dir in [components, &shapes_dir, &shape_root, &engine_dir] {
        ensure_real_dir(dir)?;
    }

    let target = engine_dir.join(&folder);
    if let Some(exe) = existing_valid_package(&target, &parsed.version, platform, &parsed.backend) {
        return Ok(ShapeInstallOutcome::AlreadyInstalled {
            folder,
            version: parsed.version,
            exe,
        });
    }

    let stage = engine_dir.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    let result = (|| -> Result<PathBuf, String> {
        let files = release_zip::extract_package_files(
            archive,
            &stage,
            asset
                .installed_bytes
                .unwrap_or(engine_package::MAX_PACKAGE_EXPANDED),
            release_zip::q4_lite_file_allowed,
            check,
        )?;
        let manifest_path = stage.join(engine_package::MANIFEST_NAME);
        let build_path = stage.join("BUILD.json");
        if !manifest_path.is_file() || !build_path.is_file() {
            return Err(
                "strata-q4-lite 形状引擎包缺少 engine-component.json 或 BUILD.json / Shape engine package lacks engine-component.json or BUILD.json"
                    .into(),
            );
        }
        verify(&stage, &files)?;
        let manifest: Value =
            serde_json::from_slice(&fs::read(&manifest_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let entrypoint = manifest["entrypoint"]
            .as_str()
            .filter(|entry| plain_relative_entrypoint(entry))
            .ok_or(
                "形状引擎清单的 entrypoint 无效 / Invalid entrypoint in shape engine manifest",
            )?;
        let exe_in_stage = stage.join(entrypoint);
        let exe_meta = fs::symlink_metadata(&exe_in_stage).map_err(|_| {
            format!(
                "strata-q4-lite 形状引擎包缺少入口程序 {entrypoint} / Shape engine package lacks entrypoint {entrypoint}"
            )
        })?;
        if exe_meta.file_type().is_symlink() || !exe_meta.is_file() {
            return Err(format!(
                "strata-q4-lite 入口程序 {entrypoint} 不是普通文件 / Shape engine entrypoint {entrypoint} is not a regular file"
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&exe_in_stage, fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
            for sibling in [
                "strata",
                "strata-q4-lite",
                "strata-vision",
                "strata-vision-hip",
                "strata-device",
            ] {
                let p = stage.join(sibling);
                if fs::symlink_metadata(&p)
                    .is_ok_and(|m| m.is_file() && !m.file_type().is_symlink())
                {
                    let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o755));
                }
            }
        }
        check()?;
        if fs::symlink_metadata(&target).is_ok() {
            // Incomplete or broken previous folder at the same target: swap atomically.
            let aside = engine_dir.join(format!(".old-{}", uuid::Uuid::new_v4()));
            fs::rename(&target, &aside).map_err(|e| e.to_string())?;
            if let Err(error) = fs::rename(&stage, &target) {
                let _ = fs::rename(&aside, &target);
                return Err(error.to_string());
            }
            clear(&aside);
        } else {
            fs::rename(&stage, &target).map_err(|e| e.to_string())?;
        }
        Ok(target.join(entrypoint))
    })();
    clear(&stage);
    let exe = result?;
    Ok(ShapeInstallOutcome::Installed {
        folder,
        version: parsed.version,
        exe,
    })
}

fn cancelled(state: &RuntimeState, id: &str) -> Result<(), String> {
    let tasks = state.tasks.lock().map_err(|e| e.to_string())?;
    if tasks.get(id).is_none_or(|record| record.cancelled) {
        return Err(
            "任务已取消；已下载的 strata-q4-lite 安装包保留以供续传 / Task cancelled; partial strata-q4-lite download is kept for resume"
                .into(),
        );
    }
    Ok(())
}

fn pick_asset(
    assets: &[RuntimeReleaseAsset],
    platform: &str,
    requested_asset_name: Option<&str>,
    probe: &gpu_select::GpuProbe,
    runtime_version: Option<&str>,
) -> Result<RuntimeReleaseAsset, String> {
    let platform_assets: Vec<&RuntimeReleaseAsset> = assets
        .iter()
        .filter(|asset| {
            engine_package::parse_q4_lite_package_name(&asset.name)
                .is_some_and(|parsed| parsed.platform == platform)
        })
        .collect();
    if platform_assets.is_empty() {
        return Err(format!(
            "此平台（{platform}）暂无 strata-q4-lite 官方包，请前往上游 Strata 应用安装 / No official strata-q4-lite package for this platform ({platform}); install from upstream Strata"
        ));
    }
    if let Some(requested) = requested_asset_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let chosen = platform_assets
            .into_iter()
            .find(|asset| asset.name == requested)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "签名 feed 中未找到所选 strata-q4-lite 包：{requested} / Selected strata-q4-lite package not found in signed feed: {requested}"
                )
            })?;
        if runtime_too_old(&chosen, runtime_version) {
            return Err(format!(
                "所选 strata-q4-lite 包需要 Strata {} 或更新版本，请先更新 Strata / Selected strata-q4-lite package needs Strata {}+; update Strata first",
                chosen.min_runtime.as_deref().unwrap_or("?"),
                chosen.min_runtime.as_deref().unwrap_or("?")
            ));
        }
        return Ok(chosen);
    }
    let status =
        status_from_with_runtime(None, platform, assets, probe, None, None, runtime_version);
    // Only a package positively matched to this host's GPU is auto-installed. A lone package that
    // is for another chip (e.g. the B70/B65-only SYCL build on a plain Arc) is never picked.
    let chosen = status
        .variants
        .iter()
        .find(|v| v.recommended && v.compatible == Some(true))
        .or_else(|| {
            let mut compatible = status
                .variants
                .iter()
                .filter(|v| v.compatible == Some(true));
            match (compatible.next(), compatible.next()) {
                (Some(only), None) => Some(only),
                _ => None,
            }
        })
        .map(|v| v.asset_name.clone())
        .ok_or_else(|| {
            let too_old: Vec<_> = status
                .variants
                .iter()
                .filter_map(|v| v.min_runtime.as_deref())
                .filter(|required| runtime_too_old(
                    &RuntimeReleaseAsset { min_runtime: Some((*required).to_owned()), ..Default::default() },
                    runtime_version,
                ))
                .collect();
            let needs = too_old
                .iter()
                .max_by(|a, b| engine_package::version_key(a).cmp(&engine_package::version_key(b)));
            match needs {
                Some(required) => format!(
                    "本机 Strata 版本过旧，请先更新到 Strata {required} 或更新版本再安装 / This Strata is too old; update to Strata {required}+ first"
                ),
                None => "无法自动确定适合本机显卡的 strata-q4-lite 包，请前往上游 Strata 安装或手动选择后端变体 / Could not automatically select a strata-q4-lite package for this GPU; install from upstream Strata or choose a backend variant".to_owned(),
            }
        })?;
    platform_assets
        .into_iter()
        .find(|asset| asset.name == chosen)
        .cloned()
        .ok_or_else(|| {
            "所选 strata-q4-lite 包不可用 / Selected strata-q4-lite package is unavailable".into()
        })
}

/// Start (or return the running) background task that downloads, verifies, and installs
/// `strata-q4-lite` into the user's component folder.
pub fn start_install_shape_engine(
    state: Arc<RuntimeState>,
    asset_name: Option<String>,
) -> Result<TaskStatus, String> {
    if state.shutting_down.load(Ordering::Acquire) {
        return Err(
            "后台正在退出，未启动安装 / Supervisor is shutting down; install not started".into(),
        );
    }
    let platform = component_engine::host_platform();
    if engine_package::host_platform(std::env::consts::OS, std::env::consts::ARCH).is_none() {
        return Err(format!(
            "此平台（{platform}）暂无 strata-q4-lite 官方包，请前往上游 Strata 应用安装 / No official strata-q4-lite package for this platform ({platform}); install from upstream Strata"
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let task = TaskStatus {
        id: id.clone(),
        kind: TASK_KIND.into(),
        state: "running".into(),
        message: "正在读取签名更新清单（strata-q4-lite）… / Checking signed update feed (strata-q4-lite)…".into(),
        started_at: now(),
        finished_at: None,
    };
    {
        let mut tasks = state.tasks.lock().map_err(|e| e.to_string())?;
        if let Some(existing) = tasks
            .values()
            .find(|record| record.status.state == "running" && record.status.kind == TASK_KIND)
        {
            return Ok(existing.status.clone());
        }
        processes::admit_task_logs(&mut tasks, &state.logs, &id)?;
        tasks.insert(
            id.clone(),
            TaskRecord {
                status: task.clone(),
                profile_id: None,
                runtime_path: None,
                cancelled: false,
                process: None,
            },
        );
        let persisted = processes::persist_task(
            &state.database,
            tasks
                .get(&id)
                .ok_or("安装任务不存在 / Install task missing")?,
        )
        .and_then(|_| crate::store_set(&state, STORE_KEY.into(), json!({ "taskId": id })));
        if let Err(error) = persisted {
            processes::abandon_unstarted_task(
                &state.database,
                &mut tasks,
                &state.logs,
                &id,
                &error,
            );
            return Err(error);
        }
    }
    let run_state = state.clone();
    let run_id = id.clone();
    tokio::spawn(async move {
        let result = run(run_state.clone(), &run_id, asset_name).await;
        if let Ok(mut tasks) = run_state.tasks.lock() {
            if let Some(record) = tasks.get_mut(&run_id) {
                record.status.finished_at = Some(now());
                record.status.state = if result.is_ok() {
                    "completed"
                } else if record.cancelled {
                    "cancelled"
                } else {
                    "failed"
                }
                .into();
                record.status.message = match result {
                    Ok(message) => message,
                    Err(error) => error,
                };
                processes::log(
                    &run_state.logs,
                    &run_id,
                    &record.status.state,
                    &record.status.message,
                );
                let _ = processes::persist_task(&run_state.database, record);
                let _ = processes::persist_task_logs(&run_state.database, &run_state.logs, &run_id);
            }
        }
    });
    Ok(task)
}

/// After a successful runtime update, start updating an already-installed `strata-q4-lite`
/// shape engine when the signed feed offers a newer compatible package for this host.
///
/// Returns `Ok(None)` when no `strata-q4-lite` engine is installed or when the installed
/// version is already at least the feed's recommended version (never downgrades or reinstalls).
pub(crate) async fn refresh_installed_after_runtime_update(
    state: Arc<RuntimeState>,
) -> Result<Option<String>, String> {
    let Some(components) = component_engine::components_dir() else {
        return Ok(None);
    };
    let platform = component_engine::host_platform();
    let Ok(installed) = component_engine::resolve_shape_in(
        &components,
        SHAPE_Q4_LITE_ID,
        SHAPE_Q4_LITE_NAME,
        None,
        None,
        &platform,
    ) else {
        return Ok(None);
    };

    let mut info = super::update_info(&state, false).await;
    if info
        .as_ref()
        .map_or(true, |info| info.shape_q4_lite_assets.is_empty())
    {
        info = super::update_info(&state, true).await;
    }
    let info = info?;
    let probe = tokio::task::spawn_blocking(gpu_select::probe_host)
        .await
        .unwrap_or_default();
    let runtime_version = conservative_runtime_version(&state);
    let asset = pick_asset(
        &info.shape_q4_lite_assets,
        &platform,
        None,
        &probe,
        runtime_version.as_deref(),
    )?;
    let parsed = engine_package::parse_q4_lite_package_name(&asset.name)
        .ok_or("不是 strata-q4-lite 形状引擎包 / Not a strata-q4-lite shape engine package")?;
    if !installed_is_outdated(Some(&installed.version), &parsed.version) {
        return Ok(None);
    }
    let task = start_install_shape_engine(state, None)?;
    Ok(Some(task.id))
}

async fn run(
    state: Arc<RuntimeState>,
    id: &str,
    requested_asset_name: Option<String>,
) -> Result<String, String> {
    cancelled(&state, id)?;
    let components = component_engine::components_dir()
        .ok_or("无法确定 Strata 组件目录 / Could not determine Strata components directory")?;
    let platform = component_engine::host_platform();

    let mut info = super::update_info(&state, false).await;
    if info
        .as_ref()
        .map_or(true, |info| info.shape_q4_lite_assets.is_empty())
    {
        info = super::update_info(&state, true).await;
    }
    let info = info?;
    let probe = tokio::task::spawn_blocking(gpu_select::probe_host)
        .await
        .unwrap_or_default();
    let runtime_version = conservative_runtime_version(&state);
    let asset = pick_asset(
        &info.shape_q4_lite_assets,
        &platform,
        requested_asset_name.as_deref(),
        &probe,
        runtime_version.as_deref(),
    )?;
    let parsed = engine_package::parse_q4_lite_package_name(&asset.name)
        .ok_or("不是 strata-q4-lite 形状引擎包 / Not a strata-q4-lite shape engine package")?;
    let folder = folder_name(&asset)?;
    let target = components
        .join("shapes")
        .join(SHAPE_Q4_LITE_NAME)
        .join("engine")
        .join(&folder);
    if existing_valid_package(&target, &parsed.version, &platform, &parsed.backend).is_some() {
        return Ok(format!(
            "已安装 strata-q4-lite {}（无需重复下载）/ Installed strata-q4-lite {} (already present)",
            parsed.version, parsed.version
        ));
    }

    installation::progress(
        &state,
        id,
        format!(
            "正在下载 strata-q4-lite {}（{}）… / Downloading strata-q4-lite {} ({})…",
            parsed.version,
            crate::byte_size::human_bytes(asset.size),
            parsed.version,
            crate::byte_size::human_bytes(asset.size)
        ),
    )?;
    let (archive, _source_label) = super::download_route::download(
        &state,
        id,
        (
            "strata-q4-lite 形状引擎包",
            "strata-q4-lite shape engine package",
        ),
        &asset.url,
        &asset.sha256,
        asset.size,
    )
    .await?;

    cancelled(&state, id)?;
    installation::progress(
        &state,
        id,
        format!(
            "下载完成，正在解包并校验签名清单与每个文件（strata-q4-lite {}）… / Download complete; extracting and verifying signed manifest and files (strata-q4-lite {})…",
            parsed.version, parsed.version
        ),
    )?;

    let install_state = state.clone();
    let install_id = id.to_owned();
    let install_components = components.clone();
    let install_asset = asset.clone();
    let install_platform = platform.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        let check = || cancelled(&install_state, &install_id);
        let verify = |stage: &Path, files: &[String]| {
            engine_package::verify_shape_extracted(
                stage,
                files,
                &install_asset,
                &install_platform,
                &check,
            )
        };
        install_archive(
            &install_components,
            &archive,
            &install_asset,
            &install_platform,
            &verify,
            &check,
        )
    })
    .await
    .map_err(|e| e.to_string())??;

    installation::progress(
        &state,
        id,
        format!(
            "正在完成 strata-q4-lite {} 安装… / Finalizing strata-q4-lite {} installation…",
            parsed.version, parsed.version
        ),
    )?;

    match outcome {
        ShapeInstallOutcome::AlreadyInstalled { version, .. } => Ok(format!(
            "已安装 strata-q4-lite {version}（无需重复安装）/ Installed strata-q4-lite {version} (already present)"
        )),
        ShapeInstallOutcome::Installed { version, .. } => Ok(format!(
            "已安装 strata-q4-lite {version} / Installed strata-q4-lite {version}"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::GzEncoder, Compression};

    fn make_asset(
        version: &str,
        platform: &str,
        backend: &str,
        variant: &str,
    ) -> RuntimeReleaseAsset {
        let name = if variant.is_empty() {
            format!("strata-q4-lite-{version}-{platform}-{backend}.tar.gz")
        } else {
            format!("strata-q4-lite-{version}-{platform}-{backend}-{variant}.tar.gz")
        };
        RuntimeReleaseAsset {
            url: engine_package::official_download_url("v0.2.29", &name),
            name,
            size: 1024,
            sha256: "0".repeat(64),
            variant: engine_package::shape_variant(backend, variant)
                .unwrap_or("metal")
                .to_owned(),
            engine_version: Some(version.into()),
            manifest_sha256: Some("1".repeat(64)),
            installed_bytes: Some(1024 * 1024),
            archs: match backend {
                "metal" => vec!["apple-gpu".into()],
                "cuda" => vec!["sm_86".into(), "sm_120".into(), "compute_120".into()],
                "hip" => vec!["gfx1200".into(), "gfx1201".into()],
                "sycl" => vec!["bmg-g31".into()],
                _ => vec![],
            },
            nvidia_min_driver: (backend == "cuda").then(|| {
                if variant == "cuda13" {
                    "580.65".into()
                } else {
                    "575.51".into()
                }
            }),
            min_runtime: (backend == "sycl" && variant == "port").then(|| "0.1.78".into()),
            match_reason: None,
        }
    }

    /// Synthetic flat tar.gz package builder for unit tests (not a real upstream binary).
    fn make_tar_gz(dir: &Path, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let path = dir.join(name);
        let mut builder = tar::Builder::new(GzEncoder::new(
            fs::File::create(&path).unwrap(),
            Compression::fast(),
        ));
        for (entry_name, data) in files {
            let mut header = tar::Header::new_gnu();
            let bytes = entry_name.as_bytes();
            header.as_gnu_mut().unwrap().name[..bytes.len()].copy_from_slice(bytes);
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(0);
            header.set_cksum();
            builder.append(&header, *data).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap();
        path
    }

    fn synthetic_manifest(
        version: &str,
        platform: &str,
        backend: &str,
        entrypoint: &str,
    ) -> Vec<u8> {
        // Clearly synthetic manifest used only for archive layout / idempotency tests
        // (signature verification is tested separately against real signed v0.2.29 bytes).
        json!({
            "schema_version": 2,
            "id": SHAPE_Q4_LITE_ID,
            "name": SHAPE_Q4_LITE_ID,
            "shape": SHAPE_Q4_LITE_NAME,
            "version": version,
            "platform": platform,
            "backend": backend,
            "entrypoint": entrypoint,
            "files": []
        })
        .to_string()
        .into_bytes()
    }

    fn ok_verify(_: &Path, _: &[String]) -> Result<(), String> {
        Ok(())
    }

    fn ok_check() -> Result<(), String> {
        Ok(())
    }

    #[test]
    fn folder_name_path_safety_rejects_traversal_slashes_empty_and_oversized() {
        assert_eq!(
            folder_name_from_parts("0.1.77", "macos-arm64", "metal", "").unwrap(),
            "0.1.77-macos-arm64-metal"
        );
        assert_eq!(
            folder_name_from_parts("0.1.77", "windows-x86_64", "cuda", "cuda13").unwrap(),
            "0.1.77-windows-x86_64-cuda-cuda13"
        );
        for bad in [
            "",
            ".",
            "..",
            ".hidden",
            "0.1.77/../escape",
            "/abs/path",
            "0.1.77\\windows",
            "0.1.77-macos-arm64-metal..",
            "0.1.77 macos",
            "0.1.77\0null",
        ] {
            assert!(validate_folder_name(bad).is_err(), "must reject {bad:?}");
        }
        let oversized = "a".repeat(MAX_FOLDER_LEN + 1);
        assert!(validate_folder_name(&oversized).is_err());
        assert!(folder_name_from_parts("0.1.77", "macos-arm64", "metal", "../x").is_err());
        assert!(folder_name_from_parts("0.1.77", "macos-arm64", "metal", "a\\b").is_err());
        assert!(folder_name_from_parts("", "macos-arm64", "metal", "").is_err());
        assert!(folder_name_from_parts("/etc", "macos-arm64", "metal", "").is_err());
    }

    #[test]
    fn version_comparison_matches_semver_ordering() {
        assert!(version_at_least("0.1.78", "0.1.77"));
        assert!(version_at_least("0.1.77", "0.1.77"));
        assert!(!version_at_least("0.1.76", "0.1.77"));
        assert!(!version_at_least("not-a-version", "0.1.77"));
    }

    #[test]
    fn install_archive_extracts_flat_metal_package_is_idempotent_and_resolves_via_component_engine()
    {
        let temp = tempfile::tempdir().unwrap();
        let components = temp.path().join("components");
        let asset = make_asset("0.1.77", "macos-arm64", "metal", "");
        let manifest = synthetic_manifest("0.1.77", "macos-arm64", "metal", "strata");
        let archive = make_tar_gz(
            temp.path(),
            "q4-lite-good.tar.gz",
            &[
                ("BUILD.json", br#"{"version":"0.1.77","backend":"metal"}"#),
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"binary-v1"),
                ("strata-vision", b"vision"),
                ("metal/kernels/moe.metal", b"kernel"),
                ("licenses/strata-static-components.txt", b"license"),
            ],
        );

        let first = install_archive(
            &components,
            &archive,
            &asset,
            "macos-arm64",
            &ok_verify,
            &ok_check,
        )
        .unwrap();
        assert_eq!(
            first,
            ShapeInstallOutcome::Installed {
                folder: "0.1.77-macos-arm64-metal".into(),
                version: "0.1.77".into(),
                exe: components.join("shapes/q4_lite/engine/0.1.77-macos-arm64-metal/strata"),
            }
        );
        // Existing read-only resolver picks it up immediately with no changes.
        let resolved = component_engine::resolve_shape_in(
            &components,
            SHAPE_Q4_LITE_ID,
            SHAPE_Q4_LITE_NAME,
            None,
            None,
            "macos-arm64",
        )
        .unwrap();
        assert_eq!(resolved.version, "0.1.77");
        assert_eq!(resolved.backend, "metal");
        assert!(resolved.exe.ends_with("0.1.77-macos-arm64-metal/strata"));
        // Must NOT auto-pin (.updates/state.json is never created).
        assert!(!components
            .join("shapes/q4_lite/.updates/state.json")
            .exists());

        // Idempotent same-version skip: installing again does not overwrite or re-extract.
        let archive_v2 = make_tar_gz(
            temp.path(),
            "q4-lite-second.tar.gz",
            &[
                ("BUILD.json", br#"{"version":"0.1.77","backend":"metal"}"#),
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"should-not-overwrite"),
            ],
        );
        let second = install_archive(
            &components,
            &archive_v2,
            &asset,
            "macos-arm64",
            &|_, _| panic!("idempotent skip must not re-verify or re-extract"),
            &ok_check,
        )
        .unwrap();
        assert!(matches!(
            second,
            ShapeInstallOutcome::AlreadyInstalled { .. }
        ));
        assert_eq!(fs::read(&resolved.exe).unwrap(), b"binary-v1");
    }

    #[test]
    fn install_archive_cleans_up_staging_on_failure_and_respects_existing_pin() {
        let temp = tempfile::tempdir().unwrap();
        let components = temp.path().join("components");
        let asset = make_asset("0.1.77", "macos-arm64", "metal", "");
        let manifest = synthetic_manifest("0.1.77", "macos-arm64", "metal", "strata");

        // Bad path traversal, disallowed file, missing BUILD.json, failing verify, cancelled.
        let traversal = make_tar_gz(
            temp.path(),
            "traversal.tar.gz",
            &[
                ("../escape", b"bad"),
                ("BUILD.json", b"{}"),
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"bin"),
            ],
        );
        assert!(install_archive(
            &components,
            &traversal,
            &asset,
            "macos-arm64",
            &ok_verify,
            &ok_check
        )
        .is_err());

        let disallowed = make_tar_gz(
            temp.path(),
            "disallowed.tar.gz",
            &[
                ("evil.sh", b"rm -rf /"),
                ("BUILD.json", b"{}"),
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"bin"),
            ],
        );
        assert!(install_archive(
            &components,
            &disallowed,
            &asset,
            "macos-arm64",
            &ok_verify,
            &ok_check
        )
        .is_err());

        let missing_build = make_tar_gz(
            temp.path(),
            "nobuild.tar.gz",
            &[
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"bin"),
            ],
        );
        assert!(install_archive(
            &components,
            &missing_build,
            &asset,
            "macos-arm64",
            &ok_verify,
            &ok_check
        )
        .is_err());

        let good = make_tar_gz(
            temp.path(),
            "good.tar.gz",
            &[
                ("BUILD.json", br#"{"version":"0.1.77"}"#),
                (engine_package::MANIFEST_NAME, &manifest),
                ("strata", b"bin"),
            ],
        );
        assert!(install_archive(
            &components,
            &good,
            &asset,
            "macos-arm64",
            &|_, _| Err("signature invalid".into()),
            &ok_check,
        )
        .is_err());
        assert!(install_archive(
            &components,
            &good,
            &asset,
            "macos-arm64",
            &ok_verify,
            &|| Err("cancelled".into()),
        )
        .is_err());

        // Zero partial or staging directories left behind.
        let engine_dir = components.join("shapes/q4_lite/engine");
        assert_eq!(fs::read_dir(&engine_dir).unwrap().count(), 0);

        // Pre-existing rollback pin is untouched by install.
        let updates_dir = components.join("shapes/q4_lite/.updates");
        fs::create_dir_all(&updates_dir).unwrap();
        let pin_json = json!({"engine": {"pinned": "0.1.76-macos-arm64-metal"}}).to_string();
        fs::write(updates_dir.join("state.json"), &pin_json).unwrap();
        install_archive(
            &components,
            &good,
            &asset,
            "macos-arm64",
            &ok_verify,
            &ok_check,
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(updates_dir.join("state.json")).unwrap(),
            pin_json
        );
    }

    #[test]
    fn status_from_reports_variants_recommendations_and_unsupported_platform() {
        let win_assets = vec![
            make_asset("0.1.77", "windows-x86_64", "cuda", "cuda12"),
            make_asset("0.1.77", "windows-x86_64", "cuda", "cuda13"),
            make_asset("0.1.76", "windows-x86_64", "hip", "rx9070"),
            make_asset("0.1.78", "windows-x86_64", "sycl", "port"),
        ];
        let nvidia = gpu_select::GpuProbe {
            nvidia_driver: Some("581.15".into()),
            nvidia_caps: vec![(12, 0)],
            ..Default::default()
        };
        let status = status_from(None, "windows-x86_64", &win_assets, &nvidia, None, None);
        assert!(status.available);
        assert_eq!(status.variants.len(), 4);
        assert_eq!(status.variants[0].variant, "cuda13");
        assert!(status.variants[0].recommended);

        let unsupported = status_from(None, "freebsd-x86_64", &win_assets, &nvidia, None, None);
        assert!(!unsupported.available);
        assert!(unsupported.variants.is_empty());
        assert!(unsupported.unavailable_reason.is_some());
    }

    #[test]
    fn sycl_chip_exclusive_package_is_not_offered_to_a_generic_intel_host() {
        let assets = vec![make_asset("0.1.78", "windows-x86_64", "sycl", "port")];
        let generic_intel = gpu_select::GpuProbe {
            intel_discrete: true,
            ..Default::default()
        };
        // Unknown chip id: the B70/B65-only (`bmg-g31`) package must not be recommended.
        let status = status_from_with_runtime(
            None,
            "windows-x86_64",
            &assets,
            &generic_intel,
            None,
            None,
            Some("0.1.78"),
        );
        assert_eq!(status.variants.len(), 1);
        assert_eq!(status.variants[0].compatible, Some(false));
        assert!(!status.variants[0].recommended);
        assert!(pick_asset(
            &assets,
            "windows-x86_64",
            None,
            &generic_intel,
            Some("0.1.78")
        )
        .is_err());

        let b70 = gpu_select::GpuProbe {
            intel_discrete: true,
            intel_archs: vec!["bmg-g31".into()],
            ..Default::default()
        };
        let chosen =
            pick_asset(&assets, "windows-x86_64", None, &b70, Some("0.1.78")).expect("B70 matches");
        assert_eq!(
            chosen.name,
            "strata-q4-lite-0.1.78-windows-x86_64-sycl-port.tar.gz"
        );
        // A different Intel chip (e.g. A770 = `acm-g10`) still does not match B70/B65.
        let a770 = gpu_select::GpuProbe {
            intel_discrete: true,
            intel_archs: vec!["acm-g10".into()],
            ..Default::default()
        };
        assert!(pick_asset(&assets, "windows-x86_64", None, &a770, Some("0.1.78")).is_err());
    }

    #[test]
    fn sycl_package_respects_signed_min_runtime() {
        let assets = vec![make_asset("0.1.78", "windows-x86_64", "sycl", "port")];
        let b70 = gpu_select::GpuProbe {
            intel_discrete: true,
            intel_archs: vec!["bmg-g31".into()],
            ..Default::default()
        };
        // Runtime older than the signed `min_runtime` (0.1.78): not compatible, not chosen.
        let old = status_from_with_runtime(
            None,
            "windows-x86_64",
            &assets,
            &b70,
            None,
            None,
            Some("0.1.77"),
        );
        assert_eq!(old.variants[0].compatible, Some(false));
        assert!(pick_asset(&assets, "windows-x86_64", None, &b70, Some("0.1.77")).is_err());
        let err = pick_asset(&assets, "windows-x86_64", None, &b70, Some("0.1.77")).unwrap_err();
        assert!(
            err.contains("0.1.78"),
            "error should name the required runtime: {err}"
        );
        // Unknown runtime version is treated as too old rather than assumed fine.
        assert!(pick_asset(&assets, "windows-x86_64", None, &b70, None).is_err());
        // An explicitly requested package is still gated by `min_runtime`.
        let requested = pick_asset(
            &assets,
            "windows-x86_64",
            Some("strata-q4-lite-0.1.78-windows-x86_64-sycl-port.tar.gz"),
            &b70,
            Some("0.1.77"),
        );
        assert!(requested.is_err());
    }

    #[test]
    fn non_sycl_packages_still_ignore_intel_chip_identity() {
        // CUDA/HIP/Metal selection is unchanged by the Intel-arch probe field.
        let assets = vec![
            make_asset("0.1.77", "windows-x86_64", "hip", "rx9070"),
            make_asset("0.1.77", "linux-x86_64", "cuda", "cuda13"),
        ];
        let amd = gpu_select::GpuProbe {
            amd_gfx: vec!["gfx1201".into()],
            intel_discrete: true,
            intel_archs: vec!["bmg-g31".into()],
            ..Default::default()
        };
        let chosen =
            pick_asset(&assets, "windows-x86_64", None, &amd, Some("0.1.77")).expect("rx9070");
        assert!(chosen.name.contains("hip-rx9070"), "{}", chosen.name);
        let nvidia = gpu_select::GpuProbe {
            nvidia_driver: Some("581".into()),
            nvidia_caps: vec![(12, 0)],
            ..Default::default()
        };
        let chosen = pick_asset(&assets, "linux-x86_64", None, &nvidia, None).expect("cuda13");
        assert_eq!(chosen.variant, "cuda13");
    }

    #[test]
    fn installed_is_outdated_checks_presence_and_semver_order() {
        assert!(!installed_is_outdated(None, "0.1.84"));
        assert!(installed_is_outdated(Some("0.1.83"), "0.1.84"));
        assert!(!installed_is_outdated(Some("0.1.84"), "0.1.84"));
        assert!(!installed_is_outdated(Some("0.1.85"), "0.1.84"));
        assert!(!installed_is_outdated(Some("not-a-version"), "0.1.84"));
        assert!(!installed_is_outdated(Some("0.1.83"), "not-a-version"));
    }

    #[test]
    fn runtime_engine_version_reads_real_engine_build_json_locations() {
        let temp = tempfile::tempdir().unwrap();

        // Standard managed runtime layout: <root>/engine/BUILD.json.
        let managed = temp.path().join("managed");
        fs::create_dir_all(managed.join("engine")).unwrap();
        fs::write(
            managed.join("engine/BUILD.json"),
            br#"{"version":"0.1.84"}"#,
        )
        .unwrap();
        assert_eq!(runtime_engine_version(&managed).as_deref(), Some("0.1.84"));

        // Alternate backend engine folders (e.g. engine_cuda12, engine_hip, engine-sycl).
        for (dir_name, version) in [
            ("engine_cuda12", "0.1.82"),
            ("engine_hip", "0.1.83"),
            ("engine-sycl", "0.1.85"),
        ] {
            let root = temp.path().join(format!("root-{dir_name}"));
            fs::create_dir_all(root.join(dir_name)).unwrap();
            fs::write(
                root.join(dir_name).join("BUILD.json"),
                format!(r#"{{"version":"{version}"}}"#),
            )
            .unwrap();
            assert_eq!(
                runtime_engine_version(&root).as_deref(),
                Some(version),
                "expected {dir_name}/BUILD.json to yield {version}"
            );
        }

        // Legacy/upstream Control layout with components/engine/BUILD.json remains supported.
        let control_legacy = temp.path().join("control-legacy");
        fs::create_dir_all(control_legacy.join("components/engine")).unwrap();
        fs::write(
            control_legacy.join("components/engine/BUILD.json"),
            br#"{"version":"0.1.80"}"#,
        )
        .unwrap();
        assert_eq!(
            runtime_engine_version(&control_legacy).as_deref(),
            Some("0.1.80")
        );

        // Missing or unparsable BUILD.json yields None.
        let empty = temp.path().join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert_eq!(runtime_engine_version(&empty), None);

        let invalid = temp.path().join("invalid");
        fs::create_dir_all(invalid.join("engine")).unwrap();
        fs::write(invalid.join("engine/BUILD.json"), br#"{"version":"local"}"#).unwrap();
        assert_eq!(runtime_engine_version(&invalid), None);

        // Separate engine-dsv41 folder is not treated as the runtime's own engine.
        let dsv41_only = temp.path().join("dsv41-only");
        fs::create_dir_all(dsv41_only.join(crate::runtime_upgrade::dsv41_engine::DIR)).unwrap();
        fs::write(
            dsv41_only
                .join(crate::runtime_upgrade::dsv41_engine::DIR)
                .join("BUILD.json"),
            br#"{"version":"0.9.9"}"#,
        )
        .unwrap();
        assert_eq!(runtime_engine_version(&dsv41_only), None);
    }

    fn register_test_profile(state: &RuntimeState, id: &str, install_dir: &Path) {
        let profile = crate::types::ServiceProfile {
            id: id.into(),
            name: id.into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: install_dir.to_string_lossy().into_owned(),
            python_path: String::new(),
            config_path: install_dir
                .join("config.json")
                .to_string_lossy()
                .into_owned(),
            managed: true,
        };
        let serialized = serde_json::to_string(&profile).unwrap();
        state
            .database
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO local_installations(id,profile,original_profile,imported_at) VALUES(?1,?2,?2,0)",
                rusqlite::params![profile.id, serialized],
            )
            .unwrap();
    }

    #[test]
    fn conservative_runtime_version_returns_lowest_known_or_none_if_any_unknown() {
        let temp = tempfile::tempdir().unwrap();
        let state = RuntimeState::open(temp.path().join("state")).unwrap();

        // No registered profiles -> None.
        assert_eq!(conservative_runtime_version(&state), None);

        // Single managed runtime with engine/BUILD.json -> its version.
        let rt_new = temp.path().join("rt-new");
        fs::create_dir_all(rt_new.join("engine")).unwrap();
        fs::write(rt_new.join("engine/BUILD.json"), br#"{"version":"0.1.84"}"#).unwrap();
        register_test_profile(&state, "rt-new", &rt_new);
        assert_eq!(
            conservative_runtime_version(&state).as_deref(),
            Some("0.1.84")
        );

        // Second older runtime -> lowest version across all registered profiles.
        let rt_old = temp.path().join("rt-old");
        fs::create_dir_all(rt_old.join("engine_cuda12")).unwrap();
        fs::write(
            rt_old.join("engine_cuda12/BUILD.json"),
            br#"{"version":"0.1.81"}"#,
        )
        .unwrap();
        register_test_profile(&state, "rt-old", &rt_old);
        assert_eq!(
            conservative_runtime_version(&state).as_deref(),
            Some("0.1.81")
        );

        // Adding a runtime with an unreadable/missing BUILD.json forces conservative None
        // rather than skipping it and letting a newer runtime satisfy min_runtime.
        let rt_unknown = temp.path().join("rt-unknown");
        fs::create_dir_all(&rt_unknown).unwrap();
        register_test_profile(&state, "rt-unknown", &rt_unknown);
        assert_eq!(conservative_runtime_version(&state), None);
    }

    #[test]
    fn refresh_installed_after_runtime_update_skips_when_not_installed() {
        let temp = tempfile::tempdir().unwrap();
        let components = temp.path().join("components");
        fs::create_dir_all(&components).unwrap();
        let state = RuntimeState::open(temp.path().join("state")).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let started = component_engine::with_components_dir(&components, || {
            rt.block_on(refresh_installed_after_runtime_update(state.clone()))
        })
        .unwrap();
        assert_eq!(started, None);
        assert!(state.tasks.lock().unwrap().is_empty());
    }
}
