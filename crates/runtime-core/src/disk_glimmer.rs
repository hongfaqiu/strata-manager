//! Meta Muse-Glimmer 1.5 30B (upstream Strata 0.2.38+ `--family glimmer`, checked against v0.2.38
//! `terminal/strata_control/glimmer_family.py`, `glimmer_fit.py`, and
//! `terminal/data/glimmer-sources.json` `released: true`): 12 official GGUF builds
//! (ISTA-DASLab GSQ-RCO -> Unsloth primary -> Meta official INT4-Q4_K) plus the default DFlash-2
//! draft companion (`dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf`).
//!
//! Where setup puts them: `<data>/models/glimmer/`.
//! Optional picture reader (`mmproj-Muse-Glimmer-1.5-30B-Q8_0.gguf`, 2,055,298,080 B) is recorded
//! for reference and excluded from Manager's default download set (`images=false` in Manager).

use std::path::{Path, PathBuf};

use super::{exists, file_len, Plan, GB, SOURCE};
use crate::types::{SetupDiskPreflight, SetupDiskVolume};

/// Manager internal family id.
pub(crate) const FAMILY: &str = "glimmer";
/// Upstream `setup.py --family` value and `<data>/models/<folder>` name (`glimmer_family.FAMILY`).
pub(crate) const UPSTREAM_FAMILY: &str = "glimmer";
/// Upstream `glimmer_family.TAG`: run config is `strata-glimmer-<build lower>.json`.
pub(crate) const TAG_PREFIX: &str = "glimmer-";
/// First Strata release shipping Meta Muse-Glimmer 1.5 30B (`data/glimmer-sources.json` `released: true`).
pub(crate) const MIN_RELEASE: [u32; 3] = [0, 2, 38];

/// Default DFlash-2 draft companion (`glimmer_family.DFLASH_FILE`), included in the required download set.
pub(crate) const DFLASH_FILE: (&str, u64) =
    ("dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf", 1_645_665_280);
/// Exact SHA-256 digest of `DFLASH_FILE` from `glimmer_family.GSQ_FILES`.
#[allow(dead_code)]
pub(crate) const DFLASH_SHA256: &str =
    "c3e5501f312c505bd77debe4094e45a192aa7b06ec0d7e3a7a3ce0492b15d076";

/// Optional ViT-G/14 picture reader (`glimmer_family.MMPROJ_FILE`, recorded for reference; excluded while Manager images=false).
#[allow(dead_code)]
pub(crate) const VISION_FILE: (&str, u64) =
    ("mmproj-Muse-Glimmer-1.5-30B-Q8_0.gguf", 2_055_298_080);

#[derive(Debug)]
pub(crate) struct GlimmerSet {
    /// `--model` value for `setup.py`.
    pub model: &'static str,
    pub primary_file: &'static str,
    pub primary_bytes: u64,
    #[allow(dead_code)]
    pub sha256: &'static str,
    /// Upstream `glimmer_fit.MIN_RAM_GIB` = 16.
    pub ram_gb: f64,
}

/// Ordered official catalog from `glimmer_family.BUILDS`:
/// ISTA-DASLab GSQ-RCO (4) -> Unsloth primary (7) -> Meta official INT4-Q4_K (1).
pub(crate) const SETS: [GlimmerSet; 12] = [
    GlimmerSet {
        model: "GSQ-RCO-IQ2_XS",
        primary_file: "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ2_XS.gguf",
        primary_bytes: 10_989_277_440,
        sha256: "06ad2611f6118d314d478f52d9b99bc74e58e6185b6f7fe923e3d97ce81f9484",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "GSQ-RCO-IQ2_S",
        primary_file: "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ2_S.gguf",
        primary_bytes: 11_805_729_024,
        sha256: "fe871ecf9420538c62023caaa024f77c023e8df0509a75ae6e57b7282d2281d0",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "GSQ-RCO-IQ3_XXS",
        primary_file: "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_XXS.gguf",
        primary_bytes: 12_627_774_976,
        sha256: "744d7b43e7b256047920671588dc3e6ad6fb23b99f5cc68e512cfc856c620762",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "GSQ-RCO-IQ3_S",
        primary_file: "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf",
        primary_bytes: 13_442_362_880,
        sha256: "646f88d3fc5837a5d1c2a5e698c26669c800ca3a693ad069301708849ea984a5",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "NVFP4",
        primary_file: "Muse-Glimmer-1.5-30B-NVFP4.gguf",
        primary_bytes: 16_358_746_144,
        sha256: "5d663ba8062efe86452504283ce17ade96e9696582b7a2e82a712dfb21308a24",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "UD-Q4_K_XL",
        primary_file: "Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf",
        primary_bytes: 15_686_273_120,
        sha256: "638bff03d01a73b9a6efb869f8044e629f42664e947d1fc41956cdc192d584fa",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "UD-IQ4_XS",
        primary_file: "Muse-Glimmer-1.5-30B-UD-IQ4_XS.gguf",
        primary_bytes: 15_678_766_368,
        sha256: "99ffe674d68fe1fa100f27b635cf7f75387f08a1660accad96a27609b89f412b",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "UD-Q5_K_XL",
        primary_file: "Muse-Glimmer-1.5-30B-UD-Q5_K_XL.gguf",
        primary_bytes: 21_777_060_128,
        sha256: "875403b2b9fa8764ad62953b323f196814361ef3067f50e645f329f31869cb54",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "UD-Q6_K_XL",
        primary_file: "Muse-Glimmer-1.5-30B-UD-Q6_K_XL.gguf",
        primary_bytes: 26_245_435_936,
        sha256: "0ebdc4f468f57a18a26afb9bb1d62cef9afb8d98d88c2dc669a6632412606bfc",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "Q8_0",
        primary_file: "Muse-Glimmer-1.5-30B-Q8_0.gguf",
        primary_bytes: 29_612_982_336,
        sha256: "3ecb6a111c87cd1ebf51898b2f5472d2d4faeb639ca9dfa058d34fac19a3e77f",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "BF16",
        primary_file: "Muse-Glimmer-1.5-30B-BF16.gguf",
        primary_bytes: 55_725_521_120,
        sha256: "f370c4c7b51cf69b9e53070555a724067efb1e11ac64b324cc17e802dd953e87",
        ram_gb: 16.0,
    },
    GlimmerSet {
        model: "INT4-Q4_K",
        primary_file: "Muse-Glimmer-1.5-30B-INT4-Q4_K.gguf",
        primary_bytes: 15_686_273_440,
        sha256: "ded20b3bb3e98b9872a53e6e4c59b4b2e4c77d793c9559ac5c534d415addeb91",
        ram_gb: 16.0,
    },
];

impl GlimmerSet {
    /// Upstream run tag: `glimmer-<build lower>`.
    pub(crate) fn tag(&self) -> String {
        format!("{TAG_PREFIX}{}", self.model.to_ascii_lowercase())
    }

    /// Required download files for Manager's default set (model + DFlash-2 draft; Vision excluded).
    pub(crate) fn required_files(&self) -> Vec<(&'static str, u64)> {
        vec![(self.primary_file, self.primary_bytes), DFLASH_FILE]
    }

    pub(crate) fn file_names(&self) -> Vec<String> {
        self.required_files()
            .into_iter()
            .map(|(name, _)| name.to_owned())
            .collect()
    }

    /// Total download bytes (model + DFlash-2 draft).
    pub(crate) fn download_bytes(&self) -> u64 {
        self.required_files()
            .into_iter()
            .map(|(_, bytes)| bytes)
            .sum()
    }
}

pub(crate) fn set(model: &str) -> Option<&'static GlimmerSet> {
    SETS.iter().find(|set| set.model == model)
}

fn check_no_symlink(path: &Path) -> Result<(), String> {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("断点下载文件指向另一个目录；请核验该文件位置后重试".into());
    }
    Ok(())
}

/// Bytes already present vs still to fetch for a single file in `folder`.
/// Matches `disk_nemochonk::have` resume semantics (`<name>.part` / `<name>.done`).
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

/// Preparation-space plan for Meta Muse-Glimmer 1.5 30B under `<data>/models/glimmer/`.
/// Counts remaining download bytes (model GGUF + DFlash-2 draft) and the 2 GB runtime margin.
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

    #[test]
    fn glimmer_sets_match_upstream_exact_sizes_sha256_and_tags() {
        assert_eq!(SETS.len(), 12);
        let iq3s = set("GSQ-RCO-IQ3_S").unwrap();
        assert_eq!(iq3s.tag(), "glimmer-gsq-rco-iq3_s");
        assert_eq!(iq3s.primary_file, "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf");
        assert_eq!(iq3s.primary_bytes, 13_442_362_880);
        assert_eq!(
            iq3s.sha256,
            "646f88d3fc5837a5d1c2a5e698c26669c800ca3a693ad069301708849ea984a5"
        );
        assert_eq!(iq3s.download_bytes(), 13_442_362_880 + DFLASH_FILE.1);
        assert_eq!(iq3s.ram_gb, 16.0);
        assert_eq!(
            iq3s.file_names(),
            vec![
                "Muse-Glimmer-1.5-30B-GSQ-RCO-IQ3_S.gguf".to_owned(),
                "dflash-Muse-Glimmer-1.5-30B-Q4_K.gguf".to_owned(),
            ]
        );

        let bf16 = set("BF16").unwrap();
        assert_eq!(bf16.tag(), "glimmer-bf16");
        assert_eq!(bf16.primary_bytes, 55_725_521_120);
        assert_eq!(bf16.download_bytes(), 55_725_521_120 + DFLASH_FILE.1);

        let meta = set("INT4-Q4_K").unwrap();
        assert_eq!(meta.tag(), "glimmer-int4-q4_k");
        assert_eq!(meta.primary_bytes, 15_686_273_440);
        assert_eq!(
            meta.sha256,
            "ded20b3bb3e98b9872a53e6e4c59b4b2e4c77d793c9559ac5c534d415addeb91"
        );

        assert_eq!(DFLASH_FILE.1, 1_645_665_280);
        assert_eq!(VISION_FILE.1, 2_055_298_080);
        assert!(set("Ultra").is_none());
        assert!(set("SQ-96").is_none());
    }

    #[test]
    fn glimmer_disk_plan_empty_directory_counts_model_dflash_and_runtime_margin() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        fs::create_dir_all(&root).unwrap();

        let p = plan(&root, data, "GSQ-RCO-IQ2_XS").unwrap();
        let expected = 10_989_277_440 + DFLASH_FILE.1;
        assert_eq!(p.report.model_download_bytes_estimate, Some(expected));
        assert_eq!(p.report.reusable_model_bytes, 0);
        assert_eq!(
            p.report.volumes[0].required_additional_bytes_estimate,
            expected
        );
        assert_eq!(p.report.additional_bytes_estimate, Some(expected + 2 * GB));
    }

    // NTFS allocates every byte of a `set_len` file, so sparse multi-GB fixture files skip Windows.
    #[cfg(not(windows))]
    #[test]
    fn glimmer_disk_plan_reuses_complete_and_partial_files() {
        let temp = tempfile::tempdir().unwrap();
        let (root, data) = (temp.path().join("Strata"), temp.path().join("data"));
        let folder = data.join("models").join(UPSTREAM_FAMILY);
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&folder).unwrap();

        let sparse = |path: PathBuf, size: u64| {
            fs::File::create(path).unwrap().set_len(size).unwrap();
        };

        let s = set("GSQ-RCO-IQ2_XS").unwrap();
        sparse(folder.join(s.primary_file), s.primary_bytes);
        let with_model = plan(&root, data.clone(), "GSQ-RCO-IQ2_XS").unwrap();
        assert_eq!(
            with_model.report.model_download_bytes_estimate,
            Some(DFLASH_FILE.1)
        );
        assert_eq!(with_model.report.reusable_model_bytes, s.primary_bytes);

        let partial_draft = 10_000_000_u64;
        sparse(
            folder.join(format!("{}.part", DFLASH_FILE.0)),
            partial_draft,
        );
        let with_partial = plan(&root, data, "GSQ-RCO-IQ2_XS").unwrap();
        assert_eq!(
            with_partial.report.model_download_bytes_estimate,
            Some(DFLASH_FILE.1 - partial_draft)
        );
        assert_eq!(
            with_partial.report.reusable_model_bytes,
            s.primary_bytes + partial_draft
        );
    }
}
