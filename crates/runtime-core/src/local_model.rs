//! 「使用已有模型」(#75): reuse GGUF files the user already has, the way upstream
//! `START-HERE.bat --family F --model Q --gguf-dir DIR` does. The folder is scanned read-only:
//! GGUF shards are grouped by model and quantization, the header magic and sizes are checked, and
//! each group is mapped to what upstream setup.py can install from it.
//!
//! Upstream setup.py (v0.1.45 and main) has no `--mtp` setup flag. It finds an existing MTP draft
//! layer at `<data folder>/mtp/rt/experts.bin` (`find_in(roots, "mtp/rt/experts.bin")`), and the
//! generated run config then passes `--mtp <...>/mtp/rt` to the engine. An MTP path chosen here is
//! therefore mapped to `--data-dir <data folder>` for setup, and to the engine's `--mtp` for the
//! ORCA.md import, which writes its own config.
use crate::{
    disk,
    gguf_check::{self, ShardCheck},
    orca_import,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

/// setup.py MODELS: the quantizations Strata runs. Any other quant in a GGUF name is refused upstream
/// (`gguf_unsupported`, #444): the engine has no kernels for it.
pub const SUPPORTED_QUANTS: [&str; 26] = [
    "Q2_0",
    "IQ2_XS",
    "IQ3_XXS",
    "IQ3_S",
    "IQ1_M",
    "Q4_K_M",
    "Q5_K_M",
    "Q6_K",
    "UD-IQ1_M",
    "UD-Q2_0",
    "UD-IQ2_XS",
    "UD-Q2_K_XL",
    "UD-IQ3_XXS",
    "UD-Q3_K_XL",
    "UD-IQ4_XS-v31",
    "UD-IQ4_XS",
    "UD-Q4_K_XL",
    "UD-Q5_K_XL",
    "UD-Q6_K_XL",
    "UD-Q8_K_XL",
    "Q8_0",
    "GSQ-RCO-IQ2_S",
    "GSQ-RCO-IQ3_XXS",
    "GSQ-RCO-IQ3_S",
    "TQ1_0",
    "TQ2_0",
];

/// (family, quant) pairs the verified official installer accepts; shared with `run_setup`.
pub fn setup_supports(family: &str, quant: &str) -> bool {
    match family {
        "qwen" => ["Q2_0", "IQ2_XS", "IQ3_XXS", "IQ3_S"].contains(&quant),
        "swift" => ["IQ2_XS", "IQ3_XXS", "IQ3_S"].contains(&quant),
        "coder" => quant == "IQ1_M",
        "unsloth" => [
            "UD-IQ1_M",
            "UD-Q2_0",
            "UD-IQ2_XS",
            "UD-Q2_K_XL",
            "UD-IQ3_XXS",
            "UD-Q3_K_XL",
            "UD-IQ4_XS-v31",
            "UD-IQ4_XS",
            "UD-Q4_K_XL",
            "UD-Q5_K_XL",
            "UD-Q6_K_XL",
            "Q8_0",
        ]
        .contains(&quant),
        // setup.py OWN_PATH_FAMILIES qwen36 / ornith; MIN_ENGINE (0,1,45)
        "qwen36" => ["UD-Q4_K_XL", "UD-Q6_K_XL", "Q8_0"].contains(&quant),
        "ornith" => ["Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"].contains(&quant),
        // setup.py FAMILIES gyro (agentionai): Gyro-S (TQ1_0), Gyro-M (TQ2_0); GYRO_ENGINE (0,1,45,1).
        "gyro" => ["TQ1_0", "TQ2_0"].contains(&quant),
        // setup.py MULTI_FILE_FAMILIES deepseek41 (Strata 0.2.5+): the official IST-DAS sets, and from 0.2.9 Unsloth's
        // UD-IQ1_S / UD-IQ1_M; Unsloth's 508 GB UD-Q8_K_XL is a multi-GPU set the Manager does not offer.
        "deepseek41" => crate::disk::DSV41_SETS.iter().any(|set| set.model == quant),
        // setup.py FAMILIES nvfp4 (ready-made packs, NVIDIA only): NVFP4, NVFP4-NVIDIA, NVFP4-QAD (prepared here).
        "nvfp4" => crate::disk::nvfp4::set(quant).is_some(),
        // Strata 0.2.26+ Qwen4-35B-A3B (upstream --family qwen4-35b-a3b): .strata builds + Unsloth UD GGUFs + GSQ-RCO GGUFs (0.2.29+).
        "qwen4" => {
            crate::disk::qwen4::set(quant).is_some()
                || matches!(quant, "UD-Q5_K_XL" | "UD-Q6_K_XL" | "UD-Q8_K_XL")
        }
        // Strata 0.2.25+ inclusionAI Ling-3.2-Air (upstream --family ling-3.2-air): SQ-96 .strata + MTP.
        "ling32" => crate::disk::ling32::set(quant).is_some(),
        // Strata 0.2.35+ NemoChonk-Nano-95B-A7B (upstream --family nemochonk): Ultra / Compact .strata.
        "nemochonk" => crate::disk::nemochonk::set(quant).is_some(),
        // Strata 0.2.38+ Meta Muse-Glimmer 1.5 30B (upstream --family glimmer): 12 official GGUF builds + DFlash-2 draft.
        "glimmer" => crate::disk::glimmer::set(quant).is_some(),
        _ => false,
    }
}

/// Map Manager's internal family id to the `--family` argument upstream `setup.py` expects.
/// Qwen4-35B-A3B uses `qwen4` internally (`qwen4-35b-a3b` upstream); Ling-3.2-Air uses `ling32` (`ling-3.2-air` upstream);
/// NemoChonk-Nano-95B-A7B uses `nemochonk` and Meta Muse-Glimmer 1.5 30B uses `glimmer` both internally and upstream.
pub fn setup_cli_family(family: &str) -> &str {
    match family {
        "qwen4" => crate::disk::qwen4::UPSTREAM_FAMILY,
        "ling32" => crate::disk::ling32::UPSTREAM_FAMILY,
        "nemochonk" => crate::disk::nemochonk::UPSTREAM_FAMILY,
        "glimmer" => crate::disk::glimmer::UPSTREAM_FAMILY,
        other => other,
    }
}

const FAMILIES: [&str; 11] = [
    "qwen",
    "swift",
    "coder",
    "unsloth",
    "qwen36",
    "ornith",
    "gyro",
    "qwen4",
    "ling32",
    "nemochonk",
    "glimmer",
];
const SUPPORTED_GGUFS: &str = "Strata 只能运行 ISTA-DASLab 的 GSQ-RCO 文件（Qwen3.8-Flash-Next Q2_0、IQ2_XS、IQ3_XXS、IQ3_S；Swift 1.5；Coder IQ1_M）、Unsloth 的 UD-IQ1_M、UD-Q2_0、UD-IQ2_XS、UD-Q2_K_XL、UD-IQ3_XXS、UD-Q3_K_XL、UD-IQ4_XS-v31、UD-IQ4_XS、UD-Q4_K_XL、UD-Q5_K_XL、UD-Q6_K_XL、Q8_0，agentionai 的 Gyro 量化（Qwen3.8-Flash-Next-Gyro-S TQ1_0、Gyro-M TQ2_0），Qwen3.6-35B-A3B 的 UD-Q4_K_XL、UD-Q6_K_XL、Q8_0，Ornith-1.5-35B-A3B 的 Q4_K_M、Q5_K_M、Q6_K、Q8_0，DeepSeek-V4.1-Flash 的官方 IST-DAS 和 UD-IQ1_S / UD-IQ1_M 文件，Qwen3.8-Flash-Next 的 NVFP4 现成包（NVFP4、NVFP4-NVIDIA、NVFP4-QAD，仅 NVIDIA），Qwen4-35B-A3B 的 Compact、Balanced、Ultra（.strata）与 Unsloth UD-Q4_K_XL、UD-IQ4_XS、UD-IQ3_XXS（Strata 0.2.26+），inclusionAI Ling-3.2-Air 的 SQ-96（.strata，Strata 0.2.25+；上游 setup.py #444），NemoChonk-Nano-95B-A7B 的 Ultra、Compact（.strata，Strata 0.2.35+），以及 Meta Muse-Glimmer 1.5 30B 的 GSQ-RCO-IQ2_XS..IQ3_S、NVFP4、UD-Q4_K_XL..BF16 与 INT4-Q4_K（Strata 0.2.38+）";
const MAX_ENTRIES: usize = 4096;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocalModelRequest {
    /// Folder with every shard, as `--gguf-dir`.
    pub gguf_directory: String,
    /// Optional MTP draft layer: `<data>/mtp/rt`, `<data>/mtp` or `<data>`.
    #[serde(default)]
    pub mtp_path: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocalShard {
    pub name: String,
    pub bytes: u64,
    /// ok | missing | unreadable | notGguf | tooSmall (shorter than its own GGUF tensor directory says)
    pub state: String,
    /// The length the shard's GGUF header says it needs, when it could be read.
    pub expected_bytes: Option<u64>,
    /// A download leftover beside it (`.part`, `.incomplete`, `.downloading`, HF `--local-dir` cache).
    pub partial_download: Option<String>,
    /// `split.no` / `split.count` disagree with the file name (a shard of another split).
    #[serde(skip)]
    split_mismatch: Option<String>,
    /// `general.architecture` from the shard's GGUF header, when it could be read.
    #[serde(skip)]
    architecture: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelGroup {
    pub id: String,
    /// The file name without the shard suffix and `.gguf`.
    pub name: String,
    pub first_shard: String,
    pub quant: Option<String>,
    /// official | renamed | orca | unsupported | unknown
    pub kind: String,
    /// setup.py `--family` (official/renamed) or "orca".
    pub family: Option<String>,
    pub shards: Vec<LocalShard>,
    pub total_bytes: u64,
    pub complete: bool,
    pub installable: bool,
    pub warnings: Vec<String>,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelScan {
    pub directory: String,
    /// The file the user picked, when a file rather than a folder was chosen.
    pub selected_file: Option<String>,
    pub groups: Vec<LocalModelGroup>,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MtpCheck {
    pub input: String,
    /// `.../rt`, passed to the engine as `--mtp`.
    pub rt_directory: Option<String>,
    /// The folder holding `mtp/rt` (upstream's data folder), passed to setup as `--data-dir`.
    pub data_directory: Option<String>,
    pub experts_bytes: u64,
    pub problems: Vec<String>,
}

fn absolute(path: &str, what: &str) -> Result<PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(format!("请选择{what}"));
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err(format!("{what}必须是绝对路径"));
    }
    Ok(path)
}

/// `-0000i-of-0000N.gguf`: (index, total, stem).
fn shard_parts(name: &str) -> Option<(u32, u32, &str)> {
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".gguf") || name.len() < 22 {
        return None;
    }
    let base = &name[..name.len() - 5];
    let tail = &base[base.len() - 15..];
    let bytes = tail.as_bytes();
    if bytes[0] != b'-' || &tail[6..10] != "-of-" {
        return None;
    }
    let index: u32 = tail[1..6].parse().ok()?;
    let total: u32 = tail[10..15].parse().ok()?;
    (tail[1..6].bytes().all(|b| b.is_ascii_digit())
        && tail[10..15].bytes().all(|b| b.is_ascii_digit())
        && index >= 1
        && total >= index)
        .then_some((index, total, &base[..base.len() - 15]))
}

fn is_quant_token(token: &str) -> bool {
    let upper = token.to_ascii_uppercase();
    if ["BF16", "F16", "F32"].contains(&upper.as_str()) {
        return true;
    }
    let rest = upper
        .strip_prefix('I')
        .or_else(|| upper.strip_prefix('T'))
        .unwrap_or(&upper);
    let Some(rest) = rest.strip_prefix('Q') else {
        return false;
    };
    let mut parts = rest.split('_');
    let digits = parts.next().unwrap_or_default();
    !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
        && parts.all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// setup.py GGUF_QUANT: the quantization a GGUF's name says (Unsloth's UD- prefix included).
/// Catalog name `UD-IQ4_XS-v31` may appear on a stem; Hub files for that set stay `…-UD-IQ4_XS-…`
/// and are distinguished by four shards via `official_choice` / `model_spec`.
pub fn quant_of(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let tokens: Vec<&str> = stem.split('-').collect();
    if lower.contains("qwen4") && lower.contains("35b-a3b") && lower.contains("gsq-rco") {
        for win in tokens.windows(3) {
            if win[0].eq_ignore_ascii_case("gsq") && win[1].eq_ignore_ascii_case("rco") {
                let upper = win[2].to_ascii_uppercase();
                if matches!(upper.as_str(), "IQ2_S" | "IQ3_XXS" | "IQ3_S") {
                    return Some(format!("GSQ-RCO-{upper}"));
                }
            }
        }
    }
    let mut last_i = tokens.len().checked_sub(1)?;
    let mut v31 = false;
    let last_tok = tokens[last_i];
    if last_tok.len() > 1
        && last_tok.as_bytes()[0].eq_ignore_ascii_case(&b'v')
        && last_tok[1..].bytes().all(|b| b.is_ascii_digit())
    {
        v31 = last_tok.eq_ignore_ascii_case("v31");
        last_i = last_i.checked_sub(1)?;
    }
    let last = tokens[last_i];
    if !is_quant_token(last) {
        return None;
    }
    let ud = last_i >= 1 && tokens[last_i - 1].eq_ignore_ascii_case("UD");
    let upper = last.to_ascii_uppercase();
    if !ud
        && !v31
        && lower.contains("qwen4")
        && lower.contains("35b-a3b")
        && lower.contains("gsq-rco")
        && matches!(upper.as_str(), "IQ2_S" | "IQ3_XXS" | "IQ3_S")
    {
        return Some(format!("GSQ-RCO-{upper}"));
    }
    let base = format!("{}{}", if ud { "UD-" } else { "" }, upper);
    Some(if v31 { format!("{base}-v31") } else { base })
}

/// The published first-shard name of each installable (family, quant), as `--gguf-dir` expects it.
fn official_choice(first: &str) -> Option<(String, String)> {
    for family in FAMILIES {
        for quant in SUPPORTED_QUANTS {
            if !setup_supports(family, quant) {
                continue;
            }
            if let Ok((_, names, _, _)) = disk::model_spec(family, quant) {
                if names.first().is_some_and(|n| n == first) {
                    return Some((family.into(), quant.into()));
                }
            }
        }
    }
    None
}

/// For a renamed copy: the family its name points to. setup.py's `gguf_dir_shards` then finds it as the one
/// first shard in the folder whose name contains the size. The name must still say which model it is, as the
/// community catalogue's `inferFamily` requires: ISTA-DASLab's GSQ-RCO layout for Qwen/Swift/Coder, Flash-Next for
/// every Qwen3.8 family, 35B-A3B for Qwen3.6. A new model (DeepSeek-V4.1-Flash-1017 GGUF, Qwen4-Next) is not
/// guessed into a Qwen3.8 family just because its quantization is one Strata runs.
pub(crate) fn inferred_family(stem: &str, quant: &str) -> Option<&'static str> {
    let lower = stem.to_ascii_lowercase();
    if lower.split(['-', '_']).any(|t| t == "ple") {
        return None;
    }
    let family = if matches!(quant, "TQ1_0" | "TQ2_0") {
        "gyro"
    } else if lower.contains("ornith-1.5") && lower.contains("35b") {
        "ornith"
    } else if lower.contains("qwen4") && lower.contains("35b-a3b") {
        "qwen4"
    } else if lower.contains("qwen3.6") {
        "qwen36"
    } else if lower.contains("swift") {
        "swift"
    } else if quant == "IQ1_M" {
        "coder"
    } else if quant.starts_with("UD-") || quant == "Q8_0" {
        "unsloth"
    } else {
        "qwen"
    };
    if !setup_supports(family, quant) {
        return None;
    }
    if matches!(family, "qwen" | "swift" | "coder") && !lower.contains("gsq-rco") {
        return None;
    }
    if family == "gyro" && !lower.contains("-gyro") {
        return None;
    }
    if family == "qwen4" && !(quant.starts_with("UD-") || quant.starts_with("GSQ-RCO-")) {
        return None;
    }
    if family == "qwen36" && !lower.contains("35b-a3b") {
        return None;
    }
    if !matches!(family, "qwen36" | "qwen4" | "ornith") && !lower.contains("flash-next") {
        return None;
    }
    Some(family)
}

/// The GGUF `general.architecture` a family's engine path reads (upstream `model_family_from_arch`):
/// Qwen3.6-35B-A3B and Ornith-1.5-35B-A3B are `qwen35moe`, Flash-Next families are `qwen4exp`.
fn family_architecture(family: &str) -> &'static str {
    match family {
        "qwen36" | "ornith" => "qwen35moe",
        _ => "qwen4exp",
    }
}

const AWAIT_UPSTREAM: &str = "需等上游支持";

/// A leftover of an unfinished download of `name`: `<name>.part` (setup.py), `.incomplete`/`.downloading`
/// (browsers, download managers), or Hugging Face's `hf download --local-dir` working file
/// `.cache/huggingface/download/<name>.<hash>.incomplete`.
fn partial_download(directory: &Path, name: &str) -> Option<String> {
    for suffix in [
        ".part",
        ".incomplete",
        ".downloading",
        ".crdownload",
        ".tmp",
    ] {
        let candidate = format!("{name}{suffix}");
        if directory.join(&candidate).is_file() {
            return Some(candidate);
        }
    }
    let cache = directory
        .join(".cache")
        .join("huggingface")
        .join("download");
    fs::read_dir(&cache)
        .ok()?
        .take(MAX_ENTRIES)
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|n| n.starts_with(name) && n.ends_with(".incomplete"))
        .map(|n| format!(".cache/huggingface/download/{n}"))
}

/// `split`: (1-based index, total) from the file name, checked against gguf-split's `split.no`/`split.count`.
fn shard_state(path: &Path, split: Option<(u32, u32)>) -> LocalShard {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let directory = path.parent().unwrap_or(Path::new(""));
    let bytes = disk::file_len(path).unwrap_or(0);
    let mut expected_bytes = None;
    let mut split_mismatch = None;
    let mut architecture = None;
    // Completeness is the GGUF header's own tensor directory (upstream check_shards), not a size floor:
    // gguf-split's first shard of an Unsloth upload holds only metadata (about 10 MB) and is whole.
    let state = if !path.is_file() {
        "missing"
    } else {
        match gguf_check::check(path) {
            ShardCheck::Whole(header) => {
                expected_bytes = Some(header.need_bytes);
                architecture = header.architecture.clone();
                if let (Some((index, total)), Some(count)) = (split, header.split_count) {
                    let no = header.split_no.unwrap_or(u64::from(index) - 1);
                    if count != u64::from(total) || no + 1 != u64::from(index) {
                        split_mismatch = Some(format!(
                            "{name} 的 GGUF 头写的是第 {} 个分片、共 {count} 个，与文件名（第 {index} 个、共 {total} 个）不一致；可能混入了其他模型或其他量化的分片",
                            no + 1
                        ));
                    }
                }
                "ok"
            }
            ShardCheck::Short { need, .. } => {
                expected_bytes = need;
                "tooSmall"
            }
            ShardCheck::NotGguf => "notGguf",
            ShardCheck::Unreadable(_) => "unreadable",
        }
    };
    let partial_download = if state == "ok" {
        None
    } else {
        partial_download(directory, &name)
    };
    LocalShard {
        name,
        bytes,
        state: state.into(),
        expected_bytes,
        partial_download,
        split_mismatch,
        architecture,
    }
}

fn describe_shard(shard: &LocalShard) -> Option<String> {
    let downloading = shard
        .partial_download
        .as_deref()
        .map(|p| format!("；同目录还有未完成的下载 {p}，请等下载完成后再导入"))
        .unwrap_or_default();
    match shard.state.as_str() {
        "ok" => shard.split_mismatch.clone(),
        "missing" => Some(format!(
            "缺少分片 {}；所有分片需放在同一目录并保留原文件名{downloading}",
            shard.name
        )),
        "tooSmall" => Some(match shard.expected_bytes {
            Some(need) => format!(
                "{} 不完整：只有 {} 字节，按它的 GGUF 文件头应有 {} 字节（缺 {} 字节）；可能仍在下载或复制中断{downloading}",
                shard.name,
                shard.bytes,
                need,
                need.saturating_sub(shard.bytes)
            ),
            None => format!(
                "{} 不完整：只有 {} 字节，GGUF 文件头本身就被截断了；可能仍在下载或复制中断{downloading}",
                shard.name, shard.bytes
            ),
        }),
        "notGguf" => Some(format!(
            "{} 不是有效的 GGUF 文件（文件头不是 GGUF）；可能已损坏或不是模型文件{downloading}",
            shard.name
        )),
        _ => Some(format!("无法读取 {}；请检查文件权限或磁盘连接", shard.name)),
    }
}

fn group(directory: &Path, first: &str, stem: &str, total: u32) -> LocalModelGroup {
    let names: Vec<String> = if total > 1 {
        (1..=total)
            .map(|i| format!("{stem}-{i:05}-of-{total:05}.gguf"))
            .collect()
    } else {
        vec![first.to_owned()]
    };
    // Every split file is a GGUF of its own (gguf-split): each header is checked against its length.
    let shards: Vec<LocalShard> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            shard_state(
                &directory.join(n),
                (total > 1).then_some((i as u32 + 1, total)),
            )
        })
        .collect();
    let mut problems: Vec<String> = shards.iter().filter_map(describe_shard).collect();
    let mut warnings = Vec::new();
    let complete = shards
        .iter()
        .all(|s| s.state == "ok" && s.split_mismatch.is_none());
    let total_bytes = shards.iter().map(|s| s.bytes).sum();
    let from_name = quant_of(stem);
    let official = official_choice(first);
    // Prefer the catalog quant from the first-shard name so UD-IQ4_XS-v31 (4 shards) is not
    // collapsed to the old 3-shard UD-IQ4_XS. A renamed 4-shard UD-IQ4_XS set is treated as v31.
    let quant = match (&official, from_name, total) {
        (Some((_, q)), _, _) => Some(q.clone()),
        (_, Some(q), 4) if q == "UD-IQ4_XS" => Some("UD-IQ4_XS-v31".into()),
        (_, q, _) => q,
    };
    let (kind, family) = if first.starts_with("Qwen3.8-Flash-Next-Uncensored-") {
        if let Err(reason) = orca_import::check_shard_name(first) {
            problems.push(reason);
        } else {
            warnings.push("OrcaRouter 去审查模型：按上游 ORCA.md 的兼容流程打包（--compat-bf16），上下文固定 32K、仅文本".into());
        }
        ("orca", Some("orca".to_owned()))
    } else if let Some((family, _)) = &official {
        ("official", Some(family.clone()))
    } else if let Some(q) = quant.as_deref().filter(|q| SUPPORTED_QUANTS.contains(q)) {
        match inferred_family(stem, q) {
            Some(family) => {
                warnings.push(format!("文件名与官方发布名不同；官方安装器会把它当作 --family {family} --model {q} 使用。请确认这是该模型的 {q} 版本，同一目录中不要再放其他 {q} 文件"));
                ("renamed", Some(family.to_owned()))
            }
            None => {
                problems.push(format!(
                    "无法从文件名确定 {q} 文件对应的官方模型系列；如果这是 Strata 还没支持的新模型，{AWAIT_UPSTREAM}。{SUPPORTED_GGUFS}"
                ));
                ("unknown", None)
            }
        }
    } else if let Some(q) = quant.as_deref() {
        problems.push(format!(
            "{q} 量化 Strata 引擎无法运行（不是名单限制，引擎没有对应内核）。{SUPPORTED_GGUFS}"
        ));
        ("unsupported", None)
    } else {
        problems.push(format!("无法从文件名识别量化版本。{SUPPORTED_GGUFS}"));
        ("unknown", None)
    };
    // Second check: the first shard's own GGUF header. A file named like a supported model but holding another
    // architecture (a new DeepSeek or Qwen release) would otherwise be handed to setup as a Qwen3.8 family.
    let (kind, family) = match (kind, family) {
        (kind @ ("official" | "renamed"), Some(family)) => {
            let expected = family_architecture(&family);
            match shards.first().and_then(|s| s.architecture.as_deref()) {
                Some(found) if found != expected => {
                    warnings.clear();
                    problems.push(format!(
                        "{first} 的 GGUF 架构是 {found}，不是 Strata 能运行的 {expected}（文件名看起来像 --family {family}）；这可能是 Strata 还没支持的新模型，{AWAIT_UPSTREAM}"
                    ));
                    ("unknown", None)
                }
                _ => (kind, Some(family)),
            }
        }
        other => other,
    };
    if total > 1 && shards.first().is_some_and(|s| s.name != first) {
        problems.push(format!("请选择第 1 个分片（{}）所在的目录", names[0]));
    }
    let installable = complete && problems.is_empty() && kind != "unsupported" && kind != "unknown";
    LocalModelGroup {
        id: names[0].clone(),
        name: stem.to_owned(),
        first_shard: names[0].clone(),
        quant: if kind == "orca" {
            quant.or(Some(orca_import::QUANT.into()))
        } else {
            quant
        },
        kind: kind.into(),
        family,
        shards,
        total_bytes,
        complete,
        installable,
        warnings,
        problems,
    }
}

/// DeepSeek-V4.1-Flash's shared files (setup.py md["shared"], the first release's Engram name): setup finds them beside the
/// shards itself, so they are not models of their own in the scan.
fn is_dsv41_shared(name: &str) -> bool {
    disk::dsv41::SHARED_FILES.iter().any(|(n, _)| *n == name) || name == "engram-IQ4_NL.gguf"
}

/// Strata 0.2.9 setup.py `--gguf-dir` for DeepSeek-V4.1-Flash: an official set's files, checked against the sizes upstream
/// pins (DSV41_ISTA_FILES, DSV41_NEW_SHARD1, DSV41_ISTA6_FILES, DSV41_UD_FILES). None when the names are not a set's.
fn deepseek_group(directory: &Path, stem: &str, total: u32) -> Option<LocalModelGroup> {
    use disk::dsv41::{layout_of, Layout, Recipe};
    let first = format!("{stem}-00001-of-{total:05}.gguf");
    let (set, layout) = disk::DSV41_SETS.iter().find_map(|set| {
        [Layout::Four, Layout::Six]
            .into_iter()
            .find(|layout| {
                set.layout_files(*layout)
                    .first()
                    .is_some_and(|(name, _)| *name == first)
            })
            .map(|layout| (set, layout))
    })?;
    let files = set.layout_files(layout);
    let shards: Vec<LocalShard> = files
        .iter()
        .enumerate()
        .map(|(i, (name, _))| shard_state(&directory.join(name), Some((i as u32 + 1, total))))
        .collect();
    let mut problems: Vec<String> = shards.iter().filter_map(describe_shard).collect();
    for (shard, (_, sizes)) in shards.iter().zip(&files) {
        if shard.state == "ok" && !sizes.contains(&shard.bytes) {
            let expected: Vec<String> = sizes.iter().map(u64::to_string).collect();
            problems.push(format!(
                "{} 的大小（{} 字节）与上游固定的官方文件不一致（应为 {} 字节）；Strata 只接受官方发布的 DeepSeek 文件，可能仍在下载或复制中",
                shard.name,
                shard.bytes,
                expected.join(" 或 ")
            ));
        }
    }
    let complete = shards
        .iter()
        .all(|s| s.state == "ok" && s.split_mismatch.is_none());
    let mut warnings = vec![format!(
        "DeepSeek-V4.1-Flash {}：使用已有文件需要 Strata 0.2.9 或更新版本；Engram、DSpark 等共用文件在这里、上一级目录或已下载过时直接使用，否则另外下载",
        set.model
    )];
    match layout {
        Layout::Six => {
            warnings.push("ISTA-DASLab 2026-10-27 重新切分的六分片文件：前 5 个是模型，第 6 个是 Engram（不必有，缺少时另外下载）".into());
            if layout_of(set, |n| directory.join(n).exists()) == Layout::Four {
                warnings.push("同一目录也有这个量化的四分片文件，官方安装器会用四分片那一组".into());
            }
        }
        Layout::Four if set.new_shard1 == shards.first().map(|s| s.bytes) => warnings.push(
            "第 1 个分片是 ISTA-DASLab 2026-10-26 重新发布的版本（同一权重、更新的聊天模板），Strata 0.2.9 起按它自己的大小接受".into(),
        ),
        Layout::Four => {}
    }
    if set.recipe == Recipe::UdLow {
        warnings.push("Unsloth 1-bit 量化：上游没有与原模型对比测量质量（61 项任务答对 53 项，IST-DAS 2.25 为 56 项），也还没在 Windows 和 Strix Halo 上测试过".into());
    }
    let total_bytes = shards.iter().map(|s| s.bytes).sum();
    let installable = complete && problems.is_empty();
    Some(LocalModelGroup {
        id: first.clone(),
        name: stem.to_owned(),
        first_shard: first,
        quant: Some(set.model.to_owned()),
        kind: "official".into(),
        family: Some(disk::dsv41::FAMILY.to_owned()),
        shards,
        total_bytes,
        complete,
        installable,
        warnings,
        problems,
    })
}

/// A folder of an NVFP4 set (setup.py NVFP4_REPOS, `models/<owner>--<repo>`): not GGUF shards but a pinned file list,
/// read in place by setup from `--data-dir`. Files are shown by their top-level entry (`pack/`, `tensors/`, the GGUFs),
/// each checked against the pinned sizes; the FP8 n-gram table and the token embedding count when the other ready-made
/// pack beside it has them (setup links them). The QAD checkpoint counts as whole once it was prepared here.
fn nvfp4_group(directory: &Path) -> Option<LocalModelGroup> {
    use disk::nvfp4::{self, Role};
    let folder = nvfp4::repository_folder(directory)?;
    let set = nvfp4::set_in(&folder)?;
    let prepared = set.prepared() && nvfp4::prepared_done(&folder);
    let sibling_has = |path: &str, bytes: u64| {
        folder.parent().is_some_and(|models| {
            nvfp4::SETS
                .iter()
                .filter(|o| o.model != set.model)
                .any(|o| disk::file_len(&models.join(o.folder()).join(path)).ok() == Some(bytes))
        })
    };
    let mut entries: Vec<(String, u64, u64, bool)> = Vec::new(); // (name, have, want, ok)
    if prepared {
        for name in ["dense.gguf", "ple-nvfp4.gguf"] {
            let path = folder.join(nvfp4::PREPARED_DIR).join(name);
            let have = disk::file_len(&path).unwrap_or(0);
            entries.push((
                format!("{}/{name}", nvfp4::PREPARED_DIR),
                have,
                have,
                have > 0,
            ));
        }
    } else {
        for file in set.files {
            let top = match file.path.split_once('/') {
                Some((dir, _)) => format!("{dir}/"),
                None => file.path.to_owned(),
            };
            let have = disk::file_len(&folder.join(file.path)).unwrap_or(0);
            let ok = have == file.bytes
                || matches!(file.role, Role::Ple | Role::Embd)
                    && sibling_has(file.path, file.bytes);
            match entries.iter_mut().find(|(name, ..)| *name == top) {
                Some(entry) => {
                    entry.1 += have;
                    entry.2 += file.bytes;
                    entry.3 &= ok;
                }
                None => entries.push((top, have, file.bytes, ok)),
            }
        }
    }
    let shards: Vec<LocalShard> = entries
        .iter()
        .map(|(name, have, want, ok)| LocalShard {
            name: name.clone(),
            bytes: *have,
            state: if *ok {
                "ok"
            } else if *have == 0 {
                "missing"
            } else {
                "tooSmall"
            }
            .into(),
            expected_bytes: Some(*want),
            partial_download: None,
            split_mismatch: None,
            architecture: None,
        })
        .collect();
    let mut problems: Vec<String> = shards
        .iter()
        .filter(|s| s.state != "ok")
        .map(|s| {
            format!(
                "{} 缺少或大小与上游固定的文件不一致（{} / {} 字节）；可能仍在下载或复制中",
                s.name,
                s.bytes,
                s.expected_bytes.unwrap_or(0)
            )
        })
        .collect();
    if let Err(layout) = nvfp4::local_data_directory(set, &folder) {
        problems.push(layout);
    }
    let complete = shards.iter().all(|s| s.state == "ok");
    let mut warnings = vec!["仅 NVIDIA 显卡：AMD、Intel 和 Mac 的引擎没有 NVFP4 内核".to_owned()];
    match set.prepare_gb {
        Some(_) if prepared => warnings.push(format!(
            "已在本机转换完成；tensors/ 下约 {:.0} GB 的源文件不再需要，可以删除",
            set.download_gb
        )),
        Some(gb) => warnings.push(format!(
            "安装时会在本机转换一次（约 20–40 分钟，另需约 {gb:.0} GB 磁盘，并安装 PyTorch / transformers）"
        )),
        None => {}
    }
    let first = set
        .dense()
        .map(|dense| dense.path.to_owned())
        .unwrap_or_else(|| "tensors/".into());
    Some(LocalModelGroup {
        id: set.folder(),
        name: set.folder(),
        first_shard: first,
        quant: Some(set.model.to_owned()),
        kind: "official".into(),
        family: Some(nvfp4::FAMILY.to_owned()),
        total_bytes: shards.iter().map(|s| s.bytes).sum(),
        installable: complete && problems.is_empty(),
        complete,
        shards,
        warnings,
        problems,
    })
}

fn has_model_gguf(directory: &Path) -> bool {
    fs::read_dir(directory).is_ok_and(|entries| {
        entries.take(MAX_ENTRIES).flatten().any(|e| {
            let lower = e.file_name().to_string_lossy().to_ascii_lowercase();
            lower.ends_with(".gguf") && !lower.starts_with("mmproj") && e.path().is_file()
        })
    })
}

/// Folders below `root` (up to three levels) that hold model GGUFs: a Hugging Face repository downloaded whole
/// keeps each quantization in its own folder (`UD-Q6_K_XL/`, ISTA-DASLab's `IQ3_S/`), and the hub cache adds
/// `snapshots/<revision>/`. Hidden folders (`.cache`, `.git`) and the cache's `blobs` are not models.
fn gguf_folders(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut level = vec![root.to_owned()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for dir in &level {
            let Ok(entries) = fs::read_dir(dir) else {
                continue;
            };
            for entry in entries.take(256).flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let path = entry.path();
                if name.starts_with('.') || name == "blobs" || !path.is_dir() {
                    continue;
                }
                if has_model_gguf(&path) {
                    found.push(path);
                } else {
                    next.push(path);
                }
            }
        }
        if !found.is_empty() || next.is_empty() {
            break;
        }
        level = next;
    }
    // The hub cache: only the revision refs/main points to, when it is among them.
    let snapshot = |p: &Path| {
        p.ancestors()
            .find(|a| {
                a.parent()
                    .and_then(Path::file_name)
                    .is_some_and(|n| n == "snapshots")
            })
            .map(Path::to_owned)
    };
    if let Some(main) = found.iter().find_map(|p| snapshot(p)).and_then(|snap| {
        let repo = snap.parent()?.parent()?;
        let revision = fs::read_to_string(repo.join("refs").join("main")).ok()?;
        Some(repo.join("snapshots").join(revision.trim()))
    }) {
        if found.iter().any(|p| p.starts_with(&main)) {
            found.retain(|p| p.starts_with(&main));
        }
    }
    found.sort();
    found
}

/// Read-only scan of a folder (or the folder of a chosen GGUF file). A folder without GGUFs whose model files
/// are one folder down (a whole Hugging Face repository, or its hub-cache folder) is scanned there when there is
/// exactly one such folder; otherwise the folders are named.
pub fn scan(path: &str) -> Result<LocalModelScan, String> {
    let chosen = absolute(path, "模型目录或 GGUF 文件")?;
    if chosen.is_dir() && nvfp4_group(&chosen).is_some() {
        return scan_at(&chosen);
    }
    if chosen.is_dir() && !has_model_gguf(&chosen) {
        let folders = gguf_folders(&chosen);
        if folders.len() == 1 {
            return scan_at(&folders[0]);
        }
        if folders.len() > 1 {
            let mut result = scan_at(&chosen)?;
            let names: Vec<String> = folders
                .iter()
                .take(12)
                .map(|f| {
                    f.strip_prefix(&chosen)
                        .unwrap_or(f)
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            result.problems = vec![format!(
                "{} 里没有直接放 GGUF 文件，模型在子目录里（Hugging Face 仓库每个量化一个目录）：{}。请选择要用的那个量化目录",
                chosen.display(),
                names.join("、")
            )];
            return Ok(result);
        }
    }
    scan_at(&chosen)
}

fn scan_at(path: &Path) -> Result<LocalModelScan, String> {
    let path = path.to_owned();
    let meta = fs::metadata(&path).map_err(|e| format!("无法访问 {}: {e}", path.display()))?;
    let (directory, selected_file) = if meta.is_file() {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !name.to_ascii_lowercase().ends_with(".gguf") {
            return Err(format!("{name} 不是 .gguf 文件"));
        }
        (
            path.parent().ok_or("文件没有所在目录")?.to_owned(),
            Some(name),
        )
    } else {
        (path.clone(), None)
    };
    if selected_file.is_none() {
        if let Some(group) = nvfp4_group(&directory) {
            let folder = disk::nvfp4::repository_folder(&directory).unwrap_or(directory);
            return Ok(LocalModelScan {
                directory: folder.to_string_lossy().into(),
                selected_file,
                groups: vec![group],
                problems: Vec::new(),
            });
        }
    }
    let entries = fs::read_dir(&directory)
        .map_err(|e| format!("无法读取目录 {}: {e}", directory.display()))?;
    let mut firsts: Vec<(String, String, u32)> = Vec::new();
    let mut later: Vec<(String, u32)> = Vec::new();
    for entry in entries.take(MAX_ENTRIES).flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let lower = name.to_ascii_lowercase();
        if !lower.ends_with(".gguf")
            || lower.starts_with("mmproj")
            || is_dsv41_shared(&name)
            || !entry
                .file_type()
                .is_ok_and(|t| t.is_file() || t.is_symlink())
        {
            continue;
        }
        match shard_parts(&name) {
            Some((1, total, stem)) => firsts.push((name.clone(), stem.to_owned(), total)),
            Some((_, total, stem)) => later.push((stem.to_owned(), total)),
            None => firsts.push((name.clone(), name[..name.len() - 5].to_owned(), 1)),
        }
    }
    // A later shard without its first one still shows up, so a missing shard 1 is explained.
    for (stem, total) in later {
        if !firsts.iter().any(|(_, s, t)| s == &stem && *t == total) {
            firsts.push((format!("{stem}-00001-of-{total:05}.gguf"), stem, total));
        }
    }
    firsts.sort();
    firsts.dedup();
    let mut groups: Vec<LocalModelGroup> = firsts
        .iter()
        .map(|(first, stem, total)| {
            deepseek_group(&directory, stem, *total)
                .unwrap_or_else(|| group(&directory, first, stem, *total))
        })
        .collect();
    let rank = |g: &LocalModelGroup| match g.kind.as_str() {
        "official" => 0,
        "renamed" => 1,
        "orca" => 2,
        _ => 3,
    };
    groups.sort_by(|a, b| {
        (!a.installable, rank(a), &a.name).cmp(&(!b.installable, rank(b), &b.name))
    });
    let mut problems = Vec::new();
    if groups.is_empty() {
        problems.push(format!(
            "{} 中没有找到 GGUF 模型文件（mmproj 视觉文件除外）",
            directory.display()
        ));
    }
    Ok(LocalModelScan {
        directory: directory.to_string_lossy().into(),
        selected_file,
        groups,
        problems,
    })
}

/// A complete, installable GGUF set found in a known models folder (upstream app / Terminal / Manager
/// downloads): 「发现 N 个已下载模型」 offers it to 使用已有模型 instead of a new download.
#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedModel {
    /// The folder that holds the shards: what 使用已有模型 scans and setup gets as `--gguf-dir`.
    pub directory: String,
    /// The models folder it was found under (`<data>/models`, `Documents/Strata/Models`, …).
    pub root: String,
    pub group: LocalModelGroup,
}

const MAX_DOWNLOADED: usize = 64;

/// `models` and `Models` are one folder on Windows and macOS volumes.
fn folder_key(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(target_os = "linux") {
        text.into_owned()
    } else {
        text.to_lowercase()
    }
}

/// Read-only: complete, installable GGUF sets directly in each root or up to three folders below it
/// (`<root>/<tag>/*.gguf`, a Hugging Face repository, its hub cache). Missing roots are skipped.
pub fn find_downloaded(roots: &[PathBuf]) -> Vec<DownloadedModel> {
    let mut found = Vec::new();
    let mut seen_roots = HashSet::new();
    let mut seen_folders = HashSet::new();
    for root in roots {
        let Ok(root) = dunce::canonicalize(root) else {
            continue;
        };
        if !root.is_dir() || !seen_roots.insert(folder_key(&root)) {
            continue;
        }
        let mut folders = if has_model_gguf(&root) {
            vec![root.clone()]
        } else {
            gguf_folders(&root)
        };
        // NVFP4 sets sit at models/<owner>--<repo> (the QAD checkpoint has no GGUF until it is prepared).
        for set in &disk::nvfp4::SETS {
            let folder = root.join(set.folder());
            if folder.is_dir() && !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        for folder in folders {
            // An NVFP4 set's pack/ or prepared/ folder is the set's repository folder.
            let folder = disk::nvfp4::repository_folder(&folder)
                .filter(|repo| disk::nvfp4::set_in(repo).is_some())
                .unwrap_or(folder);
            if !seen_folders.insert(folder_key(&folder)) {
                continue;
            }
            let Ok(scan) = scan_at(&folder) else {
                continue;
            };
            for group in scan.groups {
                if group.installable && group.complete && found.len() < MAX_DOWNLOADED {
                    found.push(DownloadedModel {
                        directory: scan.directory.clone(),
                        root: root.to_string_lossy().into_owned(),
                        group,
                    });
                }
            }
        }
    }
    found
}

/// `--mtp`'s draft layer: an `rt` folder holding `experts.bin`. `<x>/rt`, `<x>/mtp/rt` and `<x>` are accepted.
pub fn check_mtp(path: &str) -> Result<MtpCheck, String> {
    let input = absolute(path, "MTP 草稿层目录")?;
    let candidates = [
        input.clone(),
        input.join("rt"),
        input.join("mtp").join("rt"),
    ];
    let found = candidates
        .iter()
        .find(|c| disk::file_len(&c.join("experts.bin")).unwrap_or(0) > 0);
    let mut problems = Vec::new();
    let (rt, data) = match found {
        Some(rt) => {
            let parent = rt.parent().map(Path::to_owned);
            let data = parent
                .as_ref()
                .filter(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("mtp"))
                })
                .and_then(|p| p.parent())
                .map(Path::to_owned);
            (Some(rt.clone()), data)
        }
        None => {
            problems.push(format!(
                "{} 中没有找到 MTP 草稿层（需要 rt\\experts.bin，例如 Strata-data\\mtp\\rt）",
                input.display()
            ));
            (None, None)
        }
    };
    let experts_bytes = rt
        .as_ref()
        .map(|rt| disk::file_len(&rt.join("experts.bin")).unwrap_or(0))
        .unwrap_or(0);
    Ok(MtpCheck {
        input: input.to_string_lossy().into(),
        rt_directory: rt.map(|p| p.to_string_lossy().into()),
        data_directory: data.map(|p| p.to_string_lossy().into()),
        experts_bytes,
        problems,
    })
}

/// The scanned group that `run_setup` installs for (family, quant), or why the folder cannot be used.
pub fn setup_group(
    request: &LocalModelRequest,
    family: &str,
    quant: &str,
) -> Result<LocalModelGroup, String> {
    let scan = scan(&request.gguf_directory)?;
    if scan.selected_file.is_some() {
        return Err("请选择模型所在目录（--gguf-dir 是目录）".into());
    }
    let matching: Vec<&LocalModelGroup> = scan
        .groups
        .iter()
        .filter(|g| {
            matches!(g.kind.as_str(), "official" | "renamed")
                && g.family.as_deref() == Some(family)
                && g.quant.as_deref() == Some(quant)
        })
        .collect();
    let Some(group) = matching.first() else {
        return Err(format!(
            "{} 中没有 --family {family} --model {quant} 可用的 GGUF 文件",
            scan.directory
        ));
    };
    if matching.len() > 1 && matching.iter().all(|g| g.kind == "renamed") {
        return Err(format!(
            "目录中有多个 {quant} 文件，官方安装器无法确定使用哪一个；请只保留一个模型的分片"
        ));
    }
    if !group.installable {
        return Err(group
            .problems
            .first()
            .cloned()
            .unwrap_or_else(|| "所选模型文件不完整".into()));
    }
    Ok((*group).clone())
}

/// The MTP data folder for setup's `--data-dir`, or why the chosen layout cannot be found by setup.
pub fn setup_mtp_data(request: &LocalModelRequest) -> Result<Option<PathBuf>, String> {
    let Some(path) = request.mtp_path.as_deref().filter(|p| !p.trim().is_empty()) else {
        return Ok(None);
    };
    let check = check_mtp(path)?;
    if let Some(problem) = check.problems.first() {
        return Err(problem.clone());
    }
    check
        .data_directory
        .map(PathBuf::from)
        .map(Some)
        .ok_or_else(|| {
            "官方安装器只在 <数据目录>\\mtp\\rt 查找 MTP 草稿层；请选择名为 mtp 的目录下的 rt 目录"
                .into()
        })
}

fn drive(path: &Path) -> Option<String> {
    match path.components().next()? {
        Component::Prefix(prefix) => {
            Some(prefix.as_os_str().to_string_lossy().to_ascii_uppercase())
        }
        _ => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let existing = path.ancestors().find(|p| p.exists())?;
                fs::metadata(existing).ok().map(|m| m.dev().to_string())
            }
            #[cfg(not(unix))]
            {
                None
            }
        }
    }
}

/// Upstream's data-folder migration moves `<source>/models` on the data folder's drive into the data folder.
/// Refuse a `--data-dir` that would move the `--gguf-dir` files away from under setup.
pub fn migration_hazard(gguf_directory: &Path, data: &Path) -> Option<String> {
    let containing = gguf_directory
        .ancestors()
        .find(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("models"))
        })
        .and_then(Path::parent)?;
    // Only Strata folders (setup.py beside them) and Strata-data folders are migration sources upstream.
    let source = containing.join("setup.py").is_file()
        || containing
            .file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("Strata-data"));
    if !source || containing == data || drive(containing) != drive(data) || drive(data).is_none() {
        return None;
    }
    Some(format!(
        "模型目录位于 {}，与 MTP 所在的数据目录 {} 在同一磁盘；官方安装器会把同盘旧数据目录中的模型移动到新数据目录，--gguf-dir 将失效。请把 MTP 放到 {}\\mtp\\rt，或不指定 MTP",
        containing.display(),
        data.display(),
        containing.display()
    ))
}

/// The setup family of a renamed copy's intent: `local:<slug>` (setup_handoff registers `local-<slug>-<quant>`).
pub const RENAMED_FAMILY_PREFIX: &str = "local:";

/// A renamed copy (upstream #5052): setup.py looks for an existing pack by size alone (`find_in(roots, "packs/<tag>")`),
/// so a renamed IQ3_S (a fine-tune, say) next to an installed official IQ3_S would run the official pack. It is kept apart
/// like a community model (community_model.rs):
/// - its own data folder `<data>/local/<slug>-<quant>` with an empty pack folder made first, so setup packs these files;
///   a pack made from other files of the same name is rebuilt, and the MTP layer and projectors of the data folder setup
///   would have used are linked in;
/// - the config setup writes (`strata-<tag>.json`) is renamed to `strata-local-<slug>-<quant>.json` with `model_name`
///   `local-<slug>-<quant>`, and the official config of that size is put back as it was.
///
/// Qwen3.6 has no pack (its own path reads the GGUF) and keeps the plain path.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RenamedCopy {
    pub slug: String,
    /// `local/<slug>-<quant>`, under the data folder setup would otherwise use.
    pub folder: PathBuf,
    pub tag: String,
    pub setup_config: String,
    pub config_file: String,
    pub model_name: String,
    /// Shard names, sizes and modification times: a pack made from other files is not reused.
    pub source: String,
}

/// `local-<slug>-<quant>`: the registered model name of a renamed copy.
pub fn renamed_model_name(slug: &str, quant: &str) -> String {
    format!("local-{slug}-{}", quant.to_ascii_lowercase())
}

/// The file name without its quantization, as a folder- and config-safe slug (`qwen3.8-flash-next-gsq-rco-tuned`).
fn renamed_slug(stem: &str, quant: &str) -> String {
    let base = if stem.len() >= quant.len()
        && stem.is_char_boundary(stem.len() - quant.len())
        && stem[stem.len() - quant.len()..].eq_ignore_ascii_case(quant)
    {
        &stem[..stem.len() - quant.len()]
    } else {
        stem
    };
    let mut slug = String::new();
    for c in base.chars().map(|c| c.to_ascii_lowercase()) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' {
            slug.push(c);
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug: String = slug
        .trim_matches(|c| c == '-' || c == '.')
        .chars()
        .take(48)
        .collect();
    let slug = slug.trim_end_matches(['-', '.']).to_owned();
    if slug.is_empty() {
        "model".into()
    } else {
        slug
    }
}

/// How a scanned group is installed apart, or None (official files, Qwen3.6, Ornith, ORCA).
pub(crate) fn renamed_copy(directory: &Path, group: &LocalModelGroup) -> Option<RenamedCopy> {
    if group.kind != "renamed" {
        return None;
    }
    let (family, quant) = (group.family.as_deref()?, group.quant.as_deref()?);
    if matches!(family, "qwen36" | "ornith") {
        return None;
    }
    let tag = crate::community_model::setup_tag(family, quant)?;
    let slug = renamed_slug(&group.name, quant);
    let model_name = renamed_model_name(&slug, quant);
    let source = group
        .shards
        .iter()
        .map(|shard| {
            let modified = fs::metadata(directory.join(&shard.name))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            format!("{} {} {modified}", shard.name, shard.bytes)
        })
        .collect::<Vec<_>>()
        .join("\n");
    Some(RenamedCopy {
        folder: Path::new("local").join(format!("{slug}-{}", quant.to_ascii_lowercase())),
        setup_config: format!("strata-{tag}.json"),
        config_file: format!("strata-{model_name}.json"),
        slug,
        tag,
        model_name,
        source,
    })
}

/// stash → setup.py (with `--data-dir <own folder>`) → finish, with community_model's helper in the runtime folder.
pub(crate) fn renamed_steps(
    copy: &RenamedCopy,
    data: &Path,
    base: &Path,
    setup: crate::processes::Step,
) -> Vec<crate::processes::Step> {
    let helper = |args: Vec<String>| crate::processes::Step {
        program: setup.program.clone(),
        args: [
            vec![
                "-u".into(),
                "-c".into(),
                crate::community_model::HELPER.into(),
                setup.cwd.to_string_lossy().into(),
            ],
            args,
        ]
        .concat(),
        cwd: setup.cwd.clone(),
        env: setup.env.clone(),
    };
    let stash = helper(vec![
        "stash".into(),
        copy.setup_config.clone(),
        data.join("packs")
            .join(&copy.tag)
            .to_string_lossy()
            .into_owned(),
        copy.source.clone(),
        base.to_string_lossy().into_owned(),
    ]);
    let finish = helper(vec![
        "finish".into(),
        copy.setup_config.clone(),
        copy.config_file.clone(),
        copy.model_name.clone(),
    ]);
    vec![stash, setup, finish]
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::gguf_check::fixture::{self, Tensor};

    /// A metadata-only GGUF padded to `size` (whole: its header lists no tensors).
    fn gguf(path: &Path, size: u64) {
        fixture::write(path, None, &[], 0);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_len(size)
            .unwrap();
    }
    fn tensors() -> Vec<Tensor> {
        vec![
            Tensor {
                name: "blk.0.ffn_down_exps",
                dims: vec![256, 512],
                type_id: 14,
            },
            Tensor {
                name: "output_norm",
                dims: vec![64],
                type_id: 0,
            },
        ]
    }
    const BIG: u64 = 64 * 1024 * 1024 + 1;

    #[test]
    fn quant_names_follow_setup_gguf_quant() {
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S").as_deref(),
            Some("IQ3_S")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-UD-IQ4_XS").as_deref(),
            Some("UD-IQ4_XS")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-UD-IQ4_XS-v31").as_deref(),
            Some("UD-IQ4_XS-v31")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-UD-IQ1_M").as_deref(),
            Some("UD-IQ1_M")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-Uncensored-iq3_xxs").as_deref(),
            Some("IQ3_XXS")
        );
        assert_eq!(quant_of("model-Q4_K_M").as_deref(), Some("Q4_K_M"));
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-Gyro-M-TQ2_0").as_deref(),
            Some("TQ2_0")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-Gyro-S-TQ1_0").as_deref(),
            Some("TQ1_0")
        );
        assert_eq!(
            quant_of("Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0").as_deref(),
            Some("TQ2_0")
        );
        assert_eq!(quant_of("model-TQ2_K").as_deref(), Some("TQ2_K"));
        assert_eq!(quant_of("Qwen3.8-Flash-Next-BF16").as_deref(), Some("BF16"));
        assert_eq!(quant_of("readme"), None);
        assert_eq!(
            shard_parts("A-IQ3_S-00002-of-00002.gguf"),
            Some((2, 2, "A-IQ3_S"))
        );
        assert_eq!(shard_parts("single.gguf"), None);
    }

    // NTFS allocates every byte of a `set_len` file.
    #[cfg(not(windows))]
    #[test]
    fn deepseek_sets_are_found_at_their_pinned_sizes() {
        use crate::disk::dsv41::{set, Layout, SHARED_FILES};
        let dir = tempfile::tempdir().unwrap();
        let ud = set("UD-IQ1_S").unwrap();
        for (name, sizes) in ud.layout_files(Layout::Four) {
            gguf(&dir.path().join(name), sizes[0]);
        }
        gguf(
            &dir.path().join(ud.engram_shard_name().unwrap()),
            ud.engram_shard.unwrap(),
        );
        // The shared DSpark file beside them is not a model of its own.
        gguf(&dir.path().join(SHARED_FILES[2].0), BIG);
        let scan = scan(&dir.path().to_string_lossy()).unwrap();
        assert_eq!(scan.groups.len(), 1, "{:?}", scan.groups);
        let g = &scan.groups[0];
        assert_eq!(
            (g.kind.as_str(), g.family.as_deref(), g.quant.as_deref()),
            ("official", Some("deepseek41"), Some("UD-IQ1_S"))
        );
        assert!(g.installable && g.complete, "{g:?}");
        assert!(g.warnings.iter().any(|w| w.contains("0.2.9")));
        assert!(g.warnings.iter().any(|w| w.contains("Strix Halo")));
        let request = LocalModelRequest {
            gguf_directory: dir.path().to_string_lossy().into(),
            mtp_path: None,
        };
        assert_eq!(
            setup_group(&request, "deepseek41", "UD-IQ1_S").unwrap().id,
            g.id
        );

        // The six-shard re-split, one shard of another size.
        let six = tempfile::tempdir().unwrap();
        let ista = set("IST-DAS-2.25bpw").unwrap();
        for (i, (name, sizes)) in ista.layout_files(Layout::Six).into_iter().enumerate() {
            gguf(
                &six.path().join(name),
                if i == 3 { sizes[0] - 1 } else { sizes[0] },
            );
        }
        let found = super::scan(&six.path().to_string_lossy()).unwrap();
        let g = &found.groups[0];
        assert_eq!(g.quant.as_deref(), Some("IST-DAS-2.25bpw"));
        assert_eq!(g.shards.len(), 5);
        assert!(!g.installable, "{g:?}");
        assert!(g.problems.iter().any(|p| p.contains(&ista.six_names()[3])));
        assert!(g.warnings.iter().any(|w| w.contains("六分片")));
    }

    #[test]
    fn official_shards_map_to_family_and_model() {
        let dir = tempfile::tempdir().unwrap();
        for i in 1..=2 {
            gguf(
                &dir.path().join(format!(
                    "Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-{i:05}-of-00002.gguf"
                )),
                BIG,
            );
        }
        let scan = scan(&dir.path().to_string_lossy()).unwrap();
        let g = &scan.groups[0];
        assert_eq!(
            (g.kind.as_str(), g.family.as_deref(), g.quant.as_deref()),
            ("official", Some("qwen"), Some("IQ3_S"))
        );
        assert!(g.installable && g.complete, "{g:?}");
        let request = LocalModelRequest {
            gguf_directory: dir.path().to_string_lossy().into(),
            mtp_path: None,
        };
        assert_eq!(setup_group(&request, "qwen", "IQ3_S").unwrap().id, g.id);
        assert!(setup_group(&request, "qwen", "IQ3_XXS")
            .unwrap_err()
            .contains("--model IQ3_XXS"));
    }

    #[test]
    fn downloaded_models_are_found_below_known_models_folders() {
        let dir = tempfile::tempdir().unwrap();
        let models = dir.path().join("Models");
        let tag = models.join("iq3_s");
        fs::create_dir_all(&tag).unwrap();
        for i in 1..=2 {
            gguf(
                &tag.join(format!(
                    "Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-{i:05}-of-00002.gguf"
                )),
                BIG,
            );
        }
        // An unfinished download is not offered.
        let partial = models.join("iq2_xs");
        fs::create_dir_all(&partial).unwrap();
        gguf(
            &partial.join("Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-00001-of-00002.gguf"),
            BIG,
        );
        let found = find_downloaded(&[models.clone(), models.clone(), dir.path().join("missing")]);
        assert_eq!(found.len(), 1, "{found:?}");
        let model = &found[0];
        assert_eq!(
            (model.group.family.as_deref(), model.group.quant.as_deref()),
            (Some("qwen"), Some("IQ3_S"))
        );
        assert_eq!(
            dunce::canonicalize(&model.directory).unwrap(),
            dunce::canonicalize(&tag).unwrap()
        );
        assert_eq!(
            dunce::canonicalize(&model.root).unwrap(),
            dunce::canonicalize(&models).unwrap()
        );
        // A root that is itself a model folder is offered as is.
        assert_eq!(find_downloaded(std::slice::from_ref(&tag)).len(), 1);
        assert!(find_downloaded(&[]).is_empty());
    }

    #[test]
    fn a_missing_or_broken_shard_is_explained_in_chinese() {
        let dir = tempfile::tempdir().unwrap();
        gguf(
            &dir.path()
                .join("Swift-Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-00001-of-00002.gguf"),
            BIG,
        );
        let scan1 = scan(&dir.path().to_string_lossy()).unwrap();
        assert!(!scan1.groups[0].installable);
        assert!(
            scan1.groups[0].problems[0].contains("缺少分片"),
            "{:?}",
            scan1.groups[0].problems
        );
        let second = dir
            .path()
            .join("Swift-Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-00002-of-00002.gguf");
        fs::write(&second, vec![0_u8; 16]).unwrap();
        fs::File::options()
            .write(true)
            .open(&second)
            .unwrap()
            .set_len(BIG)
            .unwrap();
        let scan2 = scan(&dir.path().to_string_lossy()).unwrap();
        assert!(
            scan2.groups[0]
                .problems
                .iter()
                .any(|p| p.contains("不是有效的 GGUF")),
            "{:?}",
            scan2.groups[0].problems
        );
        fixture::write(&second, Some((1, 2)), &tensors(), 100);
        let scan3 = scan(&dir.path().to_string_lossy()).unwrap();
        assert!(scan3.groups[0]
            .problems
            .iter()
            .any(|p| p.contains("不完整") && p.contains("缺 100 字节")));
    }

    /// The reported false positive: Unsloth's UD-Q6_K_XL shard 1 is gguf-split metadata only, 10,946,624
    /// bytes (setup.py's pinned size). A 64 MiB size floor called it 「文件不完整」 and the model 不可用.
    #[test]
    fn a_small_metadata_only_first_split_is_whole_and_installable() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir
            .path()
            .join("Qwen3.8-Flash-Next-UD-Q6_K_XL-00001-of-00006.gguf");
        fixture::write(&first, Some((0, 6)), &[], 0);
        fs::File::options()
            .write(true)
            .open(&first)
            .unwrap()
            .set_len(10_946_624)
            .unwrap();
        for i in 2..=6_u16 {
            fixture::write(
                &dir.path().join(format!(
                    "Qwen3.8-Flash-Next-UD-Q6_K_XL-{i:05}-of-00006.gguf"
                )),
                Some((i - 1, 6)),
                &tensors(),
                0,
            );
        }
        let found = super::scan(&dir.path().to_string_lossy()).unwrap();
        let g = &found.groups[0];
        assert_eq!(
            (g.kind.as_str(), g.family.as_deref(), g.quant.as_deref()),
            ("official", Some("unsloth"), Some("UD-Q6_K_XL"))
        );
        assert!(g.complete && g.installable, "{g:?}");
        assert_eq!(g.shards[0].bytes, 10_946_624);
        let request = LocalModelRequest {
            gguf_directory: dir.path().to_string_lossy().into(),
            mtp_path: None,
        };
        assert!(setup_group(&request, "unsloth", "UD-Q6_K_XL").is_ok());

        // A truncated shard 4 is still refused, with the numbers; a download leftover is named.
        let fourth = dir
            .path()
            .join("Qwen3.8-Flash-Next-UD-Q6_K_XL-00004-of-00006.gguf");
        fixture::write(&fourth, Some((3, 6)), &tensors(), 4096);
        let cache = dir.path().join(".cache/huggingface/download");
        fs::create_dir_all(&cache).unwrap();
        fs::write(
            cache.join("Qwen3.8-Flash-Next-UD-Q6_K_XL-00004-of-00006.gguf.abc123.incomplete"),
            b"x",
        )
        .unwrap();
        let found = super::scan(&dir.path().to_string_lossy()).unwrap();
        let g = &found.groups[0];
        assert!(!g.installable);
        assert_eq!(g.shards[3].state, "tooSmall");
        assert!(
            g.problems[0].contains("00004-of-00006")
                && g.problems[0].contains("缺 4096 字节")
                && g.problems[0].contains(".incomplete"),
            "{:?}",
            g.problems
        );
        assert!(setup_group(&request, "unsloth", "UD-Q6_K_XL")
            .unwrap_err()
            .contains("不完整"));

        // A missing shard, and a shard of another split put under this name.
        fs::remove_file(&fourth).unwrap();
        fixture::write(
            &dir.path()
                .join("Qwen3.8-Flash-Next-UD-Q6_K_XL-00005-of-00006.gguf"),
            Some((4, 4)),
            &tensors(),
            0,
        );
        let found = super::scan(&dir.path().to_string_lossy()).unwrap();
        let problems = &found.groups[0].problems;
        assert!(
            problems
                .iter()
                .any(|p| p.contains("缺少分片") && p.contains("00004")),
            "{problems:?}"
        );
        assert!(
            problems.iter().any(|p| p.contains("共 4 个")),
            "{problems:?}"
        );
    }

    /// Hugging Face layouts: `hf download --local-dir` of the whole repo (a folder per quantization plus
    /// `.cache/huggingface`), and the hub cache (`snapshots/<rev>/<quant>/` symlinks into `blobs/`), under a
    /// path with spaces and Chinese characters.
    #[test]
    fn hugging_face_repo_and_hub_cache_layouts_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("我的 模型").join("Qwen3.8-Flash-Next-GGUF");
        let quant = root.join("UD-Q4_K_XL");
        fs::create_dir_all(&quant).unwrap();
        fs::create_dir_all(root.join(".cache/huggingface/download/UD-Q4_K_XL")).unwrap();
        for i in 1..=4 {
            gguf(
                &quant.join(format!(
                    "Qwen3.8-Flash-Next-UD-Q4_K_XL-{i:05}-of-00004.gguf"
                )),
                1024,
            );
        }
        let found = scan(&root.to_string_lossy()).unwrap();
        assert_eq!(found.directory, quant.to_string_lossy());
        assert!(found.groups[0].installable, "{found:?}");
        assert_eq!(found.groups[0].family.as_deref(), Some("unsloth"));

        // Two quantizations: name both instead of guessing.
        let other = root.join("UD-Q6_K_XL");
        fs::create_dir_all(&other).unwrap();
        gguf(
            &other.join("Qwen3.8-Flash-Next-UD-Q6_K_XL-00001-of-00006.gguf"),
            1024,
        );
        let found = scan(&root.to_string_lossy()).unwrap();
        assert!(found.groups.is_empty());
        assert!(
            found.problems[0].contains("UD-Q4_K_XL") && found.problems[0].contains("UD-Q6_K_XL"),
            "{:?}",
            found.problems
        );

        #[cfg(unix)]
        {
            let repo = dir
                .path()
                .join("hub")
                .join("models--unsloth--Qwen3.8-Flash-Next-GGUF");
            let blobs = repo.join("blobs");
            let old = repo.join("snapshots").join("aaaa").join("UD-Q4_K_XL");
            let main = repo.join("snapshots").join("bbbb").join("UD-Q4_K_XL");
            for d in [&blobs, &old, &main, &repo.join("refs")] {
                fs::create_dir_all(d).unwrap();
            }
            fs::write(repo.join("refs").join("main"), "bbbb").unwrap();
            for i in 1..=4 {
                let name = format!("Qwen3.8-Flash-Next-UD-Q4_K_XL-{i:05}-of-00004.gguf");
                let blob = blobs.join(format!("{i:064x}"));
                gguf(&blob, 1024);
                std::os::unix::fs::symlink(&blob, main.join(&name)).unwrap();
                std::os::unix::fs::symlink(&blob, old.join(&name)).unwrap();
            }
            let found = scan(&repo.to_string_lossy()).unwrap();
            assert_eq!(
                found.directory,
                main.to_string_lossy(),
                "refs/main's revision"
            );
            let g = &found.groups[0];
            assert!(g.installable && g.total_bytes == 4096, "{g:?}");
            // A blob still downloading: the symlink's shard is cut short and refused.
            fixture::write(
                &blobs.join(format!("{:064x}", 3)),
                Some((2, 4)),
                &tensors(),
                1,
            );
            let found = scan(&main.to_string_lossy()).unwrap();
            assert_eq!(found.groups[0].shards[2].state, "tooSmall");
        }
    }

    #[test]
    fn renamed_files_warn_and_unsupported_quants_explain_the_engine_limit() {
        let dir = tempfile::tempdir().unwrap();
        gguf(
            &dir.path()
                .join("my-Qwen3.8-Flash-Next-GSQ-RCO-IQ3_XXS.gguf"),
            BIG,
        );
        // UD-Q2_K_XL is a supported Unsloth Dynamic v3.1 set; keep an unsupported quant here
        // so the engine-kernel refusal path still has coverage.
        gguf(
            &dir.path()
                .join("Qwen3.8-Flash-Next-UD-Q3_K_M-00001-of-00001.gguf"),
            BIG,
        );
        gguf(&dir.path().join("mmproj-F16.gguf"), BIG);
        let scan = scan(&dir.path().to_string_lossy()).unwrap();
        assert_eq!(scan.groups.len(), 2, "mmproj is not a model");
        let renamed = scan.groups.iter().find(|g| g.kind == "renamed").unwrap();
        assert!(renamed.installable && !renamed.warnings.is_empty());
        assert_eq!(renamed.family.as_deref(), Some("qwen"));
        let bad = scan
            .groups
            .iter()
            .find(|g| g.kind == "unsupported")
            .unwrap();
        assert!(
            !bad.installable
                && bad.problems[0].contains("UD-Q3_K_M")
                && bad.problems[0].contains("内核")
        );
    }

    #[test]
    fn a_renamed_copy_is_installed_apart_under_its_own_name() {
        // Upstream #5052: a renamed copy must not run the installed pack of its size.
        let dir = tempfile::tempdir().unwrap();
        for i in 1..=2 {
            gguf(
                &dir.path().join(format!(
                    "Qwen3.8-Flash-Next-GSQ-RCO-Tuned_v2-IQ3_S-0000{i}-of-00002.gguf"
                )),
                BIG,
            );
        }
        gguf(&dir.path().join("Qwen3.8-Flash-Next-UD-Q4_K_XL.gguf"), BIG);
        let found = scan(&dir.path().to_string_lossy()).unwrap();
        let group = found
            .groups
            .iter()
            .find(|g| g.kind == "renamed" && g.quant.as_deref() == Some("IQ3_S"))
            .unwrap();
        let copy = renamed_copy(dir.path(), group).unwrap();
        assert_eq!(copy.slug, "qwen3.8-flash-next-gsq-rco-tuned-v2");
        assert_eq!(
            copy.folder,
            Path::new("local").join("qwen3.8-flash-next-gsq-rco-tuned-v2-iq3_s")
        );
        assert_eq!(copy.tag, "iq3_s");
        assert_eq!(copy.setup_config, "strata-iq3_s.json");
        assert_eq!(
            copy.model_name,
            "local-qwen3.8-flash-next-gsq-rco-tuned-v2-iq3_s"
        );
        assert_eq!(
            copy.config_file,
            "strata-local-qwen3.8-flash-next-gsq-rco-tuned-v2-iq3_s.json"
        );
        assert_eq!(renamed_model_name(&copy.slug, "IQ3_S"), copy.model_name);
        assert_eq!(copy.source.lines().count(), 2);
        assert!(copy.source.contains(&format!(
            "Qwen3.8-Flash-Next-GSQ-RCO-Tuned_v2-IQ3_S-00001-of-00002.gguf {BIG} "
        )));
        // Other files under the same name are a different source: their pack is rebuilt.
        gguf(
            &dir.path()
                .join("Qwen3.8-Flash-Next-GSQ-RCO-Tuned_v2-IQ3_S-00002-of-00002.gguf"),
            BIG + 1,
        );
        let again = scan(&dir.path().to_string_lossy()).unwrap();
        let group2 = again
            .groups
            .iter()
            .find(|g| g.kind == "renamed" && g.quant.as_deref() == Some("IQ3_S"))
            .unwrap();
        assert_ne!(
            renamed_copy(dir.path(), group2).unwrap().source,
            copy.source
        );
        let unsloth = found
            .groups
            .iter()
            .find(|g| g.quant.as_deref() == Some("UD-Q4_K_XL"))
            .unwrap();
        let unsloth = renamed_copy(dir.path(), unsloth).unwrap();
        assert_eq!(
            (unsloth.slug.as_str(), unsloth.tag.as_str()),
            ("qwen3.8-flash-next", "unsloth-ud-q4_k_xl")
        );
        assert_eq!(unsloth.setup_config, "strata-unsloth-ud-q4_k_xl.json");
        // Official names, Qwen3.6 (no pack) and ORCA keep their own paths.
        for (kind, family) in [
            ("official", "qwen"),
            ("renamed", "qwen36"),
            ("orca", "orca"),
        ] {
            let other = LocalModelGroup {
                kind: kind.into(),
                family: Some(family.into()),
                ..group.clone()
            };
            assert!(
                renamed_copy(dir.path(), &other).is_none(),
                "{kind} {family}"
            );
        }
        assert_eq!(renamed_slug("--IQ3_S", "IQ3_S"), "model");
        assert!(renamed_slug(&format!("{}-IQ3_S", "x".repeat(80)), "IQ3_S").len() <= 48);
        assert_eq!(renamed_slug("模型-Flash-Next-IQ3_S", "IQ3_S"), "flash-next");
    }

    #[test]
    fn renamed_copy_steps_stash_setup_and_rename() {
        let dir = tempfile::tempdir().unwrap();
        let group = LocalModelGroup {
            id: String::new(),
            name: "Swift-Qwen3.8-Flash-Next-GSQ-RCO-mine-IQ2_XS".into(),
            first_shard: String::new(),
            quant: Some("IQ2_XS".into()),
            kind: "renamed".into(),
            family: Some("swift".into()),
            shards: vec![],
            total_bytes: 0,
            complete: true,
            installable: true,
            warnings: vec![],
            problems: vec![],
        };
        let copy = renamed_copy(dir.path(), &group).unwrap();
        let (data, base) = (PathBuf::from("/d/local/x"), PathBuf::from("/d"));
        let setup = crate::processes::Step {
            program: "python".into(),
            args: vec![
                "-u".into(),
                "setup.py".into(),
                "--data-dir".into(),
                data.to_string_lossy().into(),
            ],
            cwd: PathBuf::from("/rt"),
            env: Default::default(),
        };
        let steps = renamed_steps(&copy, &data, &base, setup);
        assert_eq!(steps.len(), 3);
        assert_eq!(
            steps[0].args[..3],
            ["-u", "-c", crate::community_model::HELPER]
        );
        assert_eq!(steps[0].args[3], "/rt");
        assert_eq!(
            steps[0].args[4..],
            [
                "stash".to_string(),
                "strata-swift-iq2_xs.json".into(),
                data.join("packs")
                    .join("swift-iq2_xs")
                    .to_string_lossy()
                    .into(),
                String::new(),
                "/d".into()
            ]
        );
        assert_eq!(steps[1].args[1], "setup.py");
        assert_eq!(
            steps[2].args[4..],
            [
                "finish",
                "strata-swift-iq2_xs.json",
                "strata-local-swift-qwen3.8-flash-next-gsq-rco-mine-iq2_xs.json",
                "local-swift-qwen3.8-flash-next-gsq-rco-mine-iq2_xs"
            ]
        );
    }

    #[test]
    fn inferred_family_needs_the_model_name_like_the_community_catalogue() {
        // Families Strata runs keep their renamed copies.
        for (stem, quant, family) in [
            ("my-Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S", "IQ3_S", "qwen"),
            ("Qwen3.8-Flash-Next-GSQ-RCO-Q2_0-copy", "Q2_0", "qwen"),
            (
                "Swift-Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-v2",
                "IQ2_XS",
                "swift",
            ),
            ("Coder-Qwen3.8-Flash-Next-GSQ-RCO-IQ1_M", "IQ1_M", "coder"),
            ("qwen3.8-flash-next-UD-Q4_K_XL", "UD-Q4_K_XL", "unsloth"),
            ("Qwen3.8-Flash-Next-Q8_0-backup", "Q8_0", "unsloth"),
            ("Qwen3.6-35B-A3B-UD-Q6_K_XL", "UD-Q6_K_XL", "qwen36"),
            ("Qwen3.8-Flash-Next-Gyro-M-TQ2_0", "TQ2_0", "gyro"),
            (
                "Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0",
                "TQ2_0",
                "gyro",
            ),
            ("Qwen3.8-Flash-Next-Gyro-S-TQ1_0", "TQ1_0", "gyro"),
            (
                "Qwen4-35B-A3B-abliterated-UD-Q4_K_XL",
                "UD-Q4_K_XL",
                "qwen4",
            ),
            (
                "Huihui-Qwen4-35B-A3B-abliterated-UD-Q8_K_XL",
                "UD-Q8_K_XL",
                "qwen4",
            ),
            (
                "Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S",
                "GSQ-RCO-IQ3_S",
                "qwen4",
            ),
            ("Ornith-1.5-35B-Q4_K_M", "Q4_K_M", "ornith"),
            ("Ornith-1.5-35B-A3B-CRACK-Q8_0", "Q8_0", "ornith"),
        ] {
            assert_eq!(inferred_family(stem, quant), Some(family), "{stem}");
        }
        assert_eq!(
            quant_of("Qwen4-35B-A3B-GSQ-RCO-abliterated-IQ3_S").as_deref(),
            Some("GSQ-RCO-IQ3_S")
        );
        assert_eq!(
            quant_of("Qwen4-35B-A3B-GSQ-RCO-IQ2_S-abliterated").as_deref(),
            Some("GSQ-RCO-IQ2_S")
        );
        assert_eq!(
            quant_of("Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-Strata").as_deref(),
            Some("GSQ-RCO-IQ3_XXS")
        );
        assert!(setup_supports("qwen4", "UD-Q8_K_XL"));
        assert!(setup_supports("qwen4", "GSQ-RCO-IQ2_S"));
        assert!(setup_supports("ornith", "Q4_K_M"));
        // New models and PLE-only tables are never guessed into an executable family.
        for (stem, quant) in [
            ("Qwen3.8-Flash-Next-PLE-Q8_0", "Q8_0"),
            ("DeepSeek-V4.1-Flash-1017-UD-Q4_K_XL", "UD-Q4_K_XL"),
            ("DeepSeek-V4.1-Flash-1017-Q8_0", "Q8_0"),
            ("Qwen4-Next-80B-A3B-IQ3_S", "IQ3_S"),
            ("Qwen4-Next-80B-A3B-UD-Q4_K_XL", "UD-Q4_K_XL"),
            ("Qwen4-35B-A3B-Uncensored-Q4_K_M", "Q4_K_M"),
            ("my-qwen-IQ3_XXS", "IQ3_XXS"),
            ("Qwen3.8-Flash-Next-IQ3_S", "IQ3_S"),
            ("Qwen3.6-27B-UD-Q4_K_XL", "UD-Q4_K_XL"),
            ("Qwen3.8-Flash-Next-TQ2_0", "TQ2_0"),
            ("Other-Model-Gyro-M-TQ2_0", "TQ2_0"),
        ] {
            assert_eq!(inferred_family(stem, quant), None, "{stem}");
        }
        let ornith_group = LocalModelGroup {
            id: "o1".into(),
            name: "Ornith-1.5-35B-Q4_K_M".into(),
            first_shard: "Ornith-1.5-35B-Q4_K_M.gguf".into(),
            quant: Some("Q4_K_M".into()),
            kind: "renamed".into(),
            family: Some("ornith".into()),
            shards: vec![],
            total_bytes: BIG,
            complete: true,
            installable: true,
            warnings: vec![],
            problems: vec![],
        };
        assert!(renamed_copy(Path::new("."), &ornith_group).is_none());
    }

    #[test]
    fn new_models_are_unknown_and_wait_for_upstream() {
        let dir = tempfile::tempdir().unwrap();
        for i in 1..=2 {
            gguf(
                &dir.path().join(format!(
                    "DeepSeek-V4.1-Flash-1017-UD-Q4_K_XL-{i:05}-of-00002.gguf"
                )),
                BIG,
            );
        }
        gguf(&dir.path().join("Qwen4-Next-80B-A3B-IQ3_S.gguf"), BIG);
        let found = scan(&dir.path().to_string_lossy()).unwrap();
        assert_eq!(found.groups.len(), 2, "{found:?}");
        for g in &found.groups {
            assert_eq!(
                (g.kind.as_str(), g.family.as_deref()),
                ("unknown", None),
                "{g:?}"
            );
            assert!(!g.installable && g.complete, "{g:?}");
            assert!(
                g.problems.iter().any(|p| p.contains(AWAIT_UPSTREAM)),
                "{g:?}"
            );
        }
        let request = LocalModelRequest {
            gguf_directory: dir.path().to_string_lossy().into(),
            mtp_path: None,
        };
        assert!(setup_group(&request, "unsloth", "UD-Q4_K_XL").is_err());
        assert!(setup_group(&request, "qwen", "IQ3_S").is_err());
    }

    #[test]
    fn a_flash_next_name_with_another_architecture_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        // Named like the official Unsloth upload, but the header says a DeepSeek architecture.
        fixture::write_arch(
            &dir.path()
                .join("Qwen3.8-Flash-Next-UD-Q4_K_XL-00001-of-00001.gguf"),
            "deepseek41",
            None,
            &[],
            0,
        );
        // A renamed GSQ-RCO copy holding a new Qwen architecture.
        fixture::write_arch(
            &dir.path().join("my-Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S.gguf"),
            "qwen4next",
            None,
            &[],
            0,
        );
        let found = scan(&dir.path().to_string_lossy()).unwrap();
        assert_eq!(found.groups.len(), 2, "{found:?}");
        for g in &found.groups {
            assert_eq!(g.kind, "unknown", "{g:?}");
            assert!(
                !g.installable && g.family.is_none() && g.warnings.is_empty(),
                "{g:?}"
            );
            assert!(
                g.problems
                    .iter()
                    .any(|p| p.contains("GGUF 架构") && p.contains(AWAIT_UPSTREAM)),
                "{g:?}"
            );
        }
        // Qwen3.6 is qwen35moe: its own architecture passes, Flash-Next's does not.
        let q36 = tempfile::tempdir().unwrap();
        let name = "my-Qwen3.6-35B-A3B-UD-Q4_K_XL.gguf";
        fixture::write_arch(&q36.path().join(name), "qwen35moe", None, &[], 0);
        let g = &scan(&q36.path().to_string_lossy()).unwrap().groups[0];
        assert_eq!(
            (g.kind.as_str(), g.family.as_deref()),
            ("renamed", Some("qwen36")),
            "{g:?}"
        );
        fixture::write_arch(&q36.path().join(name), "qwen4exp", None, &[], 0);
        let g = &scan(&q36.path().to_string_lossy()).unwrap().groups[0];
        assert_eq!(g.kind, "unknown", "{g:?}");
    }

    #[test]
    fn orca_shards_route_to_the_orca_md_import() {
        let dir = tempfile::tempdir().unwrap();
        for (name, _) in orca_import::SHARDS {
            gguf(&dir.path().join(name), BIG);
        }
        gguf(
            &dir.path()
                .join("Qwen3.8-Flash-Next-Uncensored-IQ3_M-00001-of-00002.gguf"),
            BIG,
        );
        let path = dir.path().join(orca_import::SHARDS[0].0);
        let scan = scan(&path.to_string_lossy()).unwrap();
        assert_eq!(
            scan.selected_file.as_deref(),
            Some(orca_import::SHARDS[0].0)
        );
        let ok = scan
            .groups
            .iter()
            .find(|g| g.id == orca_import::SHARDS[0].0)
            .unwrap();
        assert_eq!((ok.kind.as_str(), ok.installable), ("orca", true));
        let m = scan
            .groups
            .iter()
            .find(|g| g.name.contains("IQ3_M"))
            .unwrap();
        assert!(!m.installable && m.problems.iter().any(|p| p.contains("Q5_0")));
    }

    #[test]
    fn mtp_paths_resolve_to_rt_and_the_setup_data_folder() {
        let dir = tempfile::tempdir().unwrap();
        let rt = dir.path().join("Strata-data").join("mtp").join("rt");
        fs::create_dir_all(&rt).unwrap();
        fs::write(rt.join("experts.bin"), b"x").unwrap();
        for input in [
            rt.clone(),
            rt.parent().unwrap().to_owned(),
            dir.path().join("Strata-data"),
        ] {
            let check = check_mtp(&input.to_string_lossy()).unwrap();
            assert_eq!(
                check.rt_directory.as_deref(),
                Some(rt.to_string_lossy().as_ref())
            );
            assert_eq!(
                check.data_directory.as_deref(),
                Some(dir.path().join("Strata-data").to_string_lossy().as_ref())
            );
        }
        let request = LocalModelRequest {
            gguf_directory: "/x".into(),
            mtp_path: Some(rt.to_string_lossy().into()),
        };
        assert_eq!(
            setup_mtp_data(&request).unwrap(),
            Some(dir.path().join("Strata-data"))
        );
        let empty = check_mtp(&dir.path().to_string_lossy()).unwrap();
        assert!(empty.rt_directory.is_none() && empty.problems[0].contains("experts.bin"));
        let loose = dir.path().join("draft").join("rt");
        fs::create_dir_all(&loose).unwrap();
        fs::write(loose.join("experts.bin"), b"x").unwrap();
        let request = LocalModelRequest {
            gguf_directory: "/x".into(),
            mtp_path: Some(loose.to_string_lossy().into()),
        };
        assert!(setup_mtp_data(&request).unwrap_err().contains("mtp"));
    }

    #[test]
    fn same_drive_data_folders_that_would_move_the_gguf_dir_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let models = dir.path().join("Strata-0.1.45").join("models");
        let data = dir.path().join("Strata-data");
        fs::create_dir_all(&models).unwrap();
        fs::create_dir_all(&data).unwrap();
        assert!(
            migration_hazard(&models, &data).is_none(),
            "a folder that is not a Strata install is never migrated"
        );
        fs::write(models.parent().unwrap().join("setup.py"), b"").unwrap();
        assert!(migration_hazard(&models, &data)
            .unwrap()
            .contains("--gguf-dir"));
        assert!(migration_hazard(&models, models.parent().unwrap()).is_none());
        assert!(
            migration_hazard(&dir.path().join("plain"), &data).is_none(),
            "no models/ ancestor: nothing migrates"
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn nvfp4_packs_are_found_and_set_up_from_their_data_folder() {
        use crate::disk::nvfp4;
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("Strata-data");
        let models = data.join("models");
        let sparse = |path: PathBuf, size: u64| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::File::create(path).unwrap().set_len(size).unwrap();
        };
        let gptq = nvfp4::set("NVFP4").unwrap();
        let folder = models.join(gptq.folder());
        for file in gptq.files {
            sparse(folder.join(file.path), file.bytes);
        }
        // Choosing the pack/ folder finds the repository folder; one group, the official family and model.
        let scan = scan(&folder.join("pack").to_string_lossy()).unwrap();
        assert_eq!(scan.directory, folder.to_string_lossy());
        assert_eq!(scan.groups.len(), 1);
        let group = &scan.groups[0];
        assert_eq!(
            (
                group.kind.as_str(),
                group.family.as_deref(),
                group.quant.as_deref()
            ),
            ("official", Some("nvfp4"), Some("NVFP4"))
        );
        assert!(group.installable && group.complete, "{:?}", group.problems);
        assert!(setup_supports("nvfp4", "NVFP4-QAD") && !setup_supports("nvfp4", "IQ3_S"));
        let request = LocalModelRequest {
            gguf_directory: folder.to_string_lossy().into(),
            ..Default::default()
        };
        assert_eq!(
            setup_group(&request, "nvfp4", "NVFP4").unwrap().id,
            gptq.folder()
        );

        // NVIDIA's checkpoint before and after the one-time conversion; both are offered from models/.
        let qad = nvfp4::set("NVFP4-QAD").unwrap();
        let source = models.join(qad.folder());
        for file in qad.files {
            sparse(source.join(file.path), file.bytes);
        }
        let before = scan_at(&source).unwrap();
        assert_eq!(before.groups[0].quant.as_deref(), Some("NVFP4-QAD"));
        assert!(before.groups[0]
            .warnings
            .iter()
            .any(|w| w.contains("110 GB")));
        for mark in nvfp4::PREPARED_MARKS {
            sparse(source.join(nvfp4::PREPARED_DIR).join(mark), 0);
        }
        for name in ["dense.gguf", "ple-nvfp4.gguf"] {
            sparse(source.join(nvfp4::PREPARED_DIR).join(name), 1000);
        }
        fs::remove_dir_all(source.join("tensors")).unwrap();
        let after = scan_at(&source.join(nvfp4::PREPARED_DIR)).unwrap();
        assert!(after.groups[0].installable && after.groups[0].complete);
        let found = find_downloaded(std::slice::from_ref(&models));
        let mut quants: Vec<_> = found.iter().filter_map(|m| m.group.quant.clone()).collect();
        quants.sort();
        assert_eq!(quants, ["NVFP4", "NVFP4-QAD"]);

        // Outside <data>/models/<owner>--<repo>, setup cannot find it: listed, not installable.
        let loose = temp.path().join("Downloads").join("nvfp4");
        for file in gptq.files {
            sparse(loose.join(file.path), file.bytes);
        }
        let group = &scan_at(&loose).unwrap().groups[0];
        assert!(!group.installable);
        assert!(group.problems.iter().any(|p| p.contains("models/")));
    }

    #[test]
    fn gyro_official_and_abliterated_tq_ggufs_are_recognized() {
        let dir = tempfile::tempdir().unwrap();
        let official_path = dir.path().join("Qwen3.8-Flash-Next-Gyro-M-TQ2_0.gguf");
        gguf(&official_path, BIG);
        let renamed_path = dir
            .path()
            .join("Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0.gguf");
        fixture::write_arch(&renamed_path, "qwen4exp", None, &[], 0);
        fs::File::options()
            .write(true)
            .open(&renamed_path)
            .unwrap()
            .set_len(BIG)
            .unwrap();

        let found = scan(&dir.path().to_string_lossy()).unwrap();
        assert_eq!(found.groups.len(), 2, "{found:?}");

        let official = found
            .groups
            .iter()
            .find(|g| g.first_shard == "Qwen3.8-Flash-Next-Gyro-M-TQ2_0.gguf")
            .unwrap();
        assert_eq!(
            (
                official.kind.as_str(),
                official.family.as_deref(),
                official.quant.as_deref()
            ),
            ("official", Some("gyro"), Some("TQ2_0"))
        );
        assert!(official.installable && official.complete, "{official:?}");
        assert!(official.warnings.is_empty(), "{:?}", official.warnings);

        let renamed = found
            .groups
            .iter()
            .find(|g| g.first_shard == "Qwen3.8-Flash-Next-Gyro-M-abliterated-TQ2_0.gguf")
            .unwrap();
        assert_eq!(
            (
                renamed.kind.as_str(),
                renamed.family.as_deref(),
                renamed.quant.as_deref()
            ),
            ("renamed", Some("gyro"), Some("TQ2_0"))
        );
        assert!(renamed.installable && renamed.complete, "{renamed:?}");
        assert!(!renamed.warnings.is_empty(), "{renamed:?}");
        assert!(setup_supports("gyro", "TQ1_0") && setup_supports("gyro", "TQ2_0"));
        assert!(!setup_supports("gyro", "Q2_0"));
    }

    #[test]
    fn qwen4_setup_supports_and_cli_family_mapping() {
        for quant in [
            "Compact",
            "Balanced",
            "Ultra",
            "UD-Q4_K_XL",
            "UD-IQ4_XS",
            "UD-IQ3_XXS",
            "GSQ-RCO-IQ2_S",
            "GSQ-RCO-IQ3_XXS",
            "GSQ-RCO-IQ3_S",
        ] {
            assert!(
                setup_supports("qwen4", quant),
                "qwen4 should support {quant}"
            );
            let (tag, names, bytes, _ram) = disk::model_spec("qwen4", quant).unwrap();
            assert_eq!(tag, format!("qwen4-35b-a3b-{}", quant.to_ascii_lowercase()));
            assert!(!names.is_empty());
            assert!(bytes > 20_000_000_000);
        }
        assert!(!setup_supports("qwen4", "IQ3_S"));
        assert!(!setup_supports("qwen4", "Q2_0"));
        assert_eq!(setup_cli_family("qwen4"), "qwen4-35b-a3b");
        assert_eq!(setup_cli_family("qwen"), "qwen");
        assert_eq!(setup_cli_family("deepseek41"), "deepseek41");
    }

    #[test]
    fn ling32_setup_supports_and_cli_family_mapping() {
        assert!(setup_supports("ling32", "SQ-96"));
        assert!(!setup_supports("ling32", "Compact"));
        assert!(!setup_supports("ling32", "IQ3_S"));
        let (tag, names, bytes, ram) = disk::model_spec("ling32", "SQ-96").unwrap();
        assert_eq!(tag, "ling-3.2-air-sq-96");
        assert_eq!(
            names,
            vec![
                "Ling-3.2-Air-SQ-96.strata".to_owned(),
                "Ling-3.2-Air-MTP.strata".to_owned(),
            ]
        );
        assert_eq!(bytes, 86_845_456_384 + 990_724_096);
        assert_eq!(ram, 16.0);
        assert_eq!(setup_cli_family("ling32"), "ling-3.2-air");
    }

    #[test]
    fn nemochonk_setup_supports_and_cli_family_mapping() {
        assert!(setup_supports("nemochonk", "Ultra"));
        assert!(setup_supports("nemochonk", "Compact"));
        assert!(!setup_supports("nemochonk", "SQ-96"));
        assert!(!setup_supports("nemochonk", "Balanced"));
        let (tag, names, bytes, ram) = disk::model_spec("nemochonk", "Ultra").unwrap();
        assert_eq!(tag, "nemochonk-ultra");
        assert_eq!(
            names,
            vec![
                "NemoChonk-Nano-95B-A7B-Ultra.strata".to_owned(),
                "tokenizer/tekken.json".to_owned(),
                "tokenizer/tokenizer.json".to_owned(),
                "tokenizer/chat_template.jinja".to_owned(),
                "tokenizer/generation_config.json".to_owned(),
            ]
        );
        assert_eq!(
            bytes,
            50_699_124_736 + 33_528_416 + 22_176_222 + 3_117 + 168
        );
        assert_eq!(ram, 16.0);
        assert_eq!(setup_cli_family("nemochonk"), "nemochonk");
    }

    #[test]
    fn glimmer_setup_supports_and_cli_family_mapping() {
        for quant in [
            "GSQ-RCO-IQ2_XS",
            "GSQ-RCO-IQ2_S",
            "GSQ-RCO-IQ3_XXS",
            "GSQ-RCO-IQ3_S",
            "NVFP4",
            "UD-Q4_K_XL",
            "UD-IQ4_XS",
            "UD-Q5_K_XL",
            "UD-Q6_K_XL",
            "Q8_0",
            "BF16",
            "INT4-Q4_K",
        ] {
            assert!(setup_supports("glimmer", quant), "should support {quant}");
        }
        assert!(!setup_supports("glimmer", "Ultra"));
        assert!(!setup_supports("glimmer", "SQ-96"));
        let (tag, names, bytes, ram) = disk::model_spec("glimmer", "GSQ-RCO-IQ3_S").unwrap();
        assert_eq!(tag, "glimmer-gsq-rco-iq3_s");
        assert_eq!(
            names,
            vec![
                "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf".to_owned(),
                "dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf".to_owned(),
            ]
        );
        assert_eq!(bytes, 13_442_362_880 + 1_645_665_280);
        assert_eq!(ram, 16.0);
        assert_eq!(setup_cli_family("glimmer"), "glimmer");
    }
}
