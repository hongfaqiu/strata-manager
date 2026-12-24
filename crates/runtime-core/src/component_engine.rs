//! Upstream Strata 0.2+ run configs written by the desktop app or the Terminal bundle
//! (setup.py in CONTROL mode, `strata_cli/launch/adopt.py`) name their engine as
//! `"exe": "component:strata-engine"` instead of a path. `serve/server.py` then asks the
//! per-user component folder for the engine package that fits this PC when it starts
//! (`strata_control/engine_component.py::expand`). The engine never lives in the Strata
//! folder or beside the config in that layout, so joining `exe` to `cwd` always misses.
//!
//! Layout (`components_dir()`):
//! `<components>/engine/<version>-<platform>-<backend>/engine-component.json` + the entrypoint.
//!
//! Shape engine layout (upstream 0.2.27+):
//! `<components>/shapes/<shape>/engine/<version>-<platform>-<backend>[-<variant>]/engine-component.json`
//! beside the entrypoint and sibling program files, with optional rollback pin in
//! `<components>/shapes/<shape>/.updates/state.json` (`engine.pinned`).
//! Manager only resolves already-installed shape engine packages (every shape in `KNOWN_SHAPES`)
//! read-only and never downloads or installs them; real-model launch is not yet verified on
//! real hardware（可解析已安装的 shape 引擎组件；真实模型启动尚未在真机验证）.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const REFERENCE_PREFIX: &str = "component:";
const COMPONENT_ID: &str = "strata-engine";
pub const SHAPE_Q4_LITE_ID: &str = "strata-q4-lite";
pub const SHAPE_Q4_LITE_NAME: &str = "q4_lite";
/// Upstream shape engine directories probed during runtime discovery (`qwen4` -> `q4_lite`,
/// `ling32` -> `ling32`, `nemochonk` -> `nemochonk`, `glimmer` -> `glimmer`,
/// `deepseek41` -> `dsv41`).
pub const KNOWN_SHAPES: &[&str] = &[
    SHAPE_Q4_LITE_NAME,
    "ling32",
    "nemochonk",
    "glimmer",
    "dsv41",
];
const MANIFEST: &str = "engine-component.json";
const MAX_PACKAGES: usize = 64;
const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;

pub fn is_reference(exe: &str) -> bool {
    exe.starts_with(REFERENCE_PREFIX)
}

/// The per-user component folder, as upstream `components_dir()` computes it:
/// `STRATA_COMPONENTS_DIR`, else `%LOCALAPPDATA%\Strata\components` on Windows,
/// else `$XDG_DATA_HOME/strata/components` (default `~/.local/share`).
pub fn components_dir() -> Option<PathBuf> {
    #[cfg(test)]
    if let Some(dir) = TEST_COMPONENTS_DIR.with(|dir| dir.borrow().clone()) {
        return Some(dir);
    }
    if let Some(dir) = std::env::var_os("STRATA_COMPONENTS_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    if cfg!(windows) {
        let local = std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.map(|h| h.join("AppData").join("Local")))?;
        Some(local.join("Strata").join("components"))
    } else {
        let data = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home.map(|h| h.join(".local").join("share")))?;
        Some(data.join("strata").join("components"))
    }
}

#[cfg(test)]
thread_local! {
    static TEST_COMPONENTS_DIR: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// Tests point the component folder somewhere private without touching the process environment.
#[cfg(test)]
pub(crate) fn with_components_dir<R>(dir: &Path, run: impl FnOnce() -> R) -> R {
    TEST_COMPONENTS_DIR.with(|cell| *cell.borrow_mut() = Some(dir.to_owned()));
    let result = run();
    TEST_COMPONENTS_DIR.with(|cell| *cell.borrow_mut() = None);
    result
}

/// This machine as upstream's `os-arch` key (`targets.host_platform`).
pub fn host_platform() -> String {
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    };
    format!("{os}-{arch}")
}

/// Read-only status of a shape engine package in a Strata component folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeEngineStatus {
    /// A usable package for this platform (and backend, if given) is installed.
    Installed {
        version: String,
        backend: String,
        exe: PathBuf,
    },
    /// No usable package is installed (directory absent, empty, or only other platforms/backends).
    NotInstalled,
    /// Shape directory exists but reading or validating its package(s) failed.
    ReadError(String),
}

impl ShapeEngineStatus {
    pub fn version(&self) -> Option<&str> {
        match self {
            Self::Installed { version, .. } => Some(version.as_str()),
            Self::NotInstalled | Self::ReadError(_) => None,
        }
    }
}

/// One installed engine package that can be started on this platform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentEngine {
    pub exe: PathBuf,
    pub version: String,
    pub backend: String,
}

fn plain_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.contains('\0')
        && !path.starts_with(['/', '\\'])
        && !path.contains(':')
        && !path.split(['/', '\\']).any(|part| part == "..")
}

/// Upstream shape name grammar (`shape_engine.py`): `[a-z][a-z0-9_]{1,21}[a-z0-9]`, no `"__"`.
fn is_valid_shape_name(shape: &str) -> bool {
    let bytes = shape.as_bytes();
    if !(3..=23).contains(&bytes.len()) || shape.contains("__") {
        return false;
    }
    bytes[0].is_ascii_lowercase()
        && (bytes[bytes.len() - 1].is_ascii_lowercase() || bytes[bytes.len() - 1].is_ascii_digit())
        && bytes[1..bytes.len() - 1]
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

fn component_id_for_shape(shape: &str) -> Option<String> {
    is_valid_shape_name(shape).then(|| format!("strata-{}", shape.replace('_', "-")))
}

/// Upstream sibling program name grammar: `[A-Za-z0-9][A-Za-z0-9._-]{0,62}` (trailing `.exe`
/// stripped, no path separators or `..`).
fn parse_program_name(raw: &str) -> Option<String> {
    if raw.is_empty() || !raw.is_ascii() || raw.contains(['/', '\\', '\0']) || raw.contains("..") {
        return None;
    }
    let stripped = if raw.len() >= 4 && raw[raw.len() - 4..].eq_ignore_ascii_case(".exe") {
        &raw[..raw.len() - 4]
    } else {
        raw
    };
    let bytes = stripped.as_bytes();
    if bytes.is_empty() || bytes.len() > 63 || !bytes[0].is_ascii_alphanumeric() {
        return None;
    }
    if !bytes[1..]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return None;
    }
    Some(stripped.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ComponentTarget {
    Engine,
    Shape {
        component_id: String,
        shape: &'static str,
        program: Option<String>,
    },
}

/// Match a component reference name (without the `component:` prefix) against [`KNOWN_SHAPES`]
/// using [`component_id_for_shape`]. Accepts both bare `<component_id>` and
/// `<component_id>/<program>` forms (#312).
fn match_known_shape(name: &str) -> Option<(String, &'static str, Option<&str>)> {
    for &shape in KNOWN_SHAPES {
        let Some(component_id) = component_id_for_shape(shape) else {
            continue;
        };
        if name == component_id {
            return Some((component_id, shape, None));
        }
        if let Some(raw_program) = name
            .strip_prefix(component_id.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
        {
            return Some((component_id, shape, Some(raw_program)));
        }
    }
    None
}

fn parse_target(reference: &str) -> Result<ComponentTarget, String> {
    let name = reference
        .strip_prefix(REFERENCE_PREFIX)
        .unwrap_or(reference);
    if name.is_empty() || name == COMPONENT_ID {
        return Ok(ComponentTarget::Engine);
    }
    if let Some((component_id, shape, raw_program)) = match_known_shape(name) {
        let program = match raw_program {
            None => None,
            Some(raw) => Some(parse_program_name(raw).ok_or_else(|| {
                format!(
                    "运行配置引用的 shape 引擎组件（component:{name}）程序名无效（仅允许包目录内的普通程序名，不得含路径或 ..）"
                )
            })?),
        };
        return Ok(ComponentTarget::Shape {
            component_id,
            shape,
            program,
        });
    }
    Err(unsupported_component_reason(name)
        .unwrap_or_else(|| format!("运行配置引用了未知组件 {name}")))
}

enum RegularFileError {
    Missing,
    Symlink,
    NotFile,
}

fn check_regular_file_no_symlink(base: &Path, rel: &str) -> Result<PathBuf, RegularFileError> {
    let mut current = base.to_path_buf();
    let parts: Vec<&str> = rel.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return Err(RegularFileError::Missing);
    }
    for (idx, part) in parts.iter().enumerate() {
        current.push(part);
        let meta = match fs::symlink_metadata(&current) {
            Ok(meta) => meta,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Err(RegularFileError::Missing);
            }
            Err(_) => return Err(RegularFileError::NotFile),
        };
        if meta.file_type().is_symlink() {
            return Err(RegularFileError::Symlink);
        }
        let is_last = idx + 1 == parts.len();
        if is_last {
            if !meta.is_file() {
                return Err(RegularFileError::NotFile);
            }
        } else if !meta.is_dir() {
            return Err(RegularFileError::NotFile);
        }
    }
    Ok(current)
}

fn read_package(folder: &Path, platform: &str) -> Result<ComponentEngine, String> {
    read_package_for(folder, platform, COMPONENT_ID, None)
}

fn read_package_manifest(
    folder: &Path,
    expected_id: &str,
    expected_shape: Option<&str>,
) -> Result<(String, String, String, String), String> {
    let path = folder.join(MANIFEST);
    let meta = fs::symlink_metadata(&path).map_err(|_| format!("{MANIFEST} 缺失"))?;
    if !meta.is_file() || meta.len() > MAX_MANIFEST_BYTES {
        return Err(format!("{MANIFEST} 无效"));
    }
    let text = fs::read_to_string(&path).map_err(|_| format!("{MANIFEST} 无法读取"))?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|_| format!("{MANIFEST} 不是有效的 JSON"))?;
    let field = |key: &str| {
        value[key]
            .as_str()
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("{MANIFEST} 缺少 {key}"))
    };
    if let Some(shape) = expected_shape {
        if value["id"].as_str() != Some(expected_id) {
            return Err(format!("{MANIFEST} 的 id 不是 {expected_id}"));
        }
        let manifest_name = match value.get("name") {
            None | Some(Value::Null) => Some(expected_id),
            Some(v) => v.as_str(),
        };
        if manifest_name != Some(expected_id) {
            return Err(format!("{MANIFEST} 的 name 不是 {expected_id}"));
        }
        let manifest_shape = field("shape")?;
        if component_id_for_shape(&manifest_shape).as_deref() != Some(expected_id)
            || manifest_shape != shape
        {
            return Err(format!(
                "{MANIFEST} 的 shape（{manifest_shape}）与组件 {expected_id} 不匹配"
            ));
        }
    } else if value["id"].as_str() != Some(expected_id) {
        return Err(format!("{MANIFEST} 不是引擎组件"));
    }
    let version = field("version")?;
    let package_platform = field("platform")?;
    let backend = field("backend")?;
    let entrypoint = field("entrypoint")?;
    if !plain_relative(&entrypoint) {
        return Err(format!("{MANIFEST} 的 entrypoint 无效"));
    }
    Ok((version, package_platform, backend, entrypoint))
}

fn read_package_for(
    folder: &Path,
    platform: &str,
    expected_id: &str,
    expected_shape: Option<&str>,
) -> Result<ComponentEngine, String> {
    let (version, package_platform, backend, entrypoint) =
        read_package_manifest(folder, expected_id, expected_shape)?;
    if package_platform != platform {
        return Err(format!(
            "{version} {package_platform}-{backend} 不是本机平台（{platform}）的引擎"
        ));
    }
    let exe = if expected_shape.is_some() {
        match check_regular_file_no_symlink(folder, &entrypoint) {
            Ok(exe) => exe,
            Err(RegularFileError::Missing) => {
                return Err(format!(
                    "{version} {package_platform}-{backend} 缺少引擎文件 {entrypoint}"
                ));
            }
            Err(RegularFileError::Symlink) => {
                return Err(format!(
                    "{version} {package_platform}-{backend} 的入口文件 {entrypoint} 是符号链接，已拒绝"
                ));
            }
            Err(RegularFileError::NotFile) => {
                return Err(format!(
                    "{version} {package_platform}-{backend} 的入口文件 {entrypoint} 不是普通文件"
                ));
            }
        }
    } else {
        let exe = folder.join(&entrypoint);
        if !exe.is_file() {
            return Err(format!(
                "{version} {package_platform}-{backend} 缺少引擎文件 {entrypoint}"
            ));
        }
        exe
    };
    Ok(ComponentEngine {
        exe,
        version,
        backend,
    })
}

fn pinned_folder(components: &Path) -> Option<String> {
    let text = fs::read_to_string(components.join(".updates").join("state.json")).ok()?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    value["engine"]["pinned"]
        .as_str()
        .filter(|v| !v.is_empty() && !v.contains(['/', '\\']))
        .map(str::to_owned)
}

fn version_order(value: &str) -> Vec<u64> {
    value
        .split(['.', '-', '+'])
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

fn shape_missing_reason(component_id: &str, detail: &str) -> String {
    format!(
        "配置使用上游 shape 引擎组件（component:{component_id}），但没找到本机可用的引擎包（{detail}）；Manager 不下载 shape 引擎，请先用上游 Strata 应用或官方终端安装该模型/引擎后再试（Manager 仅可解析已安装的 shape 引擎组件，真实模型启动尚未在真机验证）"
    )
}

pub fn resolve_shape_in(
    components: &Path,
    component_id: &str,
    shape: &str,
    program: Option<&str>,
    backend: Option<&str>,
    platform: &str,
) -> Result<ComponentEngine, String> {
    let shapes_dir = components.join("shapes");
    let shape_root = shapes_dir.join(shape);
    let engine_dir = shape_root.join("engine");
    for dir in [&shapes_dir, &shape_root, &engine_dir] {
        match fs::symlink_metadata(dir) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(format!(
                        "配置使用上游 shape 引擎组件（component:{component_id}），但目录 {} 是符号链接，Manager 拒绝通过符号链接目录加载 shape 引擎",
                        dir.display()
                    ));
                }
                if !meta.is_dir() {
                    return Err(shape_missing_reason(
                        component_id,
                        &format!("组件目录 {} 不是有效目录", dir.display()),
                    ));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return Err(shape_missing_reason(
                    component_id,
                    &format!("组件目录 {} 里没有引擎包", engine_dir.display()),
                ));
            }
            Err(_) => {
                return Err(shape_missing_reason(
                    component_id,
                    &format!("无法读取组件目录 {}", dir.display()),
                ));
            }
        }
    }
    let Ok(entries) = fs::read_dir(&engine_dir) else {
        return Err(shape_missing_reason(
            component_id,
            &format!("无法读取组件目录 {}", engine_dir.display()),
        ));
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !path.is_symlink())
        .collect();
    dirs.sort();
    dirs.truncate(MAX_PACKAGES);
    let mut usable = Vec::new();
    let mut reasons = Vec::new();
    for dir in &dirs {
        match read_package_for(dir, platform, component_id, Some(shape)) {
            Ok(engine) if backend.is_some_and(|wanted| wanted != engine.backend) => {
                reasons.push(format!(
                    "{} 是 {} 引擎，配置要求 {}",
                    engine.version,
                    engine.backend,
                    backend.unwrap_or_default()
                ));
            }
            Ok(engine) => usable.push((dir.clone(), engine)),
            Err(reason) => reasons.push(reason),
        }
    }
    let chosen = pinned_folder(&shape_root)
        .and_then(|pin| {
            usable
                .iter()
                .find(|(dir, _)| dir.file_name().is_some_and(|n| n.to_string_lossy() == pin))
                .cloned()
        })
        .or_else(|| {
            usable
                .into_iter()
                .max_by(|(_, a), (_, b)| version_order(&a.version).cmp(&version_order(&b.version)))
        });
    let Some((pkg_dir, mut engine)) = chosen else {
        let detail = if reasons.is_empty() {
            format!("组件目录 {} 里没有引擎包", engine_dir.display())
        } else {
            format!("{}：{}", engine_dir.display(), reasons.join("；"))
        };
        return Err(shape_missing_reason(component_id, &detail));
    };
    if let Some(prog_name) = program {
        let prog_file = if platform.starts_with("windows-") {
            format!("{prog_name}.exe")
        } else {
            prog_name.to_owned()
        };
        match check_regular_file_no_symlink(&pkg_dir, &prog_file) {
            Ok(exe) => engine.exe = exe,
            Err(RegularFileError::Missing) => {
                return Err(format!(
                    "配置使用上游 shape 引擎组件（component:{component_id}/{prog_name}），已安装的引擎 {} 没有 {prog_name}，需要更新的引擎；Manager 不下载 shape 引擎，请先用上游 Strata 应用或官方终端安装或更新该模型/引擎后再试",
                    engine.version
                ));
            }
            Err(RegularFileError::Symlink) => {
                return Err(format!(
                    "配置使用上游 shape 引擎组件（component:{component_id}/{prog_name}），但已安装的引擎 {} 中的程序文件 {prog_file} 是符号链接，Manager 拒绝加载符号链接程序",
                    engine.version
                ));
            }
            Err(RegularFileError::NotFile) => {
                return Err(format!(
                    "配置使用上游 shape 引擎组件（component:{component_id}/{prog_name}），但已安装的引擎 {} 中的程序文件 {prog_file} 不是普通文件",
                    engine.version
                ));
            }
        }
    }
    Ok(engine)
}

fn extract_shape_missing_detail<'a>(component_id: &str, err: &'a str) -> Option<&'a str> {
    let prefix = format!(
        "配置使用上游 shape 引擎组件（component:{component_id}），但没找到本机可用的引擎包（"
    );
    let suffix = "）；Manager 不下载 shape 引擎，请先用上游 Strata 应用或官方终端安装该模型/引擎后再试（Manager 仅可解析已安装的 shape 引擎组件，真实模型启动尚未在真机验证）";
    err.strip_prefix(&prefix)?.strip_suffix(suffix)
}

fn is_not_installed_reason(reason: &str) -> bool {
    reason.contains("不是本机平台（") || reason.contains("配置要求 ")
}

fn classify_shape_resolve_error(component_id: &str, err: String) -> ShapeEngineStatus {
    let Some(detail) = extract_shape_missing_detail(component_id, &err) else {
        return ShapeEngineStatus::ReadError(err);
    };
    if detail.ends_with("里没有引擎包") {
        return ShapeEngineStatus::NotInstalled;
    }
    if let Some((_, reasons)) = detail.rsplit_once('：') {
        let mut items = reasons.split('；').peekable();
        if items.peek().is_some() && items.all(is_not_installed_reason) {
            return ShapeEngineStatus::NotInstalled;
        }
    }
    ShapeEngineStatus::ReadError(detail.to_owned())
}

/// Read-only lookup for an installed shape engine under a given `components` folder.
/// Reuses [`resolve_shape_in`] (pin wins, else newest version) and classifies its missing-package
/// message into [`ShapeEngineStatus::NotInstalled`] vs [`ShapeEngineStatus::ReadError`].
pub fn installed_shape_engine_in(
    components: &Path,
    shape: &str,
    backend: Option<&str>,
    platform: &str,
) -> Result<ShapeEngineStatus, String> {
    let component_id =
        component_id_for_shape(shape).ok_or_else(|| format!("无效的 shape 名称：{shape}"))?;
    match resolve_shape_in(components, &component_id, shape, None, backend, platform) {
        Ok(engine) => Ok(ShapeEngineStatus::Installed {
            version: engine.version,
            backend: engine.backend,
            exe: engine.exe,
        }),
        Err(err) => Ok(classify_shape_resolve_error(&component_id, err)),
    }
}

/// Read-only lookup for an installed shape engine in this user's [`components_dir`].
pub fn installed_shape_engine(
    shape: &str,
    backend: Option<&str>,
    platform: &str,
) -> Result<ShapeEngineStatus, String> {
    if component_id_for_shape(shape).is_none() {
        return Err(format!("无效的 shape 名称：{shape}"));
    }
    let Some(components) = components_dir() else {
        return Ok(ShapeEngineStatus::NotInstalled);
    };
    installed_shape_engine_in(&components, shape, backend, platform)
}

/// Convenience wrapper for [`installed_shape_engine`] on [`host_platform`].
pub fn installed_shape_engine_for_host(
    shape: &str,
    backend: Option<&str>,
) -> Result<ShapeEngineStatus, String> {
    installed_shape_engine(shape, backend, &host_platform())
}

/// Read-only shape engine lookup for a Strata runtime folder: checks the runtime's own
/// `<root>/components` ([`MANAGED_COMPONENTS_DIR`]) first, then falls back to the per-user
/// [`components_dir`].
pub fn installed_shape_engine_for_runtime_on(
    root: &Path,
    shape: &str,
    backend: Option<&str>,
    platform: &str,
) -> Result<ShapeEngineStatus, String> {
    installed_shape_engine_for_runtime_in(
        root,
        components_dir().as_deref(),
        shape,
        backend,
        platform,
    )
}

pub(crate) fn installed_shape_engine_for_runtime_in(
    root: &Path,
    components: Option<&Path>,
    shape: &str,
    backend: Option<&str>,
    platform: &str,
) -> Result<ShapeEngineStatus, String> {
    if component_id_for_shape(shape).is_none() {
        return Err(format!("无效的 shape 名称：{shape}"));
    }
    let managed = root.join(MANAGED_COMPONENTS_DIR);
    let managed_status = installed_shape_engine_in(&managed, shape, backend, platform)?;
    if matches!(managed_status, ShapeEngineStatus::Installed { .. }) {
        return Ok(managed_status);
    }
    if let Some(user_components) = components {
        if user_components != managed {
            let user_status = installed_shape_engine_in(user_components, shape, backend, platform)?;
            if !matches!(user_status, ShapeEngineStatus::NotInstalled) {
                return Ok(user_status);
            }
        }
    }
    Ok(managed_status)
}

/// Convenience wrapper for [`installed_shape_engine_for_runtime_on`] on [`host_platform`].
pub fn installed_shape_engine_for_runtime(
    root: &Path,
    shape: &str,
    backend: Option<&str>,
) -> Result<ShapeEngineStatus, String> {
    installed_shape_engine_for_runtime_on(root, shape, backend, &host_platform())
}

/// The engine a `component:strata-engine` (or already-installed shape engine from [`KNOWN_SHAPES`])
/// reference names on this PC, or why none fits. Like upstream it prefers a rollback pin, else
/// the newest version; `backend` (the run config's own `backend`, e.g. `hip`) narrows the choice.
/// GPU detection and the full SHA-256 check stay with upstream's server, which does them when it
/// starts the engine.
pub fn resolve_in(
    components: &Path,
    reference: &str,
    backend: Option<&str>,
    platform: &str,
) -> Result<ComponentEngine, String> {
    match parse_target(reference)? {
        ComponentTarget::Engine => {}
        ComponentTarget::Shape {
            component_id,
            shape,
            program,
        } => {
            return resolve_shape_in(
                components,
                &component_id,
                shape,
                program.as_deref(),
                backend,
                platform,
            );
        }
    }
    let folder = components.join("engine");
    let Ok(entries) = fs::read_dir(&folder) else {
        return Err(format!("组件目录 {} 里没有引擎包", folder.display()));
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && !path.is_symlink())
        .collect();
    dirs.sort();
    dirs.truncate(MAX_PACKAGES);
    let mut usable = Vec::new();
    let mut reasons = Vec::new();
    for dir in &dirs {
        match read_package(dir, platform) {
            Ok(engine) if backend.is_some_and(|wanted| wanted != engine.backend) => {
                reasons.push(format!(
                    "{} 是 {} 引擎，配置要求 {}",
                    engine.version,
                    engine.backend,
                    backend.unwrap_or_default()
                ));
            }
            Ok(engine) => usable.push((dir.clone(), engine)),
            Err(reason) => reasons.push(reason),
        }
    }
    if let Some(pin) = pinned_folder(components) {
        if let Some((_, engine)) = usable
            .iter()
            .find(|(dir, _)| dir.file_name().is_some_and(|n| n.to_string_lossy() == pin))
        {
            return Ok(engine.clone());
        }
    }
    usable
        .into_iter()
        .map(|(_, engine)| engine)
        .max_by(|a, b| version_order(&a.version).cmp(&version_order(&b.version)))
        .ok_or_else(|| {
            if reasons.is_empty() {
                format!("组件目录 {} 里没有引擎包", folder.display())
            } else {
                format!("{}：{}", folder.display(), reasons.join("；"))
            }
        })
}

/// An upstream Strata Control folder (the desktop app's `control\`, or a Control the component
/// updater put in `<components>/control/<version>`): `strata.py` beside `strata_control/`. Its run
/// configs name `component:strata-engine`, so its engine is never inside the folder.
pub fn is_control_root(root: &Path) -> bool {
    root.join("strata.py").is_file() && root.join("strata_control").is_dir()
}

/// The engine a Control folder (`is_control_root`) starts: the one Manager installed beside it,
/// else the package upstream's server would pick from this user's component folder (a rollback
/// pin, else the newest that fits this platform). `None` for any other folder, and when no
/// package fits. Used for the engine version and the picture reader of such a runtime (#241).
pub fn control_engine(root: &Path) -> Option<ComponentEngine> {
    control_engine_in(root, components_dir().as_deref(), &host_platform())
}

pub(crate) fn control_engine_in(
    root: &Path,
    components: Option<&Path>,
    platform: &str,
) -> Option<ComponentEngine> {
    if !is_control_root(root) {
        return None;
    }
    managed_package(root, platform).or_else(|| {
        resolve_in(
            components?,
            &format!("{REFERENCE_PREFIX}{COMPONENT_ID}"),
            None,
            platform,
        )
        .ok()
    })
}

/// Where the engine Manager itself installed (`<root>/engine`, the signed Metal package on a Mac)
/// is exposed to upstream as a component folder: `<root>/components`.
pub const MANAGED_COMPONENTS_DIR: &str = "components";
const MANAGED_ENGINE_DIR: &str = "engine";
const MANAGED_MARKER: &str = ".strata-manager-metal.json";

/// The engine package Manager installed into `<root>/engine` and verified against the signed
/// manifest (its marker exists), when it fits this PC. The Mac has no per-user component folder
/// of its own: the prebuilt Metal engine lives here, so this is what `component:strata-engine`
/// means for a runtime Manager set up.
pub fn managed_package(root: &Path, platform: &str) -> Option<ComponentEngine> {
    let folder = root.join(MANAGED_ENGINE_DIR);
    if !folder.join(MANAGED_MARKER).is_file() {
        return None;
    }
    read_package(&folder, platform).ok()
}

/// Makes the managed engine visible the way upstream's `engine_component.scan` expects:
/// `<root>/components/engine/<version>-<platform>-<backend>` pointing at `<root>/engine`, and
/// returns `<root>/components` for `STRATA_COMPONENTS_DIR`. `None` when there is no managed
/// engine (nothing is created then). Links this function made earlier for another version are
/// replaced; anything else in the folder is left alone.
pub fn ensure_managed_view(root: &Path, platform: &str) -> Result<Option<PathBuf>, String> {
    let Some(engine) = managed_package(root, platform) else {
        return Ok(None);
    };
    let components = root.join(MANAGED_COMPONENTS_DIR);
    let engines = components.join("engine");
    fs::create_dir_all(&engines)
        .map_err(|e| format!("无法创建组件目录 {}：{e}", engines.display()))?;
    let wanted = format!("{}-{platform}-{}", engine.version, engine.backend);
    let target = Path::new("..").join("..").join(MANAGED_ENGINE_DIR);
    let mut present = false;
    if let Ok(entries) = fs::read_dir(&engines) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_symlink() || !fs::read_link(&path).is_ok_and(|link| link == target) {
                continue;
            }
            if entry.file_name().to_string_lossy() == wanted {
                present = true;
            } else {
                // A stale link this function made for an earlier engine version.
                let _ = fs::remove_file(&path);
            }
        }
    }
    if present {
        return Ok(Some(components));
    }
    link_dir(&target, &engines.join(&wanted))
        .map_err(|e| format!("无法链接引擎到组件目录 {}：{e}", engines.display()))?;
    Ok(Some(components))
}

#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(not(unix))]
fn link_dir(_target: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "this platform has no managed component view",
    ))
}

/// `resolve_in` against this user's component folder, after the engine Manager installed beside
/// the run config (`config.cwd`/engine).
pub fn resolve(reference: &str, config: &Value) -> Result<ComponentEngine, String> {
    resolve_for(reference, config, &host_platform())
}

fn resolve_for(reference: &str, config: &Value, platform: &str) -> Result<ComponentEngine, String> {
    resolve_with_components(reference, config, components_dir().as_deref(), platform)
}

pub(crate) fn resolve_with_components(
    reference: &str,
    config: &Value,
    components: Option<&Path>,
    platform: &str,
) -> Result<ComponentEngine, String> {
    let target = parse_target(reference)?;
    let backend = config.get("backend").and_then(Value::as_str);
    if matches!(target, ComponentTarget::Engine) {
        if let Some(root) = config
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|cwd| !cwd.is_empty())
        {
            if let Some(engine) = managed_package(Path::new(root), platform)
                .filter(|engine| backend.is_none_or(|wanted| wanted == engine.backend))
            {
                return Ok(engine);
            }
        }
    }
    let components = components.ok_or_else(|| match &target {
        ComponentTarget::Engine => "无法确定 Strata 组件目录".to_owned(),
        ComponentTarget::Shape { component_id, .. } => {
            shape_missing_reason(component_id, "无法确定 Strata 组件目录")
        }
    })?;
    resolve_in(components, reference, backend, platform)
}

/// Whether `exe` is a concrete binary inside an installed Strata component or shape engine
/// package (under `components_dir()` or `<runtime_root>/components`) rather than a runtime's own
/// `engine/` folder or an unrelated external directory.
pub fn is_installed_component_exe(exe: &Path, runtime_root: Option<&Path>) -> bool {
    is_installed_component_exe_in(exe, components_dir().as_deref(), runtime_root)
}

pub(crate) fn is_installed_component_exe_in(
    exe: &Path,
    components: Option<&Path>,
    runtime_root: Option<&Path>,
) -> bool {
    let Ok(exe_meta) = fs::symlink_metadata(exe) else {
        return false;
    };
    if exe_meta.file_type().is_symlink() || !exe_meta.is_file() {
        return false;
    }
    let Some(raw_parent) = exe.parent() else {
        return false;
    };
    let Ok(parent) = dunce::canonicalize(raw_parent) else {
        return false;
    };
    let managed = runtime_root.map(|root| root.join(MANAGED_COMPONENTS_DIR));
    let candidates = [components, managed.as_deref()];
    for candidate in candidates.into_iter().flatten() {
        let Ok(cand_meta) = fs::symlink_metadata(candidate) else {
            continue;
        };
        if cand_meta.file_type().is_symlink() || !cand_meta.is_dir() {
            continue;
        }
        let Ok(canonical_root) = dunce::canonicalize(candidate) else {
            continue;
        };
        let Ok(rel) = parent.strip_prefix(&canonical_root) else {
            continue;
        };
        let mut segments = Vec::new();
        let mut valid_components = true;
        for component in rel.components() {
            match component {
                std::path::Component::Normal(part) => match part.to_str() {
                    Some(s) => segments.push(s),
                    None => {
                        valid_components = false;
                        break;
                    }
                },
                _ => {
                    valid_components = false;
                    break;
                }
            }
        }
        if !valid_components {
            continue;
        }
        let (expected_id, expected_shape): (String, Option<&str>) = match segments.as_slice() {
            ["engine", pkg] if !pkg.is_empty() && !pkg.starts_with('.') => {
                (COMPONENT_ID.to_owned(), None)
            }
            ["shapes", shape, "engine", pkg]
                if is_valid_shape_name(shape) && !pkg.is_empty() && !pkg.starts_with('.') =>
            {
                let Some(id) = component_id_for_shape(shape) else {
                    continue;
                };
                (id, Some(*shape))
            }
            _ => continue,
        };
        let mut current = canonical_root.clone();
        let mut has_symlink = false;
        for seg in &segments {
            current.push(seg);
            if !fs::symlink_metadata(&current)
                .is_ok_and(|meta| meta.is_dir() && !meta.file_type().is_symlink())
            {
                has_symlink = true;
                break;
            }
        }
        if has_symlink {
            continue;
        }
        if read_package_manifest(&parent, &expected_id, expected_shape).is_ok() {
            return true;
        }
    }
    false
}

/// The engine path for a run config's `exe`: None when it is a plain path (the caller
/// joins it to `cwd` as before), the package's binary when it is a component reference.
pub fn expand(exe: &str, config: &Value) -> Option<Result<PathBuf, String>> {
    is_reference(exe).then(|| {
        resolve(exe, config)
            .map(|engine| engine.exe)
            .map_err(|why| explain_component_error(&why))
    })
}

/// `component:strata-q4-<shape>` is an upstream Qwen4 shape-engine reference. Manager can
/// currently only resolve already-installed `strata-q4-lite` packages read-only (real-model
/// launch is not yet verified on real hardware) and neither resolves nor installs other shape
/// engines. Point the user at the upstream Strata app / official terminal tools without claiming
/// Manager support or that upstream has shipped them.
pub fn unsupported_component_reason(name: &str) -> Option<String> {
    if name.is_empty() || name == COMPONENT_ID || match_known_shape(name).is_some() {
        return None;
    }
    if name.starts_with("strata-q4-") || name == "strata-q4" {
        return Some(format!(
            "运行配置引用了上游 Qwen4 形状引擎组件（component:{name}）。Manager 目前只能解析已安装的 strata-q4-lite，其它形状引擎不解析也不安装；请改用上游 Strata 应用或官方终端工具处理，勿在 Manager 内强行启动。 / This run config names an upstream Qwen4 shape engine (component:{name}). Manager can currently only resolve an already-installed strata-q4-lite package and does not resolve or install other shape engines. Use the upstream Strata app or official terminal tools instead, and do not force-start it in Manager."
        ));
    }
    Some(format!("运行配置引用了未知组件 {name}"))
}

/// The plain sentence when a component reference finds no engine.
pub fn missing_reason(why: &str) -> String {
    format!(
        "配置使用 Strata 应用安装的引擎组件（component:strata-engine），但没找到本机可用的引擎包（{why}）；请打开 Strata 应用在设置里「更新引擎」，或运行 strata update 后重新扫描"
    )
}

/// Turn a `resolve` error into the user-facing fatal reason. Shape-engine / unknown-component
/// messages are already complete; missing-package reasons still go through [`missing_reason`].
pub fn explain_component_error(why: &str) -> String {
    if why.contains("shape 引擎组件") || why.contains("strata-q4") || why.contains("未知组件")
    {
        why.to_owned()
    } else {
        missing_reason(why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn package(components: &Path, folder: &str, manifest: Value, entry: Option<&str>) {
        let dir = components.join("engine").join(folder);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(MANIFEST), manifest.to_string()).unwrap();
        if let Some(entry) = entry {
            fs::write(dir.join(entry), b"engine").unwrap();
        }
    }

    fn manifest(version: &str, platform: &str, backend: &str) -> Value {
        json!({"schema_version": 2, "id": "strata-engine", "name": "strata-engine", "version": version,
               "platform": platform, "backend": backend, "entrypoint": "strata.exe", "build_id": "x", "files": []})
    }

    /// The Strata desktop app's Control folder: `strata.py` + `strata_control/`, no engine inside.
    fn control_folder(root: &Path) {
        fs::create_dir_all(root.join("strata_control")).unwrap();
        fs::create_dir_all(root.join("serve")).unwrap();
        fs::write(root.join("strata.py"), b"# fixture").unwrap();
        fs::write(root.join("setup.py"), b"# fixture").unwrap();
        fs::write(root.join("serve/server.py"), b"# fixture").unwrap();
    }

    #[test]
    fn a_control_folder_reads_the_engine_from_the_component_folder() {
        // #241: D:\Strata\control (Strata 0.2.15 desktop app) with engine 0.1.60 in
        // %LOCALAPPDATA%\Strata\components; the NVFP4 gate saw no engine version at all.
        let temp = tempfile::tempdir().unwrap();
        let control = temp.path().join("D/Strata/control");
        control_folder(&control);
        let components = temp.path().join("AppData/Local/Strata/components");
        for version in ["0.1.59", "0.1.60"] {
            package(
                &components,
                &format!("{version}-windows-x86_64-cuda"),
                manifest(version, "windows-x86_64", "cuda"),
                Some("strata.exe"),
            );
        }
        let engine = control_engine_in(&control, Some(&components), "windows-x86_64").unwrap();
        assert_eq!(engine.version, "0.1.60");
        assert_eq!(engine.backend, "cuda");
        // A rollback pin wins, as upstream's server picks it.
        fs::create_dir_all(components.join(".updates")).unwrap();
        fs::write(
            components.join(".updates/state.json"),
            json!({"engine": {"pinned": "0.1.59-windows-x86_64-cuda"}}).to_string(),
        )
        .unwrap();
        let pinned = control_engine_in(&control, Some(&components), "windows-x86_64").unwrap();
        assert_eq!(pinned.version, "0.1.59");
        // Another platform's packages, no component folder, or a folder that is not a Control: no guess.
        assert!(control_engine_in(&control, Some(&components), "linux-x86_64").is_none());
        assert!(control_engine_in(&control, None, "windows-x86_64").is_none());
        let plain = temp.path().join("checkout");
        fs::create_dir_all(plain.join("serve")).unwrap();
        fs::write(plain.join("setup.py"), b"# fixture").unwrap();
        fs::write(plain.join("serve/server.py"), b"# fixture").unwrap();
        assert!(!is_control_root(&plain));
        assert!(control_engine_in(&plain, Some(&components), "windows-x86_64").is_none());
    }

    #[test]
    fn a_control_folder_prefers_the_engine_manager_installed_beside_it() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        managed_engine(&root, "0.1.47", true);
        control_folder(&root);
        let components = temp.path().join("components");
        let mut newer = manifest("0.1.69", "macos-arm64", "metal");
        newer["entrypoint"] = json!("strata");
        package(
            &components,
            "0.1.69-macos-arm64-metal",
            newer,
            Some("strata"),
        );
        let engine = control_engine_in(&root, Some(&components), "macos-arm64").unwrap();
        assert_eq!(engine.version, "0.1.47");
    }

    #[test]
    fn finds_the_newest_engine_package_for_this_platform() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("AppData/Local/Strata/components");
        package(
            &root,
            "0.1.44-windows-x86_64-cuda",
            manifest("0.1.44", "windows-x86_64", "cuda"),
            Some("strata.exe"),
        );
        package(
            &root,
            "0.1.45-windows-x86_64-cuda",
            manifest("0.1.45", "windows-x86_64", "cuda"),
            Some("strata.exe"),
        );
        package(
            &root,
            "0.1.46-linux-x86_64-cuda",
            manifest("0.1.46", "linux-x86_64", "cuda"),
            Some("strata.exe"),
        );
        let engine = resolve_in(&root, "component:strata-engine", None, "windows-x86_64").unwrap();
        assert_eq!(engine.version, "0.1.45");
        assert_eq!(
            engine.exe,
            root.join("engine/0.1.45-windows-x86_64-cuda/strata.exe")
        );
    }

    #[test]
    fn honours_the_rollback_pin_and_the_configured_backend() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        package(
            root,
            "0.1.44-windows-x86_64-cuda",
            manifest("0.1.44", "windows-x86_64", "cuda"),
            Some("strata.exe"),
        );
        package(
            root,
            "0.1.45-windows-x86_64-cuda",
            manifest("0.1.45", "windows-x86_64", "cuda"),
            Some("strata.exe"),
        );
        package(
            root,
            "0.1.45-windows-x86_64-hip",
            manifest("0.1.45", "windows-x86_64", "hip"),
            Some("strata.exe"),
        );
        let hip = resolve_in(
            root,
            "component:strata-engine",
            Some("hip"),
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(hip.backend, "hip");
        fs::create_dir_all(root.join(".updates")).unwrap();
        fs::write(
            root.join(".updates/state.json"),
            json!({"engine": {"pinned": "0.1.44-windows-x86_64-cuda"}}).to_string(),
        )
        .unwrap();
        let pinned = resolve_in(root, "component:", None, "windows-x86_64").unwrap();
        assert_eq!(pinned.version, "0.1.44");
    }

    #[test]
    fn says_why_no_package_fits() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let empty =
            resolve_in(root, "component:strata-engine", None, "windows-x86_64").unwrap_err();
        assert!(empty.contains("没有引擎包"), "{empty}");
        package(
            root,
            "0.1.45-windows-x86_64-cuda",
            manifest("0.1.45", "windows-x86_64", "cuda"),
            None,
        );
        let missing =
            resolve_in(root, "component:strata-engine", None, "windows-x86_64").unwrap_err();
        assert!(missing.contains("缺少引擎文件 strata.exe"), "{missing}");
        let mut escape = manifest("0.1.46", "windows-x86_64", "cuda");
        escape["entrypoint"] = json!("../strata.exe");
        package(root, "0.1.46-windows-x86_64-cuda", escape, None);
        assert!(resolve_in(root, "component:strata-engine", None, "windows-x86_64").is_err());
        assert!(resolve_in(root, "component:other", None, "windows-x86_64")
            .unwrap_err()
            .contains("未知组件"));
        let q4 = resolve_in(root, "component:strata-q4-demo", None, "windows-x86_64").unwrap_err();
        assert!(q4.contains("strata-q4-demo"), "{q4}");
        assert!(
            q4.contains("Manager 目前只能解析已安装的 strata-q4-lite，其它形状引擎不解析也不安装"),
            "{q4}"
        );
        assert!(q4.contains("Qwen4") && q4.contains("官方终端工具"), "{q4}");
        assert!(q4.contains("official terminal tools"), "{q4}");
        assert!(!q4.contains("strata launch"), "{q4}");
        assert!(
            !q4.contains("已发布") && !q4.contains("already shipped"),
            "{q4}"
        );
        assert!(!q4.contains("已支持"), "{q4}");
        assert_eq!(explain_component_error(&q4), q4);
        let bare_q4 = resolve_in(root, "component:strata-q4", None, "windows-x86_64").unwrap_err();
        assert!(bare_q4.contains("strata-q4"), "{bare_q4}");
        assert!(
            !bare_q4.contains("已支持") && !bare_q4.contains("已发布"),
            "{bare_q4}"
        );
        assert_eq!(explain_component_error(&bare_q4), bare_q4);
        assert!(unsupported_component_reason("strata-q4-lite").is_none());
        assert!(unsupported_component_reason("strata-q4-lite/strata-q4-lite").is_none());
        let missing_q4_lite =
            resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").unwrap_err();
        assert!(
            missing_q4_lite.contains("strata-q4-lite"),
            "{missing_q4_lite}"
        );
        assert!(
            missing_q4_lite.contains("Manager 不下载 shape 引擎")
                && missing_q4_lite.contains("上游 Strata 应用或官方终端"),
            "{missing_q4_lite}"
        );
        assert!(
            !missing_q4_lite.contains("已支持") && !missing_q4_lite.contains("已发布"),
            "{missing_q4_lite}"
        );
        assert_eq!(explain_component_error(&missing_q4_lite), missing_q4_lite);
        assert!(explain_component_error("没有引擎包").contains("component:strata-engine"));
    }
    fn managed_engine(root: &Path, version: &str, marker: bool) {
        let dir = root.join("engine");
        fs::create_dir_all(&dir).unwrap();
        let mut manifest = manifest(version, "macos-arm64", "metal");
        manifest["entrypoint"] = json!("strata");
        fs::write(dir.join(MANIFEST), manifest.to_string()).unwrap();
        fs::write(dir.join("strata"), b"engine").unwrap();
        if marker {
            fs::write(dir.join(MANAGED_MARKER), "{}").unwrap();
        }
    }

    #[test]
    fn the_engine_manager_installed_is_what_the_reference_means() {
        // The Mac user's report: setup.py in CONTROL mode wrote `component:strata-engine`, but the
        // prebuilt engine is in <root>/engine and there is no per-user component folder.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        managed_engine(&root, "0.1.47", true);
        let empty = temp.path().join("nothing-here");
        let config = json!({"cwd": root.to_string_lossy(), "backend": "metal"});
        let engine = with_components_dir(&empty, || {
            let found = resolve_for("component:strata-engine", &config, "macos-arm64").unwrap();
            // A pinned backend that does not match falls through to the component folder.
            assert!(resolve_for(
                "component:strata-engine",
                &json!({"cwd": root.to_string_lossy(), "backend": "cuda"}),
                "macos-arm64"
            )
            .is_err());
            found
        });
        assert_eq!(engine.exe, root.join("engine").join("strata"));
        assert_eq!(engine.version, "0.1.47");
        assert_eq!(engine.backend, "metal");
        // Without Manager's marker (a hand-made engine folder) nothing is assumed.
        let other = temp.path().join("other");
        managed_engine(&other, "0.1.47", false);
        assert!(managed_package(&other, "macos-arm64").is_none());
        // And a package for another platform never counts.
        assert!(managed_package(&root, "windows-x86_64").is_none());
    }

    #[cfg(unix)]
    #[test]
    fn the_managed_view_links_the_engine_for_upstreams_scan_and_follows_upgrades() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        assert_eq!(ensure_managed_view(root, "macos-arm64").unwrap(), None);
        assert!(!root.join(MANAGED_COMPONENTS_DIR).exists());
        managed_engine(root, "0.1.47", true);
        let components = ensure_managed_view(root, "macos-arm64").unwrap().unwrap();
        assert_eq!(components, root.join("components"));
        let link = components.join("engine/0.1.47-macos-arm64-metal");
        assert!(link.is_symlink());
        // Upstream's scan reads the manifest through the link.
        assert!(link.join(MANIFEST).is_file());
        assert!(link.join("strata").is_file());
        // A second call keeps it; a newer engine replaces only the link made for the old one.
        ensure_managed_view(root, "macos-arm64").unwrap();
        fs::write(components.join("engine/notes.txt"), "mine").unwrap();
        managed_engine(root, "0.1.48", true);
        ensure_managed_view(root, "macos-arm64").unwrap();
        assert!(!link.is_symlink());
        assert!(components
            .join("engine/0.1.48-macos-arm64-metal")
            .is_symlink());
        assert!(components.join("engine/notes.txt").is_file());
    }

    fn shape_package(
        components: &Path,
        shape: &str,
        folder: &str,
        manifest: Value,
        files: &[&str],
    ) -> PathBuf {
        let dir = components
            .join("shapes")
            .join(shape)
            .join("engine")
            .join(folder);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(MANIFEST), manifest.to_string()).unwrap();
        for file in files {
            let target = dir.join(file);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(target, b"shape-engine").unwrap();
        }
        dir
    }

    fn shape_manifest(version: &str, platform: &str, backend: &str, entrypoint: &str) -> Value {
        json!({
            "schema_version": 2,
            "id": "strata-q4-lite",
            "name": "strata-q4-lite",
            "shape": "q4_lite",
            "version": version,
            "platform": platform,
            "backend": backend,
            "entrypoint": entrypoint,
            "build_id": "x",
            "files": []
        })
    }

    #[test]
    fn shape_q4_lite_resolves_plain_and_program_newest_version_backend_and_pin() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        shape_package(
            root,
            "q4_lite",
            "0.1.74-windows-x86_64-cuda",
            shape_manifest("0.1.74", "windows-x86_64", "cuda", "strata.exe"),
            &["strata.exe", "strata-q4-lite.exe"],
        );
        // Optional variant suffix in folder name + newest version + omitted `name` defaulting to `id`.
        let mut newest_manifest = shape_manifest("0.1.76", "windows-x86_64", "cuda", "strata.exe");
        newest_manifest.as_object_mut().unwrap().remove("name");
        shape_package(
            root,
            "q4_lite",
            "0.1.76-windows-x86_64-cuda-sm120",
            newest_manifest,
            &["strata.exe", "strata-q4-lite.exe"],
        );
        shape_package(
            root,
            "q4_lite",
            "0.1.75-windows-x86_64-hip",
            shape_manifest("0.1.75", "windows-x86_64", "hip", "strata.exe"),
            &["strata.exe", "strata-q4-lite.exe"],
        );
        shape_package(
            root,
            "q4_lite",
            "0.1.77-linux-x86_64-cuda",
            shape_manifest("0.1.77", "linux-x86_64", "cuda", "strata"),
            &["strata", "strata-q4-lite"],
        );

        // Plain reference -> entrypoint of newest version for this platform.
        let plain = resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").unwrap();
        assert_eq!(plain.version, "0.1.76");
        assert_eq!(
            plain.exe,
            root.join("shapes/q4_lite/engine/0.1.76-windows-x86_64-cuda-sm120/strata.exe")
        );

        // Sibling program reference: Windows auto-appends `.exe`, trailing `.exe` normalized.
        let sibling = resolve_in(
            root,
            "component:strata-q4-lite/strata-q4-lite",
            Some("cuda"),
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(sibling.version, "0.1.76");
        assert_eq!(sibling.backend, "cuda");
        assert_eq!(
            sibling.exe,
            root.join("shapes/q4_lite/engine/0.1.76-windows-x86_64-cuda-sm120/strata-q4-lite.exe")
        );
        let sibling_with_exe = resolve_in(
            root,
            "component:strata-q4-lite/strata-q4-lite.exe",
            Some("cuda"),
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(sibling_with_exe.exe, sibling.exe);

        // Linux strips `.exe` and resolves sibling without `.exe`.
        let linux = resolve_in(
            root,
            "component:strata-q4-lite/strata-q4-lite.exe",
            None,
            "linux-x86_64",
        )
        .unwrap();
        assert_eq!(linux.version, "0.1.77");
        assert_eq!(
            linux.exe,
            root.join("shapes/q4_lite/engine/0.1.77-linux-x86_64-cuda/strata-q4-lite")
        );

        // Backend filtering picks matching backend even when another backend has a newer version.
        let hip = resolve_in(
            root,
            "component:strata-q4-lite/strata-q4-lite",
            Some("hip"),
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(hip.version, "0.1.75");
        assert_eq!(hip.backend, "hip");
        let missing_backend = resolve_in(
            root,
            "component:strata-q4-lite",
            Some("sycl"),
            "windows-x86_64",
        )
        .unwrap_err();
        assert!(
            missing_backend.contains("strata-q4-lite"),
            "{missing_backend}"
        );
        assert!(
            missing_backend.contains("配置要求 sycl"),
            "{missing_backend}"
        );
        assert_eq!(explain_component_error(&missing_backend), missing_backend);

        // Rollback pin in `<shape root>/.updates/state.json`.
        let updates = root.join("shapes/q4_lite/.updates");
        fs::create_dir_all(&updates).unwrap();
        fs::write(
            updates.join("state.json"),
            json!({"engine": {"pinned": "0.1.74-windows-x86_64-cuda"}}).to_string(),
        )
        .unwrap();
        let pinned = resolve_in(
            root,
            "component:strata-q4-lite",
            Some("cuda"),
            "windows-x86_64",
        )
        .unwrap();
        assert_eq!(pinned.version, "0.1.74");
    }

    #[test]
    fn shape_q4_lite_rejects_missing_entry_missing_program_and_bad_program_names() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        // Missing entrypoint file.
        shape_package(
            root,
            "q4_lite",
            "0.1.74-windows-x86_64-cuda",
            shape_manifest("0.1.74", "windows-x86_64", "cuda", "strata.exe"),
            &[],
        );
        let no_entry =
            resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").unwrap_err();
        assert!(no_entry.contains("strata-q4-lite"), "{no_entry}");
        assert!(no_entry.contains("缺少引擎文件 strata.exe"), "{no_entry}");
        assert!(no_entry.contains("Manager 不下载 shape 引擎"), "{no_entry}");
        assert_eq!(explain_component_error(&no_entry), no_entry);

        // Present entrypoint, missing sibling program.
        shape_package(
            root,
            "q4_lite",
            "0.1.74-windows-x86_64-cuda",
            shape_manifest("0.1.74", "windows-x86_64", "cuda", "strata.exe"),
            &["strata.exe"],
        );
        let no_prog = resolve_in(
            root,
            "component:strata-q4-lite/strata-q4-lite",
            None,
            "windows-x86_64",
        )
        .unwrap_err();
        assert!(no_prog.contains("strata-q4-lite"), "{no_prog}");
        assert!(
            no_prog.contains("已安装的引擎 0.1.74 没有 strata-q4-lite，需要更新的引擎"),
            "{no_prog}"
        );
        assert_eq!(explain_component_error(&no_prog), no_prog);

        // Invalid program names containing paths, `..`, empty, `.exe`, or non-ASCII.
        for bad in [
            "component:strata-q4-lite/",
            "component:strata-q4-lite/..",
            "component:strata-q4-lite/../strata",
            "component:strata-q4-lite/sub/strata-q4-lite",
            "component:strata-q4-lite/sub\\strata-q4-lite",
            "component:strata-q4-lite/.exe",
            "component:strata-q4-lite/-flag",
            "component:strata-q4-lite/中文",
        ] {
            let err = resolve_in(root, bad, None, "windows-x86_64").unwrap_err();
            assert!(err.contains("strata-q4-lite"), "{bad} -> {err}");
            assert!(err.contains("程序名无效"), "{bad} -> {err}");
            assert_eq!(explain_component_error(&err), err);
        }
    }

    #[test]
    fn shape_and_strata_engine_packages_never_cross_resolve() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        // A shape package placed under `<components>/engine/` is neither `strata-engine` nor `q4_lite`.
        let shape_in_engine = shape_manifest("0.1.74", "windows-x86_64", "cuda", "strata.exe");
        package(
            root,
            "0.1.74-windows-x86_64-cuda",
            shape_in_engine,
            Some("strata.exe"),
        );
        assert!(resolve_in(root, "component:strata-engine", None, "windows-x86_64").is_err());
        assert!(resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").is_err());

        // Conversely, a `strata-engine` package placed under `shapes/q4_lite/engine/` is rejected.
        shape_package(
            root,
            "q4_lite",
            "0.1.74-windows-x86_64-cuda",
            manifest("0.1.74", "windows-x86_64", "cuda"),
            &["strata.exe"],
        );
        let wrong_id =
            resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").unwrap_err();
        assert!(wrong_id.contains("id 不是 strata-q4-lite"), "{wrong_id}");

        // Wrong `name` or wrong/missing `shape` are also rejected.
        let mut wrong_name = shape_manifest("0.1.75", "windows-x86_64", "cuda", "strata.exe");
        wrong_name["name"] = json!("strata-engine");
        shape_package(
            root,
            "q4_lite",
            "0.1.75-windows-x86_64-cuda",
            wrong_name,
            &["strata.exe"],
        );
        let mut wrong_shape = shape_manifest("0.1.76", "windows-x86_64", "cuda", "strata.exe");
        wrong_shape["shape"] = json!("q4_other");
        shape_package(
            root,
            "q4_lite",
            "0.1.76-windows-x86_64-cuda",
            wrong_shape,
            &["strata.exe"],
        );
        let err = resolve_in(root, "component:strata-q4-lite", None, "windows-x86_64").unwrap_err();
        assert!(err.contains("name 不是 strata-q4-lite"), "{err}");
        assert!(err.contains("与组件 strata-q4-lite 不匹配"), "{err}");
    }

    #[test]
    fn managed_package_never_hijacks_shape_engine_references() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        managed_engine(&root, "0.1.47", true);
        let empty_components = temp.path().join("empty-components");
        let config = json!({"cwd": root.to_string_lossy(), "backend": "metal"});

        with_components_dir(&empty_components, || {
            // `strata-engine` still resolves the Mac managed engine.
            let engine = resolve_for("component:strata-engine", &config, "macos-arm64").unwrap();
            assert_eq!(engine.version, "0.1.47");

            // `strata-q4-lite` MUST NOT be hijacked into the managed `0.1.47` engine.
            let err = resolve_for("component:strata-q4-lite", &config, "macos-arm64").unwrap_err();
            assert!(err.contains("strata-q4-lite"), "{err}");
            assert_eq!(explain_component_error(&err), err);

            let prog_err = resolve_for(
                "component:strata-q4-lite/strata-q4-lite",
                &config,
                "macos-arm64",
            )
            .unwrap_err();
            assert!(prog_err.contains("strata-q4-lite"), "{prog_err}");
        });

        // When `strata-q4-lite` IS installed under components, `resolve_for` returns that shape package.
        let components = temp.path().join("components");
        shape_package(
            &components,
            "q4_lite",
            "0.1.75-macos-arm64-metal",
            shape_manifest("0.1.75", "macos-arm64", "metal", "strata"),
            &["strata", "strata-q4-lite"],
        );
        with_components_dir(&components, || {
            let shape = resolve_for(
                "component:strata-q4-lite/strata-q4-lite",
                &config,
                "macos-arm64",
            )
            .unwrap();
            assert_eq!(shape.version, "0.1.75");
            assert_eq!(
                shape.exe,
                components.join("shapes/q4_lite/engine/0.1.75-macos-arm64-metal/strata-q4-lite")
            );
        });
    }

    #[cfg(unix)]
    #[test]
    fn shape_q4_lite_rejects_symlinks_for_dirs_entrypoint_and_program() {
        use std::os::unix::fs::symlink;

        let temp = tempfile::tempdir().unwrap();
        let real_bin = temp.path().join("real-bin");
        fs::write(&real_bin, b"real").unwrap();

        // 1. Symlink entrypoint file is rejected.
        let c1 = temp.path().join("c1");
        let dir1 = shape_package(
            &c1,
            "q4_lite",
            "0.1.75-macos-arm64-metal",
            shape_manifest("0.1.75", "macos-arm64", "metal", "strata"),
            &[],
        );
        symlink(&real_bin, dir1.join("strata")).unwrap();
        let err1 = resolve_in(&c1, "component:strata-q4-lite", None, "macos-arm64").unwrap_err();
        assert!(
            err1.contains("strata-q4-lite") && err1.contains("符号链接"),
            "{err1}"
        );

        // 2. Symlink sibling program file is rejected even when entrypoint is a regular file.
        let c2 = temp.path().join("c2");
        let dir2 = shape_package(
            &c2,
            "q4_lite",
            "0.1.75-macos-arm64-metal",
            shape_manifest("0.1.75", "macos-arm64", "metal", "strata"),
            &["strata"],
        );
        symlink(&real_bin, dir2.join("strata-q4-lite")).unwrap();
        let err2 = resolve_in(
            &c2,
            "component:strata-q4-lite/strata-q4-lite",
            None,
            "macos-arm64",
        )
        .unwrap_err();
        assert!(
            err2.contains("strata-q4-lite") && err2.contains("符号链接"),
            "{err2}"
        );

        // 3. Symlink package directory is skipped.
        let c3 = temp.path().join("c3");
        let real_pkg = temp.path().join("external-pkg");
        fs::create_dir_all(&real_pkg).unwrap();
        fs::write(
            real_pkg.join(MANIFEST),
            shape_manifest("0.1.75", "macos-arm64", "metal", "strata").to_string(),
        )
        .unwrap();
        fs::write(real_pkg.join("strata"), b"ok").unwrap();
        let engine_dir3 = c3.join("shapes/q4_lite/engine");
        fs::create_dir_all(&engine_dir3).unwrap();
        symlink(&real_pkg, engine_dir3.join("0.1.75-macos-arm64-metal")).unwrap();
        let err3 = resolve_in(&c3, "component:strata-q4-lite", None, "macos-arm64").unwrap_err();
        assert!(err3.contains("没有引擎包"), "{err3}");

        // 4. Symlink `shapes`, `q4_lite`, or `engine` directory itself is rejected.
        let real_target = temp.path().join("real-target");
        fs::create_dir_all(&real_target).unwrap();

        let c_shapes = temp.path().join("c_shapes");
        fs::create_dir_all(&c_shapes).unwrap();
        symlink(&real_target, c_shapes.join("shapes")).unwrap();
        let err_s =
            resolve_in(&c_shapes, "component:strata-q4-lite", None, "macos-arm64").unwrap_err();
        assert!(
            err_s.contains("strata-q4-lite") && err_s.contains("符号链接"),
            "{err_s}"
        );

        let c_q4 = temp.path().join("c_q4");
        fs::create_dir_all(c_q4.join("shapes")).unwrap();
        symlink(&real_target, c_q4.join("shapes/q4_lite")).unwrap();
        let err_q = resolve_in(&c_q4, "component:strata-q4-lite", None, "macos-arm64").unwrap_err();
        assert!(
            err_q.contains("strata-q4-lite") && err_q.contains("符号链接"),
            "{err_q}"
        );

        let c_eng = temp.path().join("c_eng");
        fs::create_dir_all(c_eng.join("shapes/q4_lite")).unwrap();
        symlink(&real_target, c_eng.join("shapes/q4_lite/engine")).unwrap();
        let err_e =
            resolve_in(&c_eng, "component:strata-q4-lite", None, "macos-arm64").unwrap_err();
        assert!(
            err_e.contains("strata-q4-lite") && err_e.contains("符号链接"),
            "{err_e}"
        );
    }

    #[test]
    fn installed_shape_engine_classifies_installed_low_missing_and_corrupt_manifest() {
        let temp = tempfile::tempdir().unwrap();

        // 1. Not installed: only a main engine package exists (no shapes directory), or empty shapes dir.
        let missing_dir = temp.path().join("missing");
        package(
            &missing_dir,
            "0.1.73-windows-x86_64-cuda",
            manifest("0.1.73", "windows-x86_64", "cuda"),
            Some("strata.exe"),
        );
        with_components_dir(&missing_dir, || {
            assert_eq!(
                installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap(),
                ShapeEngineStatus::NotInstalled
            );
            // Empty shapes/<shape>/engine directory is still NotInstalled.
            fs::create_dir_all(missing_dir.join("shapes/q4_lite/engine")).unwrap();
            assert_eq!(
                installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap(),
                ShapeEngineStatus::NotInstalled
            );
        });

        // Another platform's valid package is NotInstalled on windows-x86_64.
        let other_platform_dir = temp.path().join("other-platform");
        shape_package(
            &other_platform_dir,
            "q4_lite",
            "0.1.75.1-linux-x86_64-cuda",
            shape_manifest("0.1.75.1", "linux-x86_64", "cuda", "strata"),
            &["strata"],
        );
        with_components_dir(&other_platform_dir, || {
            assert_eq!(
                installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap(),
                ShapeEngineStatus::NotInstalled
            );
        });

        // 2. Installed (too-old version, e.g. 0.1.73) — reports Installed with that version.
        let low_dir = temp.path().join("low");
        shape_package(
            &low_dir,
            "q4_lite",
            "0.1.73-windows-x86_64-cuda",
            shape_manifest("0.1.73", "windows-x86_64", "cuda", "strata.exe"),
            &["strata.exe"],
        );
        with_components_dir(&low_dir, || {
            let status = installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap();
            assert_eq!(status.version(), Some("0.1.73"));
            assert!(matches!(
                status,
                ShapeEngineStatus::Installed { ref version, ref backend, .. }
                    if version == "0.1.73" && backend == "cuda"
            ));
        });

        // 3. Installed (satisfies 0.1.74+, e.g. 0.1.75.1 with variant suffix) + rollback pin + ling32.
        let ok_dir = temp.path().join("ok");
        shape_package(
            &ok_dir,
            "q4_lite",
            "0.1.74-windows-x86_64-cuda",
            shape_manifest("0.1.74", "windows-x86_64", "cuda", "strata.exe"),
            &["strata.exe"],
        );
        shape_package(
            &ok_dir,
            "q4_lite",
            "0.1.75.1-windows-x86_64-cuda-cuda13",
            shape_manifest("0.1.75.1", "windows-x86_64", "cuda", "strata.exe"),
            &["strata.exe"],
        );
        let ling32_manifest = json!({
            "schema_version": 2,
            "id": "strata-ling32",
            "name": "strata-ling32",
            "shape": "ling32",
            "version": "0.1.73",
            "platform": "windows-x86_64",
            "backend": "cuda",
            "entrypoint": "strata.exe",
            "build_id": "x",
            "files": []
        });
        shape_package(
            &ok_dir,
            "ling32",
            "0.1.73-windows-x86_64-cuda",
            ling32_manifest,
            &["strata.exe"],
        );
        with_components_dir(&ok_dir, || {
            let q4 = installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap();
            assert_eq!(q4.version(), Some("0.1.75.1"));
            let ling = installed_shape_engine("ling32", None, "windows-x86_64").unwrap();
            assert_eq!(ling.version(), Some("0.1.73"));

            // Rollback pin wins, matching resolve_shape_in.
            let updates = ok_dir.join("shapes/q4_lite/.updates");
            fs::create_dir_all(&updates).unwrap();
            fs::write(
                updates.join("state.json"),
                json!({"engine": {"pinned": "0.1.74-windows-x86_64-cuda"}}).to_string(),
            )
            .unwrap();
            let pinned = installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap();
            assert_eq!(pinned.version(), Some("0.1.74"));
        });

        // 4. Shape directory exists but manifest is corrupt -> ReadError.
        let corrupt_dir = temp.path().join("corrupt");
        let broken_pkg = corrupt_dir.join("shapes/q4_lite/engine/0.1.75-windows-x86_64-cuda");
        fs::create_dir_all(&broken_pkg).unwrap();
        fs::write(broken_pkg.join(MANIFEST), "{not valid json").unwrap();
        fs::write(broken_pkg.join("strata.exe"), b"engine").unwrap();
        with_components_dir(&corrupt_dir, || {
            let status = installed_shape_engine("q4_lite", None, "windows-x86_64").unwrap();
            match status {
                ShapeEngineStatus::ReadError(reason) => {
                    assert!(reason.contains("不是有效的 JSON"), "{reason}");
                }
                other => panic!("expected ReadError for corrupt manifest, got {other:?}"),
            }
        });

        // 5. Runtime-aware lookup prefers <root>/components over user components_dir(), and falls back.
        let runtime_root = temp.path().join("runtime");
        fs::create_dir_all(&runtime_root).unwrap();
        with_components_dir(&low_dir, || {
            let from_user = installed_shape_engine_for_runtime_on(
                &runtime_root,
                "q4_lite",
                None,
                "windows-x86_64",
            )
            .unwrap();
            assert_eq!(from_user.version(), Some("0.1.73"));

            shape_package(
                &runtime_root.join(MANAGED_COMPONENTS_DIR),
                "q4_lite",
                "0.1.75.1-windows-x86_64-cuda-cuda13",
                shape_manifest("0.1.75.1", "windows-x86_64", "cuda", "strata.exe"),
                &["strata.exe"],
            );
            let from_managed = installed_shape_engine_for_runtime_on(
                &runtime_root,
                "q4_lite",
                None,
                "windows-x86_64",
            )
            .unwrap();
            assert_eq!(from_managed.version(), Some("0.1.75.1"));
        });

        // Invalid shape name returns Err.
        assert!(installed_shape_engine("../bad", None, "windows-x86_64").is_err());
    }

    #[test]
    fn known_shape_components_resolve_plain_and_program_and_reject_unknown() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();

        for (shape, component_id, program, version) in [
            (
                "nemochonk",
                "strata-nemochonk",
                "strata-nemochonk",
                "0.1.85",
            ),
            ("glimmer", "strata-glimmer", "strata-glimmer", "0.1.86"),
            ("ling32", "strata-ling32", "strata-ling32", "0.1.73"),
            ("dsv41", "strata-dsv41", "strata-dsv41", "0.1.87"),
        ] {
            let entry_win = "strata.exe";
            let prog_win = format!("{program}.exe");
            let manifest_win = json!({
                "schema_version": 2,
                "id": component_id,
                "name": component_id,
                "shape": shape,
                "version": version,
                "platform": "windows-x86_64",
                "backend": "cuda",
                "entrypoint": entry_win,
                "build_id": "x",
                "files": []
            });
            let folder_win = format!("{version}-windows-x86_64-cuda");
            shape_package(
                root,
                shape,
                &folder_win,
                manifest_win,
                &[entry_win, prog_win.as_str()],
            );

            let manifest_linux = json!({
                "schema_version": 2,
                "id": component_id,
                "name": component_id,
                "shape": shape,
                "version": version,
                "platform": "linux-x86_64",
                "backend": "cuda",
                "entrypoint": "strata",
                "build_id": "x",
                "files": []
            });
            let folder_linux = format!("{version}-linux-x86_64-cuda");
            shape_package(
                root,
                shape,
                &folder_linux,
                manifest_linux,
                &["strata", program],
            );

            assert!(unsupported_component_reason(component_id).is_none());
            assert!(unsupported_component_reason(&format!("{component_id}/{program}")).is_none());

            // Bare `<component_id>` resolves to the package entrypoint.
            let bare_ref = format!("component:{component_id}");
            let bare = resolve_in(root, &bare_ref, Some("cuda"), "windows-x86_64").unwrap();
            assert_eq!(bare.version, version);
            assert_eq!(bare.backend, "cuda");
            assert_eq!(
                bare.exe,
                root.join(format!("shapes/{shape}/engine/{folder_win}/{entry_win}"))
            );

            // `<component_id>/<program>` resolves to the sibling program (with `.exe` handling).
            let prog_ref = format!("component:{component_id}/{program}");
            let sibling = resolve_in(root, &prog_ref, Some("cuda"), "windows-x86_64").unwrap();
            assert_eq!(sibling.version, version);
            assert_eq!(
                sibling.exe,
                root.join(format!("shapes/{shape}/engine/{folder_win}/{prog_win}"))
            );
            let linux_sibling = resolve_in(
                root,
                &format!("component:{component_id}/{program}.exe"),
                Some("cuda"),
                "linux-x86_64",
            )
            .unwrap();
            assert_eq!(
                linux_sibling.exe,
                root.join(format!("shapes/{shape}/engine/{folder_linux}/{program}"))
            );

            // Invalid sibling program name fails with the standard shape program error.
            let bad_prog = resolve_in(
                root,
                &format!("component:{component_id}/../escape"),
                None,
                "windows-x86_64",
            )
            .unwrap_err();
            assert!(
                bad_prog.contains(component_id) && bad_prog.contains("程序名无效"),
                "{bad_prog}"
            );
            assert_eq!(explain_component_error(&bad_prog), bad_prog);

            // Missing package for another platform stays a shape-engine error (not wrapped in strata-engine).
            let missing_plat = resolve_in(root, &bare_ref, None, "macos-arm64").unwrap_err();
            assert!(
                missing_plat.contains(component_id)
                    && missing_plat.contains("Manager 不下载 shape 引擎"),
                "{missing_plat}"
            );
            assert_eq!(explain_component_error(&missing_plat), missing_plat);
        }

        // Unknown shape/component names still fail as unknown components.
        for unknown in ["component:strata-foo", "component:strata-foo/strata-foo"] {
            let err = resolve_in(root, unknown, None, "windows-x86_64").unwrap_err();
            assert!(
                err.contains("未知组件") && err.contains("strata-foo"),
                "{err}"
            );
            assert_eq!(explain_component_error(&err), err);
        }
    }

    #[test]
    fn recognizes_installed_component_and_shape_exe_paths_only() {
        let temp = tempfile::tempdir().unwrap();
        let components = temp.path().join("components");
        let runtime_root = temp.path().join("runtime");
        let other_root = temp.path().join("other-runtime");
        fs::create_dir_all(&runtime_root).unwrap();

        let std_pkg = components.join("engine/0.1.73-windows-x86_64-cuda");
        fs::create_dir_all(&std_pkg).unwrap();
        fs::write(std_pkg.join("strata.exe"), b"engine").unwrap();
        fs::write(
            std_pkg.join(MANIFEST),
            manifest("0.1.73", "windows-x86_64", "cuda").to_string(),
        )
        .unwrap();

        let q4_pkg = components.join("shapes/q4_lite/engine/0.1.77-windows-x86_64-cuda-cuda13");
        fs::create_dir_all(&q4_pkg).unwrap();
        fs::write(q4_pkg.join("strata.exe"), b"engine").unwrap();
        fs::write(q4_pkg.join("strata-q4-lite.exe"), b"engine").unwrap();
        fs::write(
            q4_pkg.join(MANIFEST),
            shape_manifest("0.1.77", "windows-x86_64", "cuda", "strata.exe").to_string(),
        )
        .unwrap();

        let managed_pkg = runtime_root
            .join(MANAGED_COMPONENTS_DIR)
            .join("shapes/q4_lite/engine/0.1.77-windows-x86_64-cuda-cuda13");
        fs::create_dir_all(&managed_pkg).unwrap();
        fs::write(managed_pkg.join("strata.exe"), b"engine").unwrap();
        fs::write(
            managed_pkg.join(MANIFEST),
            shape_manifest("0.1.77", "windows-x86_64", "cuda", "strata.exe").to_string(),
        )
        .unwrap();

        // Standard and shape component packages (even sibling binaries and another platform) match.
        assert!(is_installed_component_exe_in(
            &std_pkg.join("strata.exe"),
            Some(&components),
            None
        ));
        assert!(is_installed_component_exe_in(
            &q4_pkg.join("strata.exe"),
            Some(&components),
            None
        ));
        assert!(is_installed_component_exe_in(
            &q4_pkg.join("strata-q4-lite.exe"),
            Some(&components),
            None
        ));

        // Runtime-managed <root>/components/shapes/... matches only when runtime_root is provided.
        assert!(is_installed_component_exe_in(
            &managed_pkg.join("strata.exe"),
            Some(&components),
            Some(&runtime_root)
        ));
        assert!(!is_installed_component_exe_in(
            &managed_pkg.join("strata.exe"),
            Some(&components),
            None
        ));

        // Ordinary external runtime engine (even with engine-component.json) must not match.
        let external_pkg = other_root.join("engine");
        fs::create_dir_all(&external_pkg).unwrap();
        fs::write(external_pkg.join("strata.exe"), b"engine").unwrap();
        fs::write(
            external_pkg.join(MANIFEST),
            manifest("0.1.73", "windows-x86_64", "cuda").to_string(),
        )
        .unwrap();
        assert!(!is_installed_component_exe_in(
            &external_pkg.join("strata.exe"),
            Some(&components),
            Some(&runtime_root)
        ));

        // Missing manifest, wrong id/shape, or arbitrary path inside components must not match.
        let no_manifest = components.join("engine/0.1.74-windows-x86_64-cuda");
        fs::create_dir_all(&no_manifest).unwrap();
        fs::write(no_manifest.join("strata.exe"), b"engine").unwrap();
        assert!(!is_installed_component_exe_in(
            &no_manifest.join("strata.exe"),
            Some(&components),
            None
        ));

        let wrong_id = components.join("shapes/q4_lite/engine/0.1.76-windows-x86_64-cuda");
        fs::create_dir_all(&wrong_id).unwrap();
        fs::write(wrong_id.join("strata.exe"), b"engine").unwrap();
        fs::write(
            wrong_id.join(MANIFEST),
            manifest("0.1.76", "windows-x86_64", "cuda").to_string(),
        )
        .unwrap();
        assert!(!is_installed_component_exe_in(
            &wrong_id.join("strata.exe"),
            Some(&components),
            None
        ));

        let wrong_shape = components.join("shapes/q4_lite/engine/0.1.78-windows-x86_64-cuda");
        fs::create_dir_all(&wrong_shape).unwrap();
        fs::write(wrong_shape.join("strata.exe"), b"engine").unwrap();
        let mut bad_shape_manifest =
            shape_manifest("0.1.78", "windows-x86_64", "cuda", "strata.exe");
        bad_shape_manifest["shape"] = json!("ling32");
        fs::write(wrong_shape.join(MANIFEST), bad_shape_manifest.to_string()).unwrap();
        assert!(!is_installed_component_exe_in(
            &wrong_shape.join("strata.exe"),
            Some(&components),
            None
        ));

        let arbitrary = components.join("custom/bin");
        fs::create_dir_all(&arbitrary).unwrap();
        fs::write(arbitrary.join("strata.exe"), b"engine").unwrap();
        fs::write(
            arbitrary.join(MANIFEST),
            manifest("0.1.73", "windows-x86_64", "cuda").to_string(),
        )
        .unwrap();
        assert!(!is_installed_component_exe_in(
            &arbitrary.join("strata.exe"),
            Some(&components),
            None
        ));
    }
}
