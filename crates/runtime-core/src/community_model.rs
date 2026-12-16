//! Community (third-party) Qwen3.8-Flash-Next GGUFs from the 「选择模型」 list: one tracked setup task that
//! downloads the pinned files (Hugging Face repo + 40-hex revision, setup.py's resumable download and mirrors),
//! checks every file's size and SHA-256, then runs the official installer on them with `--gguf-dir` like
//! 「使用已有模型」. The install is kept apart from the official one of the same size:
//! - its own data folder (`<data>/community/<slug>-<quant>`) with an empty pack folder made first, so setup builds
//!   a pack from these files instead of reusing the official pack (`find_in(roots, "packs/<tag>")` takes the data
//!   folder first); the MTP draft layer and the projector are still reused from the other data folders;
//! - the config setup writes (`strata-<tag>.json`) is renamed to `strata-community-<slug>-<quant>.json` with
//!   `model_name` `community-<slug>-<quant>`, and the official config of that size is put back as it was;
//! - the remembered data folder in Strata's settings.json is restored (a `--data-dir` can become the default on
//!   a PC that had no model files yet).
//!
//! Images use the official projector setup verifies (setup accepts only ISTA's SHA-256 for it).
use crate::{disk, local_model, processes::Step};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

pub const FAMILY_PREFIX: &str = "community:";
const MAX_FILES: usize = 8;
const MAX_VECTOR_BYTES: u64 = 64 * 1024 * 1024;
/// The four Hugging Face tokenizer files of Qwen4-35B-A3B (upstream `qwen4_family.TOKENIZER_FILES`,
/// Strata v0.2.31): setup.py's `qwen4_tokenizer_raw` needs all four (by pin) beside the model to build
/// the runtime tokenizer under `own=True`, and `tokenizer.json` has no bundled fallback (#290).
const QWEN4_TOKENIZER_FILES: [&str; 4] = [
    "tokenizer.json",
    "tokenizer_config.json",
    "chat_template.jinja",
    "generation_config.json",
];
/// What upstream's `strata_tokenizer.extract_hf` writes under `<pack>/tokenizer` that must exist after
/// setup runs; `finish` refuses to register a config whose pack lacks them (#290).
#[cfg(test)]
const QWEN4_RUNTIME_TOKENIZER: [&str; 4] = [
    "vocab.json",
    "merges.txt",
    "tokenizer.json",
    "chat_template.jinja",
];
/// A community model's shards together: anything under 1 GB cannot be a Flash-Next quantization.
const MIN_TOTAL_BYTES: u64 = disk::GB;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommunityFile {
    /// Path inside the repository (`Q2_0/<name>.gguf`).
    pub path: String,
    pub size: u64,
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommunitySetupRequest {
    pub slug: String,
    pub repo: String,
    pub revision: String,
    pub family: String,
    pub quant: String,
    pub files: Vec<CommunityFile>,
    /// Accepted for symmetry with the catalog; setup uses the official projector (see the module note).
    #[serde(default)]
    pub mmproj: Option<CommunityFile>,
    /// A refusal-direction control vector (GGUF), passed as `--experimental-speed-projection` (PC engines).
    #[serde(default)]
    pub control_vector: Option<CommunityFile>,
}

/// `community-<slug>-<quant>`: the registered model name (setup_handoff matches configs by it).
pub fn model_name(slug: &str, quant: &str) -> String {
    format!("community-{slug}-{}", quant.to_ascii_lowercase())
}
pub fn config_file(slug: &str, quant: &str) -> String {
    format!("strata-{}.json", model_name(slug, quant))
}
/// setup.py FAMILIES[*]["tag"] + model: the pack folder and config name setup uses.
pub(crate) fn setup_tag(family: &str, quant: &str) -> Option<String> {
    let prefix = match family {
        "qwen" => "",
        "swift" => "swift-",
        "coder" => "coder-",
        "unsloth" => "unsloth-",
        "gyro" => "gyro-",
        "qwen36" => "qwen36-",
        "ornith" => "ornith-1.5-35b-a3b-",
        "qwen4" => crate::disk::qwen4::TAG_PREFIX,
        _ => return None,
    };
    Some(format!("{prefix}{quant}").to_ascii_lowercase())
}

fn is_qwen4_strata_quant(family: &str, quant: &str) -> bool {
    family == "qwen4" && matches!(quant, "Compact" | "Balanced" | "Ultra")
}

fn is_official_qwen4_strata_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "qwen4-35b-a3b-compact.strata"
            | "qwen4-35b-a3b-balanced.strata"
            | "qwen4-35b-a3b-ultra.strata"
    )
}

fn local_file_name(
    request: &CommunitySetupRequest,
    file: &CommunityFile,
    index: usize,
) -> Result<String, String> {
    if request.family == "gyro" && request.files.len() == 1 {
        return Ok(format!("Qwen3.8-Flash-Next-{}.gguf", request.quant));
    }
    if is_qwen4_strata_quant(&request.family, &request.quant) {
        let name = repo_file_name_ext(&file.path, &[".strata", ".gguf", ".json", ".jinja"])?;
        if index == 0 {
            if is_official_qwen4_strata_name(&name) {
                return Ok(format!(
                    "community-{}-{}.strata",
                    request.slug,
                    request.quant.to_ascii_lowercase()
                ));
            }
            return Ok(name);
        }
        if index == 1 {
            return Ok(crate::disk::qwen4::PLE_Q4.0.into());
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".strata") {
            return Ok(crate::disk::qwen4::MTP_FILE.0.into());
        }
        // One of the four official HF tokenizer files: it lands under its canonical name beside the
        // model file, where setup.py's qwen4_tokenizer_raw looks (the model folder itself, pin-checked).
        return Ok(lower);
    }
    repo_file_name(&file.path)
}

fn is_slug(slug: &str) -> bool {
    (1..=64).contains(&slug.len())
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}
fn is_repo_part(part: &str) -> bool {
    (1..=96).contains(&part.len())
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        && part.as_bytes()[0].is_ascii_alphanumeric()
        && !part.contains("..")
}
fn is_repo(repo: &str) -> bool {
    let mut parts = repo.split('/');
    matches!((parts.next(), parts.next(), parts.next()), (Some(owner), Some(name), None) if is_repo_part(owner) && is_repo_part(name))
}
fn is_hex(value: &str, len: usize) -> bool {
    value.len() == len
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// A plain relative repository path: no `..`, no absolute or drive prefix, no backslash, allowed extension.
fn repo_file_name_ext(path: &str, exts: &[&str]) -> Result<String, String> {
    if path.is_empty() || path.len() > 300 || path.contains('\\') || path.contains(':') {
        return Err(format!("社区模型文件路径无效：{path}"));
    }
    let parsed = Path::new(path);
    if !parsed
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(format!("社区模型文件路径无效：{path}"));
    }
    let name = parsed
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| format!("社区模型文件路径无效：{path}"))?;
    let lower = name.to_ascii_lowercase();
    if name.starts_with('.') || !exts.iter().any(|ext| lower.ends_with(ext)) {
        if exts == [".gguf"] {
            return Err(format!("社区模型文件必须是 .gguf：{path}"));
        }
        return Err(format!("社区模型文件扩展名不受支持：{path}"));
    }
    Ok(name)
}
fn repo_file_name(path: &str) -> Result<String, String> {
    repo_file_name_ext(path, &[".gguf"])
}
fn validate_file_source(file: &CommunityFile, name: &str) -> Result<(), String> {
    match (&file.repo, &file.revision) {
        (None, None) => Ok(()),
        (Some(repo), Some(rev)) if is_repo(repo) && is_hex(rev, 40) => Ok(()),
        _ => Err(format!("{name} 的跨仓库来源（repo / revision）无效")),
    }
}
fn shard_of(name: &str) -> Option<(String, u32, u32)> {
    let stem = name.strip_suffix(".gguf")?;
    let (head, total) = stem.rsplit_once("-of-")?;
    let (stem, index) = head.rsplit_once('-')?;
    if index.len() != 5 || total.len() != 5 {
        return None;
    }
    Some((stem.to_string(), index.parse().ok()?, total.parse().ok()?))
}

/// Everything the task trusts, checked before anything is downloaded.
pub fn validate(request: &CommunitySetupRequest) -> Result<(), String> {
    if !is_slug(&request.slug) {
        return Err("社区模型标识无效".into());
    }
    if !is_repo(&request.repo) {
        return Err("Hugging Face 仓库名无效".into());
    }
    if !is_hex(&request.revision, 40) {
        return Err("社区模型必须固定到 40 位提交（revision）".into());
    }
    if setup_tag(&request.family, &request.quant).is_none()
        || !local_model::setup_supports(&request.family, &request.quant)
    {
        return Err(format!(
            "{} {} 不是官方安装器能准备的组合",
            request.family, request.quant
        ));
    }
    if request.files.is_empty() || request.files.len() > MAX_FILES {
        return Err("社区模型分片数量无效".into());
    }
    if is_qwen4_strata_quant(&request.family, &request.quant) {
        if !(2..=7).contains(&request.files.len()) {
            return Err("Qwen4 .strata 社区模型需要主模型文件与 PLE-Q4 表".into());
        }
        let name0 = repo_file_name_ext(&request.files[0].path, &[".strata"])?;
        if !request.files[0]
            .sha256
            .as_deref()
            .is_some_and(|sha| is_hex(sha, 64))
        {
            return Err(format!(
                "{name0} 缺少 SHA-256，Manager 不下载无法校验的文件"
            ));
        }
        validate_file_source(&request.files[0], &name0)?;
        let lower0 = name0.to_ascii_lowercase();
        let qlower = request.quant.to_ascii_lowercase();
        if !lower0.contains("qwen4")
            || !lower0.contains("35b-a3b")
            || !lower0.contains(&qlower)
            || lower0.contains("mtp")
            || lower0.contains("vision")
            || lower0.contains("loop")
            || request.files[0].size < 5 * disk::GB
        {
            return Err(format!(
                "{name0} 不是有效的 Qwen4 {} .strata 主模型文件",
                request.quant
            ));
        }

        let name1 = repo_file_name_ext(&request.files[1].path, &[".gguf"])?;
        if !request.files[1]
            .sha256
            .as_deref()
            .is_some_and(|sha| is_hex(sha, 64))
        {
            return Err(format!(
                "{name1} 缺少 SHA-256，Manager 不下载无法校验的文件"
            ));
        }
        validate_file_source(&request.files[1], &name1)?;
        let lower1 = name1.to_ascii_lowercase();
        if !lower1.contains("qwen4")
            || !lower1.contains("ple")
            || !lower1.contains("q4")
            || request.files[1].size < 10 * disk::GB
        {
            return Err(format!("{name1} 不是有效的 Qwen4 PLE-Q4 文件"));
        }

        let (mut has_mtp, mut tokenizer_seen) = (false, [false; QWEN4_TOKENIZER_FILES.len()]);
        for file in &request.files[2..] {
            let name = repo_file_name_ext(&file.path, &[".strata", ".json", ".jinja"])?;
            if !file.sha256.as_deref().is_some_and(|sha| is_hex(sha, 64)) {
                return Err(format!("{name} 缺少 SHA-256，Manager 不下载无法校验的文件"));
            }
            validate_file_source(file, &name)?;
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".strata") {
                if has_mtp || !lower.contains("mtp") || file.size == 0 || file.size > 2 * disk::GB {
                    return Err(format!("{name} 不是有效的 Qwen4 MTP 附属文件"));
                }
                has_mtp = true;
            } else {
                // One of the four official HF tokenizer files, at most one copy of each, SHA-256
                // required above: setup.py converts the runtime tokenizer from all four beside the
                // model and cannot download any of them under --gguf-dir (#290). A request may
                // still carry fewer than four for an older catalog; the finish step then refuses
                // to register a pack whose runtime tokenizer was not built.
                match QWEN4_TOKENIZER_FILES
                    .iter()
                    .position(|known| *known == lower.as_str())
                {
                    Some(slot)
                        if !tokenizer_seen[slot]
                            && file.size > 0
                            && file.size <= MAX_VECTOR_BYTES =>
                    {
                        tokenizer_seen[slot] = true;
                    }
                    _ => return Err(format!("{name} 不是有效的 Qwen4 分词器文件")),
                }
            }
        }
        if let Some(mmproj) = &request.mmproj {
            let name = repo_file_name_ext(&mmproj.path, &[".strata"])?;
            if !name.to_ascii_lowercase().contains("vision")
                || mmproj.size == 0
                || mmproj.size > 4 * disk::GB
            {
                return Err(format!("{name} 不是有效的 Qwen4 Vision .strata 文件"));
            }
            if !mmproj.sha256.as_deref().is_some_and(|sha| is_hex(sha, 64)) {
                return Err(format!("{name} 缺少 SHA-256"));
            }
            validate_file_source(mmproj, &name)?;
        }
    } else if request.family == "qwen4" {
        if request.files.len() != 2 {
            return Err("Qwen4-35B-A3B 社区模型需要完整的 2 个分片（主模型 + PLE 表）".into());
        }
        let name0 = repo_file_name(&request.files[0].path)?;
        if !request.files[0]
            .sha256
            .as_deref()
            .is_some_and(|sha| is_hex(sha, 64))
        {
            return Err(format!(
                "{name0} 缺少 SHA-256，Manager 不下载无法校验的文件"
            ));
        }
        validate_file_source(&request.files[0], &name0)?;
        let (stem0, number0, total0) =
            shard_of(&name0).ok_or_else(|| format!("{name0} 不是完整的 2 分片第 1 个分片"))?;
        if number0 != 1 || total0 != 2 {
            return Err(format!("{name0} 不是完整分片组的第 1 个分片"));
        }
        if local_model::quant_of(&stem0).as_deref() != Some(request.quant.as_str()) {
            return Err(format!("{name0} 的文件名不是 {} 量化", request.quant));
        }
        if local_model::inferred_family(&stem0, &request.quant) != Some("qwen4") {
            return Err(format!("{name0} 的文件名对应的不是 qwen4 家族"));
        }

        let name1 = repo_file_name(&request.files[1].path)?;
        if !request.files[1]
            .sha256
            .as_deref()
            .is_some_and(|sha| is_hex(sha, 64))
        {
            return Err(format!(
                "{name1} 缺少 SHA-256，Manager 不下载无法校验的文件"
            ));
        }
        validate_file_source(&request.files[1], &name1)?;
        let same_group = shard_of(&name1) == Some((stem0, 2, 2));
        let lower1 = name1.to_ascii_lowercase();
        let compatible_ple = lower1.starts_with("qwen4-35b-a3b-")
            && (lower1.ends_with("-00002-of-00002.gguf") || lower1.contains("-ngram-"))
            && request.files[1].size >= 10 * disk::GB;
        if !same_group && !compatible_ple {
            return Err(format!("{name1} 不是有效的 Qwen4 第 2 分片或 PLE 表"));
        }
        if request.files[0].size.saturating_add(request.files[1].size) < MIN_TOTAL_BYTES {
            return Err("社区模型文件大小异常".into());
        }
        if let Some(mmproj) = &request.mmproj {
            let name = repo_file_name(&mmproj.path)?;
            if mmproj.size == 0 || mmproj.size > 4 * disk::GB {
                return Err(format!("{name} 大小异常"));
            }
            if !mmproj.sha256.as_deref().is_some_and(|sha| is_hex(sha, 64)) {
                return Err(format!("{name} 缺少 SHA-256"));
            }
            validate_file_source(mmproj, &name)?;
        }
    } else {
        if matches!(request.family.as_str(), "qwen36" | "gyro" | "ornith")
            && request.files.len() != 1
        {
            return Err(format!("{} 社区模型必须是单个 GGUF 文件", request.family));
        }
        let mut stem: Option<String> = None;
        let mut total_bytes = 0_u64;
        for (index, file) in request.files.iter().enumerate() {
            let name = repo_file_name(&file.path)?;
            if !file.sha256.as_deref().is_some_and(|sha| is_hex(sha, 64)) {
                return Err(format!("{name} 缺少 SHA-256，Manager 不下载无法校验的文件"));
            }
            validate_file_source(file, &name)?;
            let (file_stem, number, total) = match shard_of(&name) {
                Some(shard) => shard,
                None => (name.trim_end_matches(".gguf").to_string(), 1, 1),
            };
            if number as usize != index + 1 || total as usize != request.files.len() {
                return Err(format!("{name} 不是完整分片组的第 {} 个分片", index + 1));
            }
            if stem.get_or_insert_with(|| file_stem.clone()) != &file_stem {
                return Err("社区模型分片不属于同一组文件".into());
            }
            if local_model::quant_of(&file_stem).as_deref() != Some(request.quant.as_str()) {
                return Err(format!("{name} 的文件名不是 {} 量化", request.quant));
            }
            if local_model::inferred_family(&file_stem, &request.quant)
                != Some(request.family.as_str())
            {
                return Err(format!("{name} 的文件名对应的不是 {} 家族", request.family));
            }
            total_bytes = total_bytes.saturating_add(file.size);
        }
        if total_bytes < MIN_TOTAL_BYTES {
            return Err("社区模型文件大小异常".into());
        }
        if let Some(mmproj) = &request.mmproj {
            let name = repo_file_name(&mmproj.path)?;
            return Err(format!("{name}：仅 Qwen4 社区模型可携带仓库视觉编码器"));
        }
    }
    if let Some(vector) = &request.control_vector {
        let name = repo_file_name(&vector.path)?;
        if vector.path.contains('/') || request.family != "qwen" {
            return Err(format!(
                "{name}：去拒答向量只支持仓库根目录、Qwen3.8-Flash-Next 家族"
            ));
        }
        if vector.size == 0 || vector.size > MAX_VECTOR_BYTES {
            return Err(format!("{name} 大小异常"));
        }
        if !vector.sha256.as_deref().is_some_and(|sha| is_hex(sha, 64)) {
            return Err(format!("{name} 缺少 SHA-256"));
        }
        validate_file_source(vector, &name)?;
    }
    Ok(())
}

pub(crate) struct Prepared {
    pub root: PathBuf,
    pub data_directory: PathBuf,
    pub gguf_directory: PathBuf,
    pub pack_directory: PathBuf,
    pub setup_config: String,
    pub community_config: String,
    pub model_name: String,
    #[cfg_attr(not(test), allow(dead_code))]
    pub download_bytes: u64,
    pub plan: disk::Plan,
}

/// Folders, names and the disk plan; reads only.
/// Where setup keeps the official shard a community file may be identical to (`<data>/models/<QUANT>/...` or Qwen4 PLE).
fn official_counterpart(
    data: &Path,
    request: &CommunitySetupRequest,
    _name: &str,
    size: u64,
) -> Option<PathBuf> {
    if request.family == "qwen4" {
        let ple_q5_1: (&str, u64) = (
            "Qwen4-35B-A3B-UD-Q5_K_XL-00002-of-00002.gguf",
            15_360_344_256,
        );
        let qwen4_dir = data
            .join("models")
            .join(crate::disk::qwen4::UPSTREAM_FAMILY);
        return [
            crate::disk::qwen4::GGUF_SHARD2,
            ple_q5_1,
            crate::disk::qwen4::GGUF_SHARD2_Q8_0,
            crate::disk::qwen4::PLE_Q4,
            crate::disk::qwen4::MTP_FILE,
            crate::disk::qwen4::VISION_FILE,
            crate::disk::qwen4::GGUF_MMPROJ,
        ]
        .into_iter()
        .find(|(_, official_size)| *official_size == size)
        .map(|(official_name, _)| qwen4_dir.join(official_name));
    }
    let name = _name;
    if request.family != "qwen" {
        return None;
    }
    let at = name.rfind("-of-")?.checked_sub(6)?;
    let suffix = name.get(at..)?;
    if !suffix.starts_with("-0000") || !suffix.ends_with(".gguf") {
        return None;
    }
    let official = format!("Qwen3.8-Flash-Next-GSQ-RCO-{}{suffix}", request.quant);
    Some(data.join("models").join(&request.quant).join(official))
}

fn qwen4_extra_bytes(quant: &str) -> u64 {
    if let Some(set) = crate::disk::qwen4::set(quant) {
        return set.extra_bytes();
    }
    let gb = match quant {
        "UD-Q5_K_XL" => 30,
        "UD-Q6_K_XL" => 33,
        "UD-Q8_K_XL" => 45,
        _ => 25,
    };
    gb * disk::GB
}

pub(crate) fn prepare(
    root: &Path,
    request: &CommunitySetupRequest,
    settings: &disk::Settings,
) -> Result<Prepared, String> {
    validate(request)?;
    let mut data = settings
        .data_dir
        .clone()
        .unwrap_or_else(|| root.parent().unwrap_or(root).join("Strata-data"));
    if !data.is_absolute() {
        data = root.join(data);
    }
    let quant = request.quant.to_ascii_lowercase();
    let community = data
        .join("community")
        .join(format!("{}-{quant}", request.slug));
    let gguf_directory = community.join("models").join(&request.quant);
    let tag = setup_tag(&request.family, &request.quant).ok_or("未知的模型家族")?;
    let pack_directory = community.join("packs").join(&tag);
    let mut download_bytes = 0_u64;
    let mut reusable = 0_u64;
    let mut files: Vec<(String, &CommunityFile)> = Vec::new();
    for (index, file) in request.files.iter().enumerate() {
        files.push((local_file_name(request, file, index)?, file));
    }
    if request.family == "qwen4" {
        if let Some(mmproj) = &request.mmproj {
            let local_mmproj = if is_qwen4_strata_quant(&request.family, &request.quant) {
                crate::disk::qwen4::VISION_FILE.0.to_owned()
            } else {
                repo_file_name(&mmproj.path)?
            };
            files.push((local_mmproj, mmproj));
        }
    }
    if let Some(vector) = &request.control_vector {
        files.push((repo_file_name(&vector.path)?, vector));
    }
    for (name, file) in files {
        let have = disk::file_len(&gguf_directory.join(&name))?;
        if have == file.size {
            reusable += have;
            continue;
        }
        // An official shard of the same size already downloaded in the data folder:
        // the fetch step hard-links it after checking its SHA-256 (see HELPER reuse_official), so no download.
        if let Some(official) = official_counterpart(&data, request, &name, file.size) {
            if disk::file_len(&official)? == file.size {
                reusable += file.size;
                continue;
            }
        }
        let partial = disk::file_len(&gguf_directory.join(format!("{name}.part")))?;
        reusable += partial.min(file.size);
        download_bytes += file.size.saturating_sub(partial.min(file.size));
    }
    let (pack_bytes, mtp_bytes) = match request.family.as_str() {
        "qwen4" => (qwen4_extra_bytes(&request.quant), 0),
        "qwen36" | "ornith" => (0, 0),
        "qwen" if request.quant == "Q2_0" => (40 * disk::GB, 8 * disk::GB),
        _ => (2 * disk::GB, 8 * disk::GB),
    };
    let mut requirements = vec![(gguf_directory.clone(), download_bytes)];
    if pack_bytes > 0 {
        requirements.push((pack_directory.clone(), pack_bytes));
    }
    if mtp_bytes > 0 {
        requirements.push((data.join("mtp"), mtp_bytes));
    }
    requirements.push((root.to_owned(), 2 * disk::GB));
    let mut plan = disk::Plan {
        report: crate::types::SetupDiskPreflight {
            status: "ready".into(),
            data_directory: community.to_string_lossy().into(),
            model_directory: gguf_directory.to_string_lossy().into(),
            model_download_bytes_estimate: Some(download_bytes),
            reusable_model_bytes: reusable,
            additional_bytes_estimate: Some(requirements.iter().map(|(_, b)| b).sum()),
            estimate: true,
            volumes: requirements
                .iter()
                .filter(|(_, b)| *b > 0)
                .map(|(directory, bytes)| crate::types::SetupDiskVolume {
                    directory: directory.to_string_lossy().into(),
                    mount_point: None,
                    available_bytes: None,
                    required_additional_bytes_estimate: *bytes,
                })
                .collect(),
            reason: String::new(),
            reason_codes: vec![],
            reason_details: vec![],
            source: format!("Hugging Face {}@{}", request.repo, &request.revision[..7]),
        },
        data_directory: community.clone(),
        gguf_directory: Some(gguf_directory.clone()),
        renamed: None,
    };
    disk::measure(&mut plan, disk::read_space);
    Ok(Prepared {
        root: root.to_owned(),
        data_directory: community,
        gguf_directory,
        pack_directory,
        setup_config: format!("strata-{tag}.json"),
        community_config: config_file(&request.slug, &request.quant),
        model_name: model_name(&request.slug, &request.quant),
        download_bytes,
        plan,
    })
}

/// Python run with the runtime's interpreter in its folder: setup.py's download (resume, HF_ENDPOINT mirrors,
/// ModelScope fallback to Hugging Face for unknown repos) and SHA-256 check, the config stash/rename and the
/// settings.json restore. No shell is involved.
pub const HELPER: &str = r#"
import json, os, shutil, sys
from pathlib import Path
root, cmd, rest = Path(sys.argv[1]), sys.argv[2], sys.argv[3:]
sys.path.insert(0, str(root))
import setup

def settings_file():
    try:
        return Path(setup.settings_path())
    except Exception:
        return None

def write_json(path, value):
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_text(json.dumps(value, indent=1) + "\n", encoding="utf-8")
    tmp.replace(path)

def official_roots():
    """The data folders setup itself reads model files from (data_folder's sources): the remembered one, the default
    one, other installs, and a Strata-data folder nested in any of them."""
    found = []
    try:
        found.append(Path(setup.data_folder_in_place()[0]))
    except Exception:
        pass
    try:
        settings = setup.load_settings()
        found += [Path(setup.home()), *[Path(p) for p in setup.other_installs(settings)]]
        if settings.get("data_dir"):
            found.append(Path(settings["data_dir"]))
    except Exception:
        pass
    found += [f / "Strata-data" for f in list(found)]
    return list(dict.fromkeys(found))

def file_sha256(path):
    import hashlib
    h, done, total = hashlib.sha256(), 0, path.stat().st_size
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(16 * 1024 * 1024), b""):
            h.update(chunk); done += len(chunk)
            if done % (4 * 1024 ** 3) < 16 * 1024 * 1024:
                print(f"  checking {path.name}: {done * 100 // max(total, 1)}%", flush=True)
    return h.hexdigest()

def reuse_official(dst, size, sha, community):
    """A community file that is byte-for-byte one of official shards (ISTA_FILES or qwen4_family.GGUF_PLE_SHARDS)
    is taken from an official download already on this PC instead of downloading it again: a hard link (no extra disk),
    else a local copy. The official file is only read; a candidate is used only when its own SHA-256 matches."""
    rel_paths = []
    for n, v in getattr(setup, "ISTA_FILES", {}).items():
        if tuple(v) == (size, sha):
            quant = n.split("-0000", 1)[0].rsplit("-", 1)[-1]     # ...-GSQ-RCO-<QUANT>-00001-of-00002.gguf
            rel_paths.extend([("models", quant, n), ("models", quant.lower(), n), ("models", n)])
    try:
        from strata_control import qwen4_family
        for ple_name, ple_size, ple_sha, *_ in getattr(qwen4_family, "GGUF_PLE_SHARDS", {}).values():
            if (ple_size, ple_sha) == (size, sha):
                rel_paths.append(("models", qwen4_family.FAMILY, ple_name))
        for q4_name, q4_val in getattr(qwen4_family, "FILES", {}).items():
            if tuple(q4_val[:2]) == (size, sha):
                rel_paths.append(("models", qwen4_family.FAMILY, q4_name))
        for q4_val in getattr(qwen4_family, "GGUF_FILES", {}).values():
            if len(q4_val) >= 3 and (q4_val[1], q4_val[2]) == (size, sha):
                rel_paths.append(("models", qwen4_family.FAMILY, q4_val[0]))
        for tok_name, tok_val in getattr(qwen4_family, "TOKENIZER_FILES", {}).items():
            if tuple(tok_val[:2]) == (size, sha):
                rel_paths.extend([("models", qwen4_family.FAMILY, "tokenizer", tok_name), ("models", qwen4_family.FAMILY, tok_name)])
    except Exception:
        pass
    if not rel_paths:
        return False
    for base in official_roots():
        for rel in rel_paths:
            cand = base.joinpath(*rel)
            try:
                if community in cand.resolve().parents or not cand.is_file() or cand.stat().st_size != size:
                    continue
                mark = cand.with_name(cand.name + ".done")
                marked = mark.exists() and f"sha256 {sha}" in mark.read_text(encoding="utf-8", errors="replace")
                if not marked and file_sha256(cand) != sha:
                    print(f"  {cand} differs from the published file; not reused", flush=True)
                    continue
                tmp = dst.with_name(dst.name + ".reuse")
                if tmp.exists():
                    tmp.unlink()
                try:
                    os.link(cand, tmp)
                    how = "hard link"
                except OSError:
                    shutil.copyfile(cand, tmp)
                    how = "copy"
                    if file_sha256(tmp) != sha:
                        tmp.unlink()
                        print(f"  the copy of {cand} did not verify; downloading instead", flush=True)
                        return False
                tmp.replace(dst)
                dst.with_name(dst.name + ".done").write_text(f"sha256 {sha}\nreused {how} {cand}\n", encoding="utf-8")
                print(f"  {dst.name}: reused the official file {cand} ({how}, SHA-256 matches)", flush=True)
                return True
            except OSError as e:
                print(f"  could not reuse {cand}: {e}", flush=True)
    return False

if cmd == "fetch":
    dest, repo, rev, items = Path(rest[0]), rest[1], rest[2], rest[3:]
    dest.mkdir(parents=True, exist_ok=True)
    community = dest.resolve().parent.parent
    for item in items:
        parts = item.split("|")
        remote, size, sha = parts[0], parts[1], parts[2]
        local_name = parts[3] if len(parts) >= 4 and parts[3] else remote.rsplit("/", 1)[-1]
        item_repo = parts[4] if len(parts) >= 5 and parts[4] else repo
        item_rev = parts[5] if len(parts) >= 6 and parts[5] else rev
        size = int(size)
        dst = dest / local_name
        mark = dst.with_name(dst.name + ".done")
        if dst.exists() and dst.stat().st_size == size and mark.exists() and f"sha256 {sha}" in mark.read_text(encoding="utf-8", errors="replace"):
            print(f"{dst.name} already downloaded and verified", flush=True)
            continue
        if reuse_official(dst, size, sha, community):
            continue
        setup.download(f"{setup.hf_endpoint()}/{item_repo}/resolve/{item_rev}/{remote}", dst, f"{item_repo.split('/')[-1]}: {dst.name}")
        if dst.stat().st_size != size:
            setup.fail(f"{dst.name} is {dst.stat().st_size:,} bytes, not {size:,}", "delete it and its .done mark, then download again")
        setup.verify_sha256(dst, size, sha)
        print(f"  {dst.name}: SHA-256 verified", flush=True)
    print("community files ready", flush=True)
elif cmd == "stash":
    generic, pack = rest[0], Path(rest[1])
    # A renamed local copy (local_model.rs RenamedCopy) also passes the files it was made from and the data folder setup
    # would have used: a pack built from other files is rebuilt, and that folder's MTP layer and projectors are linked in.
    source, base = (rest[2] if len(rest) > 2 else None), (Path(rest[3]) if len(rest) > 3 and rest[3] else None)
    cfg, stash, none = root / generic, root / (generic + ".community-stash"), root / (generic + ".community-none")
    for f in (stash, none):
        if f.exists():
            f.unlink()
    if cfg.exists():
        shutil.copy2(cfg, stash)
    else:
        none.write_text("", encoding="utf-8")
    sf = settings_file()
    snap = {"existed": bool(sf and sf.exists()), "data_dir": None}
    if snap["existed"]:
        try:
            snap["data_dir"] = json.loads(sf.read_text(encoding="utf-8")).get("data_dir")
        except (OSError, ValueError):
            pass
    write_json(root / (generic + ".community-settings"), snap)
    own = pack.parent.parent
    if source is not None:
        mark = own / "source.txt"
        if pack.is_dir() and mark.is_file() and mark.read_text(encoding="utf-8", errors="replace") != source:
            shutil.rmtree(pack)                   # made from other files of the same name: never run that pack
            print(f"rebuilding {pack.name}: the model files changed", flush=True)
        mark.parent.mkdir(parents=True, exist_ok=True)
        mark.write_text(source, encoding="utf-8")
    pack.mkdir(parents=True, exist_ok=True)       # setup takes the data folder's pack first: build ours, not the official one
    if base is not None and base.resolve() != own.resolve():
        linked = 0
        found = [p for p in (base / "mtp").rglob("*") if p.is_file()] if (base / "mtp").is_dir() else []
        found += list((base / "models").glob("mmproj-*.gguf")) if (base / "models").is_dir() else []
        for src in found:
            dst = own / src.relative_to(base)
            if dst.exists() or src.name.endswith((".part", ".tmp", ".reuse")):
                continue
            try:
                dst.parent.mkdir(parents=True, exist_ok=True)
                if src.stat().st_size < 64 * 1024 * 1024:
                    shutil.copy2(src, dst)        # small files setup may rewrite (the draft vocabulary): a copy
                else:
                    os.link(src, dst)             # weights: a hard link, no second copy; setup fetches what is not linked
                linked += 1
            except OSError as e:
                print(f"  {src.name} not linked ({e})", flush=True)
        if linked:
            print(f"reused {linked} MTP / projector files from {base}", flush=True)
    print(f"official config kept aside: {generic}", flush=True)
elif cmd == "finish":
    generic, target, name = rest[0], rest[1], rest[2]
    tokenizer_dir = Path(rest[3]) if len(rest) > 3 and rest[3] else None
    cfg, stash, none = root / generic, root / (generic + ".community-stash"), root / (generic + ".community-none")
    if not cfg.exists():
        setup.fail(f"setup wrote no {generic}", "see the log above")
    if tokenizer_dir is not None:
        # Qwen4 .strata (#290): setup writes the config even when it could not build the runtime
        # tokenizer (needs all four HF files beside the model; it cannot download them under
        # --gguf-dir). Refuse to register such a pack: leave the official config as setup left it
        # and stop with the reason named, instead of reporting a ready model that cannot start.
        missing = [n for n in ("vocab.json", "merges.txt", "tokenizer.json", "chat_template.jinja")
                   if not (tokenizer_dir / n).is_file()]
        if missing:
            setup.fail(f"the runtime tokenizer was not built in {tokenizer_dir} (missing: {', '.join(missing)})",
                       "setup needs all four Hugging Face tokenizer files (tokenizer.json, tokenizer_config.json, "
                       "chat_template.jinja, generation_config.json) beside the model file to convert the tokenizer; "
                       "Manager downloads them with the model now - run the download again to fetch any that are missing")
    value = json.loads(cfg.read_text(encoding="utf-8-sig"))
    value["model_name"] = name
    value["log"] = str(root / (Path(target).stem + ".log"))
    write_json(root / target, value)
    if stash.exists():
        stash.replace(cfg)
    elif none.exists():
        cfg.unlink()
        none.unlink()
    snapfile = root / (generic + ".community-settings")
    sf = settings_file()
    if snapfile.exists() and sf and sf.exists():
        snap = json.loads(snapfile.read_text(encoding="utf-8"))
        try:
            now = json.loads(sf.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            now = None
        if isinstance(now, dict) and now.get("data_dir") != snap.get("data_dir"):
            if snap.get("data_dir"):
                now["data_dir"] = snap["data_dir"]
            else:
                now.pop("data_dir", None)
            write_json(sf, now)
            print("remembered data folder restored", flush=True)
    if snapfile.exists():
        snapfile.unlink()
    print(f"config registered: {target} ({name})", flush=True)
else:
    sys.exit(f"unknown command {cmd}")
"#;

/// fetch → stash → setup.py --gguf-dir → finish, all with the runtime's interpreter in its folder.
#[allow(clippy::too_many_arguments)]
pub(crate) fn steps(
    prepared: &Prepared,
    request: &CommunitySetupRequest,
    python: &str,
    env: BTreeMap<String, Option<String>>,
    context: u32,
    images: bool,
    port: u16,
    setup_args: Vec<String>,
) -> Vec<Step> {
    let root = &prepared.root;
    let helper = |args: Vec<String>| Step {
        program: python.into(),
        args: [
            vec![
                "-u".into(),
                "-c".into(),
                HELPER.into(),
                root.to_string_lossy().into(),
            ],
            args,
        ]
        .concat(),
        cwd: root.clone(),
        env: env.clone(),
    };
    let item = |file: &CommunityFile, local_name: &str| {
        format!(
            "{}|{}|{}|{}|{}|{}",
            file.path,
            file.size,
            file.sha256.clone().unwrap_or_default(),
            local_name,
            file.repo.as_deref().unwrap_or(""),
            file.revision.as_deref().unwrap_or(""),
        )
    };
    let is_strata = is_qwen4_strata_quant(&request.family, &request.quant);
    let mut fetch = vec![
        "fetch".into(),
        prepared.gguf_directory.to_string_lossy().into(),
        request.repo.clone(),
        request.revision.clone(),
    ];
    let mut local_shards = Vec::with_capacity(request.files.len());
    for (index, file) in request.files.iter().enumerate() {
        let local_name = local_file_name(request, file, index).unwrap_or_else(|_| {
            file.path
                .rsplit('/')
                .next()
                .unwrap_or(&file.path)
                .to_owned()
        });
        fetch.push(item(file, &local_name));
        local_shards.push(local_name);
    }
    let qwen4_mmproj_local = if request.family == "qwen4" {
        request.mmproj.as_ref().map(|mmproj| {
            let local_name = if is_strata {
                crate::disk::qwen4::VISION_FILE.0.to_owned()
            } else {
                repo_file_name(&mmproj.path).unwrap_or_else(|_| {
                    mmproj
                        .path
                        .rsplit('/')
                        .next()
                        .unwrap_or(&mmproj.path)
                        .to_owned()
                })
            };
            fetch.push(item(mmproj, &local_name));
            local_name
        })
    } else {
        None
    };
    if let Some(vector) = &request.control_vector {
        let local_name = repo_file_name(&vector.path).unwrap_or_else(|_| {
            vector
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&vector.path)
                .to_owned()
        });
        fetch.push(item(vector, &local_name));
    }
    let mut setup = vec![
        "-u".into(),
        "setup.py".into(),
        "--yes".into(),
        "--setup".into(),
        "--no-start".into(),
        "--no-browser".into(),
        "--family".into(),
        local_model::setup_cli_family(&request.family).into(),
        "--model".into(),
        request.quant.clone(),
        "--context".into(),
        context.to_string(),
        "--vision".into(),
        if images { "yes" } else { "no" }.into(),
        "--port".into(),
        port.to_string(),
        "--data-dir".into(),
        prepared.data_directory.to_string_lossy().into(),
    ];
    setup.extend(setup_args);
    if is_strata {
        let primary_strata = local_shards
            .first()
            .map(|name| prepared.gguf_directory.join(name))
            .unwrap_or_else(|| prepared.gguf_directory.clone());
        setup.extend([
            "--ple".into(),
            "q4".into(),
            "--gguf-dir".into(),
            primary_strata.to_string_lossy().into(),
        ]);
    } else {
        setup.extend([
            "--gguf-dir".into(),
            prepared.gguf_directory.to_string_lossy().into(),
        ]);
        if request.family == "qwen4" {
            if let Some(shard1) = local_shards.first() {
                setup.extend([
                    "--gguf-file".into(),
                    format!(
                        "shard1={}",
                        prepared.gguf_directory.join(shard1).to_string_lossy()
                    ),
                ]);
            }
            if let Some(shard2) = local_shards.get(1) {
                setup.extend([
                    "--gguf-file".into(),
                    format!(
                        "shard2={}",
                        prepared.gguf_directory.join(shard2).to_string_lossy()
                    ),
                ]);
            }
            if let Some(mmproj_name) = qwen4_mmproj_local {
                setup.extend([
                    "--gguf-file".into(),
                    format!(
                        "mmproj={}",
                        prepared.gguf_directory.join(mmproj_name).to_string_lossy()
                    ),
                ]);
            }
        }
    }
    if let Some(vector) = &request.control_vector {
        let name = vector.path.rsplit('/').next().unwrap_or(&vector.path);
        setup.extend([
            "--experimental-speed-projection".into(),
            prepared.gguf_directory.join(name).to_string_lossy().into(),
        ]);
    }
    vec![
        helper(fetch),
        helper(vec![
            "stash".into(),
            prepared.setup_config.clone(),
            prepared.pack_directory.to_string_lossy().into(),
        ]),
        Step {
            program: python.into(),
            args: setup,
            cwd: root.clone(),
            env: env.clone(),
        },
        helper(vec![
            "finish".into(),
            prepared.setup_config.clone(),
            prepared.community_config.clone(),
            prepared.model_name.clone(),
            // Qwen4 .strata packs must hold the converted runtime tokenizer (see HELPER finish, #290).
            if is_strata {
                prepared
                    .pack_directory
                    .join("tokenizer")
                    .to_string_lossy()
                    .into_owned()
            } else {
                String::new()
            },
        ]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "1620faf21c845524cbe38dcbbaf850b8d155c2299df05d8b7bfb43b642c4647e";
    fn sc117(quant: &str) -> CommunitySetupRequest {
        CommunitySetupRequest {
            slug: "sc117-abliterated".into(),
            repo: "SC117/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-GGUF".into(),
            revision: "eec4e10a2c29b440a2ae85591fa11569ce752963".into(),
            family: "qwen".into(),
            quant: quant.into(),
            files: (1..=2)
                .map(|i| CommunityFile {
                    path: format!("{quant}/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-{quant}-0000{i}-of-00002.gguf"),
                    size: 30_000_000_000,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                })
                .collect(),
            mmproj: None,
            control_vector: None,
        }
    }

    #[test]
    fn accepts_the_pinned_sc117_shards() {
        for quant in ["Q2_0", "IQ2_XS", "IQ3_XXS", "IQ3_S"] {
            validate(&sc117(quant)).unwrap();
        }
        assert_eq!(
            model_name("sc117-abliterated", "IQ3_S"),
            "community-sc117-abliterated-iq3_s"
        );
        assert_eq!(
            config_file("sc117-abliterated", "Q2_0"),
            "strata-community-sc117-abliterated-q2_0.json"
        );
    }

    #[test]
    fn refuses_unpinned_unsafe_or_mismatched_requests() {
        let mut r = sc117("Q2_0");
        r.revision = "main".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.files[0].path =
            "../Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0-00001-of-00002.gguf".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.files[0].path =
            "/etc/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-Q2_0-00001-of-00002.gguf".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.files[1].sha256 = None;
        assert!(validate(&r).unwrap_err().contains("SHA-256"));
        let mut r = sc117("Q2_0");
        r.files.pop();
        assert!(validate(&r).is_err(), "an incomplete shard set");
        let mut r = sc117("Q2_0");
        r.quant = "IQ3_S".into();
        assert!(validate(&r).is_err(), "names say Q2_0");
        let mut r = sc117("Q2_0");
        r.family = "swift".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.repo = "a/b/c".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.slug = "../x".into();
        assert!(validate(&r).is_err());
        let mut r = sc117("Q2_0");
        r.files.iter_mut().for_each(|f| f.size = 1000);
        assert!(validate(&r).is_err());
    }

    #[test]
    fn control_vector_is_root_level_small_and_hashed() {
        let mut r = sc117("Q2_0");
        r.control_vector = Some(CommunityFile {
            path: "Huihui-Qwen3.8-Flash-Next-refusal-direction-r.gguf".into(),
            size: 483_520,
            sha256: Some("59f9ae8b4372107ae79044278a4406bdfe8f8861fe599aa5848515f0d072be38".into()),
            ..Default::default()
        });
        validate(&r).unwrap();
        r.control_vector.as_mut().unwrap().size = MAX_VECTOR_BYTES + 1;
        assert!(validate(&r).is_err());
    }

    #[test]
    fn steps_download_stash_setup_and_rename() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runtime");
        std::fs::create_dir_all(&root).unwrap();
        let data = temp.path().join("data");
        let request = sc117("IQ3_S");
        let prepared = prepare(
            &root,
            &request,
            &disk::Settings {
                data_dir: Some(data.clone()),
                ..disk::Settings::default()
            },
        )
        .unwrap();
        assert_eq!(
            prepared.data_directory,
            data.join("community/sc117-abliterated-iq3_s")
        );
        assert_eq!(
            prepared.pack_directory,
            data.join("community/sc117-abliterated-iq3_s/packs/iq3_s")
        );
        assert_eq!(prepared.setup_config, "strata-iq3_s.json");
        assert_eq!(prepared.download_bytes, 60_000_000_000);
        assert_eq!(
            official_counterpart(
                &data,
                &request,
                "Qwen3.8-Flash-Next-GSQ-RCO-abliterated-IQ3_S-00002-of-00002.gguf",
                30_000_000_000
            ),
            Some(data.join("models/IQ3_S/Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00002-of-00002.gguf"))
        );
        assert_eq!(
            official_counterpart(&data, &request, "Huihui-refusal-direction-r.gguf", 483_520),
            None
        );
        let steps = steps(
            &prepared,
            &request,
            "python",
            BTreeMap::new(),
            32768,
            true,
            8080,
            vec![],
        );
        assert_eq!(steps.len(), 4);
        assert_eq!(steps[0].args[4], "fetch");
        assert!(steps[0].args.iter().any(|a| a.starts_with("IQ3_S/Qwen3.8-Flash-Next-GSQ-RCO-abliterated-IQ3_S-00001-of-00002.gguf|30000000000|1620")));
        assert_eq!(steps[1].args[4], "stash");
        let setup = &steps[2].args;
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--gguf-dir" && w[1].ends_with("IQ3_S")));
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--family" && w[1] == "qwen"));
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--data-dir" && w[1].ends_with("sc117-abliterated-iq3_s")));
        assert!(!setup.iter().any(|a| a == "--experimental-speed-projection"));
        assert_eq!(
            steps[3].args[4..],
            [
                "finish",
                "strata-iq3_s.json",
                "strata-community-sc117-abliterated-iq3_s.json",
                "community-sc117-abliterated-iq3_s",
                ""
            ]
        );
    }

    use std::fs;

    fn python() -> Option<String> {
        if let Some(selected) = std::env::var_os("STRATA_MANAGER_TEST_PYTHON") {
            return Some(selected.to_string_lossy().into());
        }
        let out = std::process::Command::new(if cfg!(windows) { "py" } else { "python3" })
            .args(["-c", "import sys;print(sys.executable)"])
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    #[test]
    fn stash_for_a_renamed_copy_rebuilds_a_pack_of_other_files_and_links_the_mtp_layer() {
        let Some(python) = python() else {
            eprintln!("no Python: skipped");
            return;
        };
        let temp = tempfile::tempdir().unwrap();
        let (root, base) = (temp.path().join("root"), temp.path().join("data"));
        let own = base.join("local").join("tuned-iq3_s");
        let pack = own.join("packs").join("iq3_s");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(base.join("mtp").join("rt")).unwrap();
        fs::create_dir_all(base.join("models")).unwrap();
        fs::write(
            root.join("setup.py"),
            format!(
                "from pathlib import Path\ndef settings_path(): return Path({:?})\n",
                temp.path().join("settings.json").to_string_lossy()
            ),
        )
        .unwrap();
        fs::write(base.join("mtp/rt/experts.bin"), vec![7u8; 64 * 1024 * 1024]).unwrap();
        fs::write(base.join("mtp/rt/draft_vocab.bin"), b"vocab").unwrap();
        fs::write(base.join("mtp/rt/experts.bin.part"), b"partial").unwrap();
        fs::write(
            base.join("models/mmproj-Qwen3.8-Flash-Next-BF16.gguf"),
            b"projector",
        )
        .unwrap();
        let stash = |source: &str| {
            let out = std::process::Command::new(&python)
                .args([
                    "-c",
                    HELPER,
                    &root.to_string_lossy(),
                    "stash",
                    "strata-iq3_s.json",
                ])
                .args([
                    pack.to_string_lossy().as_ref(),
                    source,
                    base.to_string_lossy().as_ref(),
                ])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        let first = stash("a.gguf 1 1");
        assert!(pack.is_dir() && fs::read_dir(&pack).unwrap().next().is_none());
        assert_eq!(
            fs::read_to_string(own.join("source.txt")).unwrap(),
            "a.gguf 1 1"
        );
        assert!(first.contains("reused 3 MTP / projector files"), "{first}");
        assert_eq!(
            fs::read(own.join("mtp/rt/draft_vocab.bin")).unwrap(),
            b"vocab"
        );
        assert_eq!(
            fs::read(own.join("models/mmproj-Qwen3.8-Flash-Next-BF16.gguf")).unwrap(),
            b"projector"
        );
        assert!(
            !own.join("mtp/rt/experts.bin.part").exists(),
            "unfinished downloads are not linked"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let linked = fs::metadata(own.join("mtp/rt/experts.bin")).unwrap();
            assert_eq!(
                linked.ino(),
                fs::metadata(base.join("mtp/rt/experts.bin")).unwrap().ino()
            );
            assert_ne!(
                fs::metadata(own.join("mtp/rt/draft_vocab.bin"))
                    .unwrap()
                    .ino(),
                fs::metadata(base.join("mtp/rt/draft_vocab.bin"))
                    .unwrap()
                    .ino(),
                "small files are copies, so setup's rewrite cannot reach the original"
            );
        }
        // A pack made from the same files is kept; one made from other files is rebuilt.
        fs::write(pack.join("native_experts.txt"), b"x").unwrap();
        stash("a.gguf 1 1");
        assert!(pack.join("native_experts.txt").is_file());
        let changed = stash("a.gguf 2 2");
        assert!(changed.contains("rebuilding"), "{changed}");
        assert!(pack.is_dir() && !pack.join("native_experts.txt").exists());
        assert!(
            base.join("mtp/rt/experts.bin").is_file(),
            "the original MTP layer is untouched"
        );
    }

    #[test]
    fn fetch_reuses_a_verified_official_shard_and_never_a_different_one() {
        let Some(python) = python() else {
            eprintln!("no Python: skipped");
            return;
        };
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("root"), temp.path().join("data"));
        let official = data.join("models").join("IQ3_S");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&official).unwrap();
        let name = "Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00001-of-00002.gguf";
        fs::write(official.join(name), b"official shard bytes").unwrap();
        let real = {
            use sha2::Digest;
            format!("{:x}", sha2::Sha256::digest(b"official shard bytes"))
        };
        fs::write(
            root.join("setup.py"),
            format!(
                "from pathlib import Path\nISTA_FILES = {{{name:?}: (20, {real:?})}}\n\
                 def data_folder_in_place(): return Path({data:?}), []\n\
                 def load_settings(): return {{}}\n\
                 def home(): return Path({root:?})\n\
                 def other_installs(s): return []\n\
                 def hf_endpoint(): return 'https://example.invalid'\n\
                 def download(*a): raise SystemExit('download attempted')\n\
                 def fail(*a): raise SystemExit(str(a))\n\
                 def verify_sha256(*a): pass\n",
                data = data.to_string_lossy(),
                root = root.to_string_lossy()
            ),
        )
        .unwrap();
        let dest = data
            .join("community")
            .join("alesha-pro-cvec-iq3_s")
            .join("models")
            .join("IQ3_S");
        let run = |item: String| {
            std::process::Command::new(&python)
                .args([
                    "-c",
                    HELPER,
                    &root.to_string_lossy(),
                    "fetch",
                    &dest.to_string_lossy(),
                    "a/b",
                    &"a".repeat(40),
                    &item,
                ])
                .output()
                .unwrap()
        };
        let out = run(format!("IQ3_S/{name}|20|{real}"));
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(fs::read(dest.join(name)).unwrap(), b"official shard bytes");
        assert!(fs::read_to_string(dest.join(format!("{name}.done")))
            .unwrap()
            .contains(&format!("sha256 {real}")));
        // Same size, different bytes: the official file is not reused (and is left as it is).
        fs::remove_dir_all(data.join("community")).unwrap();
        fs::write(official.join(name), b"OFFICIAL SHARD BYTES").unwrap();
        let out = run(format!("IQ3_S/{name}|20|{real}"));
        assert!(!out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("not reused"));
        assert_eq!(
            fs::read(official.join(name)).unwrap(),
            b"OFFICIAL SHARD BYTES"
        );
    }

    #[test]
    fn qwen4_qwen36_and_gyro_requests_validate_and_map_cli_flags() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runtime");
        fs::create_dir_all(&root).unwrap();
        let data = temp.path().join("data");
        let settings = disk::Settings {
            data_dir: Some(data.clone()),
            ..disk::Settings::default()
        };

        let qwen4_req = CommunitySetupRequest {
            slug: "sc117-qwen4-abliterated".into(),
            repo: "SC117/Qwen4-35B-A3B-abliterated-UD-GGUF".into(),
            revision: "a".repeat(40),
            family: "qwen4".into(),
            quant: "UD-Q4_K_XL".into(),
            files: (1..=2)
                .map(|i| CommunityFile {
                    path: format!(
                        "UD-Q4_K_XL/Qwen4-35B-A3B-abliterated-UD-Q4_K_XL-0000{i}-of-00002.gguf"
                    ),
                    size: if i == 1 {
                        24_000_000_000
                    } else {
                        11_520_258_240
                    },
                    sha256: Some(SHA.into()),
                    ..Default::default()
                })
                .collect(),
            mmproj: Some(CommunityFile {
                path: "mmproj-Qwen4-35B-A3B-BF16.gguf".into(),
                size: 902_822_144,
                sha256: Some(SHA.into()),
                ..Default::default()
            }),
            control_vector: None,
        };
        validate(&qwen4_req).unwrap();
        let prepared = prepare(&root, &qwen4_req, &settings).unwrap();
        assert_eq!(
            prepared.setup_config,
            "strata-qwen4-35b-a3b-ud-q4_k_xl.json"
        );
        let s = steps(
            &prepared,
            &qwen4_req,
            "python",
            BTreeMap::new(),
            131072,
            true,
            8080,
            vec![],
        );
        let setup = &s[2].args;
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--family" && w[1] == "qwen4-35b-a3b"));
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--gguf-file" && w[1].starts_with("shard1=")));
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--gguf-file" && w[1].starts_with("shard2=")));
        assert!(setup
            .windows(2)
            .any(|w| w[0] == "--gguf-file" && w[1].starts_with("mmproj=")));

        let mut bad_q4 = qwen4_req.clone();
        bad_q4.files.pop();
        assert!(validate(&bad_q4).is_err(), "qwen4 needs 2 shards");

        let gyro_req = CommunitySetupRequest {
            slug: "agentionai-gyro-huihui".into(),
            repo: "agentionai/Qwen3.8-Flash-Next-Gyro-abliterated-Huihui-GGUF".into(),
            revision: "b".repeat(40),
            family: "gyro".into(),
            quant: "TQ2_0".into(),
            files: vec![CommunityFile {
                path: "Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0.gguf".into(),
                size: 92_000_000_000,
                sha256: Some(SHA.into()),
                ..Default::default()
            }],
            mmproj: None,
            control_vector: None,
        };
        validate(&gyro_req).unwrap();
        let gp = prepare(&root, &gyro_req, &settings).unwrap();
        let gs = steps(
            &gp,
            &gyro_req,
            "python",
            BTreeMap::new(),
            32768,
            false,
            8080,
            vec![],
        );
        assert!(gs[0]
            .args
            .iter()
            .any(|a| a.contains("|Qwen3.8-Flash-Next-TQ2_0.gguf|")));

        let q36_req = CommunitySetupRequest {
            slug: "someone-qwen36-abliterated".into(),
            repo: "someone/Qwen3.6-35B-A3B-abliterated-GGUF".into(),
            revision: "c".repeat(40),
            family: "qwen36".into(),
            quant: "UD-Q4_K_XL".into(),
            files: vec![CommunityFile {
                path: "Qwen3.6-35B-A3B-abliterated-UD-Q4_K_XL.gguf".into(),
                size: 22_000_000_000,
                sha256: Some(SHA.into()),
                ..Default::default()
            }],
            mmproj: None,
            control_vector: None,
        };
        validate(&q36_req).unwrap();
        let qp = prepare(&root, &q36_req, &settings).unwrap();
        assert_eq!(qp.setup_config, "strata-qwen36-ud-q4_k_xl.json");

        // Qwen4 .strata community build (Compact): --ple q4, .strata file path in --gguf-dir, bare official filename renamed
        let q4_strata_req = CommunitySetupRequest {
            slug: "sc117-abliterated-strata-qwen4".into(),
            repo: "SC117/Qwen4-35B-A3B-abliterated-Strata".into(),
            revision: "d".repeat(40),
            family: "qwen4".into(),
            quant: "Compact".into(),
            files: vec![
                CommunityFile {
                    path: "Qwen4-35B-A3B-Compact.strata".into(),
                    size: 11_489_329_152,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                CommunityFile {
                    path: "Qwen4-35B-A3B-PLE-Q4.gguf".into(),
                    size: 11_520_226_288,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                CommunityFile {
                    path: "Qwen4-35B-A3B-MTP-ptq-e45bb9529f2e.strata".into(),
                    size: 375_226_368,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                CommunityFile {
                    path: "tokenizer/tokenizer.json".into(),
                    size: 13_305_274,
                    sha256: Some(SHA.into()),
                    repo: Some("Qwen/Qwen4-35B-A3B".into()),
                    revision: Some("e".repeat(40)),
                },
                CommunityFile {
                    path: "tokenizer/tokenizer_config.json".into(),
                    size: 8_645,
                    sha256: Some(SHA.into()),
                    repo: Some("Qwen/Qwen4-35B-A3B".into()),
                    revision: Some("e".repeat(40)),
                },
                CommunityFile {
                    path: "tokenizer/chat_template.jinja".into(),
                    size: 11_897,
                    sha256: Some(SHA.into()),
                    repo: Some("Qwen/Qwen4-35B-A3B".into()),
                    revision: Some("e".repeat(40)),
                },
                CommunityFile {
                    path: "tokenizer/generation_config.json".into(),
                    size: 201,
                    sha256: Some(SHA.into()),
                    repo: Some("Qwen/Qwen4-35B-A3B".into()),
                    revision: Some("e".repeat(40)),
                },
            ],
            mmproj: Some(CommunityFile {
                path: "Qwen4-35B-A3B-Vision.strata".into(),
                size: 893_190_144,
                sha256: Some(SHA.into()),
                ..Default::default()
            }),
            control_vector: None,
        };
        validate(&q4_strata_req).unwrap();
        let sp = prepare(&root, &q4_strata_req, &settings).unwrap();
        assert_eq!(sp.setup_config, "strata-qwen4-35b-a3b-compact.json");
        let ss = steps(
            &sp,
            &q4_strata_req,
            "python",
            BTreeMap::new(),
            32768,
            true,
            8080,
            vec![],
        );
        assert!(ss[0]
            .args
            .iter()
            .any(|a| a.contains("|community-sc117-abliterated-strata-qwen4-compact.strata|")));
        assert!(ss[0]
            .args
            .iter()
            .any(|a| a.contains("|Qwen4-35B-A3B-PLE-Q4.gguf|")));
        assert!(ss[0]
            .args
            .iter()
            .any(|a| a.contains("|Qwen4-35B-A3B-MTP.strata|")));
        assert!(ss[0]
            .args
            .iter()
            .any(|a| a.contains("|tokenizer.json|Qwen/Qwen4-35B-A3B|")));
        // All four HF tokenizer files land beside the model file under their canonical names,
        // where setup.py's qwen4_tokenizer_raw looks for them (#290).
        for known in QWEN4_TOKENIZER_FILES {
            assert!(
                ss[0].args.iter().any(|a| a.contains(&format!("|{known}|"))),
                "fetch item for {known}"
            );
            assert_eq!(
                local_file_name(
                    &q4_strata_req,
                    q4_strata_req
                        .files
                        .iter()
                        .find(|f| f.path.ends_with(known))
                        .unwrap(),
                    // index >= 2 must not be the model/PLE slots: local_file_name only reads the
                    // index for the first two files of a .strata request.
                    2
                )
                .unwrap(),
                known
            );
        }
        // finish gets the pack's runtime tokenizer dir for a .strata request.
        assert!(ss[3]
            .args
            .iter()
            .any(|a| std::path::Path::new(a).ends_with("packs/qwen4-35b-a3b-compact/tokenizer")));
        assert!(ss[0]
            .args
            .iter()
            .any(|a| a.contains("|Qwen4-35B-A3B-Vision.strata|")));
        assert!(ss[2]
            .args
            .windows(2)
            .any(|w| w[0] == "--ple" && w[1] == "q4"));
        assert!(ss[2].args.windows(2).any(|w| w[0] == "--gguf-dir"
            && w[1].ends_with("community-sc117-abliterated-strata-qwen4-compact.strata")));
        assert!(!ss[2].args.iter().any(|a| a == "--gguf-file"));

        // Qwen4 GSQ-RCO shard 1 + cross-repo official Q8_0 PLE shard 2
        let gsq_cross_req = CommunitySetupRequest {
            slug: "sc117-gsq-qwen4".into(),
            repo: "SC117/Qwen4-35B-A3B-abliterated-GSQ-RCO-GGUF".into(),
            revision: "f".repeat(40),
            family: "qwen4".into(),
            quant: "GSQ-RCO-IQ2_S".into(),
            files: vec![
                CommunityFile {
                    path: "Qwen4-35B-A3B-GSQ-RCO-IQ2_S-abliterated-00001-of-00002.gguf".into(),
                    size: 13_386_391_840,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                CommunityFile {
                    path: "UD-Q6_K_XL/Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf".into(),
                    size: 21_760_487_616,
                    sha256: Some(
                        "537fac733dd303202d4d13e517fd27eb0726b4e6452a45ae6540fa5db067ba0e".into(),
                    ),
                    repo: Some("unsloth/Qwen4-35B-A3B-GGUF".into()),
                    revision: Some("85a51187d937d87d799be9a10fa30732ee31432c".into()),
                },
            ],
            mmproj: None,
            control_vector: None,
        };
        validate(&gsq_cross_req).unwrap();
        let gp_cross = prepare(&root, &gsq_cross_req, &settings).unwrap();
        let gs_cross = steps(
            &gp_cross,
            &gsq_cross_req,
            "python",
            BTreeMap::new(),
            32768,
            false,
            8080,
            vec![],
        );
        assert!(gs_cross[0]
            .args
            .iter()
            .any(|a| a
                .contains("|unsloth/Qwen4-35B-A3B-GGUF|85a51187d937d87d799be9a10fa30732ee31432c")));
        assert!(gs_cross[2]
            .args
            .windows(2)
            .any(|w| w[0] == "--gguf-file" && w[1].starts_with("shard1=")));
        assert!(gs_cross[2]
            .args
            .windows(2)
            .any(|w| w[0] == "--gguf-file" && w[1].starts_with("shard2=")));

        // Ornith-1.5-35B-A3B single-file community build
        let ornith_req = CommunitySetupRequest {
            slug: "ornith-ai-ornith".into(),
            repo: "ornith-ai/Ornith-1.5-35B-A3B-GGUF".into(),
            revision: "1".repeat(40),
            family: "ornith".into(),
            quant: "Q4_K_M".into(),
            files: vec![CommunityFile {
                path: "Ornith-1.5-35B-Q4_K_M.gguf".into(),
                size: 21_713_463_040,
                sha256: Some(SHA.into()),
                ..Default::default()
            }],
            mmproj: None,
            control_vector: None,
        };
        validate(&ornith_req).unwrap();
        let op = prepare(&root, &ornith_req, &settings).unwrap();
        assert_eq!(op.setup_config, "strata-ornith-1.5-35b-a3b-q4_k_m.json");
        let os = steps(
            &op,
            &ornith_req,
            "python",
            BTreeMap::new(),
            32768,
            false,
            8080,
            vec![],
        );
        assert!(os[2]
            .args
            .windows(2)
            .any(|w| w[0] == "--family" && w[1] == "ornith"));
    }

    fn q4_strata_request() -> CommunitySetupRequest {
        let tok = |name: &str, size: u64| CommunityFile {
            path: format!("tokenizer/{name}"),
            size,
            sha256: Some(SHA.into()),
            repo: Some("Qwen/Qwen4-35B-A3B".into()),
            revision: Some("e".repeat(40)),
        };
        CommunitySetupRequest {
            slug: "sc117-abliterated-strata-qwen4".into(),
            repo: "SC117/Qwen4-35B-A3B-abliterated-Strata".into(),
            revision: "d".repeat(40),
            family: "qwen4".into(),
            quant: "Balanced".into(),
            files: vec![
                CommunityFile {
                    path: "Qwen4-35B-A3B-Balanced-abliterated.strata".into(),
                    size: 22_636_199_936,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                CommunityFile {
                    path: "Qwen4-35B-A3B-PLE-Q4.gguf".into(),
                    size: 11_520_226_288,
                    sha256: Some(SHA.into()),
                    ..Default::default()
                },
                tok("tokenizer.json", 13_305_274),
                tok("tokenizer_config.json", 8_645),
                tok("chat_template.jinja", 11_897),
                tok("generation_config.json", 201),
            ],
            mmproj: None,
            control_vector: None,
        }
    }

    #[test]
    fn qwen4_strata_tokenizer_whitelist() {
        // The four official HF tokenizer files validate and land beside the model file.
        validate(&q4_strata_request()).unwrap();
        let req = q4_strata_request();
        for (index, known) in QWEN4_TOKENIZER_FILES.iter().enumerate() {
            assert_eq!(
                local_file_name(&req, &req.files[index + 2], index + 2).unwrap(),
                *known,
                "{known} lands under its canonical name"
            );
        }
        // A fifth, look-alike file is refused: the whitelist is the four names, nothing else.
        let mut extra = q4_strata_request();
        extra.files.push(CommunityFile {
            path: "tokenizer/vocab.json".into(),
            size: 5_731_416,
            sha256: Some(SHA.into()),
            ..Default::default()
        });
        assert!(
            validate(&extra).is_err(),
            "vocab.json is not an HF tokenizer file"
        );
        // A duplicate copy of one of the four is refused.
        let mut dup = q4_strata_request();
        dup.files.push(dup.files[2].clone());
        assert!(validate(&dup).is_err(), "each tokenizer file exactly once");
        // Any of the four missing is refused... except that a request without the small three
        // still validates today for catalogs built before #290; setup then fails at finish.
        for drop in 2..6 {
            let mut partial = q4_strata_request();
            partial.files.remove(drop);
            assert!(
                validate(&partial).is_ok(),
                "partial set still validates (finish guards it)"
            );
        }
        // Oversized or unhashed tokenizer files are refused.
        let mut big = q4_strata_request();
        big.files[2].size = MAX_VECTOR_BYTES + 1;
        assert!(validate(&big).is_err());
        let mut nohash = q4_strata_request();
        nohash.files[3].sha256 = None;
        assert!(validate(&nohash).is_err());
        // A non-tokenizer .json in the tail is refused, never waved through as a weight file.
        let mut stray = q4_strata_request();
        stray.files[5].path = "tokenizer/config.json".into();
        assert!(validate(&stray).is_err());
        // Seven files is the ceiling for a .strata request (model + PLE + MTP + four tokenizer).
        let mut over = q4_strata_request();
        over.files.push(CommunityFile {
            path: "Qwen4-35B-A3B-MTP-ptq-e45bb9529f2e.strata".into(),
            size: 375_226_368,
            sha256: Some(SHA.into()),
            ..Default::default()
        });
        over.files.push(over.files[2].clone());
        assert!(validate(&over).is_err(), "more than 7 files");
    }

    #[test]
    fn finish_refuses_a_qwen4_strata_pack_without_the_runtime_tokenizer() {
        let Some(python) = python() else {
            eprintln!("no Python: skipped");
            return;
        };
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("root");
        fs::create_dir_all(&root).unwrap();
        let settings = temp.path().join("settings.json");
        fs::write(
            root.join("setup.py"),
            [
                "import json, sys",
                "from pathlib import Path",
                &format!(
                    "def settings_path(): return Path({:?})",
                    settings.to_string_lossy()
                ),
                "def fail(msg, hint=None):",
                "    print('FAIL:', msg, file=sys.stderr); sys.exit(1)",
            ]
            .join("\n"),
        )
        .unwrap();
        // setup.py wrote its config; setup's tokenizer step produced nothing (the #290 shape).
        fs::write(
            root.join("strata-qwen4-35b-a3b-balanced.json"),
            serde_json::json!({"model_name": "qwen4-35b-a3b-balanced"}).to_string(),
        )
        .unwrap();
        let pack_tok = temp.path().join("pack").join("tokenizer");
        let run_finish = |tok: &Path| {
            std::process::Command::new(&python)
                .args([
                    "-c",
                    HELPER,
                    &root.to_string_lossy(),
                    "finish",
                    "strata-qwen4-35b-a3b-balanced.json",
                    "strata-community-x-balanced.json",
                    "community-x-balanced",
                    &tok.to_string_lossy(),
                ])
                .output()
                .unwrap()
        };
        let out = run_finish(&pack_tok);
        assert!(
            !out.status.success(),
            "missing runtime tokenizer must fail finish"
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains("runtime tokenizer was not built"), "{err}");
        assert!(err.contains("vocab.json"), "{err}");
        assert!(
            !root.join("strata-community-x-balanced.json").exists(),
            "no config is registered for a pack that cannot start"
        );
        // With the converted files in place, finish registers the config.
        fs::create_dir_all(&pack_tok).unwrap();
        for name in QWEN4_RUNTIME_TOKENIZER {
            fs::write(pack_tok.join(name), b"x").unwrap();
        }
        let out = run_finish(&pack_tok);
        assert!(
            out.status.success(),
            "finish with tokenizer: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let cfg: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(root.join("strata-community-x-balanced.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(cfg["model_name"], "community-x-balanced");
        // Without the tokenizer-dir argument (non-.strata flows), finish behaves as before.
        let out = std::process::Command::new(&python)
            .args([
                "-c",
                HELPER,
                &root.to_string_lossy(),
                "finish",
                "strata-qwen4-35b-a3b-balanced.json",
                "strata-community-x-balanced.json",
                "community-x-balanced",
            ])
            .output()
            .unwrap();
        assert!(out.status.success(), "finish without the check still works");
    }
}
