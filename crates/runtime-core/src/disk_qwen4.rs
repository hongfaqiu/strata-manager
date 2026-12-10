//! Qwen4-35B-A3B (upstream Strata 0.2.26+ `--family qwen4-35b-a3b`, checked against v0.2.29
//! tag `c9eea967` `terminal/strata_control/qwen4_family.py`, `qwen4_fit.py`, and `terminal/setup.py`):
//! three `.strata` builds (`Compact`, `Balanced`, `Ultra`), three Unsloth dynamic GGUF builds
//! (`UD-Q4_K_XL`, `UD-IQ4_XS`, `UD-IQ3_XXS`, sharing PLE IQ4_NL shard 2), and three ISTA-DASLab
//! GSQ-RCO GGUF builds (`GSQ-RCO-IQ2_S`, `GSQ-RCO-IQ3_XXS`, `GSQ-RCO-IQ3_S`, Strata 0.2.29+ /
//! `strata-q4-lite` 0.1.76+, NVIDIA & AMD only, sharing PLE Q8_0 shard 2).
//!
//! Where setup puts them: `<data>/models/qwen4-35b-a3b/` (`qwen4_folder`).
//! GGUF builds also write extra prepared files beside the download (trunk view + iq_pack + MTP
//! runtime, `GGUF_QUANTS[*].extra_gb`: 27.0 / 23.0 / 19.5 GB for Unsloth UD; 15.5 / 17.5 / 19.5 GB
//! for GSQ-RCO, where IQ3_S is upstream's estimate); those bytes are included in
//! `required_additional_bytes_estimate`. Upstream `ple_extra` BF16 (40.96 GB) is not downloaded
//! and not counted; upstream `run_env` (`STRATA_SPEC_COST=1` on IQ2_S / IQ3_S) is written by
//! upstream `setup.py` at install time, not by Manager.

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

/// Shared companion files for Unsloth UD GGUF builds (shard 2 PLE table IQ4_NL + mmproj-BF16.gguf).
pub(crate) const GGUF_SHARD2: (&str, u64) = (
    "Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf",
    11_520_258_240,
);
/// Shared PLE Q8_0 shard 2 for ISTA-DASLab GSQ-RCO GGUF builds (`qwen4_family.GGUF_PLE_SHARDS["Q8_0"]`).
pub(crate) const GGUF_SHARD2_Q8_0: (&str, u64) = (
    "Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf",
    21_760_487_616,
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
    /// Per-build PLE shard 2 for GGUF builds (`GGUF_SHARD2` for Unsloth UD, `GGUF_SHARD2_Q8_0` for GSQ-RCO); `None` for `.strata`.
    pub shard2: Option<(&'static str, u64)>,
    /// Extra disk written on this PC beyond the download (`GGUF_QUANTS[*].extra_gb`: trunk view + iq_pack + MTP runtime).
    pub extra_gb: f64,
    /// `setup.py` `MODELS[*].ram_gb`: `ceil((model + PLE) / 1e9)`.
    pub ram_gb: f64,
}

pub(crate) const SETS: [Qwen4Set; 9] = [
    Qwen4Set {
        model: "Compact",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Compact.strata",
        primary_bytes: 11_489_329_152,
        shard2: None,
        extra_gb: 0.0,
        ram_gb: 24.0,
    },
    Qwen4Set {
        model: "Balanced",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Balanced.strata",
        primary_bytes: 22_636_199_936,
        shard2: None,
        extra_gb: 0.0,
        ram_gb: 35.0,
    },
    Qwen4Set {
        model: "Ultra",
        format: Format::Strata,
        primary_file: "Qwen4-35B-A3B-Ultra.strata",
        primary_bytes: 28_078_309_376,
        shard2: None,
        extra_gb: 0.0,
        ram_gb: 40.0,
    },
    Qwen4Set {
        model: "UD-Q4_K_XL",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf",
        primary_bytes: 24_719_106_144,
        shard2: Some(GGUF_SHARD2),
        extra_gb: 27.0,
        ram_gb: 37.0,
    },
    Qwen4Set {
        model: "UD-IQ4_XS",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf",
        primary_bytes: 20_516_282_464,
        shard2: Some(GGUF_SHARD2),
        extra_gb: 23.0,
        ram_gb: 33.0,
    },
    Qwen4Set {
        model: "UD-IQ3_XXS",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf",
        primary_bytes: 17_214_963_808,
        shard2: Some(GGUF_SHARD2),
        extra_gb: 19.5,
        ram_gb: 29.0,
    },
    // ISTA-DASLab GSQ-RCO GGUFs (v0.2.29 c9eea967; repo ISTA-DASLab/Qwen4-35B-A3B-GSQ-RCO-GGUF @ 57c1c9fe6aeb68330d48cbe970f17e514896ba88)
    Qwen4Set {
        // (13_386_391_840 + 21_760_487_616 + 902_822_144) / 1e9 = 36.05 GB; ceil((13_386_391_840 + 21_760_487_616) / 1e9) = 36 GB
        model: "GSQ-RCO-IQ2_S",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf",
        primary_bytes: 13_386_391_840,
        shard2: Some(GGUF_SHARD2_Q8_0),
        extra_gb: 15.5,
        ram_gb: 36.0,
    },
    Qwen4Set {
        // (15_537_914_144 + 21_760_487_616 + 902_822_144) / 1e9 = 38.20 GB; ceil((15_537_914_144 + 21_760_487_616) / 1e9) = 38 GB
        model: "GSQ-RCO-IQ3_XXS",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-GSQ-RCO-IQ3_XXS-00001-of-00002.gguf",
        primary_bytes: 15_537_914_144,
        shard2: Some(GGUF_SHARD2_Q8_0),
        extra_gb: 17.5,
        ram_gb: 38.0,
    },
    Qwen4Set {
        // (16_613_949_728 + 21_760_487_616 + 902_822_144) / 1e9 = 39.28 GB; ceil((16_613_949_728 + 21_760_487_616) / 1e9) = 39 GB; extra_gb upstream estimate
        model: "GSQ-RCO-IQ3_S",
        format: Format::Gguf,
        primary_file: "Qwen4-35B-A3B-GSQ-RCO-IQ3_S-00001-of-00002.gguf",
        primary_bytes: 16_613_949_728,
        shard2: Some(GGUF_SHARD2_Q8_0),
        extra_gb: 19.5,
        ram_gb: 39.0,
    },
];

impl Qwen4Set {
    /// Upstream run tag (`qwen4_family.model_key` / `setup.py` `strata-<tag.lower()>.json`): `qwen4-35b-a3b-<build lower>`.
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
            Format::Gguf => {
                let mut files = vec![(self.primary_file, self.primary_bytes)];
                if let Some(shard2) = self.shard2 {
                    files.push(shard2);
                }
                files.push(GGUF_MMPROJ);
                files
            }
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
                (
                    "GSQ-RCO-IQ2_S",
                    "qwen4-35b-a3b-gsq-rco-iq2_s".to_owned(),
                    13_386_391_840 + 21_760_487_616 + 902_822_144,
                    15_500_000_000,
                ),
                (
                    "GSQ-RCO-IQ3_XXS",
                    "qwen4-35b-a3b-gsq-rco-iq3_xxs".to_owned(),
                    15_537_914_144 + 21_760_487_616 + 902_822_144,
                    17_500_000_000,
                ),
                (
                    "GSQ-RCO-IQ3_S",
                    "qwen4-35b-a3b-gsq-rco-iq3_s".to_owned(),
                    16_613_949_728 + 21_760_487_616 + 902_822_144,
                    19_500_000_000,
                ),
            ]
        );
        assert_eq!(
            set("GSQ-RCO-IQ2_S").unwrap().file_names(),
            vec![
                "Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf",
                "Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf",
                "mmproj-BF16.gguf",
            ]
        );
        assert_eq!(
            set("UD-IQ3_XXS").unwrap().file_names(),
            vec![
                "Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf",
                "Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf",
                "mmproj-BF16.gguf",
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

        let xxs = plan(&root, data.clone(), "UD-IQ3_XXS").unwrap();
        let xxs_set = set("UD-IQ3_XXS").unwrap();
        assert_eq!(
            xxs.report.volumes[0].required_additional_bytes_estimate,
            xxs_set.download_bytes() + 19_500_000_000
        );

        // GSQ-RCO builds use the Q8_0 PLE shard 2 (21_760_487_616 B) and their own extra_gb.
        for (quant, expected_download, expected_extra) in [
            (
                "GSQ-RCO-IQ2_S",
                13_386_391_840 + 21_760_487_616 + 902_822_144,
                15_500_000_000_u64,
            ),
            (
                "GSQ-RCO-IQ3_XXS",
                15_537_914_144 + 21_760_487_616 + 902_822_144,
                17_500_000_000_u64,
            ),
            (
                "GSQ-RCO-IQ3_S",
                16_613_949_728 + 21_760_487_616 + 902_822_144,
                19_500_000_000_u64,
            ),
        ] {
            let gsq = plan(&root, data.clone(), quant).unwrap();
            assert_eq!(
                gsq.report.model_download_bytes_estimate,
                Some(expected_download)
            );
            assert_eq!(
                gsq.report.volumes[0].required_additional_bytes_estimate,
                expected_download + expected_extra
            );
            assert_eq!(
                gsq.report.additional_bytes_estimate,
                Some(expected_download + expected_extra + 2 * GB)
            );
        }

        // Resume (.part) accounting works identically for GSQ-RCO shard1 and Q8_0 shard2.
        let folder = data.join("models").join(UPSTREAM_FAMILY);
        fs::create_dir_all(&folder).unwrap();
        let partial_shard1 = 4096_u64;
        let partial_shard2 = 8192_u64;
        fs::write(
            folder.join("Qwen4-35B-A3B-GSQ-RCO-IQ2_S-00001-of-00002.gguf.part"),
            vec![0_u8; partial_shard1 as usize],
        )
        .unwrap();
        fs::write(
            folder.join("Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf.part"),
            vec![0_u8; partial_shard2 as usize],
        )
        .unwrap();
        let resumed = plan(&root, data, "GSQ-RCO-IQ2_S").unwrap();
        let full = set("GSQ-RCO-IQ2_S").unwrap().download_bytes();
        assert_eq!(
            resumed.report.reusable_model_bytes,
            partial_shard1 + partial_shard2
        );
        assert_eq!(
            resumed.report.model_download_bytes_estimate,
            Some(full - partial_shard1 - partial_shard2)
        );
    }
}
