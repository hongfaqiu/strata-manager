//! Qwen4-35B-A3B (upstream Strata 0.2.26+ `--family qwen4-35b-a3b`, checked against v0.2.27
//! `terminal/strata_control/qwen4_family.py` and `qwen4_fit.py`): three `.strata` builds
//! (`Compact`, `Balanced`, `Ultra`) plus three Unsloth dynamic GGUF builds (`UD-Q4_K_XL`,
//! `UD-IQ4_XS`, `UD-IQ3_XXS`).
//!
//! Where setup puts them: `<data>/models/qwen4-35b-a3b/` (`qwen4_folder`).
//! GGUF builds also write extra prepared files beside the download (trunk view + iq_pack + MTP
//! runtime, `GGUF_QUANTS[*].extra_gb`: 27.0 / 23.0 / 19.5 GB); those bytes are included in
//! `required_additional_bytes_estimate`.

use std::path::{Path, PathBuf};

use super::{exists, file_len, Plan, GB, SOURCE};
use crate::types::{SetupDiskPreflight, SetupDiskVolume};

/// Manager internal family id.
pub(crate) const FAMILY: &str = "qwen4";
/// Upstream `setup.py --family` value and `<data>/models/<folder>` name (`qwen4_family.FAMILY`).
pub(crate) const UPSTREAM_FAMILY: &str = "qwen4-35b-a3b";
/// Upstream `qwen4_family.TAG`: run config is `strata-qwen4-35b-a3b-<build lower>.json`.
pub(crate) const TAG_PREFIX: &str = "qwen4-35b-a3b-";
/// First Strata release shipping Qwen4-35B-A3B (`qwen4_family.py`).
pub(crate) const MIN_RELEASE: [u32; 3] = [0, 2, 26];

/// Shared companion files for `.strata` builds (Q4 PLE default, MTP, Vision; Loop 0.147 GB excluded by default).
pub(crate) const PLE_Q4: (&str, u64) = ("Qwen4-35B-A3B-PLE-Q4.gguf", 11_520_226_288);
pub(crate) const MTP_FILE: (&str, u64) = ("Qwen4-35B-A3B-MTP.strata", 375_226_368);
pub(crate) const VISION_FILE: (&str, u64) = ("Qwen4-35B-A3B-Vision.strata", 893_190_144);

/// Shared companion files for Unsloth GGUF builds (shard 2 PLE table IQ4_NL + mmproj-BF16.gguf).
pub(crate) const GGUF_SHARD2: (&str, u64) = (
    "Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf",
    11_520_258_240,
);
pub(crate) const GGUF_MMPROJ: (&str, u64) = ("mmproj-BF16.gguf", 902_822_144);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Format {
    Strata,
    Gguf,
}

#[derive(Debug)]
pub(crate) struct Qwen4Set {
    /// `--model` value for `setup.py`.
    pub model: &'static str,
    pub format: Format,
    /// Primary model file name and exact byte length (`qwen4_family.FILES` / `GGUF_QUANTS[*].shard1`).
    pub primary_file: &'static str,
    pub primary_bytes: u64,
    /// Extra disk written on this PC beyond the download (`GGUF_QUANTS[*].extra_gb`: trunk view + iq_pack + MTP runtime).
    pub extra_gb: f64,
    /// `setup.py` `MODELS[*].ram_gb`: `ceil((model + PLE) / 1e9)`.
    pub ram_gb: f64,
}

pub(crate) const SETS: [Qwen4Set; 6] = [
    Qwen4Set {
        model: "Compact",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Compact.strata",
        primary_bytes: 11_489_329_152,
        extra_gb: 0.0,
        ram_gb: 24.0,
    },
    Qwen4Set {
        model: "Balanced",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Balanced.strata",
        primary_bytes: 22_636_199_936,
        extra_gb: 0.0,
        ram_gb: 35.0,
    },
    Qwen4Set {
        model: "Ultra",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Ultra.strata",
        primary_bytes: 28_078_309_376,
        extra_gb: 0.0,
        ram_gb: 40.0,
    },
    Qwen4Set {
        model: "UD-Q4_K_XL",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf",
        primary_bytes: 24_719_106_144,
        extra_gb: 27.0,
        ram_gb: 37.0,
    },
    Qwen4Set {
        model: "UD-IQ4_XS",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf",
        primary_bytes: 20_516_282_464,
        extra_gb: 23.0,
        ram_gb: 33.0,
    },
    Qwen4Set {
        model: "UD-IQ3_XXS",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf",
        primary_bytes: 17_214_963_808,
        extra_gb: 19.5,
        ram_gb: 29.0,
    },
];

impl Qwen4Set {
    /// Upstream run tag: `qwen4-35b-a3b-<build lower>`.
    pub(crate) fn tag(&self) -> String {
        format!("{TAG_PREFIX}{}", self.model.to_ascii_lowercase())
    }

    /// Required download files (primary model + companion files) and their exact sizes.
    pub(crate) fn required_files(&self) -> Vec<(&'static str, u64)> {
        match self.format {
            Format::Strata => vec![
                (self.primary_file, self.primary_bytes),
                PLE_Q4,
                MTP_FILE,
                VISION_FILE,
            ],
            Format::Gguf => vec![
                (self.primary_file, self.primary_bytes),
                GGUF_SHARD2,
                GGUF_MMPROJ,
            ],
        }
    }

    pub(crate) fn file_names(&self) -> Vec<String> {
        self.required_files()
            .into_iter()
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// Total download bytes (model + required companion files).
    pub(crate) fn download_bytes(&self) -> u64 {
        self.required_files()
            .into_iter()
            .map(|(_, bytes)| bytes)
            .sum()
    }

    /// Extra disk bytes written during install beyond the download (GGUF trunk view + iq_pack + MTP runtime).
    pub(crate) fn extra_bytes(&self) -> u64 {
        if self.extra_gb > 0.0 {
            (self.extra_gb * GB as f64).round() as u64
        } else {
            0
        }
    }
}

pub(crate) fn set(model: &str) -> Option<&'static Qwen4Set> {
    SETS.iter().find(|set| set.model == model)
}

/// Bytes already present vs still to fetch for one Qwen4 file in `folder`.
fn have(path: &Path, size: u64) -> Result<(u64, u64), String> {
    let len = file_len(path)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let part = path.with_file_name(format!("{name}.part"));
    if std::fs::symlink_metadata(&part).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("断点下载文件指向另一个目录；请核验该文件位置后重试".into());
    }
    if len == size && (exists(&path.with_file_name(format!("{name}.done")))? || !part.exists()) {
        return Ok((size, 0));
    }
    let partial = file_len(&part)?.min(size);
    Ok((partial, size - partial))
}

/// Preparation-space plan for Qwen4-35B-A3B under `<data>/models/qwen4-35b-a3b/`.
/// Counts remaining download bytes (model + required companion files) plus GGUF `extra_gb`
/// preparation writes and a small runtime margin.
pub(crate) fn plan(root: &Path, data: PathBuf, model: &str) -> Result<Plan, String> {
    let set = set(model).ok_or("模型/量化组合不被已核对的官方安装器支持")?;
    let folder = data.join("models").join(UPSTREAM_FAMILY);
    let (mut download, mut reusable) = (0_u64, 0_u64);
    for (name, size) in set.required_files() {
        let (here, left) = have(&folder.join(name), size)?;
        reusable = reusable.saturating_add(here);
        download = download.saturating_add(left);
    }
    let extra = set.extra_bytes();
    let runtime = 2 * GB;
    let folder_need = download.saturating_add(extra);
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
    fn qwen4_sets_match_upstream_sizes_and_tags() {
        let rows: Vec<_> = SETS
            .iter()
            .map(|s| (s.model, s.tag(), s.download_bytes(), s.extra_bytes()))
            .collect();
        assert_eq!(
            rows,
            [
                (
                    "Compact",
                    "qwen4-35b-a3b-compact".to_owned(),
                    11_489_329_152 + 11_520_226_288 + 375_226_368 + 893_190_144,
                    0,
                ),
                (
                    "Balanced",
                    "qwen4-35b-a3b-balanced".to_owned(),
                    22_636_199_936 + 11_520_226_288 + 375_226_368 + 893_190_144,
                    0,
                ),
                (
                    "Ultra",
                    "qwen4-35b-a3b-ultra".to_owned(),
                    28_078_309_376 + 11_520_226_288 + 375_226_368 + 893_190_144,
                    0,
                ),
                (
                    "UD-Q4_K_XL",
                    "qwen4-35b-a3b-ud-q4_k_xl".to_owned(),
                    24_719_106_144 + 11_520_258_240 + 902_822_144,
                    27 * GB,
                ),
                (
                    "UD-IQ4_XS",
                    "qwen4-35b-a3b-ud-iq4_xs".to_owned(),
                    20_516_282_464 + 11_520_258_240 + 902_822_144,
                    23 * GB,
                ),
                (
                    "UD-IQ3_XXS",
                    "qwen4-35b-a3b-ud-iq3_xxs".to_owned(),
                    17_214_963_808 + 11_520_258_240 + 902_822_144,
                    19_500_000_000,
                ),
            ]
        );
        assert!(set("IQ3_S").is_none());
    }

    #[test]
    fn qwen4_disk_plan_includes_companion_files_and_gguf_extra_disk() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        fs::create_dir_all(&root).unwrap();

        let compact = plan(&root, data.clone(), "Compact").unwrap();
        let compact_set = set("Compact").unwrap();
        assert_eq!(
            compact.report.model_download_bytes_estimate,
            Some(compact_set.download_bytes())
        );
        assert_eq!(
            compact.report.volumes[0].required_additional_bytes_estimate,
            compact_set.download_bytes()
        );
        assert_eq!(
            compact.report.additional_bytes_estimate,
            Some(compact_set.download_bytes() + 2 * GB)
        );

        let gguf = plan(&root, data.clone(), "UD-Q4_K_XL").unwrap();
        let gguf_set = set("UD-Q4_K_XL").unwrap();
        assert_eq!(
            gguf.report.model_download_bytes_estimate,
            Some(gguf_set.download_bytes())
        );
        assert_eq!(
            gguf.report.volumes[0].required_additional_bytes_estimate,
            gguf_set.download_bytes() + 27 * GB
        );
        assert_eq!(
            gguf.report.additional_bytes_estimate,
            Some(gguf_set.download_bytes() + 27 * GB + 2 * GB)
        );

        let xxs = plan(&root, data, "UD-IQ3_XXS").unwrap();
        let xxs_set = set("UD-IQ3_XXS").unwrap();
        assert_eq!(
            xxs.report.volumes[0].required_additional_bytes_estimate,
            xxs_set.download_bytes() + 19_500_000_000
        );
    }
}
