//! NemoChonk-Nano-95B-A7B (upstream Strata 0.2.35+ `--family nemochonk`, checked against v0.2.36
//! `terminal/strata_control/nemochonk_family.py`, `nemochonk_fit.py`, and
//! `terminal/data/nemochonk-sources.json` `released: true`): two `.strata` builds (`Ultra` and
//! `Compact`, 95B total / 7B active MoE) plus required tokenizer files under `tokenizer/`.
//!
//! Where setup puts them: `<data>/models/nemochonk/`.
//! On Hugging Face (`strata-engine/NemoChonk-Nano-95B-A7B-Preview-Strata`, ref sha
//! `d3b310494081437ae27c6617e733d733ce43a098`), both builds are single `.strata` files (no split
//! parts).
//!
//! Optional companion files (`NemoChonk-Nano-95B-A7B-DMTP5.strata`, 1,075,544,064 B;
//! `NemoChonk-Nano-95B-A7B-Vision.strata`, 1,742,110,720 B) are recorded for reference and
//! excluded from Manager's default download set (`images=false` in Manager).

use std::path::{Path, PathBuf};

use super::{exists, file_len, Plan, GB, SOURCE};
use crate::types::{SetupDiskPreflight, SetupDiskVolume};

/// Manager internal family id.
pub(crate) const FAMILY: &str = "nemochonk";
/// Upstream `setup.py --family` value and `<data>/models/<folder>` name (`nemochonk_family.FAMILY`).
pub(crate) const UPSTREAM_FAMILY: &str = "nemochonk";
/// Upstream `nemochonk_family.TAG`: run config is `strata-nemochonk-<build lower>.json`.
pub(crate) const TAG_PREFIX: &str = "nemochonk-";
/// First Strata release shipping NemoChonk-Nano-95B-A7B (`data/nemochonk-sources.json` `released: true`).
pub(crate) const MIN_RELEASE: [u32; 3] = [0, 2, 35];

/// Tokenizer files required to start (`nemochonk_family.TOKENIZER_NEEDED`, under `tokenizer/` in the HF repo).
pub(crate) const TOKENIZER_NEEDED: [(&str, u64); 4] = [
    ("tokenizer/tekken.json", 33_528_416),
    ("tokenizer/tokenizer.json", 22_176_222),
    ("tokenizer/chat_template.jinja", 3_117),
    ("tokenizer/generation_config.json", 168),
];

/// Optional DMTP5 draft shard (recorded from upstream for reference; excluded from Manager's default set).
#[allow(dead_code)]
pub(crate) const DMTP5_FILE: (&str, u64) = ("NemoChonk-Nano-95B-A7B-DMTP5.strata", 1_075_544_064);
/// Optional picture reader (recorded from upstream for reference; excluded while Manager images=false).
#[allow(dead_code)]
pub(crate) const VISION_FILE: (&str, u64) = ("NemoChonk-Nano-95B-A7B-Vision.strata", 1_742_110_720);

#[derive(Debug)]
pub(crate) struct NemochonkSet {
    /// `--model` value for `setup.py`.
    pub model: &'static str,
    pub primary_file: &'static str,
    pub primary_bytes: u64,
    #[allow(dead_code)]
    pub sha256: &'static str,
    /// Upstream `nemochonk_fit.MIN_RAM_GIB` = 16.
    pub ram_gb: f64,
}

pub(crate) const SETS: [NemochonkSet; 2] = [
    NemochonkSet {
        model: "Ultra",
        primary_file: "NemoChonk-Nano-95B-A7B-Ultra.strata",
        primary_bytes: 50_699_124_736,
        sha256: "ee07f145f15acf958082bae3028c328d13b88d1acc2140597dc1cffc2c84eb1c",
        ram_gb: 16.0,
    },
    NemochonkSet {
        model: "Compact",
        primary_file: "NemoChonk-Nano-95B-A7B-Compact.strata",
        primary_bytes: 38_153_666_560,
        sha256: "27d479070590101277acbeed0efdc0c525b0ee06bbc5b14d464e208560a60812",
        ram_gb: 16.0,
    },
];

impl NemochonkSet {
    /// Upstream run tag: `nemochonk-<build lower>`.
    pub(crate) fn tag(&self) -> String {
        format!("{TAG_PREFIX}{}", self.model.to_ascii_lowercase())
    }

    /// Required download files for Manager's default set (model + required tokenizer files;
    /// DMTP5 and Vision excluded).
    pub(crate) fn required_files(&self) -> Vec<(&'static str, u64)> {
        let mut files = Vec::with_capacity(1 + TOKENIZER_NEEDED.len());
        files.push((self.primary_file, self.primary_bytes));
        files.extend_from_slice(&TOKENIZER_NEEDED);
        files
    }

    pub(crate) fn file_names(&self) -> Vec<String> {
        self.required_files()
            .into_iter()
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// Total download bytes (model + required tokenizer files).
    pub(crate) fn download_bytes(&self) -> u64 {
        self.required_files()
            .into_iter()
            .map(|(_, bytes)| bytes)
            .sum()
    }
}

pub(crate) fn set(model: &str) -> Option<&'static NemochonkSet> {
    SETS.iter().find(|set| set.model == model)
}

fn check_no_symlink(path: &Path) -> Result<(), String> {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("断点下载文件指向另一个目录；请核验该文件位置后重试".into());
    }
    Ok(())
}

/// Bytes already present vs still to fetch for a single file in `folder`.
/// Matches `disk_ling32::have` / `disk_qwen4::have` resume semantics (`<name>.part` / `<name>.done`).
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

/// Preparation-space plan for NemoChonk-Nano-95B-A7B under `<data>/models/nemochonk/`.
/// Counts remaining download bytes (model file + required tokenizer files; no split parts)
/// and the 2 GB runtime margin.
pub(crate) fn plan(root: &Path, data: PathBuf, model: &str) -> Result<Plan, String> {
    let set = set(model).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
    let folder = data.join("models").join(UPSTREAM_FAMILY);
    let (mut download, mut reusable) = (0_u64, 0_u64);
    for (name, size) in set.required_files() {
        let (here, left) = have(&folder.join(name), size)?;
        reusable = reusable.saturating_add(here);
        download = download.saturating_add(left);
    }

    let runtime = 2 * GB;
    let requirements = vec![(folder.clone(), download), (root.to_owned(), runtime)];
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

    const TOKENIZER_BYTES: u64 = 33_528_416 + 22_176_222 + 3_117 + 168;

    #[test]
    fn nemochonk_sets_match_upstream_exact_sizes_sha256_and_tags() {
        let ultra = set("Ultra").unwrap();
        assert_eq!(ultra.tag(), "nemochonk-ultra");
        assert_eq!(ultra.primary_file, "NemoChonk-Nano-95B-A7B-Ultra.strata");
        assert_eq!(ultra.primary_bytes, 50_699_124_736);
        assert_eq!(
            ultra.sha256,
            "ee07f145f15acf958082bae3028c328d13b88d1acc2140597dc1cffc2c84eb1c"
        );
        assert_eq!(ultra.download_bytes(), 50_699_124_736 + TOKENIZER_BYTES);
        assert_eq!(ultra.ram_gb, 16.0);
        assert_eq!(
            ultra.file_names(),
            vec![
                "NemoChonk-Nano-95B-A7B-Ultra.strata".to_owned(),
                "tokenizer/tekken.json".to_owned(),
                "tokenizer/tokenizer.json".to_owned(),
                "tokenizer/chat_template.jinja".to_owned(),
                "tokenizer/generation_config.json".to_owned(),
            ]
        );

        let compact = set("Compact").unwrap();
        assert_eq!(compact.tag(), "nemochonk-compact");
        assert_eq!(
            compact.primary_file,
            "NemoChonk-Nano-95B-A7B-Compact.strata"
        );
        assert_eq!(compact.primary_bytes, 38_153_666_560);
        assert_eq!(
            compact.sha256,
            "27d479070590101277acbeed0efdc0c525b0ee06bbc5b14d464e208560a60812"
        );
        assert_eq!(compact.download_bytes(), 38_153_666_560 + TOKENIZER_BYTES);
        assert_eq!(compact.ram_gb, 16.0);

        assert_eq!(DMTP5_FILE.1, 1_075_544_064);
        assert_eq!(VISION_FILE.1, 1_742_110_720);
        assert!(set("SQ-96").is_none());
        assert!(set("Balanced").is_none());
    }

    #[test]
    fn nemochonk_disk_plan_empty_directory_counts_model_tokenizer_and_runtime_margin() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        fs::create_dir_all(&root).unwrap();

        let ultra = plan(&root, data.clone(), "Ultra").unwrap();
        let expected_ultra = 50_699_124_736 + TOKENIZER_BYTES;
        assert_eq!(
            ultra.report.model_download_bytes_estimate,
            Some(expected_ultra)
        );
        assert_eq!(ultra.report.reusable_model_bytes, 0);
        assert_eq!(
            ultra.report.volumes[0].required_additional_bytes_estimate,
            expected_ultra
        );
        assert_eq!(
            ultra.report.additional_bytes_estimate,
            Some(expected_ultra + 2 * GB)
        );

        let compact = plan(&root, data, "Compact").unwrap();
        let expected_compact = 38_153_666_560 + TOKENIZER_BYTES;
        assert_eq!(
            compact.report.model_download_bytes_estimate,
            Some(expected_compact)
        );
        assert_eq!(compact.report.reusable_model_bytes, 0);
        assert_eq!(
            compact.report.volumes[0].required_additional_bytes_estimate,
            expected_compact
        );
        assert_eq!(
            compact.report.additional_bytes_estimate,
            Some(expected_compact + 2 * GB)
        );
    }

    // NTFS allocates every byte of a `set_len` file, so sparse multi-GB fixture files skip Windows.
    #[cfg(not(windows))]
    #[test]
    fn nemochonk_disk_plan_reuses_complete_and_partial_files() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        let folder = data.join("models").join(UPSTREAM_FAMILY);
        let tok = folder.join("tokenizer");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&tok).unwrap();

        let sparse = |path: PathBuf, size: u64| {
            fs::File::create(path).unwrap().set_len(size).unwrap();
        };

        // Complete Compact model on disk: only tokenizer files + 2 GB runtime margin remain.
        let compact_set = set("Compact").unwrap();
        sparse(
            folder.join(compact_set.primary_file),
            compact_set.primary_bytes,
        );
        let with_model = plan(&root, data.clone(), "Compact").unwrap();
        assert_eq!(
            with_model.report.model_download_bytes_estimate,
            Some(TOKENIZER_BYTES)
        );
        assert_eq!(
            with_model.report.reusable_model_bytes,
            compact_set.primary_bytes
        );
        assert_eq!(
            with_model.report.volumes[0].required_additional_bytes_estimate,
            TOKENIZER_BYTES
        );
        assert_eq!(
            with_model.report.additional_bytes_estimate,
            Some(TOKENIZER_BYTES + 2 * GB)
        );

        // Partial tekken.json download (.part) counts as reusable bytes.
        let partial_tekken = 10_000_000_u64;
        sparse(tok.join("tekken.json.part"), partial_tekken);
        let with_partial = plan(&root, data, "Compact").unwrap();
        assert_eq!(
            with_partial.report.model_download_bytes_estimate,
            Some(TOKENIZER_BYTES - partial_tekken)
        );
        assert_eq!(
            with_partial.report.reusable_model_bytes,
            compact_set.primary_bytes + partial_tekken
        );
    }
}
