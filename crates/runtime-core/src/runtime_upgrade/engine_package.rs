//! Strata 0.2+ component engine packages (`strata-engine-<ver>-<platform>-<backend>-<variant>.tar.gz`).
//!
//! From 0.2.0 upstream no longer publishes `strata-windows-x64*.zip`. Engines are listed in a
//! signed feed (`strata-feed.json` + `.sig`, Ed25519 over the exact bytes) and every package
//! carries a signed `engine-component.json` with a SHA-256 per file. Manager checks, in order:
//! the feed signature and fields; GitHub's digest and size equal the feed's; after download the
//! archive SHA-256; after extraction the manifest digest, its signature and every file.
use super::RuntimeReleaseAsset;
use base64::Engine as _;
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::Path,
};
use url::Url;

/// Release feed key shipped in upstream `strata_control/update_keys.json` (0.2.0, key id below).
pub const FEED_KEY_ID: &str = "5d1bc23abbeffd0d";
const FEED_PUBLIC_KEY: &str = "KjnXZB0T1r3dmBNot8h+c4rTicRtllg1LH9fUlTw4ZY=";
pub const FEED_NAME: &str = "strata-feed.json";
pub const FEED_SIGNATURE_NAME: &str = "strata-feed.json.sig";
pub const MAX_FEED_BYTES: u64 = 1024 * 1024;
pub const MANIFEST_NAME: &str = "engine-component.json";
const MAX_MANIFEST_BYTES: u64 = 8 * 1024 * 1024;
/// Upper bound for one engine archive (the largest 0.2.0 package is 0.85 GB).
pub const MAX_PACKAGE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Upper bound for an expanded engine (the largest 0.2.0 package expands to 1.7 GB).
pub const MAX_PACKAGE_EXPANDED: u64 = 4 * 1024 * 1024 * 1024;

/// Pre-0.2 engine ZIP names and their Manager variant.
pub fn legacy_variant(name: &str) -> Option<&'static str> {
    match name {
        "strata-windows-x64.zip" => Some("cuda13"),
        "strata-windows-x64-cuda12.zip" => Some("cuda12"),
        "strata-windows-x64-hip.zip" => Some("hip"),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageName {
    pub version: String,
    pub platform: &'static str,
    pub backend: String,
    pub variant: String,
}

const PLATFORMS: [&str; 3] = ["windows-x86_64", "linux-x86_64", "macos-arm64"];

fn numeric_version(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 32
        && value.split('.').all(|part| {
            !part.is_empty() && part.len() <= 9 && part.bytes().all(|b| b.is_ascii_digit())
        })
}

fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 32
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Archive name prefix of the Strata (Qwen) engine packages.
pub const ENGINE_PACKAGE_PREFIX: &str = "strata-engine-";
/// Archive name prefix of the DeepSeek-V4.1 engine packages (feed member `dsv41`, 0.2.5+).
pub const DSV41_PACKAGE_PREFIX: &str = "strata-dsv41-";
/// Archive name prefix of the Qwen4 shape engine (`strata-q4-lite`) packages (`shape_engines`, 0.2.26+).
pub const Q4_LITE_PACKAGE_PREFIX: &str = "strata-q4-lite-";

/// Parse an upstream component engine file name. Only the exact shape is accepted.
/// Only `strata-engine-*`: a DeepSeek or shape package never counts as a Strata engine.
pub fn parse_package_name(name: &str) -> Option<PackageName> {
    parse_prefixed_package_name(name, ENGINE_PACKAGE_PREFIX)
}

/// `strata-dsv41-<ver>-<platform>-<backend>-<variant>.tar.gz`, the same shape as the engine's.
pub fn parse_dsv41_package_name(name: &str) -> Option<PackageName> {
    parse_prefixed_package_name(name, DSV41_PACKAGE_PREFIX)
}

/// `strata-q4-lite-<ver>-<platform>-<backend>[-<variant>].tar.gz`, the Qwen4 shape engine package.
pub fn parse_q4_lite_package_name(name: &str) -> Option<PackageName> {
    parse_prefixed_package_name(name, Q4_LITE_PACKAGE_PREFIX)
}

fn parse_prefixed_package_name(name: &str, prefix: &str) -> Option<PackageName> {
    let rest = name.strip_prefix(prefix)?.strip_suffix(".tar.gz")?;
    let (version, rest) = rest.split_once('-')?;
    if !numeric_version(version) {
        return None;
    }
    let platform = PLATFORMS.into_iter().find(|p| {
        rest.strip_prefix(p)
            .is_some_and(|tail| tail.starts_with('-'))
    })?;
    let tail = &rest[platform.len() + 1..];
    let (backend, variant) = match tail.split_once('-') {
        Some((backend, variant)) => (backend, variant),
        None => (tail, ""),
    };
    if !token(backend) || !(variant.is_empty() || token(variant)) {
        return None;
    }
    Some(PackageName {
        version: version.into(),
        platform,
        backend: backend.into(),
        variant: variant.into(),
    })
}

/// Manager's engine variant for an upstream backend/variant pair.
pub fn manager_variant(backend: &str, variant: &str) -> Option<&'static str> {
    Some(match (backend, variant) {
        ("cuda", "cuda13") => "cuda13",
        ("cuda", "cuda12") => "cuda12",
        // RX 9000 / Radeon AI PRO R9700 (gfx1200, gfx1201): the successor of the old HIP ZIP's main target.
        ("hip", "rx9070") => "hip",
        // RX 7000 (gfx1100-1102) and Ryzen AI Max (gfx1151).
        ("hip", "rdna3") => "hip-rdna3",
        ("hip", "rx7900") => "hip-rx7900",
        ("hip", "halo") => "hip-halo",
        // RX 6000 (gfx1030, gfx1031), new in Strata 0.2.2: Linux calls it `rx6000`, Windows
        // `rdna2`. Upstream built both but has not tested them on a real RX 6000 card.
        ("hip", "rx6000") => "hip-rx6000",
        ("hip", "rdna2") => "hip-rdna2",
        ("metal", "") => "metal",
        _ => return None,
    })
}

/// Variant identifier for a `q4_lite` shape engine package (includes Intel SYCL builds).
pub fn shape_variant(backend: &str, variant: &str) -> Option<&'static str> {
    if let Some(variant) = manager_variant(backend, variant) {
        return Some(variant);
    }
    match (backend, variant) {
        ("sycl", "") => Some("sycl"),
        ("sycl", "port") => Some("sycl-port"),
        _ => None,
    }
}

/// The feed platform of this build, if upstream publishes engines for it.
pub fn host_platform(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("windows", "x86_64") => Some("windows-x86_64"),
        ("linux", "x86_64") => Some("linux-x86_64"),
        ("macos", "aarch64") => Some("macos-arm64"),
        _ => None,
    }
}

/// Manager variant of an asset Manager can install with its release flow (Windows x64 or
/// Linux x86_64). Whether it fits this computer is [`asset_platform`]'s business.
pub fn installable_variant(name: &str) -> Option<&'static str> {
    if let Some(variant) = legacy_variant(name) {
        return Some(variant);
    }
    let package = parse_package_name(name)?;
    let variant = manager_variant(&package.backend, &package.variant)?;
    match package.platform {
        "windows-x86_64" => matches!(
            variant,
            "cuda13" | "cuda12" | "hip" | "hip-rdna3" | "hip-rdna2"
        ),
        "linux-x86_64" => matches!(
            variant,
            "cuda13" | "cuda12" | "hip" | "hip-rx7900" | "hip-halo" | "hip-rx6000"
        ),
        _ => false,
    }
    .then_some(variant)
}

pub fn is_installable_asset_name(name: &str) -> bool {
    installable_variant(name).is_some()
}

/// Feed platform of an installable asset (legacy ZIPs are Windows x64 only).
pub fn asset_platform(name: &str) -> Option<&'static str> {
    if legacy_variant(name).is_some() {
        return Some("windows-x86_64");
    }
    installable_variant(name)?;
    Some(parse_package_name(name)?.platform)
}

/// Platforms whose engines Manager installs from official releases.
pub fn release_install_platform(os: &str, arch: &str) -> Option<&'static str> {
    host_platform(os, arch).filter(|p| matches!(*p, "windows-x86_64" | "linux-x86_64"))
}

/// This build's release install platform, if any.
pub fn this_release_install_platform() -> Option<&'static str> {
    release_install_platform(std::env::consts::OS, std::env::consts::ARCH)
}

/// Whether an asset can be installed by this computer's release flow.
pub fn asset_installable_here(name: &str) -> bool {
    this_release_install_platform().is_some_and(|host| asset_platform(name) == Some(host))
}

/// Accepts a release/package version: numeric dot parts plus an optional SemVer pre-release.
pub fn valid_version(value: &str) -> bool {
    version_key(value).is_some()
}

/// Ordering key: numeric parts, then a release sorts after any pre-release of the same numbers.
pub fn version_key(value: &str) -> Option<(Vec<u32>, bool, String)> {
    let value = value.trim_start_matches('v');
    if value.is_empty() || value.len() > 80 {
        return None;
    }
    let (core, pre) = match value.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (value, None),
    };
    let numbers = core
        .split('.')
        .map(|part| {
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        })
        .collect::<Option<Vec<_>>>()?;
    if let Some(pre) = pre {
        if pre.is_empty()
            || !pre
                .split('.')
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        {
            return None;
        }
    }
    Some((numbers, pre.is_none(), pre.unwrap_or_default().to_owned()))
}

fn decode_key() -> Result<VerifyingKey, String> {
    let bytes: [u8; 32] = base64::engine::general_purpose::STANDARD
        .decode(FEED_PUBLIC_KEY)
        .map_err(|e| e.to_string())?
        .try_into()
        .map_err(|_| "内置更新公钥长度无效".to_owned())?;
    VerifyingKey::from_bytes(&bytes).map_err(|e| e.to_string())
}

fn verify_signature(signature: &Value, payload: &[u8], what: &str) -> Result<(), String> {
    if signature["alg"].as_str() != Some("ed25519") {
        return Err(format!(
            "{what}签名算法不是 Ed25519 / {what} signature is not Ed25519"
        ));
    }
    if signature["key_id"].as_str() != Some(FEED_KEY_ID) {
        return Err(format!(
            "{what}签名来自未受信任的密钥 / {what} is signed by an untrusted key"
        ));
    }
    let value = signature["value"]
        .as_str()
        .ok_or("签名缺失 / Missing signature")?;
    let raw = base64::engine::general_purpose::STANDARD
        .decode(value)
        .map_err(|_| "签名不是有效的 base64 / Signature is not valid base64".to_owned())?;
    let signature = Signature::from_slice(&raw)
        .map_err(|_| "签名长度无效 / Invalid signature length".to_owned())?;
    decode_key()?
        .verify_strict(payload, &signature)
        .map_err(|_| format!("{what}签名校验失败 / {what} signature verification failed"))
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `YYYY-MM-DDTHH:MM:SS(.fff)Z` to Unix milliseconds; anything else fails closed.
fn parse_utc(value: &str) -> Option<u64> {
    let b = value.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || !value.ends_with('Z')
    {
        return None;
    }
    let n = |r: std::ops::Range<usize>| value.get(r)?.parse::<i64>().ok();
    let (year, month, day, hour, minute, second) = (
        n(0..4)?,
        n(5..7)?,
        n(8..10)?,
        n(11..13)?,
        n(14..16)?,
        n(17..19)?,
    );
    let fraction = &value[19..value.len() - 1];
    if !(fraction.is_empty()
        || fraction.starts_with('.') && fraction[1..].bytes().all(|b| b.is_ascii_digit()))
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let seconds = days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second;
    u64::try_from(seconds).ok()?.checked_mul(1000)
}

/// Verify the signed feed bytes and its envelope. Returns the parsed feed.
pub fn verify_feed(
    feed: &[u8],
    signature: &[u8],
    previous_sequence: Option<u64>,
    now_ms: u64,
) -> Result<Value, String> {
    if feed.len() as u64 > MAX_FEED_BYTES || signature.len() > 4096 {
        return Err("更新 feed 超过大小上限 / Update feed is too large".into());
    }
    let signature: Value = serde_json::from_slice(signature)
        .map_err(|_| "更新 feed 签名文件无效 / Invalid update feed signature file".to_owned())?;
    verify_signature(&signature, feed, "更新 feed ")?;
    let value: Value = serde_json::from_slice(feed)
        .map_err(|_| "更新 feed 不是有效的 JSON / Update feed is not valid JSON".to_owned())?;
    if value["schema_version"].as_u64() != Some(1)
        || value["feed"].as_str() != Some("strata-updates")
        || value["channel"].as_str() != Some("stable")
    {
        return Err("更新 feed 的版本、名称或渠道不受支持 / Unsupported update feed schema, name or channel".into());
    }
    let sequence = value["sequence"]
        .as_u64()
        .ok_or("更新 feed 缺少序号 / Update feed has no sequence")?;
    if previous_sequence.is_some_and(|previous| sequence < previous) {
        return Err(format!(
            "更新 feed 序号 {sequence} 低于已接受的序号，疑似回放旧 feed / Update feed sequence {sequence} is older than one already accepted"
        ));
    }
    match &value["expires_at"] {
        Value::Null => {}
        Value::String(text) => {
            let expires =
                parse_utc(text).ok_or("更新 feed 过期时间无效 / Invalid update feed expiry")?;
            if expires <= now_ms {
                return Err("更新 feed 已过期 / Update feed has expired".into());
            }
        }
        _ => return Err("更新 feed 过期时间无效 / Invalid update feed expiry".into()),
    }
    Ok(value)
}

fn hex64(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Largest number of other official releases a signed feed may name. v0.2.15 uses two
/// (`v0.2.14` for the 0.1.60 engines, `v0.2.13` for the frozen DeepSeek / SYCL packages).
pub const MAX_FOREIGN_FEED_RELEASES: usize = 8;

/// A file on an official Strata GitHub Release (`tag` includes the leading `v`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfficialDownload {
    pub tag: String,
    pub name: String,
}

fn official_release_tag(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix('v')?;
    (tag.len() <= 81 && valid_version(version)).then_some(tag)
}

/// A file name Manager may fetch from an official Release: a component engine
/// archive or a legacy Windows ZIP. No slashes, encoding or `..`.
pub fn package_file_name(value: &str) -> Option<&str> {
    if value.is_empty()
        || value.len() > 160
        || value.contains("..")
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return None;
    }
    let component = (value.starts_with(ENGINE_PACKAGE_PREFIX)
        || value.starts_with(DSV41_PACKAGE_PREFIX)
        || value.starts_with(Q4_LITE_PACKAGE_PREFIX))
        && value.ends_with(".tar.gz");
    (component || legacy_variant(value).is_some()).then_some(value)
}

pub fn official_download_url(tag: &str, name: &str) -> String {
    format!("https://github.com/Niko1221/Strata/releases/download/{tag}/{name}")
}

/// Only `https://github.com/Niko1221/Strata/releases/download/<tag>/<filename>`. The
/// reconstructed URL must match `url` exactly (no userinfo, port, query, fragment,
/// trailing slash or percent-encoding).
pub fn parse_official_download_url(url: &str) -> Option<OfficialDownload> {
    let parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "https"
        || parsed.host_str() != Some("github.com")
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return None;
    }
    let segments: Vec<&str> = parsed.path_segments()?.collect();
    if segments.len() != 6
        || segments[0] != "Niko1221"
        || segments[1] != "Strata"
        || segments[2] != "releases"
        || segments[3] != "download"
    {
        return None;
    }
    let tag = official_release_tag(segments[4])?;
    let name = package_file_name(segments[5])?;
    (url == official_download_url(tag, name)).then(|| OfficialDownload {
        tag: tag.to_owned(),
        name: name.to_owned(),
    })
}

pub fn is_official_download_url(url: &str, name: &str) -> bool {
    parse_official_download_url(url).is_some_and(|location| location.name == name)
}

/// Whether cached installation metadata may reuse this official asset URL.
///
/// Component engine / dsv41 archives may be hosted on an older official tag
/// (the v0.2.15 feed serves 0.1.60 engines from v0.2.14, and dsv41 from
/// v0.2.13). Legacy ZIPs were only published on the advertised app release,
/// so a tag that does not match `release_version` is treated as a corrupted
/// cache rather than a cross-release package.
pub fn is_reusable_official_asset_url(url: &str, name: &str, release_version: &str) -> bool {
    let Some(location) = parse_official_download_url(url) else {
        return false;
    };
    if location.name != name {
        return false;
    }
    if legacy_variant(name).is_some() {
        location.tag == format!("v{release_version}") || location.tag == release_version
    } else {
        true
    }
}

/// Resolve a signed feed `url` field: a bare package name on `current_tag`, or an official
/// absolute GitHub Release URL (possibly on an older tag).
pub fn feed_package_location(url: &str, current_tag: &str) -> Option<OfficialDownload> {
    if let Some(name) = package_file_name(url) {
        official_release_tag(current_tag)?;
        return Some(OfficialDownload {
            tag: current_tag.to_owned(),
            name: name.to_owned(),
        });
    }
    parse_official_download_url(url)
}

/// Older official tags a verified feed names. Unknown or unsafe `url` values are ignored;
/// too many distinct tags are refused so a feed cannot trigger an unbounded API walk.
pub fn foreign_feed_tags(feed: &Value, current_tag: &str) -> Result<Vec<String>, String> {
    let mut tags = BTreeSet::new();
    for member in ["engine", "dsv41"] {
        for package in feed[member]["packages"].as_array().into_iter().flatten() {
            let Some(url) = package["url"].as_str() else {
                continue;
            };
            let Some(location) = feed_package_location(url, current_tag) else {
                continue;
            };
            if location.tag != current_tag {
                tags.insert(location.tag);
            }
        }
    }
    if tags.len() > MAX_FOREIGN_FEED_RELEASES {
        return Err(format!(
            "签名 feed 指向过多历史发布（{}），已拒绝 / The signed feed points at too many other releases ({})",
            tags.len(),
            tags.len()
        ));
    }
    Ok(tags.into_iter().collect())
}

/// Older official tags named by `shape_engines.packages` for `q4_lite` on `platform`.
/// Scoped to `q4_lite` + `platform` so unrelated shapes (e.g. `hy4`, `ling32`) never
/// trigger extra GitHub API calls or exceed [`MAX_FOREIGN_FEED_RELEASES`].
pub fn foreign_shape_feed_tags(
    feed: &Value,
    current_tag: &str,
    platform: &str,
) -> Result<Vec<String>, String> {
    let mut tags = BTreeSet::new();
    for package in feed["shape_engines"]["packages"]
        .as_array()
        .into_iter()
        .flatten()
    {
        if package["shape"].as_str() != Some(crate::component_engine::SHAPE_Q4_LITE_NAME)
            || package["platform"].as_str() != Some(platform)
        {
            continue;
        }
        let Some(url) = package["url"].as_str() else {
            continue;
        };
        let Some(location) = feed_package_location(url, current_tag) else {
            continue;
        };
        if location.tag != current_tag {
            tags.insert(location.tag);
        }
    }
    if tags.len() > MAX_FOREIGN_FEED_RELEASES {
        return Err(format!(
            "签名 feed 的形状引擎指向过多历史发布（{}），已拒绝 / The signed feed's shape engines point at too many other releases ({})",
            tags.len(),
            tags.len()
        ));
    }
    Ok(tags.into_iter().collect())
}

/// Engine packages for `platform` listed by a verified feed and actually attached to the release.
/// GitHub's own digest and size must equal the signed feed's, so neither source alone decides.
pub fn feed_assets(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    feed_assets_from(feed, release, tag, platform, &BTreeMap::new())
}

/// Like [`feed_assets`], but packages whose signed `url` points at another official tag
/// are checked against that release in `other_releases` (keyed by tag, e.g. `v0.2.14`).
pub fn feed_assets_from(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
    other_releases: &BTreeMap<String, Value>,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    member_assets(
        feed,
        "engine",
        parse_package_name,
        release,
        tag,
        platform,
        other_releases,
    )
}

/// DeepSeek-V4.1 engines Manager installs: Windows CUDA 13, Linux CUDA 13, Linux HIP
/// (RX 9000 / R9700, gfx1200/gfx1201) and Windows HIP rdna3 (Strata 0.2.7+: Ryzen AI Max /
/// Strix Halo, gfx1151, its ROCm runtime in `rocm/bin`). Others in the feed are ignored.
pub fn dsv41_supported(platform: &str, backend: &str, variant: &str) -> bool {
    matches!(
        (platform, backend, variant),
        ("windows-x86_64", "cuda", "cuda13")
            | ("linux-x86_64", "cuda", "cuda13")
            | ("linux-x86_64", "hip", "rx9070")
            | ("windows-x86_64", "hip", "rdna3")
    )
}

/// The signed feed's `dsv41` member (the DeepSeek-V4.1 engine, its own package) for
/// `platform`, held to the same checks as the engine packages. Kept apart from the
/// engine list so no Strata engine update can ever pick one. Two entries for the same
/// version/platform/backend/variant make the member ambiguous and are refused.
pub fn dsv41_feed_assets(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    dsv41_feed_assets_from(feed, release, tag, platform, &BTreeMap::new())
}

/// Like [`dsv41_feed_assets`], resolving official absolute URLs via `other_releases`.
pub fn dsv41_feed_assets_from(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
    other_releases: &BTreeMap<String, Value>,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    let assets = member_assets(
        feed,
        "dsv41",
        parse_dsv41_package_name,
        release,
        tag,
        platform,
        other_releases,
    )?;
    let mut seen = BTreeSet::new();
    let mut supported = Vec::new();
    for asset in assets {
        let Some(parsed) = parse_dsv41_package_name(&asset.name) else {
            continue;
        };
        if !seen.insert((
            parsed.version.clone(),
            parsed.platform,
            parsed.backend.clone(),
            parsed.variant.clone(),
        )) {
            return Err(format!(
                "签名 feed 的 DeepSeek 引擎条目重复：{} / The signed feed lists a DeepSeek engine twice",
                asset.name
            ));
        }
        if dsv41_supported(parsed.platform, &parsed.backend, &parsed.variant) {
            supported.push(asset);
        }
    }
    Ok(supported)
}

/// Verified `shape_engines.packages` entries for `q4_lite` on `platform`, checked against
/// GitHub release assets on `tag` (or `other_releases` for cross-tag URLs). Other shapes
/// (e.g. `hy4`) are ignored. Duplicate `(version, platform, backend, variant)` entries are refused.
pub fn shape_engine_assets(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    shape_engine_assets_from(feed, release, tag, platform, &BTreeMap::new())
}

/// Like [`shape_engine_assets`], resolving official absolute URLs via `other_releases`.
pub fn shape_engine_assets_from(
    feed: &Value,
    release: &Value,
    tag: &str,
    platform: &str,
    other_releases: &BTreeMap<String, Value>,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    let assets = member_assets_with(
        feed,
        "shape_engines",
        Some(crate::component_engine::SHAPE_Q4_LITE_NAME),
        parse_q4_lite_package_name,
        shape_variant,
        release,
        tag,
        platform,
        other_releases,
    )?;
    let mut seen = BTreeSet::new();
    for asset in &assets {
        let Some(parsed) = parse_q4_lite_package_name(&asset.name) else {
            continue;
        };
        if !seen.insert((
            parsed.version,
            parsed.platform,
            parsed.backend,
            parsed.variant,
        )) {
            return Err(format!(
                "签名 feed 的 strata-q4-lite 形状引擎条目重复：{} / The signed feed lists a strata-q4-lite shape engine twice",
                asset.name
            ));
        }
    }
    Ok(assets)
}

fn release_attached_assets(release: &Value) -> BTreeMap<&str, &Value> {
    release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| Some((item["name"].as_str()?, item)))
        .collect()
}

fn member_assets(
    feed: &Value,
    member: &str,
    parse: fn(&str) -> Option<PackageName>,
    release: &Value,
    tag: &str,
    platform: &str,
    other_releases: &BTreeMap<String, Value>,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    member_assets_with(
        feed,
        member,
        None,
        parse,
        manager_variant,
        release,
        tag,
        platform,
        other_releases,
    )
}

#[allow(clippy::too_many_arguments)]
fn member_assets_with(
    feed: &Value,
    member: &str,
    expected_shape: Option<&str>,
    parse: fn(&str) -> Option<PackageName>,
    variant_map: fn(&str, &str) -> Option<&'static str>,
    release: &Value,
    tag: &str,
    platform: &str,
    other_releases: &BTreeMap<String, Value>,
) -> Result<Vec<RuntimeReleaseAsset>, String> {
    let current_attached = release_attached_assets(release);
    let mut foreign_attached: BTreeMap<&str, BTreeMap<&str, &Value>> = BTreeMap::new();
    for (foreign_tag, foreign) in other_releases {
        if foreign_tag != tag && foreign["tag_name"].as_str() == Some(foreign_tag.as_str()) {
            foreign_attached.insert(foreign_tag.as_str(), release_attached_assets(foreign));
        }
    }
    let attached_on = |package_tag: &str| -> Option<&BTreeMap<&str, &Value>> {
        if package_tag == tag {
            Some(&current_attached)
        } else {
            foreign_attached.get(package_tag)
        }
    };
    let mut assets = Vec::new();
    for package in feed[member]["packages"].as_array().into_iter().flatten() {
        if let Some(shape) = expected_shape {
            if package["shape"].as_str() != Some(shape) {
                continue;
            }
        }
        if package["platform"].as_str() != Some(platform) {
            continue;
        }
        let Some(url) = package["url"].as_str() else {
            continue;
        };
        let Some(location) = feed_package_location(url, tag) else {
            continue;
        };
        let name = location.name.as_str();
        let Some(parsed) = parse(name) else {
            continue;
        };
        let variant = match package.get("variant") {
            None | Some(Value::Null) => "",
            Some(Value::String(s)) => s.as_str(),
            Some(_) => continue,
        };
        let (Some(version), Some(backend)) =
            (package["version"].as_str(), package["backend"].as_str())
        else {
            continue;
        };
        if package["format"].as_str() != Some("tar.gz")
            || parsed.platform != platform
            || parsed.version != version
            || parsed.backend != backend
            || parsed.variant != variant
        {
            continue;
        }
        let Some(manager) = variant_map(backend, variant) else {
            continue;
        };
        let (Some(size), Some(sha256), Some(manifest_sha256), Some(installed_bytes)) = (
            package["size"].as_u64(),
            package["sha256"].as_str(),
            package["manifest_sha256"].as_str(),
            package["installed_bytes"].as_u64(),
        ) else {
            continue;
        };
        if !(1..=MAX_PACKAGE_BYTES).contains(&size)
            || !(1..=MAX_PACKAGE_EXPANDED).contains(&installed_bytes)
            || !hex64(sha256)
            || !hex64(manifest_sha256)
        {
            continue;
        }
        let Some(item) = attached_on(&location.tag).and_then(|attached| attached.get(name)) else {
            continue;
        };
        let url = official_download_url(&location.tag, name);
        if item["browser_download_url"].as_str() != Some(url.as_str())
            || item["size"].as_u64() != Some(size)
            || item["digest"]
                .as_str()
                .and_then(|digest| digest.strip_prefix("sha256:"))
                .is_none_or(|digest| !digest.eq_ignore_ascii_case(sha256))
        {
            return Err(format!(
                "Release 资产 {name} 与签名 feed 的长度或 SHA256 不一致 / Release asset {name} disagrees with the signed feed"
            ));
        }
        assets.push(RuntimeReleaseAsset {
            name: name.into(),
            url,
            size,
            sha256: sha256.to_ascii_lowercase(),
            variant: manager.into(),
            engine_version: Some(version.into()),
            manifest_sha256: Some(manifest_sha256.to_ascii_lowercase()),
            installed_bytes: Some(installed_bytes),
            nvidia_min_driver: package["min_driver"]["nvidia"]
                .as_str()
                .filter(|v| {
                    v.len() <= 32
                        && v.split('.')
                            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                })
                .map(str::to_owned),
            archs: package["archs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|a| a.as_str().map(str::to_owned))
                .take(32)
                .collect(),
            min_runtime: package["min_runtime"]
                .as_str()
                .filter(|v| {
                    v.len() <= 32
                        && v.split('.')
                            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                })
                .map(str::to_owned),
            match_reason: None,
        });
    }
    Ok(assets)
}

/// Upstream's signing payload: sorted keys, no spaces, non-ASCII kept (Python
/// `json.dumps(sort_keys=True, separators=(",", ":"), ensure_ascii=False)`). Floats are
/// refused rather than risk a different number spelling.
pub fn canonical_json(value: &Value, out: &mut String) -> Result<(), String> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                return Err("清单含小数，无法按规范格式校验签名 / Manifest has a float".into());
            }
            out.push_str(&n.to_string());
        }
        Value::String(s) => out.push_str(&serde_json::to_string(s).map_err(|e| e.to_string())?),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                canonical_json(item, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort();
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).map_err(|e| e.to_string())?);
                out.push(':');
                canonical_json(&map[key], out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

/// Check a signed manifest's bytes against the feed and its own signature. Returns its file list.
pub fn verify_manifest_bytes(
    bytes: &[u8],
    asset: &RuntimeReleaseAsset,
    platform: &str,
) -> Result<BTreeMap<String, (String, u64)>, String> {
    // The DeepSeek package's manifest is an engine component too (id "strata-engine").
    let parsed = parse_package_name(&asset.name)
        .or_else(|| parse_dsv41_package_name(&asset.name))
        .ok_or("引擎包名称无效 / Invalid package name")?;
    verify_manifest_bytes_for(bytes, asset, platform, "strata-engine", None, &parsed)
}

/// Check a signed `strata-q4-lite` shape engine manifest against the feed and its own Ed25519
/// signature. Rejects main-engine manifests and any other shape.
pub fn verify_shape_manifest_bytes(
    bytes: &[u8],
    asset: &RuntimeReleaseAsset,
    platform: &str,
) -> Result<BTreeMap<String, (String, u64)>, String> {
    let parsed = parse_q4_lite_package_name(&asset.name)
        .ok_or("形状引擎包名称无效 / Invalid shape engine package name")?;
    verify_manifest_bytes_for(
        bytes,
        asset,
        platform,
        crate::component_engine::SHAPE_Q4_LITE_ID,
        Some(crate::component_engine::SHAPE_Q4_LITE_NAME),
        &parsed,
    )
}

fn verify_manifest_bytes_for(
    bytes: &[u8],
    asset: &RuntimeReleaseAsset,
    platform: &str,
    expected_id: &str,
    expected_shape: Option<&str>,
    parsed: &PackageName,
) -> Result<BTreeMap<String, (String, u64)>, String> {
    let expected = asset
        .manifest_sha256
        .as_deref()
        .ok_or("此引擎包没有签名清单信息 / Package has no signed manifest digest")?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES
        || !format!("{:x}", Sha256::digest(bytes)).eq_ignore_ascii_case(expected)
    {
        return Err(
            "引擎清单与签名 feed 不一致 / Engine manifest does not match the signed feed".into(),
        );
    }
    let manifest: Value = serde_json::from_slice(bytes)
        .map_err(|_| "引擎清单不是有效的 JSON / Engine manifest is not valid JSON".to_owned())?;
    let mut body = manifest.clone();
    let signature = body
        .as_object_mut()
        .and_then(|map| map.remove("signature"))
        .ok_or("引擎清单没有签名 / Engine manifest is unsigned")?;
    let mut payload = String::new();
    canonical_json(&body, &mut payload)?;
    verify_signature(&signature, payload.as_bytes(), "引擎清单")?;
    let shape_ok = match expected_shape {
        Some(shape) => {
            let name_ok = match manifest.get("name") {
                None | Some(Value::Null) => true,
                Some(v) => v.as_str() == Some(expected_id),
            };
            manifest["shape"].as_str() == Some(shape) && name_ok
        }
        None => true,
    };
    if manifest["id"].as_str() != Some(expected_id)
        || !shape_ok
        || manifest["schema_version"].as_u64() != Some(2)
        || manifest["platform"].as_str() != Some(platform)
        || manifest["version"].as_str() != asset.engine_version.as_deref()
        || manifest["backend"].as_str() != Some(parsed.backend.as_str())
        || manifest["variant"].as_str().unwrap_or("") != parsed.variant
    {
        return Err("引擎清单的平台、版本或类型与所选包不符 / Engine manifest platform, version or type differs from the package".into());
    }
    let mut files = BTreeMap::new();
    for file in manifest["files"].as_array().ok_or("引擎清单没有文件列表")? {
        let (Some(path), Some(sha256), Some(bytes)) = (
            file["path"].as_str(),
            file["sha256"].as_str(),
            file["bytes"].as_u64(),
        ) else {
            return Err("引擎清单文件项无效 / Invalid manifest file entry".into());
        };
        if !hex64(sha256)
            || path == MANIFEST_NAME
            || files
                .insert(path.to_owned(), (sha256.to_ascii_lowercase(), bytes))
                .is_some()
        {
            return Err(
                "引擎清单文件项无效或重复 / Invalid or duplicate manifest file entry".into(),
            );
        }
    }
    if files.is_empty() {
        return Err("引擎清单没有文件 / Engine manifest lists no files".into());
    }
    Ok(files)
}

/// After a safe extraction: the manifest is genuine and the extracted set is exactly its files.
pub fn verify_extracted(
    root: &Path,
    extracted: &[String],
    asset: &RuntimeReleaseAsset,
    platform: &str,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    verify_extracted_with(
        root,
        extracted,
        asset,
        platform,
        check,
        verify_manifest_bytes,
    )
}

/// After a safe extraction of a `strata-q4-lite` shape engine: verifies the shape manifest
/// (`id == "strata-q4-lite"`, `shape == "q4_lite"`) and every extracted file's SHA-256.
pub fn verify_shape_extracted(
    root: &Path,
    extracted: &[String],
    asset: &RuntimeReleaseAsset,
    platform: &str,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    verify_extracted_with(
        root,
        extracted,
        asset,
        platform,
        check,
        verify_shape_manifest_bytes,
    )
}

/// Parsed signed manifest: relative path -> (sha256, size in bytes).
type ManifestFiles = BTreeMap<String, (String, u64)>;
/// Signature of a `engine-component.json` verifier.
type ManifestVerifier = fn(&[u8], &RuntimeReleaseAsset, &str) -> Result<ManifestFiles, String>;

fn verify_extracted_with(
    root: &Path,
    extracted: &[String],
    asset: &RuntimeReleaseAsset,
    platform: &str,
    check: &dyn Fn() -> Result<(), String>,
    verify_manifest: ManifestVerifier,
) -> Result<(), String> {
    let mut manifest = Vec::new();
    File::open(root.join(MANIFEST_NAME))
        .map_err(|_| {
            "引擎包缺少签名清单 engine-component.json / Engine package has no engine-component.json"
                .to_owned()
        })?
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut manifest)
        .map_err(|e| e.to_string())?;
    let files = verify_manifest(&manifest, asset, platform)?;
    let present: BTreeSet<&str> = extracted
        .iter()
        .map(String::as_str)
        .filter(|name| *name != MANIFEST_NAME)
        .collect();
    let listed: BTreeSet<&str> = files.keys().map(String::as_str).collect();
    if present != listed {
        let extra: Vec<_> = present.difference(&listed).take(3).collect();
        let missing: Vec<_> = listed.difference(&present).take(3).collect();
        return Err(format!(
            "引擎包文件与签名清单不一致（多出 {extra:?}，缺少 {missing:?}）/ Package files differ from the signed manifest"
        ));
    }
    for (path, (sha256, bytes)) in &files {
        check()?;
        let mut file = File::open(root.join(path)).map_err(|e| e.to_string())?;
        let mut digest = Sha256::new();
        let mut buffer = vec![0u8; 1024 * 1024];
        let mut total = 0u64;
        loop {
            let count = file.read(&mut buffer).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            total += count as u64;
            digest.update(&buffer[..count]);
        }
        if total != *bytes || format!("{:x}", digest.finalize()) != *sha256 {
            return Err(format!(
                "引擎文件 {path} 与签名清单不一致 / Engine file {path} differs from the signed manifest"
            ));
        }
    }
    Ok(())
}

/// `BUILD.json` key that keeps the package's own `source` after [`mark_hip_engine_for_setup`].
pub const ORIGINAL_SOURCE_KEY: &str = "strata_manager_original_source";

/// Upstream `setup.py` (0.2.x, Windows) only reuses a HIP engine in `engine/` whose
/// `BUILD.json` says `"source": "prebuilt"`; otherwise it downloads the retired
/// `strata-windows-x64-hip.zip` and fails with HTTP 404. The official 0.2+ HIP packages
/// Manager installs say `"source": "f-021-rel"` (#103). For an untouched official
/// Windows HIP package (signed manifest verified, `BUILD.json` equal to its listed
/// digest) this sets `source` to `prebuilt` and keeps the original value under
/// [`ORIGINAL_SOURCE_KEY`]. Anything else is left alone. Returns whether it wrote.
pub fn mark_hip_engine_for_setup(engine: &Path) -> Result<bool, String> {
    let build_path = engine.join("BUILD.json");
    let Ok(build_bytes) = std::fs::read(&build_path) else {
        return Ok(false);
    };
    if build_bytes.len() > 64 * 1024 {
        return Ok(false);
    }
    let Ok(Value::Object(mut build)) = serde_json::from_slice::<Value>(&build_bytes) else {
        return Ok(false);
    };
    let source = build
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if build.get("backend").and_then(Value::as_str) != Some("hip")
        || source == "prebuilt"
        || source.starts_with("local")
        || build.contains_key(ORIGINAL_SOURCE_KEY)
    {
        return Ok(false);
    }
    let mut manifest = Vec::new();
    match File::open(engine.join(MANIFEST_NAME)) {
        Ok(file) => {
            file.take(MAX_MANIFEST_BYTES + 1)
                .read_to_end(&mut manifest)
                .map_err(|e| e.to_string())?;
        }
        Err(_) => return Ok(false),
    }
    if manifest.len() as u64 > MAX_MANIFEST_BYTES {
        return Ok(false);
    }
    let Ok(manifest) = serde_json::from_slice::<Value>(&manifest) else {
        return Ok(false);
    };
    if manifest["id"].as_str() != Some("strata-engine")
        || manifest["platform"].as_str() != Some("windows-x86_64")
        || manifest["backend"].as_str() != Some("hip")
    {
        return Ok(false);
    }
    let mut body = manifest.clone();
    let Some(signature) = body.as_object_mut().and_then(|map| map.remove("signature")) else {
        return Ok(false);
    };
    let mut payload = String::new();
    canonical_json(&body, &mut payload)?;
    if verify_signature(&signature, payload.as_bytes(), "引擎清单").is_err() {
        return Ok(false);
    }
    let listed = manifest["files"].as_array().and_then(|files| {
        files
            .iter()
            .find(|file| file["path"].as_str() == Some("BUILD.json"))
    });
    let digest = format!("{:x}", Sha256::digest(&build_bytes));
    if !listed.is_some_and(|file| {
        file["sha256"]
            .as_str()
            .is_some_and(|sha| sha.eq_ignore_ascii_case(&digest))
            && file["bytes"].as_u64() == Some(build_bytes.len() as u64)
    }) {
        return Ok(false);
    }
    build.insert(ORIGINAL_SOURCE_KEY.into(), Value::String(source));
    build.insert("source".into(), Value::String("prebuilt".into()));
    let text = serde_json::to_vec_pretty(&Value::Object(build)).map_err(|e| e.to_string())?;
    let temporary = engine.join("BUILD.json.strata-manager.tmp");
    std::fs::write(&temporary, text).map_err(|e| e.to_string())?;
    if let Err(error) = std::fs::rename(&temporary, &build_path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error.to_string());
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const FEED: &[u8] = include_bytes!("fixtures/strata-feed.json");
    const FEED_SIG: &[u8] = include_bytes!("fixtures/strata-feed.json.sig");
    const RELEASE: &str = include_str!("fixtures/release-v0.2.0-beta.json");
    const CUDA13_MANIFEST: &[u8] = include_bytes!("fixtures/manifest-windows-cuda13.json");
    const NOW: u64 = 1_792_400_000_000;
    /// The real v0.2.1 Windows HIP RX 9070 package: its signed manifest and `BUILD.json` (#103).
    const HIP_MANIFEST: &[u8] = include_bytes!("fixtures/manifest-windows-hip-rx9070.json");
    const HIP_BUILD: &[u8] = include_bytes!("fixtures/build-windows-hip-rx9070.json");

    #[test]
    fn official_windows_hip_engine_is_marked_prebuilt_for_setup_once() {
        let temp = tempfile::tempdir().unwrap();
        let engine = temp.path();
        std::fs::write(engine.join(MANIFEST_NAME), HIP_MANIFEST).unwrap();
        std::fs::write(engine.join("BUILD.json"), HIP_BUILD).unwrap();
        assert!(mark_hip_engine_for_setup(engine).unwrap());
        let build: Value =
            serde_json::from_slice(&std::fs::read(engine.join("BUILD.json")).unwrap()).unwrap();
        assert_eq!(build["source"], "prebuilt");
        assert_eq!(build[ORIGINAL_SOURCE_KEY], "f-021-rel");
        // Everything setup.py checks besides `source` is unchanged.
        let original: Value = serde_json::from_slice(HIP_BUILD).unwrap();
        for key in [
            "backend",
            "version",
            "archs",
            "lib_dirs",
            "vision_gpu",
            "commit",
        ] {
            assert_eq!(build[key], original[key], "{key}");
        }
        // Already marked: nothing more to write.
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
        assert!(!engine.join("BUILD.json.strata-manager.tmp").exists());
    }

    #[test]
    fn hip_marking_leaves_other_engines_alone() {
        let temp = tempfile::tempdir().unwrap();
        let engine = temp.path();
        // No engine at all.
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
        // A BUILD.json edited by hand no longer matches the signed digest.
        std::fs::write(engine.join(MANIFEST_NAME), HIP_MANIFEST).unwrap();
        let edited = String::from_utf8(HIP_BUILD.to_vec())
            .unwrap()
            .replace("gfx1200", "gfx1100");
        std::fs::write(engine.join("BUILD.json"), &edited).unwrap();
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
        assert_eq!(
            std::fs::read_to_string(engine.join("BUILD.json")).unwrap(),
            edited
        );
        // A tampered manifest fails its signature.
        std::fs::write(engine.join("BUILD.json"), HIP_BUILD).unwrap();
        let tampered = String::from_utf8(HIP_MANIFEST.to_vec())
            .unwrap()
            .replace("gfx1201", "gfx1100");
        std::fs::write(engine.join(MANIFEST_NAME), tampered).unwrap();
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
        // A CUDA package and a local HIP build are not touched.
        std::fs::write(engine.join(MANIFEST_NAME), CUDA13_MANIFEST).unwrap();
        std::fs::write(
            engine.join("BUILD.json"),
            br#"{"version":"0.1.45.3","cuda":"13.0"}"#,
        )
        .unwrap();
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
        std::fs::write(
            engine.join("BUILD.json"),
            br#"{"source":"local-hip","backend":"hip","version":"0.1.46"}"#,
        )
        .unwrap();
        assert!(!mark_hip_engine_for_setup(engine).unwrap());
    }

    #[test]
    fn package_names_parse_exactly_and_map_to_manager_variants() {
        let cases = [
            (
                "strata-engine-0.1.45.3-windows-x86_64-cuda-cuda13.tar.gz",
                Some("cuda13"),
            ),
            (
                "strata-engine-0.1.45.3-windows-x86_64-cuda-cuda12.tar.gz",
                Some("cuda12"),
            ),
            (
                "strata-engine-0.1.45.3-windows-x86_64-hip-rx9070.tar.gz",
                Some("hip"),
            ),
            (
                "strata-engine-0.1.45.3-windows-x86_64-hip-rdna3.tar.gz",
                Some("hip-rdna3"),
            ),
            (
                "strata-engine-0.1.45.3-linux-x86_64-hip-halo.tar.gz",
                Some("hip-halo"),
            ),
            (
                "strata-engine-0.1.45.3-linux-x86_64-hip-rx7900.tar.gz",
                Some("hip-rx7900"),
            ),
            (
                "strata-engine-0.1.45.3-linux-x86_64-hip-rx9070.tar.gz",
                Some("hip"),
            ),
            (
                "strata-engine-0.1.45.3-linux-x86_64-cuda-cuda13.tar.gz",
                Some("cuda13"),
            ),
            (
                "strata-engine-0.1.45.3-linux-x86_64-cuda-cuda12.tar.gz",
                Some("cuda12"),
            ),
            // Linux has no RDNA3 bundle and Windows no separate Halo package.
            ("strata-engine-0.1.45.3-linux-x86_64-hip-rdna3.tar.gz", None),
            (
                "strata-engine-0.1.45.3-windows-x86_64-hip-halo.tar.gz",
                None,
            ),
            ("strata-engine-0.1.45.3-macos-arm64-metal.tar.gz", None),
            ("strata-windows-x64.zip", Some("cuda13")),
            ("strata-windows-x64-hip.zip", Some("hip")),
            (
                "strata-engine-0.1.45.3-windows-x86_64-cuda-cuda13.zip",
                None,
            ),
            ("strata-engine-x-windows-x86_64-cuda-cuda13.tar.gz", None),
            (
                "strata-engine-0.1.45.3-windows-x86_64-cuda-../x.tar.gz",
                None,
            ),
            ("strata-control-0.1.45.3-windows-x86_64.zip", None),
        ];
        for (name, expected) in cases {
            assert_eq!(installable_variant(name), expected, "{name}");
        }
        let halo =
            parse_package_name("strata-engine-0.1.45.3-linux-x86_64-hip-halo.tar.gz").unwrap();
        assert_eq!(
            (halo.platform, halo.backend.as_str(), halo.variant.as_str()),
            ("linux-x86_64", "hip", "halo")
        );
        let metal = parse_package_name("strata-engine-0.1.45.3-macos-arm64-metal.tar.gz").unwrap();
        assert_eq!(
            manager_variant(&metal.backend, &metal.variant),
            Some("metal")
        );
    }

    #[test]
    fn versions_accept_semver_prerelease_and_order_it_before_the_release() {
        assert!(
            valid_version("0.2.0-beta")
                && valid_version("v0.1.45.3")
                && valid_version("0.2.0-rc.1")
        );
        for bad in ["", "0.2.0-", "0..1", "0.2.0-beta!", "x.1", "0.2.0-be ta"] {
            assert!(!valid_version(bad), "{bad}");
        }
        assert!(version_key("0.2.0-beta") > version_key("0.1.45.3"));
        assert!(version_key("0.2.0") > version_key("0.2.0-beta"));
        assert!(version_key("0.2.0-rc") > version_key("0.2.0-beta"));
    }

    #[test]
    fn the_real_0_2_0_feed_verifies_and_lists_four_windows_packages() {
        let feed = verify_feed(FEED, FEED_SIG, None, NOW).unwrap();
        let release: Value = serde_json::from_str(RELEASE).unwrap();
        let assets = feed_assets(&feed, &release, "v0.2.0-beta", "windows-x86_64").unwrap();
        let variants: Vec<_> = assets.iter().map(|a| a.variant.as_str()).collect();
        assert_eq!(variants, ["cuda12", "cuda13", "hip-rdna3", "hip"]);
        for asset in &assets {
            assert_eq!(asset.engine_version.as_deref(), Some("0.1.45.3"));
            assert!(asset.url.starts_with("https://github.com/Niko1221/Strata/releases/download/v0.2.0-beta/strata-engine-0.1.45.3-windows-x86_64-"));
            assert!(installable_variant(&asset.name).is_some());
        }
        let linux = feed_assets(&feed, &release, "v0.2.0-beta", "linux-x86_64").unwrap();
        let variants: Vec<_> = linux.iter().map(|a| a.variant.as_str()).collect();
        assert_eq!(
            variants,
            ["cuda12", "cuda13", "hip-halo", "hip-rx7900", "hip"]
        );
        for asset in &linux {
            assert_eq!(asset_platform(&asset.name), Some("linux-x86_64"));
            assert_eq!(
                installable_variant(&asset.name),
                Some(asset.variant.as_str())
            );
        }
        let driver = |v: &str| {
            linux
                .iter()
                .find(|a| a.variant == v)
                .unwrap()
                .nvidia_min_driver
                .clone()
        };
        assert_eq!(driver("cuda13").as_deref(), Some("580.65"));
        assert_eq!(driver("cuda12").as_deref(), Some("575.51"));
        assert_eq!(driver("hip-halo"), None);
        assert_eq!(
            release_install_platform("linux", "x86_64"),
            Some("linux-x86_64")
        );
        assert_eq!(release_install_platform("macos", "aarch64"), None);
        assert_eq!(release_install_platform("linux", "aarch64"), None);
        assert_eq!(
            asset_platform("strata-windows-x64.zip"),
            Some("windows-x86_64")
        );
    }

    const FEED_026: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.6.json");
    const FEED_026_SIG: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.6.json.sig");
    const RELEASE_026: &str = include_str!("fixtures/release-v0.2.6.json");
    /// The real v0.2.6 Windows DeepSeek-V4.1 engine package's signed manifest.
    const DSV41_WINDOWS_MANIFEST: &[u8] =
        include_bytes!("fixtures/manifest-dsv41-windows-cuda13.json");
    const NOW_026: u64 = 1_793_000_000_000;

    #[test]
    fn the_real_0_2_6_feed_lists_dsv41_engines_apart_from_the_strata_engine() {
        let feed = verify_feed(FEED_026, FEED_026_SIG, None, NOW_026).unwrap();
        let release: Value = serde_json::from_str(RELEASE_026).unwrap();
        let windows = dsv41_feed_assets(&feed, &release, "v0.2.6", "windows-x86_64").unwrap();
        assert_eq!(windows.len(), 1);
        let asset = &windows[0];
        assert_eq!(
            asset.name,
            "strata-dsv41-0.1.51-windows-x86_64-cuda-cuda13.tar.gz"
        );
        assert_eq!(asset.variant, "cuda13");
        assert_eq!(asset.engine_version.as_deref(), Some("0.1.51"));
        assert_eq!(asset.size, 417_419_650);
        assert_eq!(asset.installed_bytes, Some(598_115_318));
        assert!(asset.url.starts_with("https://github.com/"));
        assert!(asset
            .url
            .ends_with("/v0.2.6/strata-dsv41-0.1.51-windows-x86_64-cuda-cuda13.tar.gz"));
        let linux = dsv41_feed_assets(&feed, &release, "v0.2.6", "linux-x86_64").unwrap();
        let mut names: Vec<_> = linux.iter().map(|a| (a.variant.as_str(), a.size)).collect();
        names.sort();
        assert_eq!(names, [("cuda13", 439_928_756), ("hip", 362_682_652)]);
        let hip = linux.iter().find(|a| a.variant == "hip").unwrap();
        assert_eq!(hip.archs, ["gfx1200", "gfx1201"]);
        let cuda = linux.iter().find(|a| a.variant == "cuda13").unwrap();
        assert_eq!(cuda.nvidia_min_driver.as_deref(), Some("580.65"));
        // The Strata engine list never contains a DeepSeek package, and is unchanged by it.
        for platform in ["windows-x86_64", "linux-x86_64"] {
            let engines = feed_assets(&feed, &release, "v0.2.6", platform).unwrap();
            assert!(!engines.is_empty());
            assert!(engines
                .iter()
                .all(|a| a.name.starts_with(ENGINE_PACKAGE_PREFIX)));
            assert!(engines
                .iter()
                .all(|a| installable_variant(&a.name).is_some()));
        }
        assert!(installable_variant(&asset.name).is_none());
        assert!(!is_installable_asset_name(&asset.name));
        // The real signed manifest verifies for its package (and only for it).
        let files = verify_manifest_bytes(DSV41_WINDOWS_MANIFEST, asset, "windows-x86_64").unwrap();
        assert!(files.contains_key("strata-dsv41.exe"));
        assert!(verify_manifest_bytes(DSV41_WINDOWS_MANIFEST, asset, "linux-x86_64").is_err());
        assert!(verify_manifest_bytes(DSV41_WINDOWS_MANIFEST, cuda, "linux-x86_64").is_err());
    }

    const FEED_027: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.7.json");
    const FEED_027_SIG: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.7.json.sig");
    const RELEASE_027: &str = include_str!("fixtures/release-v0.2.7.json");
    /// The real v0.2.7 Windows DeepSeek-V4.1 engine package for Ryzen AI Max (hip rdna3, gfx1151).
    const DSV41_WINDOWS_RDNA3_MANIFEST: &[u8] =
        include_bytes!("fixtures/manifest-dsv41-windows-hip-rdna3.json");
    const NOW_027: u64 = 1_793_200_000_000;

    #[test]
    fn the_real_0_2_7_feed_adds_the_windows_strix_halo_dsv41_engine() {
        let feed = verify_feed(FEED_027, FEED_027_SIG, None, NOW_027).unwrap();
        let release: Value = serde_json::from_str(RELEASE_027).unwrap();
        let windows = dsv41_feed_assets(&feed, &release, "v0.2.7", "windows-x86_64").unwrap();
        let mut names: Vec<_> = windows.iter().map(|a| a.name.as_str()).collect();
        names.sort();
        assert_eq!(
            names,
            [
                "strata-dsv41-0.1.52-windows-x86_64-cuda-cuda13.tar.gz",
                "strata-dsv41-0.1.52-windows-x86_64-hip-rdna3.tar.gz"
            ]
        );
        let halo = windows.iter().find(|a| a.variant == "hip-rdna3").unwrap();
        assert_eq!(halo.archs, ["gfx1151"]);
        assert_eq!(halo.engine_version.as_deref(), Some("0.1.52"));
        assert_eq!(halo.size, 136_927_478);
        assert_eq!(halo.installed_bytes, Some(399_693_137));
        assert!(halo.nvidia_min_driver.is_none());
        assert!(halo
            .url
            .ends_with("/v0.2.7/strata-dsv41-0.1.52-windows-x86_64-hip-rdna3.tar.gz"));
        // Its real signed manifest verifies for it, carries the ROCm runtime and is never an engine asset.
        let files =
            verify_manifest_bytes(DSV41_WINDOWS_RDNA3_MANIFEST, halo, "windows-x86_64").unwrap();
        assert!(files.contains_key("strata-dsv41.exe"));
        assert!(files.contains_key("rocm/bin/hipblas.dll"));
        assert!(verify_manifest_bytes(DSV41_WINDOWS_RDNA3_MANIFEST, halo, "linux-x86_64").is_err());
        let cuda = windows.iter().find(|a| a.variant == "cuda13").unwrap();
        assert!(
            verify_manifest_bytes(DSV41_WINDOWS_RDNA3_MANIFEST, cuda, "windows-x86_64").is_err()
        );
        assert!(installable_variant(&halo.name).is_none());
        // Linux keeps its two DeepSeek packages, now 0.1.52.
        let linux = dsv41_feed_assets(&feed, &release, "v0.2.7", "linux-x86_64").unwrap();
        let mut linux: Vec<_> = linux.iter().map(|a| a.name.as_str()).collect();
        linux.sort();
        assert_eq!(
            linux,
            [
                "strata-dsv41-0.1.52-linux-x86_64-cuda-cuda13.tar.gz",
                "strata-dsv41-0.1.52-linux-x86_64-hip-rx9070.tar.gz"
            ]
        );
        // The Strata engine 0.1.52 packages are read as before (the same backends as 0.2.6), with
        // no DeepSeek package among them.
        for (platform, installable) in [("windows-x86_64", 5), ("linux-x86_64", 6)] {
            let engines = feed_assets(&feed, &release, "v0.2.7", platform).unwrap();
            assert!(engines
                .iter()
                .all(|a| a.name.starts_with(ENGINE_PACKAGE_PREFIX)
                    && a.engine_version.as_deref() == Some("0.1.52")));
            let count = engines
                .iter()
                .filter(|a| installable_variant(&a.name).is_some())
                .count();
            assert_eq!(count, installable, "{platform}");
        }
    }

    #[test]
    fn dsv41_member_is_filtered_and_duplicates_are_refused() {
        let feed = verify_feed(FEED_026, FEED_026_SIG, None, NOW_026).unwrap();
        let release: Value = serde_json::from_str(RELEASE_026).unwrap();
        // Unsupported combinations are dropped (not errors).
        assert!(dsv41_supported("windows-x86_64", "cuda", "cuda13"));
        assert!(dsv41_supported("linux-x86_64", "hip", "rx9070"));
        assert!(!dsv41_supported("windows-x86_64", "hip", "rx9070"));
        assert!(dsv41_supported("windows-x86_64", "hip", "rdna3"));
        assert!(!dsv41_supported("linux-x86_64", "hip", "rdna3"));
        assert!(!dsv41_supported("linux-x86_64", "cuda", "cuda12"));
        // A member absent from an older feed is simply empty.
        let mut older = feed.clone();
        older.as_object_mut().unwrap().remove("dsv41");
        assert!(
            dsv41_feed_assets(&older, &release, "v0.2.6", "linux-x86_64")
                .unwrap()
                .is_empty()
        );
        // The same package listed twice makes the member ambiguous.
        let mut twice = feed.clone();
        let packages = twice["dsv41"]["packages"].as_array_mut().unwrap();
        let first = packages
            .iter()
            .find(|p| p["platform"] == "windows-x86_64")
            .unwrap()
            .clone();
        packages.push(first);
        assert!(
            dsv41_feed_assets(&twice, &release, "v0.2.6", "windows-x86_64")
                .unwrap_err()
                .contains("重复")
        );
        // A dsv41 name placed in the engine member is never an engine asset.
        let mut misplaced = feed.clone();
        let package = misplaced["dsv41"]["packages"][0].clone();
        misplaced["engine"]["packages"]
            .as_array_mut()
            .unwrap()
            .push(package);
        for platform in ["windows-x86_64", "linux-x86_64"] {
            assert!(feed_assets(&misplaced, &release, "v0.2.6", platform)
                .unwrap()
                .iter()
                .all(|a| a.name.starts_with(ENGINE_PACKAGE_PREFIX)));
        }
        assert!(parse_package_name("strata-dsv41-0.1.51-linux-x86_64-hip-rx9070.tar.gz").is_none());
        assert!(
            parse_dsv41_package_name("strata-engine-0.1.51-linux-x86_64-hip-rx9070.tar.gz")
                .is_none()
        );
    }

    #[test]
    fn tampered_replayed_or_expired_feeds_fail_closed() {
        let mut tampered = FEED.to_vec();
        let at = tampered.iter().position(|b| *b == b'1').unwrap();
        tampered[at] = b'2';
        assert!(verify_feed(&tampered, FEED_SIG, None, NOW)
            .unwrap_err()
            .contains("签名校验失败"));
        assert!(verify_feed(FEED, FEED_SIG, Some(102), NOW)
            .unwrap_err()
            .contains("序号"));
        assert!(verify_feed(FEED, FEED_SIG, Some(101), NOW).is_ok());
        let wrong_key = br#"{"alg":"ed25519","key_id":"0000000000000000","value":"AA=="}"#;
        assert!(verify_feed(FEED, wrong_key, None, NOW)
            .unwrap_err()
            .contains("未受信任"));
        assert_eq!(parse_utc("1970-01-02T00:00:00Z"), Some(86_400_000));
        assert_eq!(
            parse_utc("2026-10-19T17:00:56.123Z"),
            Some(1_792_429_256_000)
        );
        assert_eq!(parse_utc("2026-10-19 17:00:56"), None);
    }

    #[test]
    fn release_assets_must_agree_with_the_signed_feed() {
        let feed = verify_feed(FEED, FEED_SIG, None, NOW).unwrap();
        let mut release: Value = serde_json::from_str(RELEASE).unwrap();
        for item in release["assets"].as_array_mut().unwrap() {
            if item["name"] == "strata-engine-0.1.45.3-windows-x86_64-cuda-cuda13.tar.gz" {
                item["size"] = json!(1);
            }
        }
        assert!(
            feed_assets(&feed, &release, "v0.2.0-beta", "windows-x86_64")
                .unwrap_err()
                .contains("不一致")
        );
        // A package the release does not actually carry is not offered.
        let mut release: Value = serde_json::from_str(RELEASE).unwrap();
        release["assets"]
            .as_array_mut()
            .unwrap()
            .retain(|a| a["name"] != "strata-engine-0.1.45.3-windows-x86_64-hip-rdna3.tar.gz");
        let assets = feed_assets(&feed, &release, "v0.2.0-beta", "windows-x86_64").unwrap();
        assert!(assets.iter().all(|a| a.variant != "hip-rdna3"));
    }

    fn cuda13_asset() -> RuntimeReleaseAsset {
        let feed = verify_feed(FEED, FEED_SIG, None, NOW).unwrap();
        let release: Value = serde_json::from_str(RELEASE).unwrap();
        feed_assets(&feed, &release, "v0.2.0-beta", "windows-x86_64")
            .unwrap()
            .into_iter()
            .find(|a| a.variant == "cuda13")
            .unwrap()
    }

    #[test]
    fn the_real_engine_manifest_signature_matches_upstream_canonical_json() {
        let files =
            verify_manifest_bytes(CUDA13_MANIFEST, &cuda13_asset(), "windows-x86_64").unwrap();
        assert_eq!(files.len(), 6);
        assert!(files.contains_key("strata.exe") && files.contains_key("cublasLt64_13.dll"));
        assert!(verify_manifest_bytes(CUDA13_MANIFEST, &cuda13_asset(), "linux-x86_64").is_err());
        // Re-serialised bytes no longer match the digest the feed signed.
        let reformatted =
            serde_json::to_vec(&serde_json::from_slice::<Value>(CUDA13_MANIFEST).unwrap()).unwrap();
        assert!(verify_manifest_bytes(&reformatted, &cuda13_asset(), "windows-x86_64").is_err());
    }

    #[test]
    fn a_forged_manifest_with_the_right_digest_slot_is_still_rejected() {
        let mut manifest: Value = serde_json::from_slice(CUDA13_MANIFEST).unwrap();
        manifest["files"][0]["sha256"] = json!("0".repeat(64));
        let bytes = serde_json::to_vec(&manifest).unwrap();
        let mut asset = cuda13_asset();
        asset.manifest_sha256 = Some(format!("{:x}", Sha256::digest(&bytes)));
        assert!(verify_manifest_bytes(&bytes, &asset, "windows-x86_64")
            .unwrap_err()
            .contains("签名校验失败"));
    }

    #[test]
    fn canonical_json_matches_python_for_unicode_and_escapes() {
        let mut out = String::new();
        canonical_json(
            &json!({"b": [1, "é\n\"x\""], "a": {"z": null, "y": true}}),
            &mut out,
        )
        .unwrap();
        assert_eq!(
            out,
            "{\"a\":{\"y\":true,\"z\":null},\"b\":[1,\"é\\n\\\"x\\\"\"]}"
        );
        assert!(canonical_json(&json!({"a": 1.5}), &mut String::new()).is_err());
    }

    #[test]
    fn extracted_files_must_equal_the_manifest() {
        let temp = tempfile::tempdir().unwrap();
        let asset = cuda13_asset();
        std::fs::write(temp.path().join(MANIFEST_NAME), CUDA13_MANIFEST).unwrap();
        let none = || Ok(());
        let error = verify_extracted(
            temp.path(),
            &[MANIFEST_NAME.into(), "strata.exe".into()],
            &asset,
            "windows-x86_64",
            &none,
        )
        .unwrap_err();
        assert!(error.contains("不一致"), "{error}");
    }

    const FEED_0214: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.14.json");
    const FEED_0214_SIG: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.14.json.sig");
    const RELEASE_0214: &str = include_str!("fixtures/release-v0.2.14.json");
    const FEED_0215: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.15.json");
    const FEED_0215_SIG: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.15.json.sig");
    const RELEASE_0215: &str = include_str!("fixtures/release-v0.2.15.json");
    const RELEASE_0213: &str = include_str!("fixtures/release-v0.2.13.json");
    const NOW_0215: u64 = 1_794_800_000_000;

    fn releases_0214_and_0213() -> BTreeMap<String, Value> {
        BTreeMap::from([
            (
                "v0.2.14".into(),
                serde_json::from_str(RELEASE_0214).unwrap(),
            ),
            (
                "v0.2.13".into(),
                serde_json::from_str(RELEASE_0213).unwrap(),
            ),
        ])
    }

    #[test]
    fn official_download_urls_are_restricted_to_the_strata_release_path() {
        let ok = "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz";
        let parsed = parse_official_download_url(ok).unwrap();
        assert_eq!(parsed.tag, "v0.2.14");
        assert_eq!(
            parsed.name,
            "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz"
        );
        assert!(is_official_download_url(
            ok,
            "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz"
        ));
        assert!(!is_official_download_url(
            ok,
            "strata-engine-0.1.60-linux-x86_64-cuda-cuda13.tar.gz"
        ));
        let relative = "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz";
        assert_eq!(
            feed_package_location(relative, "v0.2.14").unwrap(),
            OfficialDownload {
                tag: "v0.2.14".into(),
                name: relative.into(),
            }
        );
        let rejected = [
            "http://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com.evil.example/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com/evil/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com/Niko1221/Strata/archive/refs/tags/v0.2.14.tar.gz",
            "https://user:pass@github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz?token=1",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz#x",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/../v0.2.15/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz%2f..%2fpasswd",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/%2e%2e/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com:443/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-control-0.1.61-windows-x86_64.zip",
            "../strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz/../x",
        ];
        for url in rejected {
            assert!(
                feed_package_location(url, "v0.2.15").is_none(),
                "accepted unsafe url: {url}"
            );
        }
    }

    #[test]
    fn cached_official_asset_urls_allow_cross_release_component_packages_only() {
        let engine = "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz";
        let engine_name = "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz";
        assert!(is_reusable_official_asset_url(
            engine,
            engine_name,
            "0.2.15"
        ));
        assert!(is_reusable_official_asset_url(
            engine,
            engine_name,
            "0.2.14"
        ));
        assert!(!is_reusable_official_asset_url(
            engine,
            "strata-engine-0.1.60-linux-x86_64-cuda-cuda13.tar.gz",
            "0.2.15"
        ));
        assert!(!is_reusable_official_asset_url(
            "https://example.org/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            engine_name,
            "0.2.15"
        ));
        assert!(!is_reusable_official_asset_url(
            "https://github.com/evil/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz",
            engine_name,
            "0.2.15"
        ));

        let zip =
            "https://github.com/Niko1221/Strata/releases/download/v0.1.42/strata-windows-x64.zip";
        let zip_name = "strata-windows-x64.zip";
        assert!(is_reusable_official_asset_url(zip, zip_name, "0.1.42"));
        assert!(!is_reusable_official_asset_url(
            zip,
            zip_name,
            "0.1.42-preview"
        ));
        assert!(!is_reusable_official_asset_url(
            "https://github.com/Niko1221/Strata/releases/download/v0.1.41/strata-windows-x64.zip",
            zip_name,
            "0.1.42"
        ));
    }

    #[test]
    fn the_real_0_2_14_relative_feed_still_lists_windows_and_linux_engines() {
        let feed = verify_feed(FEED_0214, FEED_0214_SIG, None, NOW_0215).unwrap();
        assert_eq!(feed["sequence"].as_u64(), Some(126));
        let release: Value = serde_json::from_str(RELEASE_0214).unwrap();
        let windows = feed_assets(&feed, &release, "v0.2.14", "windows-x86_64").unwrap();
        let linux = feed_assets(&feed, &release, "v0.2.14", "linux-x86_64").unwrap();
        assert_eq!(windows.len(), 5);
        assert_eq!(linux.len(), 6);
        assert!(windows.iter().all(|asset| {
            asset.engine_version.as_deref() == Some("0.1.60")
                && asset.url.starts_with(
                    "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-windows-x86_64-",
                )
        }));
        assert!(linux.iter().all(|asset| {
            asset.engine_version.as_deref() == Some("0.1.60")
                && asset
                    .url
                    .starts_with("https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-linux-x86_64-")
        }));
        // SYCL stays listed in the feed as an absolute v0.2.13 URL; Manager still has no SYCL variant.
        let sycl = feed["engine"]["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|package| package["backend"] == "sycl")
            .unwrap();
        assert!(sycl["url"]
            .as_str()
            .unwrap()
            .starts_with("https://github.com/Niko1221/Strata/releases/download/v0.2.13/"));
        assert!(manager_variant("sycl", "").is_none());
        assert!(linux.iter().all(|asset| asset.variant != "sycl"));
    }

    #[test]
    fn the_real_0_2_15_feed_resolves_cross_release_engine_and_dsv41_packages() {
        let feed = verify_feed(FEED_0215, FEED_0215_SIG, None, NOW_0215).unwrap();
        assert_eq!(feed["schema_version"].as_u64(), Some(1));
        assert_eq!(feed["feed"].as_str(), Some("strata-updates"));
        assert_eq!(feed["channel"].as_str(), Some("stable"));
        assert_eq!(feed["sequence"].as_u64(), Some(127));
        let release: Value = serde_json::from_str(RELEASE_0215).unwrap();
        let others = releases_0214_and_0213();
        assert_eq!(
            foreign_feed_tags(&feed, "v0.2.15").unwrap(),
            ["v0.2.13", "v0.2.14"]
        );
        // Without the older release metadata, names parse but the files are not on v0.2.15.
        assert!(feed_assets(&feed, &release, "v0.2.15", "windows-x86_64")
            .unwrap()
            .is_empty());
        let windows =
            feed_assets_from(&feed, &release, "v0.2.15", "windows-x86_64", &others).unwrap();
        let linux = feed_assets_from(&feed, &release, "v0.2.15", "linux-x86_64", &others).unwrap();
        let windows_dsv41 =
            dsv41_feed_assets_from(&feed, &release, "v0.2.15", "windows-x86_64", &others).unwrap();
        let linux_dsv41 =
            dsv41_feed_assets_from(&feed, &release, "v0.2.15", "linux-x86_64", &others).unwrap();
        assert_eq!(
            windows.len(),
            5,
            "{:?}",
            windows.iter().map(|a| &a.name).collect::<Vec<_>>()
        );
        assert_eq!(linux.len(), 6);
        assert_eq!(windows_dsv41.len(), 2);
        assert_eq!(linux_dsv41.len(), 2);
        for asset in windows.iter().chain(&linux) {
            assert_eq!(asset.engine_version.as_deref(), Some("0.1.60"));
            assert!(asset.url.starts_with(
                "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-"
            ));
            let package = feed["engine"]["packages"]
                .as_array()
                .unwrap()
                .iter()
                .find(|package| package["url"].as_str().is_some_and(|url| url == asset.url))
                .unwrap();
            assert_eq!(package["size"].as_u64(), Some(asset.size));
            assert_eq!(
                package["sha256"].as_str().unwrap().to_ascii_lowercase(),
                asset.sha256
            );
        }
        for asset in windows_dsv41.iter().chain(&linux_dsv41) {
            assert_eq!(asset.engine_version.as_deref(), Some("0.1.59"));
            assert!(asset.url.starts_with(
                "https://github.com/Niko1221/Strata/releases/download/v0.2.13/strata-dsv41-0.1.59-"
            ));
            let package = feed["dsv41"]["packages"]
                .as_array()
                .unwrap()
                .iter()
                .find(|package| package["url"].as_str().is_some_and(|url| url == asset.url))
                .unwrap();
            assert_eq!(package["size"].as_u64(), Some(asset.size));
            assert_eq!(
                package["sha256"].as_str().unwrap().to_ascii_lowercase(),
                asset.sha256
            );
        }
        assert!(windows.iter().any(|asset| asset.variant == "cuda13"
            && asset.name == "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz"
            && asset.size == 577_971_407));
        assert!(linux.iter().any(|asset| asset.variant == "cuda13"
            && asset.name == "strata-engine-0.1.60-linux-x86_64-cuda-cuda13.tar.gz"
            && asset.size == 672_845_287));
        // SYCL's absolute URL is accepted as a location, but Manager still has no SYCL variant.
        let sycl_url = feed["engine"]["packages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|package| package["backend"] == "sycl")
            .and_then(|package| package["url"].as_str())
            .unwrap();
        let sycl = parse_official_download_url(sycl_url).unwrap();
        assert_eq!(sycl.tag, "v0.2.13");
        assert_eq!(sycl.name, "strata-engine-0.1.59-linux-x86_64-sycl.tar.gz");
        assert!(manager_variant("sycl", "").is_none());
        assert!(linux.iter().all(|asset| !asset.name.contains("sycl")));
        // A Linux package is not offered on Windows, and the other way around.
        assert!(windows
            .iter()
            .all(|asset| asset_platform(&asset.name) == Some("windows-x86_64")));
        assert!(linux
            .iter()
            .all(|asset| asset_platform(&asset.name) == Some("linux-x86_64")));
        // macOS official Metal 0.1.60 would resolve, but Manager does not install it from the feed.
        let macos = feed_assets_from(&feed, &release, "v0.2.15", "macos-arm64", &others).unwrap();
        assert_eq!(macos.len(), 1);
        assert_eq!(
            macos[0].url,
            "https://github.com/Niko1221/Strata/releases/download/v0.2.14/strata-engine-0.1.60-macos-arm64-metal.tar.gz"
        );
        assert_eq!(release_install_platform("macos", "aarch64"), None);
    }

    #[test]
    fn a_cross_release_package_must_still_match_the_older_release_digest() {
        let feed = verify_feed(FEED_0215, FEED_0215_SIG, None, NOW_0215).unwrap();
        let release: Value = serde_json::from_str(RELEASE_0215).unwrap();
        let mut others = releases_0214_and_0213();
        for item in others.get_mut("v0.2.14").unwrap()["assets"]
            .as_array_mut()
            .unwrap()
        {
            if item["name"] == "strata-engine-0.1.60-windows-x86_64-cuda-cuda13.tar.gz" {
                item["size"] = json!(1);
            }
        }
        assert!(
            feed_assets_from(&feed, &release, "v0.2.15", "windows-x86_64", &others)
                .unwrap_err()
                .contains("不一致")
        );
    }

    /// Real upstream v0.2.29 signed feed + v0.2.29/v0.2.28 GitHub release metadata +
    /// real signed `strata-q4-lite-0.1.77-macos-arm64-metal.tar.gz` manifest.
    const FEED_0229: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.29.json");
    const FEED_0229_SIG: &[u8] = include_bytes!("fixtures/strata-feed-v0.2.29.json.sig");
    const RELEASE_0229: &str = include_str!("fixtures/release-v0.2.29.json");
    const RELEASE_0228: &str = include_str!("fixtures/release-v0.2.28.json");
    const Q4_LITE_MACOS_MANIFEST: &[u8] =
        include_bytes!("fixtures/manifest-q4-lite-macos-metal.json");
    const ENGINE_MACOS_MANIFEST: &[u8] =
        include_bytes!("fixtures/manifest-macos-arm64-metal-0.1.47.json");
    const NOW_0229: u64 = 1_796_000_000_000;

    #[test]
    fn real_v0_2_29_feed_selects_q4_lite_packages_and_rejects_other_shapes() {
        let feed = verify_feed(FEED_0229, FEED_0229_SIG, None, NOW_0229).unwrap();
        let release_29: Value = serde_json::from_str(RELEASE_0229).unwrap();
        let release_28: Value = serde_json::from_str(RELEASE_0228).unwrap();
        let mut others = BTreeMap::new();
        others.insert("v0.2.28".to_owned(), release_28);

        // Foreign tag discovery is scoped to q4_lite + platform (no hy4/ling32/inkling2 tags).
        assert_eq!(
            foreign_shape_feed_tags(&feed, "v0.2.29", "macos-arm64").unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            foreign_shape_feed_tags(&feed, "v0.2.29", "windows-x86_64").unwrap(),
            vec!["v0.2.27", "v0.2.28"]
        );
        assert_eq!(
            foreign_shape_feed_tags(&feed, "v0.2.29", "linux-x86_64").unwrap(),
            vec!["v0.2.26", "v0.2.28"]
        );

        // macOS ARM64: bare-name URL on v0.2.29 -> metal 0.1.77 only, no hy4.
        let mac = shape_engine_assets(&feed, &release_29, "v0.2.29", "macos-arm64").unwrap();
        assert_eq!(mac.len(), 1);
        assert_eq!(
            mac[0].name,
            "strata-q4-lite-0.1.77-macos-arm64-metal.tar.gz"
        );
        assert_eq!(
            mac[0].url,
            "https://github.com/Niko1221/Strata/releases/download/v0.2.29/strata-q4-lite-0.1.77-macos-arm64-metal.tar.gz"
        );
        assert_eq!(mac[0].variant, "metal");
        assert_eq!(mac[0].engine_version.as_deref(), Some("0.1.77"));

        // Windows x86_64 with v0.2.28 cross-tag release: current-tag CUDA 12/13 + SYCL port,
        // plus cross-tag v0.2.28 HIP rdna2/rdna3/rx9070. Other shapes (hy4, ling32, inkling2) excluded.
        let win =
            shape_engine_assets_from(&feed, &release_29, "v0.2.29", "windows-x86_64", &others)
                .unwrap();
        let win_variants: BTreeSet<_> = win.iter().map(|a| a.variant.as_str()).collect();
        assert_eq!(
            win_variants,
            BTreeSet::from([
                "cuda12",
                "cuda13",
                "hip",
                "hip-rdna2",
                "hip-rdna3",
                "sycl-port"
            ])
        );
        assert!(win
            .iter()
            .all(|a| a.name.starts_with(Q4_LITE_PACKAGE_PREFIX)));
        assert!(win.iter().any(|a| a.variant == "hip-rdna3"
            && a.url.contains(
                "/releases/download/v0.2.28/strata-q4-lite-0.1.76-windows-x86_64-hip-rdna3.tar.gz"
            )));

        // Linux x86_64 with v0.2.28 cross-tag release.
        let linux =
            shape_engine_assets_from(&feed, &release_29, "v0.2.29", "linux-x86_64", &others)
                .unwrap();
        let linux_variants: BTreeSet<_> = linux.iter().map(|a| a.variant.as_str()).collect();
        assert_eq!(
            linux_variants,
            BTreeSet::from([
                "cuda12",
                "cuda13",
                "hip",
                "hip-halo",
                "hip-rx6000",
                "hip-rx7900",
                "sycl-port"
            ])
        );

        // Unsupported platform returns empty cleanly.
        assert!(
            shape_engine_assets(&feed, &release_29, "v0.2.29", "freebsd-x86_64")
                .unwrap()
                .is_empty()
        );

        // Main engine / dsv41 assets never include q4_lite packages.
        let main_win = feed_assets(&feed, &release_29, "v0.2.29", "windows-x86_64").unwrap();
        assert!(main_win
            .iter()
            .all(|a| !a.name.starts_with(Q4_LITE_PACKAGE_PREFIX)));
    }

    #[test]
    fn shape_manifest_verification_accepts_real_q4_lite_and_rejects_cross_id_manifests() {
        let feed = verify_feed(FEED_0229, FEED_0229_SIG, None, NOW_0229).unwrap();
        let release_29: Value = serde_json::from_str(RELEASE_0229).unwrap();
        let mac_asset = shape_engine_assets(&feed, &release_29, "v0.2.29", "macos-arm64")
            .unwrap()
            .pop()
            .unwrap();

        // Real signed strata-q4-lite manifest verifies cleanly.
        let files =
            verify_shape_manifest_bytes(Q4_LITE_MACOS_MANIFEST, &mac_asset, "macos-arm64").unwrap();
        assert!(files.contains_key("strata"));
        assert!(files.contains_key("BUILD.json"));
        assert!(files.contains_key("metal/kernels/moe.metal"));

        // Passing a real strata-engine manifest as q4_lite MUST be rejected.
        let fake_q4_asset_with_engine_manifest = RuntimeReleaseAsset {
            name: "strata-q4-lite-0.1.47-macos-arm64-metal.tar.gz".into(),
            url: official_download_url("v0.2.2", "strata-q4-lite-0.1.47-macos-arm64-metal.tar.gz"),
            size: 5_133_090,
            sha256: "0".repeat(64),
            variant: "metal".into(),
            engine_version: Some("0.1.47".into()),
            manifest_sha256: Some(format!("{:x}", Sha256::digest(ENGINE_MACOS_MANIFEST))),
            installed_bytes: Some(16_000_000),
            ..Default::default()
        };
        assert!(verify_shape_manifest_bytes(
            ENGINE_MACOS_MANIFEST,
            &fake_q4_asset_with_engine_manifest,
            "macos-arm64"
        )
        .is_err());

        // Vice versa: passing the real strata-q4-lite manifest as a main strata-engine MUST be rejected.
        let fake_engine_asset_with_q4_manifest = RuntimeReleaseAsset {
            name: "strata-engine-0.1.77-macos-arm64-metal.tar.gz".into(),
            url: official_download_url("v0.2.29", "strata-engine-0.1.77-macos-arm64-metal.tar.gz"),
            size: mac_asset.size,
            sha256: mac_asset.sha256.clone(),
            variant: "metal".into(),
            engine_version: Some("0.1.77".into()),
            manifest_sha256: mac_asset.manifest_sha256.clone(),
            installed_bytes: mac_asset.installed_bytes,
            ..Default::default()
        };
        assert!(verify_manifest_bytes(
            Q4_LITE_MACOS_MANIFEST,
            &fake_engine_asset_with_q4_manifest,
            "macos-arm64"
        )
        .is_err());
    }
}
