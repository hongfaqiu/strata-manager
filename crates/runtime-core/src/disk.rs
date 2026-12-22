//! Read-only preparation-space estimates for the reviewed upstream setup.py.
//! Counts missing files rather than requiring a second copy of existing weights.
use crate::{processes, types::*};
#[path = "disk_dsv41.rs"]
pub(crate) mod dsv41;
pub(crate) use dsv41::DSV41_SETS;
#[path = "disk_glimmer.rs"]
pub(crate) mod glimmer;
#[path = "disk_ling32.rs"]
pub(crate) mod ling32;
#[path = "disk_nemochonk.rs"]
pub(crate) mod nemochonk;
#[path = "disk_nvfp4.rs"]
pub(crate) mod nvfp4;
#[path = "disk_qwen4.rs"]
pub(crate) mod qwen4;
use serde_json::Value;
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(crate) const GB: u64 = 1_000_000_000;
const SOURCE: &str = "Strata v0.2.11 c3b3f5035506f3e966f1b4b7b188aeaabae92f1d setup.py MODELS + OWN_PATH_FAMILIES (qwen36) + Unsloth Dynamic v3.1 + NVFP4_REPOS (nvfp4); decimal GB. Estimates exclude unknown dependency downloads and do not guarantee RAM/VRAM readiness.";

#[derive(Default)]
pub(crate) struct Settings {
    pub(crate) data_dir: Option<PathBuf>,
    pub(crate) installs: Vec<PathBuf>,
    pub(crate) reusable_directory: Option<PathBuf>,
    /// 「使用已有模型」(#75): the user's `--gguf-dir`, used where it is.
    pub(crate) local_gguf_directory: Option<PathBuf>,
    /// The data folder holding the chosen `mtp/rt` (setup's `--data-dir`).
    pub(crate) local_data_directory: Option<PathBuf>,
    /// A renamed copy installed in its own folder under the data folder (local_model::RenamedCopy).
    pub(crate) local_renamed: Option<crate::local_model::RenamedCopy>,
}

pub(crate) struct Plan {
    pub report: SetupDiskPreflight,
    pub data_directory: PathBuf,
    pub gguf_directory: Option<PathBuf>,
    /// A renamed copy and the data folder setup would otherwise have used (its MTP layer and projectors are linked in).
    pub renamed: Option<(crate::local_model::RenamedCopy, PathBuf)>,
}

impl Plan {
    pub fn require_space(&self) -> Result<(), String> {
        match self.report.status.as_str() {
            "ready" => Ok(()),
            "insufficient" => Err(format!("准备目录可用磁盘空间不足，未启动下载或准备任务。{} 请释放空间，或选择/导入位于更大磁盘的 Strata 安装后重试；已有模型文件不会删除。", self.report.reason)),
            _ => Err(format!("无法核验准备目标磁盘，未启动下载或准备任务。{} 请检查目录/磁盘挂载和当前用户权限后重试。", self.report.reason)),
        }
    }
}

/// Upstream Strata's per-user `settings.json` (it remembers `data_dir`, the model data folder).
pub(crate) fn upstream_settings_path() -> Result<PathBuf, String> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| {
        std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Roaming"))
    });
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")));
    let Some(base) = base else {
        return Err("无法读取 Strata 用户数据目录设置".into());
    };
    Ok(base.join(if cfg!(windows) {
        "Strata/settings.json"
    } else {
        "strata/settings.json"
    }))
}

/// The upstream desktop app's own settings file (Strata 0.2.2+ `app-settings.json`, beside its
/// components folder; `strata_control/discovery.py::app_settings_file`). It names a data folder
/// too: the Terminal and the app keep whichever was chosen last (`data_dir_at`).
pub(crate) fn upstream_app_settings_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("STRATA_COMPONENTS_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir).parent()?.join("app-settings.json"));
    }
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData/Local")))
        .map(|base| base.join("Strata"));
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .map(|base| base.join("strata"));
    Some(base?.join("app-settings.json"))
}

/// The data folder a settings file names and when it was chosen: `data_dir_at` (seconds),
/// else the file's modification time, as upstream's `_data_dir_entry` reads it.
pub(crate) fn data_dir_entry(path: &Path) -> Option<(PathBuf, f64)> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return None;
    }
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let folder = value["data_dir"].as_str().filter(|s| !s.is_empty())?;
    let at = value["data_dir_at"]
        .as_f64()
        .filter(|at| at.is_finite() && *at > 0.0)
        .or_else(|| {
            let modified = meta.modified().ok()?;
            Some(
                modified
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()?
                    .as_secs_f64(),
            )
        })
        .unwrap_or(0.0);
    Some((PathBuf::from(folder), at))
}

/// The shared models folder: the Terminal's choice unless the upstream app chose a different,
/// existing folder later (a disconnected disk is never adopted, as in `sync_data_dir`).
fn newer_data_dir(terminal: &Path, app: Option<&Path>) -> Option<PathBuf> {
    let mine = data_dir_entry(terminal);
    let theirs = app.and_then(data_dir_entry);
    match (mine, theirs) {
        (Some((_, at)), Some((theirs, their_at))) if their_at > at && theirs.is_dir() => {
            Some(theirs)
        }
        (Some((mine, _)), _) => Some(mine),
        (None, Some((theirs, _))) if theirs.is_dir() => Some(theirs),
        _ => None,
    }
}

pub(crate) fn settings() -> Result<Settings, String> {
    settings_from(
        &upstream_settings_path()?,
        upstream_app_settings_path().as_deref(),
    )
}

fn settings_from(path: &Path, app_path: Option<&Path>) -> Result<Settings, String> {
    let path = path.to_path_buf();
    let Some(meta) = file_meta(&path)? else {
        return Ok(Settings {
            data_dir: newer_data_dir(&path, app_path),
            ..Settings::default()
        });
    };
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return Err("Strata settings.json 不是受支持的小型配置文件".into());
    }
    // Upstream treats invalid JSON as empty settings too.
    let value: Value = serde_json::from_slice(
        &fs::read(&path).map_err(|e| format!("无法读取 {}: {e}", path.display()))?,
    )
    .unwrap_or(Value::Null);
    let data_dir = newer_data_dir(&path, app_path);
    let installs = value["installs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(20)
        .map(PathBuf::from)
        .collect();
    Ok(Settings {
        data_dir,
        installs,
        reusable_directory: None,
        ..Settings::default()
    })
}

fn file_meta(path: &Path) -> Result<Option<fs::Metadata>, String> {
    match fs::metadata(path) {
        Ok(meta) => Ok(Some(meta)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("无法读取 {}: {error}", path.display())),
    }
}

pub(crate) fn file_len(path: &Path) -> Result<u64, String> {
    Ok(file_meta(path)?
        .filter(fs::Metadata::is_file)
        .map(|m| m.len())
        .unwrap_or(0))
}

fn exists(path: &Path) -> Result<bool, String> {
    Ok(file_meta(path)?.is_some())
}

/// Last-shard size of Unsloth Dynamic v3.1 sets (setup.py UNSLOTH_V31_SHARDS n-gram table).
const UNSLOTH_V31_TABLE_BYTES: u64 = 28_800_138_432;
/// Tags whose last shard is the shared v3.1 n-gram table (group A = 3-shard, B = 4-shard).
fn unsloth_v31_table_siblings(tag: &str) -> Option<&'static [&'static str]> {
    const A: &[&str] = &["unsloth-UD-IQ1_M", "unsloth-UD-Q2_0", "unsloth-UD-IQ2_XS"];
    const B: &[&str] = &[
        "unsloth-UD-Q2_K_XL",
        "unsloth-UD-IQ3_XXS",
        "unsloth-UD-Q3_K_XL",
        "unsloth-UD-IQ4_XS-v31",
    ];
    if A.contains(&tag) {
        Some(A)
    } else if B.contains(&tag) {
        Some(B)
    } else {
        None
    }
}
/// A sibling set's last shard at the pinned 28.8 GB size, under `models/<sibling>/`.
fn find_shared_unsloth_table(models_root: &Path, tag: &str, _last_name: &str) -> Option<PathBuf> {
    let siblings = unsloth_v31_table_siblings(tag)?;
    for sibling in siblings {
        if *sibling == tag {
            continue;
        }
        // Last shards share content (and size) across the group but keep each set's own file name.
        let dir = models_root.join(sibling);
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "gguf")
                && file_len(&path)
                    .ok()
                    .is_some_and(|n| n == UNSLOTH_V31_TABLE_BYTES)
            {
                return Some(path);
            }
        }
    }
    None
}

/// Hard-link a sibling's shared v3.1 n-gram table into `model_directory` and write `.done` so setup skips the download.
pub(crate) fn link_unsloth_v31_shared_table(
    data_directory: &Path,
    tag: &str,
    names: &[String],
) -> Result<(), String> {
    let Some(last) = names.last() else {
        return Ok(());
    };
    if unsloth_v31_table_siblings(tag).is_none() {
        return Ok(());
    }
    let model_directory = data_directory.join("models").join(tag);
    let dest = model_directory.join(last);
    if file_len(&dest)
        .ok()
        .is_some_and(|n| n == UNSLOTH_V31_TABLE_BYTES)
    {
        return Ok(());
    }
    let Some(src) = find_shared_unsloth_table(&data_directory.join("models"), tag, last) else {
        return Ok(());
    };
    fs::create_dir_all(&model_directory).map_err(|e| e.to_string())?;
    if dest.exists() {
        return Ok(());
    }
    fs::hard_link(&src, &dest).map_err(|e| format!("硬链接共享 Unsloth 表失败: {e}"))?;
    let done = model_directory.join(format!("{last}.done"));
    if !done.exists() {
        fs::write(&done, b"").map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn model_spec(
    family: &str,
    quant: &str,
) -> Result<(String, Vec<String>, u64, f64), String> {
    if family == dsv41::FAMILY {
        let set = dsv41::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((set.tag(), set.shard_names(), set.bytes(), set.experts_gb));
    }
    // NVFP4 (setup.py FAMILIES "nvfp4", ready): a pinned file list under models/<owner>--<repo>, not GGUF shards.
    if family == nvfp4::FAMILY {
        let set = nvfp4::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((
            set.tag(),
            set.files.iter().map(|file| file.path.to_owned()).collect(),
            set.bytes(),
            set.arena_gb,
        ));
    }
    // Qwen4-35B-A3B (Strata 0.2.26+, upstream --family qwen4-35b-a3b): .strata tiers + Unsloth UD GGUFs + ISTA-DASLab GSQ-RCO GGUFs (0.2.29+).
    if family == qwen4::FAMILY {
        let set = qwen4::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((
            set.tag(),
            set.file_names(),
            set.download_bytes(),
            set.ram_gb,
        ));
    }
    // inclusionAI Ling-3.2-Air (Strata 0.2.25+, upstream --family ling-3.2-air): SQ-96 .strata + MTP.
    if family == ling32::FAMILY {
        let set = ling32::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((
            set.tag(),
            set.file_names(),
            set.download_bytes(),
            set.ram_gb,
        ));
    }
    // NemoChonk-Nano-95B-A7B (Strata 0.2.35+, upstream --family nemochonk): Ultra / Compact .strata + required tokenizer files.
    if family == nemochonk::FAMILY {
        let set = nemochonk::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((
            set.tag(),
            set.file_names(),
            set.download_bytes(),
            set.ram_gb,
        ));
    }
    // Meta Muse-Glimmer 1.5 30B (Strata 0.2.38+, upstream --family glimmer): GGUF + default DFlash-2 draft.
    if family == glimmer::FAMILY {
        let set = glimmer::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        return Ok((
            set.tag(),
            set.file_names(),
            set.download_bytes(),
            set.ram_gb,
        ));
    }
    // Qwen3.6 OWN_PATH: single Unsloth MTP GGUF (setup.py QWEN36_FILES / OWN_PATH_FAMILIES).
    if family == "qwen36" {
        let (download, arena) = match quant {
            "UD-Q4_K_XL" => (22_853_663_008_u64, 22.9),
            "UD-Q6_K_XL" => (32_611_711_264, 32.6),
            "Q8_0" => (37_801_097_504, 37.8),
            _ => return Err("模型/量化组合不被已核对的官方安装器支持".into()),
        };
        return Ok((
            format!("qwen36-{quant}"),
            vec![format!("Qwen3.6-35B-A3B-{quant}.gguf")],
            download,
            arena,
        ));
    }
    // Gyro (agentionai, setup.py FAMILIES["gyro"] / GYRO_FILES): single GGUF per size.
    if family == "gyro" {
        let (file, download, arena) = match quant {
            "TQ1_0" => (
                "Qwen3.8-Flash-Next-Gyro-S-TQ1_0.gguf",
                58_487_015_808_u64,
                25.8,
            ),
            "TQ2_0" => ("Qwen3.8-Flash-Next-Gyro-M-TQ2_0.gguf", 91_965_774_272, 32.1),
            _ => return Err("模型/量化组合不被已核对的官方安装器支持".into()),
        };
        return Ok((
            format!("gyro-{quant}"),
            vec![file.to_owned()],
            download,
            arena,
        ));
    }
    let (tag, prefix, count, suffix) = match family {
        "qwen" => ("", "Qwen3.8-Flash-Next-GSQ-RCO", 2, 2),
        "swift" => ("swift-", "Swift-Qwen3.8-Flash-Next-GSQ-RCO", 2, 2),
        "coder" => ("coder-", "Qwen3.8-Flash-Next-GSQ-RCO", 2, 2),
        // setup.py: v3.1 3-shard (UD-IQ1_M/Q2_0/IQ2_XS); old UD-IQ4_XS 3 shards; v3.1 4-shard + UD-Q4_K_XL;
        // UD-Q5/Q6/Q8_0 6 (UNSLOTH_BIG_SHARDS). UD-IQ4_XS-v31 Hub files keep the UD-IQ4_XS name.
        "unsloth" if matches!(quant, "UD-IQ1_M" | "UD-Q2_0" | "UD-IQ2_XS" | "UD-IQ4_XS") => {
            ("unsloth-", "Qwen3.8-Flash-Next", 3, 3)
        }
        "unsloth" if matches!(quant, "UD-Q5_K_XL" | "UD-Q6_K_XL" | "Q8_0") => {
            ("unsloth-", "Qwen3.8-Flash-Next", 6, 6)
        }
        "unsloth" => ("unsloth-", "Qwen3.8-Flash-Next", 4, 4),
        _ => return Err("没有经过核对的模型目录规则".into()),
    };
    // Hub file stem for UD-IQ4_XS-v31 is still UD-IQ4_XS (four shards); catalog tag keeps -v31.
    let file_quant = if quant == "UD-IQ4_XS-v31" {
        "UD-IQ4_XS"
    } else {
        quant
    };
    let (download, arena) = match (family, quant) {
        ("qwen", "Q2_0") => (66_400_000_000, 34.0),
        ("qwen" | "swift", "IQ2_XS") => (68_000_000_000, 35.5),
        ("qwen" | "swift", "IQ3_XXS") => (75_800_000_000, 42.9),
        ("qwen" | "swift", "IQ3_S") => (83_600_000_000, 50.3),
        ("coder", "IQ1_M") => (58_400_000_000, 23.4),
        // Unsloth Dynamic v3.1 (setup.py MODELS, engine 0.1.57): download_gb / arena_gb.
        ("unsloth", "UD-IQ1_M") => (68_000_000_000, 34.8),
        ("unsloth", "UD-Q2_0") => (70_500_000_000, 37.4),
        ("unsloth", "UD-IQ2_XS") => (75_800_000_000, 42.3),
        ("unsloth", "UD-Q2_K_XL") => (79_600_000_000, 46.0),
        ("unsloth", "UD-IQ3_XXS") => (83_600_000_000, 50.3),
        ("unsloth", "UD-Q3_K_XL") => (89_500_000_000, 56.2),
        ("unsloth", "UD-IQ4_XS-v31") => (93_700_000_000, 60.4),
        ("unsloth", "UD-IQ4_XS") => (93_700_000_000, 59.5),
        ("unsloth", "UD-Q4_K_XL") => (111_300_000_000, 77.0),
        ("unsloth", "UD-Q5_K_XL") => (158_300_000_000, 98.4),
        ("unsloth", "UD-Q6_K_XL") => (169_200_000_000, 109.2),
        ("unsloth", "Q8_0") => (188_200_000_000, 128.3),
        _ => return Err("模型/量化组合不被已核对的官方安装器支持".into()),
    };
    Ok((
        format!("{tag}{quant}"),
        (1..=count)
            .map(|i| format!("{prefix}-{file_quant}-{i:05}-of-{suffix:05}.gguf"))
            .collect(),
        download,
        arena,
    ))
}

fn configured_model_directory(
    profile: &ServiceProfile,
    names: &[String],
) -> Result<Option<PathBuf>, String> {
    if profile.config_path.is_empty() {
        return Ok(None);
    }
    let path = Path::new(&profile.config_path);
    let Some(meta) = file_meta(path)? else {
        return Ok(None);
    };
    if !meta.is_file() || meta.len() > 4 * 1024 * 1024 {
        return Err("模型配置无法用于核验已有分片目录".into());
    }
    let value: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| format!("已有模型配置无法解析: {e}"))?;
    let root = Path::new(&profile.install_dir);
    let cwd = value["cwd"]
        .as_str()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| root.join(value["cwd"].as_str().unwrap_or(".")));
    for argument in value["args"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let argument = argument.strip_prefix("--native=").unwrap_or(argument);
        let file = Path::new(argument);
        if file
            .file_name()
            .is_some_and(|name| name == names[0].as_str())
        {
            let file = if file.is_absolute() {
                file.to_owned()
            } else {
                cwd.join(file)
            };
            if let Some(parent) = file.parent() {
                return Ok(Some(parent.to_owned()));
            }
        }
    }
    Ok(None)
}

pub(crate) fn source_roots(
    root: &Path,
    settings: &Settings,
    data: &Path,
) -> Result<Vec<PathBuf>, String> {
    let mut roots = vec![data.to_owned(), root.to_owned()];
    roots.extend(
        settings
            .installs
            .iter()
            .filter(|p| p.is_absolute())
            .cloned(),
    );
    // Mirror upstream's bounded nearby-install lookup; never scan drives.
    for base in [root.parent(), root.parent().and_then(Path::parent)]
        .into_iter()
        .flatten()
    {
        let entries =
            fs::read_dir(base).map_err(|e| format!("无法识别相邻 Strata 数据目录: {e}"))?;
        for entry in entries.take(256) {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if entry.file_type().map_err(|e| e.to_string())?.is_dir()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .to_lowercase()
                    .starts_with("strata")
            {
                roots.push(path.clone());
                if let Ok(nested) = fs::read_dir(&path) {
                    for child in nested.take(64).flatten() {
                        if child.file_type().is_ok_and(|t| t.is_dir())
                            && child
                                .file_name()
                                .to_string_lossy()
                                .to_lowercase()
                                .starts_with("strata")
                        {
                            roots.push(child.path());
                        }
                    }
                }
            }
        }
    }
    roots.extend(roots.clone().into_iter().map(|p| p.join("Strata-data")));
    roots.dedup();
    Ok(roots)
}

pub(crate) fn first_existing(
    roots: &[PathBuf],
    relative: &Path,
) -> Result<Option<PathBuf>, String> {
    for root in roots {
        let path = root.join(relative);
        if exists(&path)? {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

fn prepare_plan(
    root: &Path,
    family: &str,
    quant: &str,
    images: bool,
    settings: &Settings,
    ram_gib: f64,
    avx512: bool,
) -> Result<Plan, String> {
    let (tag, names, download, arena) = model_spec(family, quant)?;
    let mut data = settings
        .data_dir
        .clone()
        .unwrap_or_else(|| root.parent().unwrap_or(root).join("Strata-data"));
    if !data.is_absolute() {
        data = root.join(data);
    }
    if family == dsv41::FAMILY {
        if let Some(directory) = &settings.local_gguf_directory {
            // Strata 0.2.9 `--gguf-dir`: the set's files are used where they are; the shared files and the pack go
            // under the data folder (a containing models/ tree's parent, like the other families).
            let containing = directory
                .ancestors()
                .find(|p| p.file_name().is_some_and(|name| name == "models"))
                .and_then(Path::parent)
                .map(Path::to_owned);
            let data = settings
                .local_data_directory
                .clone()
                .or(containing)
                .unwrap_or(data);
            return dsv41::local_plan(root, data, quant, directory);
        }
        if settings.local_data_directory.is_some() {
            return Err("DeepSeek-V4.1-Flash 不使用 MTP 草稿层（它自带 DSpark 草稿模型）；请清空 MTP 目录 / DeepSeek-V4.1-Flash does not use an MTP layer (it has its own DSpark drafter); clear the MTP folder".into());
        }
        return dsv41::plan(root, data, quant);
    }
    if family == nvfp4::FAMILY {
        let set = nvfp4::set(quant).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
        if let Some(directory) = &settings.local_gguf_directory {
            let pack_data = nvfp4::local_data_directory(set, directory)?;
            if settings
                .local_data_directory
                .as_ref()
                .is_some_and(|mtp| mtp != &pack_data)
            {
                return Err(format!(
                    "NVFP4 包和 MTP 草稿层要在同一个数据目录（{}）；请清空 MTP 目录，安装器会在那里准备 / The NVFP4 pack and the MTP layer must share one data folder ({}); clear the MTP folder",
                    pack_data.display(),
                    pack_data.display()
                ));
            }
            data = pack_data;
        } else if let Some(directory) = &settings.local_data_directory {
            data = directory.clone();
        }
        let roots = source_roots(root, settings, &data)?;
        return nvfp4::plan(root, &roots, data, quant, images);
    }
    if family == qwen4::FAMILY {
        return qwen4::plan(root, data, quant);
    }
    if family == ling32::FAMILY {
        return ling32::plan(root, data, quant);
    }
    if family == nemochonk::FAMILY {
        return nemochonk::plan(root, data, quant);
    }
    if family == glimmer::FAMILY {
        return glimmer::plan(root, data, quant);
    }
    let mut roots = source_roots(root, settings, &data)?;
    let mut model_directory = data.join("models").join(&tag);
    let mut reuse_directory = None;
    let mut renamed_base = None;
    // Explicit --gguf-dir prevents re-downloading complete files copied by hand,
    // even without .done markers. Upstream still checks their GGUF directories.
    let mut candidates: Vec<(PathBuf, PathBuf)> = roots
        .iter()
        .map(|source| (source.join("models").join(&tag), source.clone()))
        .collect();
    if let Some(directory) = &settings.reusable_directory {
        // A profile can point at weights outside Strata's remembered folders.
        // Keep a containing models/ tree as its data root so upstream's initial
        // data-folder migration cannot move --gguf-dir out from under setup.
        let containing_data = directory
            .ancestors()
            .find(|p| p.file_name().is_some_and(|name| name == "models"))
            .and_then(Path::parent)
            .map(Path::to_owned)
            .unwrap_or_else(|| data.clone());
        candidates.insert(0, (directory.clone(), containing_data));
    }
    for (candidate, source) in candidates {
        if names
            .iter()
            .map(|name| file_len(&candidate.join(name)))
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .all(|size| *size > 0)
        {
            data = source;
            model_directory = candidate.clone();
            reuse_directory = Some(candidate);
            break;
        }
    }
    if let Some(directory) = &settings.local_gguf_directory {
        // The chosen folder is used in place, as --gguf-dir; nothing is downloaded or copied.
        let containing = directory
            .ancestors()
            .find(|p| p.file_name().is_some_and(|name| name == "models"))
            .and_then(Path::parent)
            .map(Path::to_owned);
        data = settings
            .local_data_directory
            .clone()
            .or(containing)
            .unwrap_or_else(|| data.clone());
        if let Some(copy) = &settings.local_renamed {
            renamed_base = Some(data.clone());
            data = data.join(&copy.folder);
        }
        model_directory = directory.clone();
        reuse_directory = Some(directory.clone());
    } else if let Some(directory) = &settings.local_data_directory {
        data = directory.clone();
    }
    // `--gguf-dir` makes upstream treat the shards as the person's own files: a SHA-256
    // mismatch then stops setup and the file is never deleted or repaired, so a damaged
    // shard Strata downloaded itself would fail every retry. Pass it only when the shards
    // are somewhere setup would not look by itself (a chosen folder, a profile's custom
    // folder); in <data>/models/<tag> upstream finds them, marks whole copies (#173) and
    // re-downloads a damaged one.
    let gguf_directory = match &reuse_directory {
        Some(directory)
            if settings.local_gguf_directory.is_none()
                && *directory == data.join("models").join(&tag) =>
        {
            None
        }
        other => other.clone(),
    };
    roots.retain(|r| r != &data);
    roots.insert(0, data.clone());
    if let Some(base) = &renamed_base {
        roots.retain(|r| r != base);
        roots.insert(1, base.clone());
    }
    let mut reusable = 0_u64;
    for (index, name) in names.iter().enumerate() {
        let final_path = model_directory.join(name);
        let final_bytes = file_len(&final_path)?;
        if reuse_directory.is_some()
            || (final_bytes > 0 && exists(&model_directory.join(format!("{name}.done")))?)
        {
            reusable = reusable.saturating_add(final_bytes);
        } else {
            let partial = model_directory.join(format!("{name}.part"));
            if fs::symlink_metadata(&partial).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err("断点下载文件指向另一个目录；请核验该文件位置后重试".into());
            }
            let partial_bytes = file_len(&partial)?;
            if partial_bytes > 0 {
                reusable = reusable.saturating_add(partial_bytes);
            } else if index + 1 == names.len() {
                // Unsloth v3.1 shared n-gram table: a sibling set's last shard counts as reusable.
                if find_shared_unsloth_table(&data.join("models"), &tag, name).is_some() {
                    reusable = reusable.saturating_add(UNSLOTH_V31_TABLE_BYTES);
                }
            }
        }
    }
    let missing = if reuse_directory.is_some() {
        0
    } else {
        download.saturating_sub(reusable)
    };
    // A renamed copy never takes another folder's pack of its size: that is the pack of another model.
    let pack = if renamed_base.is_some() {
        data.join("packs").join(tag.to_lowercase())
    } else {
        first_existing(&roots, &PathBuf::from("packs").join(tag.to_lowercase()))?
            .unwrap_or_else(|| data.join("packs").join(tag.to_lowercase()))
    };
    let pack_ready = exists(&pack.join("experts.bin"))? && exists(&pack.join("index.txt"))?;
    let mtp = first_existing(&roots, Path::new("mtp/rt/experts.bin"))?;
    let mtp_directory = mtp
        .as_ref()
        .and_then(|p| p.parent())
        .and_then(Path::parent)
        .map(Path::to_owned)
        .unwrap_or_else(|| data.join("mtp"));
    let q2_conversion = family == "qwen" && quant == "Q2_0" && avx512;
    // Qwen3.6: tokenizer-only pack (no experts.bin), MTP lives in the GGUF (install_own_path).
    let own_path = family == "qwen36";
    let low_ram = !own_path && family != "unsloth" && ram_gib < arena + 10.0;
    let pack_bytes = if own_path {
        if pack_ready || exists(&pack.join("tokenizer").join("vocab.json"))? {
            0
        } else {
            64 * 1024 * 1024 // tokenizer extracted from the GGUF
        }
    } else if pack_ready {
        0
    } else if q2_conversion {
        40 * GB
    } else if low_ram {
        ((arena + 1.0) * GB as f64).ceil() as u64
    } else {
        0
    };
    let mmproj = if family == "swift" {
        "mmproj-Swift-Qwen3.8-Flash-Next-BF16.gguf"
    } else if own_path {
        "mmproj-F16.gguf" // Unsloth Qwen3.6 mmproj beside the GGUF (QWEN36_FILES)
    } else {
        "mmproj-Qwen3.8-Flash-Next-BF16.gguf"
    };
    let vision_bytes = if !images {
        0
    } else if own_path {
        // install_own_path keeps mmproj next to the model GGUF under models/<tag>/
        if exists(&model_directory.join(mmproj))? {
            0
        } else {
            899_283_584 // QWEN36_FILES mmproj-F16.gguf
        }
    } else if first_existing(&roots, &PathBuf::from("models").join(mmproj))?.is_none() {
        GB
    } else {
        0
    };
    let mtp_bytes = if own_path {
        0
    } else if mtp.is_some() {
        2 * GB
    } else {
        8 * GB
    };
    let mut requirements = vec![
        (
            model_directory.clone(),
            missing.saturating_add(if own_path { vision_bytes } else { 0 }),
        ),
        (mtp_directory, mtp_bytes),
        (pack, pack_bytes),
        (data.join("models"), if own_path { 0 } else { vision_bytes }),
    ];
    // The upstream data-volume estimate does not bound wheel/engine downloads.
    // Include a small explicit runtime margin; still disclose the unknown total.
    requirements.push((root.to_owned(), 2 * GB));
    let additional = requirements.iter().map(|(_, bytes)| *bytes).sum();
    Ok(Plan {
        report: SetupDiskPreflight {
            status: "unknown".into(),
            data_directory: data.to_string_lossy().into(),
            model_directory: model_directory.to_string_lossy().into(),
            model_download_bytes_estimate: Some(missing),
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
        gguf_directory,
        renamed: settings.local_renamed.clone().zip(renamed_base),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SpaceError {
    NotAbsolute {
        directory: String,
    },
    NotDirectory {
        directory: String,
    },
    DirectoryIo {
        directory: String,
        errno: Option<i32>,
        message: String,
    },
    ReadOnly {
        directory: String,
        volume: Option<String>,
    },
    ZeroCapacity {
        directory: String,
        volume: Option<String>,
    },
    NoMount {
        directory: String,
    },
    #[cfg_attr(not(unix), allow(dead_code))]
    Unreadable {
        directory: String,
        volume: Option<String>,
        cause: UnreadableVolumeCause,
        errno: Option<i32>,
        message: String,
    },
}

impl SpaceError {
    pub(crate) fn reason_code(&self) -> SetupDiskReason {
        match self {
            Self::NotAbsolute { .. } => SetupDiskReason::NotAbsolute,
            Self::NotDirectory { .. } => SetupDiskReason::NotDirectory,
            Self::DirectoryIo { .. } => SetupDiskReason::DirectoryUnreadable,
            Self::ReadOnly { .. } => SetupDiskReason::ReadOnly,
            Self::ZeroCapacity { .. } => SetupDiskReason::ZeroCapacity,
            Self::NoMount { .. } => SetupDiskReason::NoMount,
            Self::Unreadable { cause, .. } => match cause {
                UnreadableVolumeCause::ReadOnly => SetupDiskReason::ReadOnly,
                UnreadableVolumeCause::ZeroCapacity => SetupDiskReason::ZeroCapacity,
                UnreadableVolumeCause::NoMount => SetupDiskReason::NoMount,
                UnreadableVolumeCause::PermissionDenied | UnreadableVolumeCause::Io => {
                    SetupDiskReason::Unreadable
                }
            },
        }
    }

    pub(crate) fn reason_detail(&self) -> SetupDiskReasonDetail {
        match self {
            Self::NotAbsolute { directory } => SetupDiskReasonDetail::DirectoryUnreadable {
                directory: directory.clone(),
                cause: DirectoryUnreadableCause::NotAbsolute,
                errno: None,
            },
            Self::NotDirectory { directory } => SetupDiskReasonDetail::DirectoryUnreadable {
                directory: directory.clone(),
                cause: DirectoryUnreadableCause::NotDirectory,
                errno: None,
            },
            Self::DirectoryIo {
                directory, errno, ..
            } => SetupDiskReasonDetail::DirectoryUnreadable {
                directory: directory.clone(),
                cause: DirectoryUnreadableCause::Io,
                errno: *errno,
            },
            Self::ReadOnly { directory, volume } => SetupDiskReasonDetail::UnreadableVolume {
                directory: directory.clone(),
                volume: volume.clone(),
                cause: UnreadableVolumeCause::ReadOnly,
                errno: None,
            },
            Self::ZeroCapacity { directory, volume } => SetupDiskReasonDetail::UnreadableVolume {
                directory: directory.clone(),
                volume: volume.clone(),
                cause: UnreadableVolumeCause::ZeroCapacity,
                errno: None,
            },
            Self::NoMount { directory } => SetupDiskReasonDetail::UnreadableVolume {
                directory: directory.clone(),
                volume: None,
                cause: UnreadableVolumeCause::NoMount,
                errno: None,
            },
            Self::Unreadable {
                directory,
                volume,
                cause,
                errno,
                ..
            } => SetupDiskReasonDetail::UnreadableVolume {
                directory: directory.clone(),
                volume: volume.clone(),
                cause: cause.clone(),
                errno: *errno,
            },
        }
    }

    fn with_directory(mut self, path: &Path) -> Self {
        let dir = path.to_string_lossy().into_owned();
        match &mut self {
            Self::ReadOnly { directory, .. }
            | Self::ZeroCapacity { directory, .. }
            | Self::NoMount { directory }
            | Self::Unreadable { directory, .. } => *directory = dir,
            Self::NotAbsolute { .. } | Self::NotDirectory { .. } | Self::DirectoryIo { .. } => {}
        }
        self
    }

    fn with_default_directory(mut self, fallback: &str) -> Self {
        match &mut self {
            Self::NotAbsolute { directory }
            | Self::NotDirectory { directory }
            | Self::DirectoryIo { directory, .. }
            | Self::ReadOnly { directory, .. }
            | Self::ZeroCapacity { directory, .. }
            | Self::NoMount { directory }
            | Self::Unreadable { directory, .. } => {
                if directory.is_empty() {
                    *directory = fallback.to_owned();
                }
            }
        }
        self
    }
}

impl std::fmt::Display for SpaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAbsolute { .. } => f.write_str("准备目录必须为绝对路径"),
            Self::NotDirectory { directory } => write!(f, "准备路径不是目录: {directory}"),
            Self::DirectoryIo { message, .. } => f.write_str(message),
            Self::ReadOnly { .. } => f.write_str("目标磁盘为只读；无法写入准备文件"),
            Self::ZeroCapacity { .. } => {
                f.write_str("无法读取目标磁盘容量；可能未挂载或当前用户无权限")
            }
            Self::NoMount { .. } => f.write_str("找不到目标目录对应的磁盘挂载"),
            Self::Unreadable { message, .. } => f.write_str(message),
        }
    }
}

impl From<SpaceError> for String {
    fn from(error: SpaceError) -> Self {
        error.to_string()
    }
}

fn existing_ancestor(path: &Path) -> Result<PathBuf, SpaceError> {
    if !path.is_absolute() {
        return Err(SpaceError::NotAbsolute {
            directory: path.to_string_lossy().into_owned(),
        });
    }
    let mut current = path;
    loop {
        match fs::metadata(current) {
            Ok(meta) if meta.is_dir() => {
                return dunce::canonicalize(current).map_err(|e| SpaceError::DirectoryIo {
                    directory: current.to_string_lossy().into_owned(),
                    errno: e.raw_os_error(),
                    message: e.to_string(),
                })
            }
            Ok(_) => {
                return Err(SpaceError::NotDirectory {
                    directory: current.to_string_lossy().into_owned(),
                })
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                current = current.parent().ok_or_else(|| SpaceError::DirectoryIo {
                    directory: path.to_string_lossy().into_owned(),
                    errno: None,
                    message: "准备目录没有可访问的父目录".into(),
                })?
            }
            Err(error) => {
                return Err(SpaceError::DirectoryIo {
                    directory: current.to_string_lossy().into_owned(),
                    errno: error.raw_os_error(),
                    message: format!("无法读取准备目录 {}: {error}", current.display()),
                })
            }
        }
    }
}

pub(crate) fn read_space(path: &Path) -> Result<(PathBuf, u64), SpaceError> {
    let target = existing_ancestor(path)?;
    #[cfg(unix)]
    {
        // Ask the file system that actually holds the folder. On macOS, /Users lives on the
        // writable Data volume behind a firmlink, while the only listed mount that prefixes
        // it is the sealed read-only system volume "/", so a mount-table lookup reported
        // "read-only" and the UI showed "free space unknown".
        let space = unix_space(&target).map_err(|err| err.with_directory(path))?;
        let mount = space
            .mount
            .clone()
            .or_else(|| listed_mount(&target).map(|(mount, _)| mount))
            .unwrap_or_else(|| target.clone());
        space_result(mount, space).map_err(|err| err.with_directory(path))
    }
    #[cfg(not(unix))]
    {
        mount_space_result(path, listed_mount(&target))
    }
}

/// One file system's capacity as seen from a folder on it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Space {
    pub total: u64,
    pub available: u64,
    pub read_only: bool,
    /// Where it is mounted, when the platform says so directly (macOS `statfs`).
    pub mount: Option<PathBuf>,
}

#[cfg_attr(unix, allow(dead_code))]
pub(crate) fn mount_space_result(
    directory: &Path,
    mounted: Option<(PathBuf, Space)>,
) -> Result<(PathBuf, u64), SpaceError> {
    let (mount, space) = mounted.ok_or_else(|| SpaceError::NoMount {
        directory: directory.to_string_lossy().into_owned(),
    })?;
    space_result(mount, space).map_err(|err| err.with_directory(directory))
}

pub(crate) fn space_result(mount: PathBuf, space: Space) -> Result<(PathBuf, u64), SpaceError> {
    let mount_str = mount.to_string_lossy().into_owned();
    if space.total == 0 {
        return Err(SpaceError::ZeroCapacity {
            directory: mount_str.clone(),
            volume: Some(mount_str),
        });
    }
    if space.read_only {
        return Err(SpaceError::ReadOnly {
            directory: mount_str.clone(),
            volume: Some(mount_str),
        });
    }
    Ok((mount, space.available))
}

/// The deepest mount in the system disk list that contains `target`.
fn listed_mount(target: &Path) -> Option<(PathBuf, Space)> {
    let disks = sysinfo::Disks::new_with_refreshed_list_specifics(
        sysinfo::DiskRefreshKind::nothing().with_storage(),
    );
    disks
        .list()
        .iter()
        .filter_map(|disk| {
            dunce::canonicalize(disk.mount_point())
                .ok()
                .filter(|mount| target.starts_with(mount))
                .map(|mount| {
                    (
                        mount,
                        Space {
                            total: disk.total_space(),
                            available: disk.available_space(),
                            read_only: disk.is_read_only(),
                            mount: None,
                        },
                    )
                })
        })
        .max_by_key(|(mount, _)| mount.components().count())
}

/// `statvfs` (and on macOS `statfs` for the mount point) of an existing folder.
#[cfg(unix)]
// statvfs field widths differ between Linux and macOS, so the casts are needed on one of them.
#[allow(clippy::unnecessary_cast)]
fn unix_space(target: &Path) -> Result<Space, SpaceError> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(target.as_os_str().as_bytes()).map_err(|_| {
        SpaceError::DirectoryIo {
            directory: target.to_string_lossy().into_owned(),
            errno: None,
            message: "目标目录路径包含空字符".to_owned(),
        }
    })?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        let err = std::io::Error::last_os_error();
        let cause = if err.kind() == ErrorKind::PermissionDenied {
            UnreadableVolumeCause::PermissionDenied
        } else {
            UnreadableVolumeCause::Io
        };
        return Err(SpaceError::Unreadable {
            directory: target.to_string_lossy().into_owned(),
            volume: None,
            cause,
            errno: err.raw_os_error(),
            message: format!("无法读取目标磁盘容量：{err} / Cannot read free space"),
        });
    }
    let unit = if stat.f_frsize > 0 {
        stat.f_frsize as u64
    } else {
        stat.f_bsize as u64
    };
    Ok(Space {
        total: (stat.f_blocks as u64).saturating_mul(unit),
        available: (stat.f_bavail as u64).saturating_mul(unit),
        read_only: stat.f_flag as u64 & libc::ST_RDONLY as u64 != 0,
        mount: statfs_mount(&path),
    })
}

#[cfg(target_os = "macos")]
fn statfs_mount(path: &std::ffi::CStr) -> Option<PathBuf> {
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(path.as_ptr(), &mut stat) } != 0 {
        return None;
    }
    let name = unsafe { std::ffi::CStr::from_ptr(stat.f_mntonname.as_ptr()) };
    let name = name.to_str().ok()?;
    (!name.is_empty()).then(|| PathBuf::from(name))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn statfs_mount(_path: &std::ffi::CStr) -> Option<PathBuf> {
    None
}

pub(crate) fn measure(
    plan: &mut Plan,
    reader: impl Fn(&Path) -> Result<(PathBuf, u64), SpaceError>,
) {
    let mut grouped: Vec<SetupDiskVolume> = vec![];
    let mut errors: Vec<SpaceError> = vec![];
    for mut volume in plan.report.volumes.drain(..) {
        match reader(Path::new(&volume.directory)) {
            Ok((mount, available)) => {
                let mount = mount.to_string_lossy().into_owned();
                if let Some(existing) = grouped
                    .iter_mut()
                    .find(|v| v.mount_point.as_deref() == Some(&mount))
                {
                    existing.required_additional_bytes_estimate = existing
                        .required_additional_bytes_estimate
                        .saturating_add(volume.required_additional_bytes_estimate);
                    existing.available_bytes =
                        Some(existing.available_bytes.unwrap_or(available).min(available));
                } else {
                    volume.mount_point = Some(mount);
                    volume.available_bytes = Some(available);
                    grouped.push(volume);
                }
            }
            Err(error) => {
                errors.push(error.with_default_directory(&volume.directory));
                grouped.push(volume);
            }
        }
    }
    plan.report.volumes = grouped;

    let low_details: Vec<SetupDiskReasonDetail> = plan
        .report
        .volumes
        .iter()
        .filter(|v| {
            v.available_bytes
                .is_some_and(|avail| avail < v.required_additional_bytes_estimate)
        })
        .map(|v| SetupDiskReasonDetail::InsufficientVolume {
            volume: v.mount_point.clone().unwrap_or_else(|| v.directory.clone()),
            available_bytes: v.available_bytes.unwrap_or(0),
            required_bytes: v.required_additional_bytes_estimate,
        })
        .collect();

    if !errors.is_empty() {
        plan.report.status = "unknown".into();
        plan.report.reason = errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("；");
        let mut codes = vec![errors[0].reason_code()];
        let mut details: Vec<SetupDiskReasonDetail> = Vec::new();
        for error in &errors {
            let detail = error.reason_detail();
            let duplicate = details.iter().any(|existing| match (existing, &detail) {
                (
                    SetupDiskReasonDetail::UnreadableVolume {
                        volume: Some(ev),
                        cause: ec,
                        errno: ee,
                        ..
                    },
                    SetupDiskReasonDetail::UnreadableVolume {
                        volume: Some(dv),
                        cause: dc,
                        errno: de,
                        ..
                    },
                ) => ev == dv && ec == dc && ee == de,
                _ => existing == &detail,
            });
            if !duplicate {
                details.push(detail);
            }
        }
        if !low_details.is_empty() {
            codes.push(SetupDiskReason::Insufficient);
            details.extend(low_details);
        }
        plan.report.reason_codes = codes;
        plan.report.reason_details = details;
        return;
    }

    if low_details.is_empty() {
        plan.report.status = "ready".into();
        plan.report.reason = "按现有分片/断点文件扣减后的空间估计通过；GGUF有效性由上游继续核验，依赖下载、模型质量与运行容量另行验证。".into();
        plan.report.reason_codes = vec![];
        plan.report.reason_details = vec![];
    } else {
        plan.report.status = "insufficient".into();
        plan.report.reason = low_details
            .iter()
            .filter_map(|detail| match detail {
                SetupDiskReasonDetail::InsufficientVolume {
                    volume,
                    available_bytes,
                    required_bytes,
                } => Some(format!(
                    "{} 可用 {:.2} GB，预计还需 {:.2} GB。",
                    volume,
                    *available_bytes as f64 / GB as f64,
                    *required_bytes as f64 / GB as f64
                )),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ");
        plan.report.reason_codes = vec![SetupDiskReason::Insufficient];
        plan.report.reason_details = low_details;
    }
}

struct PlanError {
    code: SetupDiskReason,
    detail: SetupDiskReasonDetail,
    message: String,
}

impl PlanError {
    fn configuration(message: String) -> Self {
        Self {
            code: SetupDiskReason::Configuration,
            detail: SetupDiskReasonDetail::Configuration {
                message: message.clone(),
            },
            message,
        }
    }

    fn backends(message: String) -> Self {
        Self {
            code: SetupDiskReason::Backends,
            detail: SetupDiskReasonDetail::Backends {
                message: message.clone(),
            },
            message,
        }
    }
}

fn plan_with_local_detailed(
    profile: &ServiceProfile,
    family: &str,
    quant: &str,
    images: bool,
    local: Option<&crate::local_model::LocalModelRequest>,
) -> Result<Plan, PlanError> {
    let root = processes::runtime_dir(profile).map_err(PlanError::configuration)?;
    let mut system = sysinfo::System::new();
    system.refresh_memory();
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let avx512 = std::is_x86_feature_detected!("avx512f");
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let avx512 = false;
    let mut settings = settings().map_err(PlanError::configuration)?;
    let (_, names, _, _) = model_spec(family, quant).map_err(PlanError::configuration)?;
    settings.reusable_directory =
        configured_model_directory(profile, &names).map_err(PlanError::configuration)?;
    if let Some(local) = local {
        if family == dsv41::FAMILY {
            // setup.py takes DeepSeek files already here (four-shard, re-published shard 1, six-shard, Unsloth's UD-IQ1)
            // with --gguf-dir from Strata 0.2.9 on.
            let release = crate::discovery::release_version(
                &root,
                crate::discovery::runtime_version(&root, None).as_deref(),
            );
            if !crate::engine_version_at_least(release.as_deref(), &dsv41::LOCAL_RELEASE) {
                return Err(PlanError::backends(format!(
                    "DeepSeek-V4.1-Flash 使用已有模型需要 Strata 0.2.9 或更新版本（当前：{0}）；请先更新 Strata / Using DeepSeek-V4.1-Flash files you already have needs Strata 0.2.9 or newer (current: {0}); update Strata first",
                    release.as_deref().unwrap_or("未知 / unknown")
                )));
            }
        }
        let group =
            crate::local_model::setup_group(local, family, quant).map_err(PlanError::backends)?;
        let directory = PathBuf::from(local.gguf_directory.trim());
        let data = crate::local_model::setup_mtp_data(local).map_err(PlanError::backends)?;
        let renamed = crate::local_model::renamed_copy(&directory, &group);
        // A renamed copy's --data-dir is a new folder of its own: setup keeps the other data folders where they are.
        // NVFP4 packs are found by --data-dir only (no --gguf-dir to move away): prepare_plan checks the folders.
        if let Some(data) = data
            .as_ref()
            .filter(|_| renamed.is_none() && family != nvfp4::FAMILY)
        {
            if let Some(hazard) = crate::local_model::migration_hazard(&directory, data) {
                return Err(PlanError::backends(hazard));
            }
        }
        settings.local_gguf_directory = Some(directory);
        settings.local_data_directory = data;
        settings.local_renamed = renamed;
    }
    let mut result = prepare_plan(
        &root,
        family,
        quant,
        images,
        &settings,
        system.total_memory() as f64 / (1_u64 << 30) as f64,
        avx512,
    )
    .map_err(PlanError::backends)?;
    measure(&mut result, read_space);
    Ok(result)
}

/// Setup plan; for 「使用已有模型」 the chosen `--gguf-dir` and the MTP data folder are validated first.
pub(crate) fn plan_with_local(
    profile: &ServiceProfile,
    family: &str,
    quant: &str,
    images: bool,
    local: Option<&crate::local_model::LocalModelRequest>,
) -> Result<Plan, String> {
    plan_with_local_detailed(profile, family, quant, images, local).map_err(|error| error.message)
}

pub(crate) fn preflight_with_local(
    profile: &ServiceProfile,
    family: &str,
    quant: &str,
    images: bool,
    local: Option<&crate::local_model::LocalModelRequest>,
) -> SetupDiskPreflight {
    match plan_with_local_detailed(profile, family, quant, images, local) {
        Ok(plan) => plan.report,
        Err(error) => SetupDiskPreflight {
            status: "unknown".into(),
            data_directory: String::new(),
            model_directory: String::new(),
            model_download_bytes_estimate: None,
            reusable_model_bytes: 0,
            additional_bytes_estimate: None,
            estimate: true,
            volumes: vec![],
            reason: error.message,
            reason_codes: vec![error.code],
            reason_details: vec![error.detail],
            source: SOURCE.into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuntimeState;

    struct Fixture {
        _temp: tempfile::TempDir,
        root: PathBuf,
        data: PathBuf,
    }
    fn fixture() -> Fixture {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runtime");
        let data = temp.path().join("data");
        fs::create_dir_all(root.join("serve")).unwrap();
        fs::create_dir_all(&data).unwrap();
        fs::write(
            root.join("setup.py"),
            b"raise Exception('must not execute')",
        )
        .unwrap();
        fs::write(root.join("serve/server.py"), b"# never execute").unwrap();
        Fixture {
            _temp: temp,
            root,
            data,
        }
    }
    fn make_plan(f: &Fixture) -> Plan {
        prepare_plan(
            &f.root,
            "qwen",
            "IQ3_S",
            false,
            &Settings {
                data_dir: Some(f.data.clone()),
                installs: vec![],
                ..Settings::default()
            },
            64.0,
            false,
        )
        .unwrap()
    }
    fn files(f: &Fixture, complete: bool) -> PathBuf {
        let dir = f.data.join("models/IQ3_S");
        fs::create_dir_all(&dir).unwrap();
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        fs::write(dir.join(&names[0]), vec![1; 4096]).unwrap();
        if complete {
            fs::write(dir.join(&names[1]), vec![2; 8192]).unwrap();
        }
        dir
    }

    #[test]
    fn the_newer_of_the_terminal_and_app_data_folders_wins() {
        let temp = tempfile::tempdir().unwrap();
        let terminal = temp.path().join("settings.json");
        let app = temp.path().join("app-settings.json");
        let (mine, theirs) = (temp.path().join("mine"), temp.path().join("theirs"));
        fs::create_dir_all(&theirs).unwrap();
        let write = |path: &Path, folder: &Path, at: f64| {
            fs::write(
                path,
                serde_json::to_vec(
                    &serde_json::json!({"data_dir": folder, "data_dir_at": at, "installs": ["i"]}),
                )
                .unwrap(),
            )
            .unwrap();
        };
        write(&terminal, &mine, 100.0);
        write(&app, &theirs, 200.0);
        let s = settings_from(&terminal, Some(&app)).unwrap();
        assert_eq!(s.data_dir.as_deref(), Some(theirs.as_path()));
        assert_eq!(s.installs, [PathBuf::from("i")]);
        // The Terminal's later choice wins.
        write(&terminal, &mine, 300.0);
        assert_eq!(
            settings_from(&terminal, Some(&app)).unwrap().data_dir,
            Some(mine.clone())
        );
        // A newer app folder that is gone (a disconnected disk) is never adopted.
        write(&app, &temp.path().join("unplugged"), 400.0);
        assert_eq!(
            settings_from(&terminal, Some(&app)).unwrap().data_dir,
            Some(mine.clone())
        );
        // Only the app names a folder.
        fs::remove_file(&terminal).unwrap();
        write(&app, &theirs, 1.0);
        assert_eq!(
            settings_from(&terminal, Some(&app)).unwrap().data_dir,
            Some(theirs.clone())
        );
        assert_eq!(settings_from(&terminal, None).unwrap().data_dir, None);
    }

    #[test]
    fn fresh_download_is_an_explicit_estimate_and_not_a_ram_promise() {
        let f = fixture();
        let p = make_plan(&f);
        assert_eq!(p.report.model_download_bytes_estimate, Some(83_600_000_000));
        assert_eq!(p.report.additional_bytes_estimate, Some(93_600_000_000));
        assert!(p.report.estimate);
        assert!(p.report.source.contains("do not guarantee RAM/VRAM"));
    }

    #[test]
    fn existing_complete_files_need_no_second_weight_copy_or_done_markers() {
        let f = fixture();
        let dir = files(&f, true);
        fs::create_dir_all(f.data.join("mtp/rt")).unwrap();
        fs::write(f.data.join("mtp/rt/experts.bin"), b"existing draft").unwrap();
        // A stale .part beside a complete file is not counted again.
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        fs::write(dir.join(format!("{}.part", names[0])), vec![0; 1024]).unwrap();
        let mut p = make_plan(&f);
        measure(&mut p, |_| {
            Ok((
                PathBuf::from(if cfg!(windows) { "C:/" } else { "/" }),
                5 * GB,
            ))
        });
        // Strata's own folder: upstream finds the shards itself; no --gguf-dir, so a
        // damaged shard is deleted and downloaded again instead of failing every retry.
        assert!(p.gguf_directory.is_none());
        assert_eq!(p.data_directory, f.data);
        assert_eq!(p.report.model_download_bytes_estimate, Some(0));
        assert_eq!(p.report.reusable_model_bytes, 12288);
        assert_eq!(p.report.additional_bytes_estimate, Some(4 * GB));
        assert_eq!(p.report.status, "ready");
        p.require_space().unwrap();
    }

    #[test]
    fn partial_download_counts_done_files_and_resume_bytes_once() {
        let f = fixture();
        let dir = files(&f, false);
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        fs::write(dir.join(format!("{}.done", names[0])), b"finished").unwrap();
        fs::write(dir.join(format!("{}.part", names[0])), vec![0; 500]).unwrap();
        fs::write(dir.join(format!("{}.part", names[1])), vec![0; 2048]).unwrap();
        let p = make_plan(&f);
        assert!(p.gguf_directory.is_none());
        assert_eq!(p.report.reusable_model_bytes, 6144);
        assert_eq!(
            p.report.model_download_bytes_estimate,
            Some(83_600_000_000 - 6144)
        );
    }

    #[test]
    fn complete_install_from_another_data_directory_stays_in_place() {
        let f = fixture();
        let other = f._temp.path().join("existing-runtime");
        let tag = other.join("models/IQ3_S");
        fs::create_dir_all(&tag).unwrap();
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        for name in names {
            fs::write(
                tag.join(name),
                b"existing weights validated later by upstream",
            )
            .unwrap();
        }
        let p = prepare_plan(
            &f.root,
            "qwen",
            "IQ3_S",
            false,
            &Settings {
                data_dir: Some(f.data.clone()),
                installs: vec![other.clone()],
                ..Settings::default()
            },
            64.0,
            false,
        )
        .unwrap();
        assert_eq!(p.data_directory, other);
        // --data-dir already points setup at <other>/models/<tag>.
        assert!(p.gguf_directory.is_none());
        assert!(tag.is_dir());
        assert_eq!(p.report.model_download_bytes_estimate, Some(0));
    }

    #[test]
    fn swift_iq3_s_uses_the_official_family_paths_and_resource_estimate() {
        let (tag, names, download, arena) = model_spec("swift", "IQ3_S").unwrap();
        assert_eq!(tag, "swift-IQ3_S");
        assert_eq!(names.len(), 2);
        assert!(names
            .iter()
            .all(|name| name.starts_with("Swift-Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-")));
        assert_eq!(download, 83_600_000_000);
        assert_eq!(arena, 50.3);
    }

    #[test]
    fn qwen36_uses_single_unsloth_gguf_and_own_path_sizes() {
        let (tag, names, download, arena) = model_spec("qwen36", "UD-Q4_K_XL").unwrap();
        assert_eq!(tag, "qwen36-UD-Q4_K_XL");
        assert_eq!(names, vec!["Qwen3.6-35B-A3B-UD-Q4_K_XL.gguf".to_string()]);
        assert_eq!(download, 22_853_663_008);
        assert_eq!(arena, 22.9);
        assert!(model_spec("qwen36", "IQ3_S").is_err());
    }

    #[test]
    fn gyro_uses_single_gguf_and_verified_sizes() {
        let (tag, names, download, arena) = model_spec("gyro", "TQ1_0").unwrap();
        assert_eq!(tag, "gyro-TQ1_0");
        assert_eq!(
            names,
            vec!["Qwen3.8-Flash-Next-Gyro-S-TQ1_0.gguf".to_string()]
        );
        assert_eq!(download, 58_487_015_808);
        assert!((arena - 25.8).abs() < 1e-9);
        let (tag, names, download, arena) = model_spec("gyro", "TQ2_0").unwrap();
        assert_eq!(tag, "gyro-TQ2_0");
        assert_eq!(
            names,
            vec!["Qwen3.8-Flash-Next-Gyro-M-TQ2_0.gguf".to_string()]
        );
        assert_eq!(download, 91_965_774_272);
        assert!((arena - 32.1).abs() < 1e-9);
        assert!(model_spec("gyro", "IQ3_S").is_err());
    }

    #[test]
    fn unsloth_higher_quants_use_six_shards_and_setup_sizes() {
        let (tag, names, download, arena) = model_spec("unsloth", "UD-Q5_K_XL").unwrap();
        assert_eq!(tag, "unsloth-UD-Q5_K_XL");
        assert_eq!(names.len(), 6);
        assert_eq!(
            names[0],
            "Qwen3.8-Flash-Next-UD-Q5_K_XL-00001-of-00006.gguf"
        );
        assert_eq!(
            names[5],
            "Qwen3.8-Flash-Next-UD-Q5_K_XL-00006-of-00006.gguf"
        );
        assert_eq!(download, 158_300_000_000);
        assert!((arena - 98.4).abs() < 1e-9);
        let (_, q6, d6, a6) = model_spec("unsloth", "UD-Q6_K_XL").unwrap();
        assert_eq!(q6.len(), 6);
        assert_eq!(d6, 169_200_000_000);
        assert!((a6 - 109.2).abs() < 1e-9);
        let (_, q8, d8, a8) = model_spec("unsloth", "Q8_0").unwrap();
        assert_eq!(q8[0], "Qwen3.8-Flash-Next-Q8_0-00001-of-00006.gguf");
        assert_eq!(d8, 188_200_000_000);
        assert!((a8 - 128.3).abs() < 1e-9);
        let (_, iq4, _, _) = model_spec("unsloth", "UD-IQ4_XS").unwrap();
        assert_eq!(iq4.len(), 3);
        let (_, q4, _, _) = model_spec("unsloth", "UD-Q4_K_XL").unwrap();
        assert_eq!(q4.len(), 4);
    }

    #[test]
    fn unsloth_v31_sets_use_shared_table_sizes_and_hub_file_names() {
        let (tag, names, download, arena) = model_spec("unsloth", "UD-IQ1_M").unwrap();
        assert_eq!(tag, "unsloth-UD-IQ1_M");
        assert_eq!(names.len(), 3);
        assert_eq!(names[0], "Qwen3.8-Flash-Next-UD-IQ1_M-00001-of-00003.gguf");
        assert_eq!(download, 68_000_000_000);
        assert!((arena - 34.8).abs() < 1e-9);
        let (_, iq4v31, d31, a31) = model_spec("unsloth", "UD-IQ4_XS-v31").unwrap();
        assert_eq!(iq4v31.len(), 4);
        assert_eq!(
            iq4v31[0],
            "Qwen3.8-Flash-Next-UD-IQ4_XS-00001-of-00004.gguf"
        );
        assert_eq!(
            iq4v31[3],
            "Qwen3.8-Flash-Next-UD-IQ4_XS-00004-of-00004.gguf"
        );
        assert_eq!(d31, 93_700_000_000);
        assert!((a31 - 60.4).abs() < 1e-9);
        let siblings = unsloth_v31_table_siblings("unsloth-UD-IQ1_M").unwrap();
        assert!(siblings.contains(&"unsloth-UD-Q2_0"));
        assert!(!siblings.contains(&"unsloth-UD-IQ4_XS-v31"));
        let siblings_b = unsloth_v31_table_siblings("unsloth-UD-IQ4_XS-v31").unwrap();
        assert!(siblings_b.contains(&"unsloth-UD-Q2_K_XL"));
        assert_eq!(unsloth_v31_table_siblings("unsloth-UD-IQ4_XS"), None);
    }

    #[test]
    fn profile_weights_outside_remembered_roots_are_reused_without_moving_the_model_tree() {
        let f = fixture();
        let other = f._temp.path().join("my-existing-assets");
        let directory = other.join("models/custom-folder");
        fs::create_dir_all(&directory).unwrap();
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        for name in &names {
            fs::write(
                directory.join(name),
                b"existing shard, validated by upstream later",
            )
            .unwrap();
        }
        let config = f.root.join("strata-existing.json");
        fs::write(&config, serde_json::to_vec(&serde_json::json!({"cwd":f.root,"args":["--native",directory.join(&names[0]),"--ple-gguf",directory.join(&names[1])]})).unwrap()).unwrap();
        let profile = ServiceProfile {
            id: "existing".into(),
            name: "existing".into(),
            base_url: "http://127.0.0.1:19973".into(),
            install_dir: f.root.to_string_lossy().into(),
            config_path: config.to_string_lossy().into(),
            python_path: String::new(),
            managed: true,
        };
        let reuse = configured_model_directory(&profile, &names).unwrap();
        assert_eq!(reuse.as_ref(), Some(&directory));
        let settings = Settings {
            data_dir: Some(f.data.clone()),
            reusable_directory: reuse,
            ..Settings::default()
        };
        let p = prepare_plan(&f.root, "qwen", "IQ3_S", false, &settings, 64.0, false).unwrap();
        assert_eq!(p.data_directory, other);
        assert_eq!(p.gguf_directory, Some(directory));
        assert_eq!(p.report.model_download_bytes_estimate, Some(0));
        assert!(config.is_file());
    }

    #[test]
    fn an_existing_local_model_is_used_in_place_with_the_mtp_data_folder() {
        // #75 「使用已有模型」: setup.py --gguf-dir <chosen> --data-dir <folder holding mtp/rt>.
        let f = fixture();
        let chosen = f._temp.path().join("downloads").join("gguf");
        fs::create_dir_all(&chosen).unwrap();
        let (_, names, _, _) = model_spec("qwen", "IQ3_S").unwrap();
        for name in &names {
            fs::write(chosen.join(name), b"shard").unwrap();
        }
        let mtp_data = f._temp.path().join("mtp-home");
        fs::create_dir_all(mtp_data.join("mtp/rt")).unwrap();
        fs::write(mtp_data.join("mtp/rt/experts.bin"), b"x").unwrap();
        let settings = Settings {
            data_dir: Some(f.data.clone()),
            local_gguf_directory: Some(chosen.clone()),
            local_data_directory: Some(mtp_data.clone()),
            ..Settings::default()
        };
        let p = prepare_plan(&f.root, "qwen", "IQ3_S", false, &settings, 64.0, false).unwrap();
        assert_eq!(p.gguf_directory, Some(chosen.clone()));
        assert_eq!(p.data_directory, mtp_data);
        assert_eq!(p.report.model_download_bytes_estimate, Some(0));
        // The chosen MTP layer is reused: only the 2 GB working margin, not the 8 GB download.
        let mtp_volume = p
            .report
            .volumes
            .iter()
            .find(|v| v.directory == mtp_data.join("mtp").to_string_lossy())
            .unwrap();
        assert_eq!(mtp_volume.required_additional_bytes_estimate, 2 * GB);
        // Without an MTP folder the default data folder is kept (MTP will be downloaded there).
        let settings = Settings {
            data_dir: Some(f.data.clone()),
            local_gguf_directory: Some(chosen.clone()),
            ..Settings::default()
        };
        let p = prepare_plan(&f.root, "qwen", "IQ3_S", false, &settings, 64.0, false).unwrap();
        assert_eq!(p.gguf_directory, Some(chosen));
        assert_eq!(p.data_directory, f.data);
    }

    #[test]
    fn a_renamed_copy_gets_its_own_data_folder_and_never_the_official_pack_of_its_size() {
        // Upstream #5052: setup.py reuses packs/<tag> by size, so a renamed IQ3_S beside an installed one ran the old model.
        let f = fixture();
        let models = f.data.join("models").join("tuned");
        fs::create_dir_all(&models).unwrap();
        for i in 1..=2 {
            fs::write(
                models.join(format!(
                    "Qwen3.8-Flash-Next-GSQ-RCO-tuned-IQ3_S-0000{i}-of-00002.gguf"
                )),
                b"shard",
            )
            .unwrap();
        }
        let official_pack = f.data.join("packs").join("iq3_s");
        fs::create_dir_all(&official_pack).unwrap();
        fs::write(official_pack.join("experts.bin"), b"x").unwrap();
        fs::write(official_pack.join("index.txt"), b"x").unwrap();
        fs::create_dir_all(f.data.join("mtp/rt")).unwrap();
        fs::write(f.data.join("mtp/rt/experts.bin"), b"x").unwrap();
        let group = crate::local_model::LocalModelGroup {
            id: String::new(),
            name: "Qwen3.8-Flash-Next-GSQ-RCO-tuned-IQ3_S".into(),
            first_shard: String::new(),
            quant: Some("IQ3_S".into()),
            kind: "renamed".into(),
            family: Some("qwen".into()),
            shards: vec![],
            total_bytes: 0,
            complete: true,
            installable: true,
            warnings: vec![],
            problems: vec![],
        };
        let copy = crate::local_model::renamed_copy(&models, &group).unwrap();
        let settings = Settings {
            data_dir: Some(f.data.clone()),
            local_gguf_directory: Some(models.clone()),
            local_renamed: Some(copy.clone()),
            ..Settings::default()
        };
        let p = prepare_plan(&f.root, "qwen", "IQ3_S", false, &settings, 64.0, false).unwrap();
        let own = f
            .data
            .join("local")
            .join("qwen3.8-flash-next-gsq-rco-tuned-iq3_s");
        assert_eq!(p.data_directory, own);
        assert_eq!(p.gguf_directory, Some(models));
        assert_eq!(p.renamed, Some((copy, f.data.clone())));
        assert_eq!(p.report.data_directory, own.to_string_lossy());
        assert!(p
            .report
            .volumes
            .iter()
            .all(|v| v.directory != official_pack.to_string_lossy()));
        // The data folder's MTP layer is linked in: the 2 GB margin, not the 8 GB download.
        assert!(p
            .report
            .volumes
            .iter()
            .any(|v| v.directory == f.data.join("mtp").to_string_lossy()
                && v.required_additional_bytes_estimate == 2 * GB));
        // The same files under their official name keep the official pack.
        let official = Settings {
            local_renamed: None,
            ..settings
        };
        let p = prepare_plan(&f.root, "qwen", "IQ3_S", false, &official, 64.0, false).unwrap();
        assert_eq!(p.data_directory, f.data);
        assert!(p.renamed.is_none());
    }

    #[test]
    fn mixed_volumes_are_checked_independently_and_same_volume_is_summed() {
        let f = fixture();
        let mut p = make_plan(&f);
        measure(&mut p, |path| {
            if path.starts_with(&f.root) {
                Ok((PathBuf::from("runtime-volume"), 500 * GB))
            } else {
                Ok((PathBuf::from("data-volume"), 20 * GB))
            }
        });
        assert_eq!(p.report.volumes.len(), 2);
        assert_eq!(p.report.status, "insufficient");
        assert_eq!(
            p.report
                .volumes
                .iter()
                .find(|v| v.mount_point.as_deref() == Some("data-volume"))
                .unwrap()
                .required_additional_bytes_estimate,
            91_600_000_000
        );
        assert!(p.require_space().unwrap_err().contains("未启动下载"));
    }

    #[test]
    fn missing_mount_or_permission_failure_is_unknown_and_rejects_preparation() {
        let f = fixture();
        let mut no_mount_plan = make_plan(&f);
        measure(&mut no_mount_plan, |path| {
            Err(SpaceError::NoMount {
                directory: path.to_string_lossy().into_owned(),
            })
        });
        assert_eq!(no_mount_plan.report.status, "unknown");
        assert!(no_mount_plan
            .report
            .volumes
            .iter()
            .all(|v| v.available_bytes.is_none()));
        assert_eq!(
            no_mount_plan.report.reason_codes,
            vec![SetupDiskReason::NoMount]
        );
        assert_eq!(
            no_mount_plan.report.reason_details[0],
            SetupDiskReasonDetail::UnreadableVolume {
                directory: no_mount_plan.report.volumes[0].directory.clone(),
                volume: None,
                cause: UnreadableVolumeCause::NoMount,
                errno: None,
            }
        );
        assert!(no_mount_plan
            .require_space()
            .unwrap_err()
            .contains("找不到目标目录对应的磁盘挂载"));

        let mut perm_plan = make_plan(&f);
        measure(&mut perm_plan, |path| {
            Err(SpaceError::Unreadable {
                directory: path.to_string_lossy().into_owned(),
                volume: None,
                cause: UnreadableVolumeCause::PermissionDenied,
                errno: Some(13),
                message: "permission denied".into(),
            })
        });
        assert_eq!(perm_plan.report.status, "unknown");
        assert!(perm_plan
            .report
            .volumes
            .iter()
            .all(|v| v.available_bytes.is_none()));
        assert_eq!(
            perm_plan.report.reason_codes,
            vec![SetupDiskReason::Unreadable]
        );
        assert_eq!(
            perm_plan.report.reason_details[0],
            SetupDiskReasonDetail::UnreadableVolume {
                directory: perm_plan.report.volumes[0].directory.clone(),
                volume: None,
                cause: UnreadableVolumeCause::PermissionDenied,
                errno: Some(13),
            }
        );
        assert!(perm_plan
            .require_space()
            .unwrap_err()
            .contains("permission denied"));
    }

    #[test]
    fn q2_conversion_and_low_ram_pack_are_separate_disk_estimates() {
        let f = fixture();
        let settings = Settings {
            data_dir: Some(f.data.clone()),
            installs: vec![],
            ..Settings::default()
        };
        let q2 = prepare_plan(&f.root, "qwen", "Q2_0", false, &settings, 64.0, true).unwrap();
        assert_eq!(q2.report.additional_bytes_estimate, Some(116_400_000_000));
        let small_ram =
            prepare_plan(&f.root, "qwen", "IQ3_S", false, &settings, 32.0, false).unwrap();
        assert_eq!(
            small_ram.report.additional_bytes_estimate,
            Some(144_900_000_000)
        );
    }

    #[test]
    fn free_space_comes_from_the_folder_file_system_not_a_read_only_parent_mount() {
        // macOS: "/" is the sealed read-only system volume; /Users is on the writable Data
        // volume. The folder's own file system decides, not the listed "/" mount.
        let data = Space {
            total: 994_662_584_320,
            available: 512_000_000_000,
            read_only: false,
            mount: Some(PathBuf::from("/System/Volumes/Data")),
        };
        assert_eq!(
            space_result(PathBuf::from("/System/Volumes/Data"), data.clone()).unwrap(),
            (PathBuf::from("/System/Volumes/Data"), 512_000_000_000)
        );
        let sealed = Space {
            read_only: true,
            ..data.clone()
        };
        assert!(space_result(PathBuf::from("/"), sealed)
            .unwrap_err()
            .to_string()
            .contains("只读"));
        assert!(space_result(PathBuf::from("/"), Space { total: 0, ..data })
            .unwrap_err()
            .to_string()
            .contains("容量"));
    }

    #[cfg(unix)]
    #[test]
    fn unix_space_reads_a_writable_folder_and_its_missing_children() {
        let temp = tempfile::tempdir().unwrap();
        let space = unix_space(temp.path()).unwrap();
        assert!(space.total > 0 && space.available > 0 && !space.read_only);
        #[cfg(target_os = "macos")]
        assert!(space
            .mount
            .as_ref()
            .is_some_and(|mount| mount.is_absolute()));
        // A folder that does not exist yet is measured on its nearest existing parent.
        let missing = temp
            .path()
            .join("Library/Application Support/io.strata.manager/runtimes/Strata-data");
        let (mount, available) = read_space(&missing).unwrap();
        assert!(mount.is_absolute() && available > 0);
        assert!(!temp.path().join("Library").exists());
    }

    #[test]
    fn real_read_only_free_space_probe_resolves_the_target_parent_volume() {
        let f = fixture();
        let before = fs::read_dir(&f.data).unwrap().count();
        let (mount, available) = read_space(&f.data.join("not-created/model")).unwrap();
        assert!(mount.is_absolute());
        assert!(available > 0);
        assert_eq!(fs::read_dir(&f.data).unwrap().count(), before);
        assert!(!f.data.join("not-created").exists());
        println!(
            "read-only disk probe: mount={} available_bytes={available}",
            mount.display()
        );
    }

    #[test]
    fn low_or_unknown_space_stops_run_setup_before_tasks_backups_or_processes() {
        for unknown in [false, true] {
            let f = fixture();
            fs::write(f.root.join("strata-original.json"), b"preserve exact bytes").unwrap();
            let state = RuntimeState::open(f._temp.path().join("manager-data")).unwrap();
            let profile = ServiceProfile {
                id: "disk-isolated".into(),
                name: "disk fixture".into(),
                base_url: "http://127.0.0.1:19973".into(),
                install_dir: f.root.to_string_lossy().into(),
                config_path: String::new(),
                python_path: "must-not-start-python".into(),
                managed: true,
            };
            let mut p = make_plan(&f);
            measure(&mut p, |path| {
                if unknown {
                    Err(SpaceError::Unreadable {
                        directory: path.to_string_lossy().into_owned(),
                        volume: None,
                        cause: UnreadableVolumeCause::PermissionDenied,
                        errno: Some(13),
                        message: "permission denied".into(),
                    })
                } else {
                    Ok((PathBuf::from("test-volume"), GB))
                }
            });
            if unknown {
                assert_eq!(p.report.reason_codes, vec![SetupDiskReason::Unreadable]);
                assert_eq!(
                    p.report.reason_details[0],
                    SetupDiskReasonDetail::UnreadableVolume {
                        directory: p.report.volumes[0].directory.clone(),
                        volume: None,
                        cause: UnreadableVolumeCause::PermissionDenied,
                        errno: Some(13),
                    }
                );
            } else {
                assert_eq!(p.report.reason_codes, vec![SetupDiskReason::Insufficient]);
                assert!(matches!(
                    &p.report.reason_details[0],
                    SetupDiskReasonDetail::InsufficientVolume { volume, available_bytes, .. }
                        if volume == "test-volume" && *available_bytes == GB
                ));
            }
            let error = crate::run_setup_with_preflight(
                state.clone(),
                profile,
                "qwen".into(),
                "IQ3_S".into(),
                8192,
                false,
                |_, _, _, _| Ok(p),
            )
            .err()
            .expect("space preflight must reject setup");
            assert!(error.contains("未启动下载或准备任务"));
            assert!(state.tasks.lock().unwrap().is_empty());
            assert!(state.processes.lock().unwrap().is_empty());
            assert_eq!(
                fs::read(f.root.join("strata-original.json")).unwrap(),
                b"preserve exact bytes"
            );
            assert_eq!(fs::read_dir(&f.root).unwrap().count(), 3);
        }
    }

    #[test]
    fn deepseek41_setup_gates_release_context_and_pack_limit_before_any_task() {
        let f = fixture();
        let state = RuntimeState::open(f._temp.path().join("manager-data")).unwrap();
        let profile = ServiceProfile {
            id: "dsv41-gate".into(),
            name: "dsv41 fixture".into(),
            base_url: "http://127.0.0.1:19974".into(),
            install_dir: f.root.to_string_lossy().into(),
            config_path: String::new(),
            python_path: "must-not-start-python".into(),
            managed: true,
        };
        let run = |context: u32, images: bool| {
            crate::run_setup_with_preflight(
                state.clone(),
                profile.clone(),
                "deepseek41".into(),
                "IST-DAS-2.00bpw".into(),
                context,
                images,
                |_, _, _, _| Err("preflight must not run".into()),
            )
            .err()
            .expect("the gate must reject setup")
        };
        let marker = |version: &str| {
            fs::write(
                f.root.join(crate::discovery::RELEASE_MARKER),
                format!(r#"{{"version":"{version}"}}"#),
            )
            .unwrap()
        };
        marker("0.2.4");
        assert!(run(8192, false).contains("需要 Strata 0.2.5"));
        marker("0.2.6");
        assert!(run(32768, false).contains("需要 Strata 0.2.7"));
        assert!(run(8192, true).contains("不支持图像"));
        // Past the gate the (failing) preflight runs: nothing else was started.
        assert_eq!(run(8192, false), "preflight must not run");
        // 0.2.7 (dsv41_context.py): 8K to 1M, text only.
        marker("0.2.7");
        assert_eq!(run(524_288, false), "preflight must not run");
        assert_eq!(run(1_048_576, false), "preflight must not run");
        assert!(run(1_048_576 + 512, false).contains("512–1048576"));
        assert!(run(768, false).contains("至少 1024"));
        assert!(run(32768, true).contains("不支持图像"));
        // A pack from an earlier install caps it at what its ds4.txt says, before any task.
        let set = crate::disk::dsv41::set("IST-DAS-2.00bpw").unwrap();
        let pack = f.data.join("packs").join(set.tag().to_lowercase());
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("ds4.txt"), "max_position_embeddings 262144\n").unwrap();
        let error = crate::run_setup_with_preflight(
            state.clone(),
            profile.clone(),
            "deepseek41".into(),
            "IST-DAS-2.00bpw".into(),
            524_288,
            false,
            |_, _, _, _| {
                let mut plan = make_plan(&f);
                plan.report.status = "ready".into();
                Ok(plan)
            },
        )
        .err()
        .expect("the pack limit must reject setup");
        assert!(error.contains("最多读取 262144"), "{error}");
        assert!(state.tasks.lock().unwrap().is_empty());
        assert!(state.processes.lock().unwrap().is_empty());
    }

    #[test]
    fn structured_reasons_for_insufficient_volumes_preserve_order_and_camel_case_json() {
        let f = fixture();
        let mut p = make_plan(&f);
        measure(&mut p, |path| {
            if path.starts_with(&f.root) {
                Ok((PathBuf::from("C:\\"), GB))
            } else {
                Ok((PathBuf::from("D:\\"), 18_200_000_000))
            }
        });
        assert_eq!(p.report.status, "insufficient");
        assert_eq!(p.report.reason_codes, vec![SetupDiskReason::Insufficient]);
        assert_eq!(
            p.report.reason_details,
            vec![
                SetupDiskReasonDetail::InsufficientVolume {
                    volume: "D:\\".into(),
                    available_bytes: 18_200_000_000,
                    required_bytes: 91_600_000_000,
                },
                SetupDiskReasonDetail::InsufficientVolume {
                    volume: "C:\\".into(),
                    available_bytes: GB,
                    required_bytes: 2 * GB,
                },
            ]
        );
        assert_eq!(
            p.report.reason,
            "D:\\ 可用 18.20 GB，预计还需 91.60 GB。 C:\\ 可用 1.00 GB，预计还需 2.00 GB。"
        );

        let json = serde_json::to_value(&p.report).unwrap();
        assert_eq!(json["reasonCodes"], serde_json::json!(["insufficient"]));
        assert_eq!(
            json["reasonDetails"],
            serde_json::json!([
                {
                    "kind": "insufficientVolume",
                    "volume": "D:\\",
                    "availableBytes": 18_200_000_000_u64,
                    "requiredBytes": 91_600_000_000_u64
                },
                {
                    "kind": "insufficientVolume",
                    "volume": "C:\\",
                    "availableBytes": GB,
                    "requiredBytes": 2 * GB
                }
            ])
        );
    }

    #[test]
    fn structured_reasons_for_unreadable_volume_capture_cause_errno_and_camel_case_json() {
        let f = fixture();
        let mut p = make_plan(&f);
        measure(&mut p, |path| {
            Err(SpaceError::Unreadable {
                directory: path.to_string_lossy().into_owned(),
                volume: Some("/mnt/models".into()),
                cause: UnreadableVolumeCause::PermissionDenied,
                errno: Some(13),
                message: "无法读取目标磁盘容量：Permission denied / Cannot read free space".into(),
            })
        });
        assert_eq!(p.report.status, "unknown");
        assert_eq!(p.report.reason_codes, vec![SetupDiskReason::Unreadable]);
        assert_eq!(p.report.reason_details.len(), 1);
        assert_eq!(
            p.report.reason_details[0],
            SetupDiskReasonDetail::UnreadableVolume {
                directory: p.report.volumes[0].directory.clone(),
                volume: Some("/mnt/models".into()),
                cause: UnreadableVolumeCause::PermissionDenied,
                errno: Some(13),
            }
        );

        let json = serde_json::to_value(&p.report).unwrap();
        assert_eq!(json["reasonCodes"], serde_json::json!(["unreadable"]));
        assert_eq!(json["reasonDetails"][0]["kind"], "unreadableVolume");
        assert_eq!(json["reasonDetails"][0]["cause"], "permissionDenied");
        assert_eq!(json["reasonDetails"][0]["volume"], "/mnt/models");
        assert_eq!(json["reasonDetails"][0]["errno"], 13);
    }

    #[test]
    fn space_result_and_read_space_map_read_only_zero_capacity_and_no_mount() {
        let base = Space {
            total: 500 * GB,
            available: 100 * GB,
            read_only: false,
            mount: Some(PathBuf::from("/mnt/data")),
        };

        let read_only = space_result(
            PathBuf::from("/mnt/ro"),
            Space {
                read_only: true,
                ..base.clone()
            },
        )
        .unwrap_err();
        assert_eq!(read_only.reason_code(), SetupDiskReason::ReadOnly);
        assert_eq!(
            read_only.reason_detail(),
            SetupDiskReasonDetail::UnreadableVolume {
                directory: "/mnt/ro".into(),
                volume: Some("/mnt/ro".into()),
                cause: UnreadableVolumeCause::ReadOnly,
                errno: None,
            }
        );
        assert_eq!(read_only.to_string(), "目标磁盘为只读；无法写入准备文件");

        let zero =
            space_result(PathBuf::from("/mnt/zero"), Space { total: 0, ..base }).unwrap_err();
        assert_eq!(zero.reason_code(), SetupDiskReason::ZeroCapacity);
        assert_eq!(
            zero.reason_detail(),
            SetupDiskReasonDetail::UnreadableVolume {
                directory: "/mnt/zero".into(),
                volume: Some("/mnt/zero".into()),
                cause: UnreadableVolumeCause::ZeroCapacity,
                errno: None,
            }
        );
        assert_eq!(
            zero.to_string(),
            "无法读取目标磁盘容量；可能未挂载或当前用户无权限"
        );

        let no_mount = mount_space_result(Path::new("/mnt/missing/data"), None).unwrap_err();
        assert_eq!(no_mount.reason_code(), SetupDiskReason::NoMount);
        assert_eq!(
            no_mount.reason_detail(),
            SetupDiskReasonDetail::UnreadableVolume {
                directory: "/mnt/missing/data".into(),
                volume: None,
                cause: UnreadableVolumeCause::NoMount,
                errno: None,
            }
        );
        assert_eq!(no_mount.to_string(), "找不到目标目录对应的磁盘挂载");

        // Verify mount_space_result keeps the user directory in `directory` and the mount point in `volume`.
        let mount_ro = mount_space_result(
            Path::new("D:\\Strata\\models"),
            Some((
                PathBuf::from("D:\\"),
                Space {
                    total: 500 * GB,
                    available: 100 * GB,
                    read_only: true,
                    mount: None,
                },
            )),
        )
        .unwrap_err();
        assert_eq!(mount_ro.reason_code(), SetupDiskReason::ReadOnly);
        assert_eq!(
            mount_ro.reason_detail(),
            SetupDiskReasonDetail::UnreadableVolume {
                directory: "D:\\Strata\\models".into(),
                volume: Some("D:\\".into()),
                cause: UnreadableVolumeCause::ReadOnly,
                errno: None,
            }
        );

        let mount_zero = mount_space_result(
            Path::new("D:\\Strata\\models"),
            Some((
                PathBuf::from("D:\\"),
                Space {
                    total: 0,
                    available: 0,
                    read_only: false,
                    mount: None,
                },
            )),
        )
        .unwrap_err();
        assert_eq!(mount_zero.reason_code(), SetupDiskReason::ZeroCapacity);
        assert_eq!(
            mount_zero.reason_detail(),
            SetupDiskReasonDetail::UnreadableVolume {
                directory: "D:\\Strata\\models".into(),
                volume: Some("D:\\".into()),
                cause: UnreadableVolumeCause::ZeroCapacity,
                errno: None,
            }
        );

        // Verify read_space directory validation branches too.
        let not_abs = read_space(Path::new("relative/models")).unwrap_err();
        assert_eq!(not_abs.reason_code(), SetupDiskReason::NotAbsolute);
        assert_eq!(
            not_abs.reason_detail(),
            SetupDiskReasonDetail::DirectoryUnreadable {
                directory: "relative/models".into(),
                cause: DirectoryUnreadableCause::NotAbsolute,
                errno: None,
            }
        );

        let f = fixture();
        let file_path = f._temp.path().join("not-a-dir");
        fs::write(&file_path, b"x").unwrap();
        let not_dir = read_space(&file_path).unwrap_err();
        assert_eq!(not_dir.reason_code(), SetupDiskReason::NotDirectory);
        assert_eq!(
            not_dir.reason_detail(),
            SetupDiskReasonDetail::DirectoryUnreadable {
                directory: file_path.to_string_lossy().into_owned(),
                cause: DirectoryUnreadableCause::NotDirectory,
                errno: None,
            }
        );

        #[cfg(unix)]
        {
            let dir_io = read_space(&file_path.join("child")).unwrap_err();
            assert_eq!(dir_io.reason_code(), SetupDiskReason::DirectoryUnreadable);
            match dir_io.reason_detail() {
                SetupDiskReasonDetail::DirectoryUnreadable { cause, errno, .. } => {
                    assert_eq!(cause, DirectoryUnreadableCause::Io);
                    assert!(errno.is_some());
                }
                other => panic!("unexpected detail: {other:?}"),
            }
        }

        // Verify all three volume branches through measure + camelCase JSON.
        for (err, expected_code, expected_cause) in [
            (read_only, "readOnly", "readOnly"),
            (zero, "zeroCapacity", "zeroCapacity"),
            (no_mount, "noMount", "noMount"),
        ] {
            let mut p = make_plan(&f);
            measure(&mut p, |_| Err(err.clone()));
            let json = serde_json::to_value(&p.report).unwrap();
            assert_eq!(json["status"], "unknown");
            assert_eq!(json["reasonCodes"], serde_json::json!([expected_code]));
            assert_eq!(json["reasonDetails"][0]["kind"], "unreadableVolume");
            assert_eq!(json["reasonDetails"][0]["cause"], expected_cause);
        }
    }

    #[test]
    fn ready_report_has_empty_structured_reasons_and_preserves_legacy_reason() {
        let f = fixture();
        let mut p = make_plan(&f);
        measure(&mut p, |_| Ok((PathBuf::from("/"), 500 * GB)));
        assert_eq!(p.report.status, "ready");
        assert!(p.report.reason_codes.is_empty());
        assert!(p.report.reason_details.is_empty());
        assert_eq!(
            p.report.reason,
            "按现有分片/断点文件扣减后的空间估计通过；GGUF有效性由上游继续核验，依赖下载、模型质量与运行容量另行验证。"
        );

        let json = serde_json::to_value(&p.report).unwrap();
        assert_eq!(json["reasonCodes"], serde_json::json!([]));
        assert_eq!(json["reasonDetails"], serde_json::json!([]));
    }

    #[test]
    fn preflight_with_local_classifies_configuration_errors() {
        let profile = ServiceProfile {
            id: "bad".into(),
            name: "bad".into(),
            base_url: "http://127.0.0.1:19975".into(),
            install_dir: String::new(),
            config_path: String::new(),
            python_path: String::new(),
            managed: true,
        };
        let report = preflight_with_local(&profile, "qwen", "IQ3_S", false, None);
        assert_eq!(report.status, "unknown");
        assert_eq!(report.reason_codes, vec![SetupDiskReason::Configuration]);
        assert_eq!(
            report.reason_details,
            vec![SetupDiskReasonDetail::Configuration {
                message: report.reason.clone(),
            }]
        );
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["reasonCodes"], serde_json::json!(["configuration"]));
        assert_eq!(json["reasonDetails"][0]["kind"], "configuration");
        assert_eq!(json["reasonDetails"][0]["message"], report.reason);
    }
}
