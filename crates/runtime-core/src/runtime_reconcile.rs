//! Defense-in-depth startup reconciliation for stale runtime bindings (#319).
//!
//! When repeated failed, cancelled, or rolled-back updates (or cleanup) leave an
//! active profile bound to a removed runtime directory, startup reconciles the
//! DB binding to an installed valid runtime with a working Python instead of
//! failing with a raw `STARTUP_FILE_MISSING`.
//!
//! Conservative guarantees:
//! - Never silently switches away from a bound runtime directory that still exists.
//! - Never deletes or overwrites user files (models, configs, shared settings).
//! - Only updates Manager DB records (`local_installations.profile`, stale
//!   `original_profile`, `kv.strataSelectedRuntime`, and stale
//!   `kv.automaticRuntimeInstallation`).
use crate::{
    diagnostics, discovery, installation, launcher_env, processes,
    runtime_upgrade::installed_runtimes, storage, storage_location, types::ServiceProfile,
    RuntimeState,
};
use rusqlite::params;
use serde_json::Value;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

pub const CODE_RUNTIME_MISSING: &str = "STARTUP_RUNTIME_MISSING";

#[derive(Clone)]
pub struct ReconcileReport {
    pub profile: ServiceProfile,
    pub rebound_from: Option<String>,
    pub rebound_to: Option<String>,
}

fn canonical(path: &Path) -> Option<PathBuf> {
    dunce::canonicalize(path).ok()
}

fn path_key(path: &Path) -> String {
    let text = canonical(path)
        .unwrap_or_else(|| path.to_path_buf())
        .to_string_lossy()
        .replace('\\', "/");
    let text = text.trim_end_matches('/').to_string();
    if cfg!(windows) {
        text.to_ascii_lowercase()
    } else {
        text
    }
}

fn same_path(left: &Path, right: &Path) -> bool {
    path_key(left) == path_key(right)
}

fn is_inside(child: &Path, parent: &Path) -> bool {
    let (child, parent) = (path_key(child), path_key(parent));
    child == parent || child.starts_with(&format!("{parent}/"))
}

fn is_valid_runtime_dir(dir: &Path) -> bool {
    dir.is_dir() && dir.join("setup.py").is_file() && dir.join("serve/server.py").is_file()
}

fn default_python_ok(path: &Path) -> bool {
    path.is_absolute()
        && path.is_file()
        && crate::output_with_timeout(
            &path.to_string_lossy(),
            &["-c", "import sys; print(sys.version_info.major)"],
            Duration::from_secs(20),
        )
        .as_deref()
            == Some("3")
}

fn resolve_working_python(
    root: &Path,
    preferred: Option<&str>,
    python_ok: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    launcher_env::resolve(root, preferred, |path| python_ok(path))
        .ok()
        .map(|env| env.python)
}

fn semver_key(value: Option<&str>) -> Vec<u32> {
    value
        .unwrap_or_default()
        .trim_start_matches('v')
        .split(|c: char| !c.is_ascii_digit())
        .take(4)
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

fn installed_at(root: &Path) -> u64 {
    fs::metadata(root.join(discovery::RELEASE_MARKER))
        .or_else(|_| fs::metadata(root.join("setup.py")))
        .ok()
        .and_then(|meta| meta.created().or_else(|_| meta.modified()).ok())
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn config_cwd_candidate(profile: &ServiceProfile) -> Option<PathBuf> {
    let config = storage::read(profile).ok()?;
    let raw = config.get("cwd").and_then(Value::as_str)?.trim();
    if raw.is_empty() {
        return None;
    }
    let path = PathBuf::from(raw);
    path.is_absolute().then_some(path)
}

fn read_profile_row(
    state: &RuntimeState,
    profile_id: &str,
) -> Result<(ServiceProfile, ServiceProfile), String> {
    let db = state.database.lock().map_err(|e| e.to_string())?;
    let (profile_raw, original_raw): (String, String) = db
        .query_row(
            "SELECT profile, original_profile FROM local_installations WHERE id=?1",
            [profile_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|_| "本机安装尚未导入，请先完成检测与导入".to_string())?;
    let profile: ServiceProfile = serde_json::from_str(&profile_raw).map_err(|e| e.to_string())?;
    let original: ServiceProfile =
        serde_json::from_str(&original_raw).map_err(|e| e.to_string())?;
    Ok((profile, original))
}

fn write_profile_row(
    state: &RuntimeState,
    profile: &ServiceProfile,
    original: &ServiceProfile,
) -> Result<(), String> {
    let profile_raw = serde_json::to_string(profile).map_err(|e| e.to_string())?;
    let original_raw = serde_json::to_string(original).map_err(|e| e.to_string())?;
    let mut db = state.database.lock().map_err(|e| e.to_string())?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE local_installations SET profile=?1, original_profile=?2 WHERE id=?3",
        params![profile_raw, original_raw, profile.id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

fn reconcile_original_fields(
    original: &mut ServiceProfile,
    old_dir: &Path,
    new_dir: &str,
    new_python: &str,
    live_config_path: &str,
) -> bool {
    let mut changed = false;
    let orig_dir = Path::new(&original.install_dir);
    if !orig_dir.is_dir() || same_path(orig_dir, old_dir) {
        if original.install_dir != new_dir {
            original.install_dir = new_dir.to_owned();
            changed = true;
        }
    }
    let orig_py = Path::new(original.python_path.trim());
    if original.python_path.trim().is_empty() || !orig_py.is_file() || is_inside(orig_py, old_dir) {
        if !new_python.is_empty() && original.python_path != new_python {
            original.python_path = new_python.to_owned();
            changed = true;
        }
    }
    if !original.config_path.trim().is_empty()
        && !Path::new(&original.config_path).is_file()
        && !live_config_path.is_empty()
        && Path::new(live_config_path).is_file()
    {
        original.config_path = live_config_path.to_owned();
        changed = true;
    }
    changed
}

fn sync_kv_after_rebind(state: &RuntimeState, old_dir: &Path, new_dir: &str, new_python: &str) {
    let selected_stale = crate::store_get(state, installed_runtimes::SELECTED_RUNTIME_KEY.into())
        .ok()
        .is_some_and(|value| match value.as_str().map(str::trim) {
            None | Some("") => true,
            Some(raw) => {
                let path = Path::new(raw);
                !is_valid_runtime_dir(path) || same_path(path, old_dir)
            }
        });
    if selected_stale {
        let _ = crate::store_set(
            state,
            installed_runtimes::SELECTED_RUNTIME_KEY.into(),
            Value::String(new_dir.to_owned()),
        );
    }
    if let Ok(mut auto) = crate::store_get(state, "automaticRuntimeInstallation".into()) {
        let auto_stale = auto["result"]["installDir"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some_and(|raw| {
                let path = Path::new(raw);
                !is_valid_runtime_dir(path) || same_path(path, old_dir)
            });
        if auto_stale {
            auto["result"]["installDir"] = Value::String(new_dir.to_owned());
            if auto["result"]["profile"].is_object() {
                auto["result"]["profile"]["installDir"] = Value::String(new_dir.to_owned());
            }
            if !new_python.is_empty() {
                auto["result"]["pythonPath"] = Value::String(new_python.to_owned());
                if auto["result"]["profile"].is_object() {
                    auto["result"]["profile"]["pythonPath"] = Value::String(new_python.to_owned());
                }
            }
            let _ = crate::store_set(state, "automaticRuntimeInstallation".into(), auto);
        }
    }
}

fn collect_runtime_children(parent: &Path, out: &mut Vec<PathBuf>) {
    if parent.is_symlink() || !parent.is_dir() {
        return;
    }
    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.take(256).flatten() {
        let path = entry.path();
        if path.is_symlink() || !path.is_dir() {
            continue;
        }
        if let Some(root) = discovery::resolve_runtime_root(&path) {
            out.push(root);
        }
    }
}

/// Finds the best valid installed runtime with a working Python:
/// 1. `kv.automaticRuntimeInstallation.result.installDir`
/// 2. `config.cwd` from the profile's own config (when provided)
/// 3. Newest valid installed runtime in Manager/known/registered folders.
fn find_replacement_runtime(
    state: &RuntimeState,
    config_cwd: Option<&Path>,
    exclude: &Path,
    extra_roots: &[PathBuf],
    include_conventional: bool,
    python_ok: &dyn Fn(&Path) -> bool,
) -> Option<(PathBuf, PathBuf)> {
    let try_dir = |dir: &Path, preferred_python: Option<&str>| -> Option<(PathBuf, PathBuf)> {
        let root = discovery::resolve_runtime_root(dir)?;
        let root = canonical(&root)?;
        if same_path(&root, exclude) || !is_valid_runtime_dir(&root) {
            return None;
        }
        let python = resolve_working_python(&root, preferred_python, python_ok)?;
        Some((root, python))
    };

    // 1. Prefer the current automatic runtime installation if intact.
    if let Ok(auto) = crate::store_get(state, "automaticRuntimeInstallation".into()) {
        if let Some(dir) = auto["result"]["installDir"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let preferred_py = auto["result"]["pythonPath"]
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(found) = try_dir(Path::new(dir), preferred_py) {
                return Some(found);
            }
        }
    }

    // 2. Next prefer the profile config's own cwd when it points at a valid runtime.
    if let Some(cwd) = config_cwd {
        if let Some(found) = try_dir(cwd, None) {
            return Some(found);
        }
    }

    // 3. Otherwise pick the newest valid installed runtime with a working Python.
    let mut dirs = Vec::new();
    for extra in extra_roots {
        collect_runtime_children(extra, &mut dirs);
        if let Some(root) = discovery::resolve_runtime_root(extra) {
            dirs.push(root);
        }
    }
    collect_runtime_children(&state.data_dir().join("runtimes"), &mut dirs);
    if let Ok(Some(custom)) = storage_location::custom_engine_root(state) {
        collect_runtime_children(&custom.join("runtimes"), &mut dirs);
    }
    let known = installed_runtimes::known_runtimes(state);
    dirs.extend(known.keys().cloned());
    if let Ok(profiles) = state.registered_profiles() {
        for p in profiles {
            if p.managed && !p.install_dir.is_empty() {
                dirs.push(PathBuf::from(p.install_dir));
            }
        }
    }
    if include_conventional {
        let profiles = state.registered_profiles().unwrap_or_default();
        for detected in discovery::discover_runtimes_with_known(
            &profiles,
            state.data_dir(),
            storage_location::custom_engine_root(state)
                .ok()
                .flatten()
                .map(|root| root.join("runtimes")),
            &known,
        ) {
            dirs.push(PathBuf::from(detected.install_dir));
        }
    }

    let mut seen = HashSet::new();
    let mut candidates: Vec<(Vec<u32>, u64, PathBuf, PathBuf)> = Vec::new();
    for dir in dirs {
        let Some(root) = discovery::resolve_runtime_root(&dir) else {
            continue;
        };
        let Some(root) = canonical(&root) else {
            continue;
        };
        if same_path(&root, exclude) || !is_valid_runtime_dir(&root) {
            continue;
        }
        if !seen.insert(path_key(&root)) {
            continue;
        }
        let known_py = known
            .iter()
            .find(|(k, _)| same_path(k, &root))
            .map(|(_, py)| py.as_str())
            .filter(|py| !py.is_empty());
        let Some(python) = resolve_working_python(&root, known_py, python_ok) else {
            continue;
        };
        let engine_ver = discovery::runtime_version(&root, None);
        let release_ver = discovery::release_version(&root, engine_ver.as_deref());
        let version = semver_key(release_ver.as_deref().or(engine_ver.as_deref()));
        let ts = installed_at(&root);
        candidates.push((version, ts, root, python));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    candidates
        .into_iter()
        .next()
        .map(|(_, _, root, python)| (root, python))
}

/// Reconciles a registered profile before starting its service.
///
/// - When the bound runtime still exists on disk, never switches to another
///   runtime directory (only repairs a missing `python_path` inside the same
///   directory, or cleans a stale `original_profile` whose directory is gone).
/// - When the bound runtime directory no longer exists, rebinds the profile,
///   stale `original_profile`, and `strataSelectedRuntime` to the best valid
///   installed runtime with a working Python, or returns a clear bilingual
///   `STARTUP_RUNTIME_MISSING` diagnostic error.
pub(crate) fn reconcile_profile_for_startup(
    state: &RuntimeState,
    profile_id: &str,
) -> Result<ServiceProfile, String> {
    reconcile_profile_with(state, profile_id, &[], true, &default_python_ok)
        .map(|report| report.profile)
}

pub(crate) fn reconcile_profile_with(
    state: &RuntimeState,
    profile_id: &str,
    extra_roots: &[PathBuf],
    include_conventional: bool,
    python_ok: &dyn Fn(&Path) -> bool,
) -> Result<ReconcileReport, String> {
    let (mut profile, mut original) = read_profile_row(state, profile_id)?;
    if !profile.managed {
        return Ok(ReconcileReport {
            profile,
            rebound_from: None,
            rebound_to: None,
        });
    }
    let bound_dir = PathBuf::from(&profile.install_dir);
    // Upstream `components/control/<ver>` has its own dedicated rebasing path.
    if discovery::current_control_root(&bound_dir).is_some() {
        return Ok(ReconcileReport {
            profile,
            rebound_from: None,
            rebound_to: None,
        });
    }

    // Conservative guard: if the bound runtime directory still exists and is valid,
    // NEVER silently switch to a different runtime directory.
    if is_valid_runtime_dir(&bound_dir) {
        let mut changed = false;
        let py_trimmed = profile.python_path.trim().to_owned();
        if !py_trimmed.is_empty() && !Path::new(&py_trimmed).is_file() {
            if let Some(own_python) = resolve_working_python(&bound_dir, None, python_ok) {
                let new_py = own_python.to_string_lossy().into_owned();
                let old_py = profile.python_path.clone();
                profile.python_path = new_py.clone();
                changed = true;
                let _ = processes::register_service_logs(&state.logs, &profile.id);
                processes::log(
                    &state.logs,
                    &profile.id,
                    "warn",
                    format!(
                        "原 Python 路径已不存在（{old_py}），已自动改用当前运行环境的 Python（{new_py}）/ Previous Python path no longer exists ({old_py}); rebound to this runtime's working Python ({new_py})"
                    ),
                );
            }
        }
        // If historical `original_profile.install_dir` was cleaned up while the active
        // runtime is intact, sync the missing fields so startup never hits OS error 2.
        let orig_dir = Path::new(&original.install_dir);
        if !orig_dir.is_dir() {
            let live_dir = canonical(&bound_dir)
                .unwrap_or_else(|| bound_dir.clone())
                .to_string_lossy()
                .into_owned();
            let live_py = profile.python_path.clone();
            let live_cfg = profile.config_path.clone();
            let old_orig_dir = orig_dir.to_path_buf();
            if reconcile_original_fields(
                &mut original,
                &old_orig_dir,
                &live_dir,
                &live_py,
                &live_cfg,
            ) {
                changed = true;
            }
        }
        if changed {
            write_profile_row(state, &profile, &original)?;
        }
        return Ok(ReconcileReport {
            profile,
            rebound_from: None,
            rebound_to: None,
        });
    }

    // Bound runtime directory is missing (or incomplete after failed updates):
    // attempt reconciliation to an installed valid runtime with a working Python.
    let old_dir_str = profile.install_dir.clone();
    let config_cwd = config_cwd_candidate(&profile);
    let Some((new_dir, new_python)) = find_replacement_runtime(
        state,
        config_cwd.as_deref(),
        &bound_dir,
        extra_roots,
        include_conventional,
        python_ok,
    ) else {
        return Err(diagnostics::error(
            CODE_RUNTIME_MISSING,
            format!(
                "当前配置绑定的运行环境目录已不存在（{old_dir_str}），且未找到其他可用的 Strata 运行环境；请在「运行环境」页面重新安装 Strata 后重试 / The bound runtime directory no longer exists ({old_dir_str}), and no other valid Strata runtime with a working Python was found; reinstall Strata on the Environment page and try again"
            ),
            "prepare",
        ));
    };

    let new_dir_str = new_dir.to_string_lossy().into_owned();
    let new_py_str = new_python.to_string_lossy().into_owned();
    profile.install_dir = new_dir_str.clone();
    profile.python_path = new_py_str.clone();
    let live_cfg = profile.config_path.clone();
    reconcile_original_fields(
        &mut original,
        &bound_dir,
        &new_dir_str,
        &new_py_str,
        &live_cfg,
    );
    write_profile_row(state, &profile, &original)?;
    sync_kv_after_rebind(state, &bound_dir, &new_dir_str, &new_py_str);
    installation::invalidate_discovery(state.data_dir());
    let _ = processes::register_service_logs(&state.logs, &profile.id);
    processes::log(
        &state.logs,
        &profile.id,
        "warn",
        format!(
            "原运行环境目录已不存在（{old_dir_str}），已自动重新绑定到当前可用运行环境（{new_dir_str}）/ Previous runtime directory no longer exists ({old_dir_str}); rebound active profile to installed runtime ({new_dir_str})"
        ),
    );
    Ok(ReconcileReport {
        profile,
        rebound_from: Some(old_dir_str),
        rebound_to: Some(new_dir_str),
    })
}

/// Best-effort startup recovery pass called when the supervisor opens.
/// Never fails supervisor boot; reconciles a stale active profile and stale
/// `strataSelectedRuntime` when a valid installed runtime is already on disk.
pub(crate) fn reconcile_active_on_startup(state: &RuntimeState) {
    reconcile_active_on_startup_with(state, &[], true, &default_python_ok);
}

pub(crate) fn reconcile_active_on_startup_with(
    state: &RuntimeState,
    extra_roots: &[PathBuf],
    include_conventional: bool,
    python_ok: &dyn Fn(&Path) -> bool,
) {
    let active_id = ["activeLocalInstallation", "activeProfile"]
        .into_iter()
        .find_map(|key| {
            crate::store_get(state, key.into())
                .ok()
                .and_then(|value| value.as_str().map(str::trim).map(str::to_owned))
                .filter(|id| !id.is_empty())
        });
    if let Some(id) = active_id {
        if let Ok((profile, _)) = read_profile_row(state, &id) {
            if profile.managed {
                let bound = Path::new(&profile.install_dir);
                let py_missing = !profile.python_path.trim().is_empty()
                    && !Path::new(profile.python_path.trim()).is_file();
                if !is_valid_runtime_dir(bound) || py_missing {
                    let _ = reconcile_profile_with(
                        state,
                        &id,
                        extra_roots,
                        include_conventional,
                        python_ok,
                    );
                }
            }
        }
    }
    // Also repair a dangling `strataSelectedRuntime` pointing at a removed folder.
    if let Ok(selected) = crate::store_get(state, installed_runtimes::SELECTED_RUNTIME_KEY.into()) {
        if let Some(raw) = selected
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let selected_path = Path::new(raw);
            if !is_valid_runtime_dir(selected_path) {
                if let Some((new_dir, _)) = find_replacement_runtime(
                    state,
                    None,
                    selected_path,
                    extra_roots,
                    include_conventional,
                    python_ok,
                ) {
                    let _ = crate::store_set(
                        state,
                        installed_runtimes::SELECTED_RUNTIME_KEY.into(),
                        Value::String(new_dir.to_string_lossy().into_owned()),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn canonical_temp() -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        (temp, root)
    }

    fn make_runtime(dir: &Path, release: &str, with_python: bool) -> PathBuf {
        fs::create_dir_all(dir.join("serve")).unwrap();
        fs::write(dir.join("setup.py"), "# fixture").unwrap();
        fs::write(dir.join("serve/server.py"), "# fixture").unwrap();
        fs::write(
            dir.join(discovery::RELEASE_MARKER),
            json!({ "version": release }).to_string(),
        )
        .unwrap();
        #[cfg(windows)]
        let py = dir.join(".venv/Scripts/python.exe");
        #[cfg(not(windows))]
        let py = dir.join(".venv/bin/python");
        if with_python {
            fs::create_dir_all(py.parent().unwrap()).unwrap();
            fs::write(&py, "#!/bin/sh\n").unwrap();
        }
        py
    }

    fn register_pair(state: &RuntimeState, profile: &ServiceProfile, original: &ServiceProfile) {
        state
            .database
            .lock()
            .unwrap()
            .execute(
                "INSERT INTO local_installations(id,profile,original_profile,imported_at) VALUES(?1,?2,?3,0)",
                params![
                    profile.id,
                    serde_json::to_string(profile).unwrap(),
                    serde_json::to_string(original).unwrap()
                ],
            )
            .unwrap();
    }

    fn make_profile(
        id: &str,
        install_dir: &Path,
        python: &Path,
        config_path: &Path,
    ) -> ServiceProfile {
        ServiceProfile {
            id: id.into(),
            name: format!("Model {id}"),
            base_url: "http://127.0.0.1:18081".into(),
            install_dir: install_dir.to_string_lossy().into_owned(),
            python_path: python.to_string_lossy().into_owned(),
            config_path: config_path.to_string_lossy().into_owned(),
            managed: true,
        }
    }

    fn fake_python_ok(path: &Path) -> bool {
        path.is_absolute() && path.is_file()
    }

    #[test]
    fn stale_install_dir_rebinds_to_automatic_installation_and_updates_original_and_selected() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let old_dir = runtimes.join("release-old");
        let old_py = old_dir.join(".venv/bin/python");
        let old_orig_cfg = old_dir.join("strata-qwen.json");
        let current_dir = runtimes.join("release-current");
        let current_py = make_runtime(&current_dir, "0.2.38", true);

        let imported_cfg = base.join("data/imports/p1/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": current_dir.join("engine/strata"), "cwd": current_dir, "args": [] })
                .to_string(),
        )
        .unwrap();

        let profile = make_profile("p1", &old_dir, &old_py, &imported_cfg);
        let original = make_profile("p1", &old_dir, &old_py, &old_orig_cfg);
        register_pair(&state, &profile, &original);
        crate::store_set(&state, "activeLocalInstallation".into(), json!("p1")).unwrap();
        crate::store_set(
            &state,
            installed_runtimes::SELECTED_RUNTIME_KEY.into(),
            json!(old_dir.to_string_lossy()),
        )
        .unwrap();
        crate::store_set(
            &state,
            "automaticRuntimeInstallation".into(),
            json!({
                "taskId": "task-1",
                "result": {
                    "installDir": current_dir.to_string_lossy(),
                    "pythonPath": current_py.to_string_lossy(),
                }
            }),
        )
        .unwrap();

        let report = reconcile_profile_with(&state, "p1", &[], false, &fake_python_ok).unwrap();
        assert_eq!(
            report.rebound_from.as_deref(),
            Some(old_dir.to_string_lossy().as_ref())
        );
        assert_eq!(
            report.rebound_to.as_deref(),
            Some(current_dir.to_string_lossy().as_ref())
        );
        assert_eq!(PathBuf::from(&report.profile.install_dir), current_dir);
        assert_eq!(PathBuf::from(&report.profile.python_path), current_py);
        // Stored profile and original_profile in DB are both updated.
        let (saved_profile, saved_original) = read_profile_row(&state, "p1").unwrap();
        assert_eq!(PathBuf::from(&saved_profile.install_dir), current_dir);
        assert_eq!(PathBuf::from(&saved_profile.python_path), current_py);
        assert_eq!(PathBuf::from(&saved_original.install_dir), current_dir);
        assert_eq!(PathBuf::from(&saved_original.python_path), current_py);
        assert_eq!(PathBuf::from(&saved_original.config_path), imported_cfg);
        // strataSelectedRuntime is also updated.
        let selected =
            crate::store_get(&state, installed_runtimes::SELECTED_RUNTIME_KEY.into()).unwrap();
        assert_eq!(selected, json!(current_dir.to_string_lossy()));
        // Clear bilingual log entry was recorded.
        let logs = state.logs.lock().unwrap();
        let entries = logs.get("p1").unwrap();
        assert!(entries.iter().any(|e| e.message.contains("已自动重新绑定")
            && e.message.contains("rebound active profile")));
    }

    #[test]
    fn stale_install_dir_falls_back_to_config_cwd_when_automatic_installation_absent() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let old_dir = base.join("data/runtimes/release-old");
        let cwd_dir = base.join("data/runtimes/release-cwd");
        let cwd_py = make_runtime(&cwd_dir, "0.2.30", true);
        let newer_other = base.join("data/runtimes/release-other");
        make_runtime(&newer_other, "0.2.40", true);

        let imported_cfg = base.join("data/imports/p2/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": cwd_dir.join("engine/strata"), "cwd": cwd_dir, "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile(
            "p2",
            &old_dir,
            &old_dir.join(".venv/bin/python"),
            &imported_cfg,
        );
        register_pair(&state, &profile, &profile);

        let report = reconcile_profile_with(&state, "p2", &[], false, &fake_python_ok).unwrap();
        assert_eq!(PathBuf::from(&report.profile.install_dir), cwd_dir);
        assert_eq!(PathBuf::from(&report.profile.python_path), cwd_py);
    }

    #[test]
    fn stale_install_dir_picks_newest_valid_sibling_with_working_python() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let old_dir = runtimes.join("release-gone");
        let v1 = runtimes.join("release-v1");
        make_runtime(&v1, "0.2.10", true);
        let v2 = runtimes.join("release-v2");
        let v2_py = make_runtime(&v2, "0.2.35", true);
        // Newest version lacks a working Python, so v2 must be chosen instead.
        let v3_no_py = runtimes.join("release-v3-broken");
        make_runtime(&v3_no_py, "0.2.40", false);

        let imported_cfg = base.join("data/imports/p3/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile(
            "p3",
            &old_dir,
            &old_dir.join(".venv/bin/python"),
            &imported_cfg,
        );
        register_pair(&state, &profile, &profile);

        let report = reconcile_profile_with(&state, "p3", &[], false, &fake_python_ok).unwrap();
        assert_eq!(PathBuf::from(&report.profile.install_dir), v2);
        assert_eq!(PathBuf::from(&report.profile.python_path), v2_py);
    }

    #[test]
    fn valid_install_dir_is_never_switched_even_when_newer_sibling_exists() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let bound = runtimes.join("release-bound");
        let bound_py = make_runtime(&bound, "0.2.20", true);
        let newer = runtimes.join("release-newer");
        let newer_py = make_runtime(&newer, "0.2.40", true);

        let imported_cfg = base.join("data/imports/p4/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile("p4", &bound, &bound_py, &imported_cfg);
        register_pair(&state, &profile, &profile);
        crate::store_set(
            &state,
            "automaticRuntimeInstallation".into(),
            json!({ "result": { "installDir": newer.to_string_lossy(), "pythonPath": newer_py.to_string_lossy() } }),
        )
        .unwrap();

        let report = reconcile_profile_with(&state, "p4", &[], false, &fake_python_ok).unwrap();
        assert!(report.rebound_from.is_none());
        assert_eq!(PathBuf::from(&report.profile.install_dir), bound);
        assert_eq!(PathBuf::from(&report.profile.python_path), bound_py);
    }

    #[test]
    fn valid_install_dir_cleans_stale_original_profile_without_switching_runtime() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let gone_original = runtimes.join("release-cleaned-up");
        let bound = runtimes.join("release-current");
        let bound_py = make_runtime(&bound, "0.2.38", true);

        let imported_cfg = base.join("data/imports/p5/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile("p5", &bound, &bound_py, &imported_cfg);
        let original = make_profile(
            "p5",
            &gone_original,
            &gone_original.join(".venv/bin/python"),
            &gone_original.join("strata.json"),
        );
        register_pair(&state, &profile, &original);

        let report = reconcile_profile_with(&state, "p5", &[], false, &fake_python_ok).unwrap();
        assert!(report.rebound_from.is_none());
        assert_eq!(PathBuf::from(&report.profile.install_dir), bound);
        let (_, saved_original) = read_profile_row(&state, "p5").unwrap();
        assert_eq!(PathBuf::from(&saved_original.install_dir), bound);
        assert_eq!(PathBuf::from(&saved_original.python_path), bound_py);
        assert_eq!(PathBuf::from(&saved_original.config_path), imported_cfg);
    }

    #[test]
    fn valid_install_dir_repairs_missing_python_within_same_runtime_only() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let bound = runtimes.join("release-bound");
        let bound_py = make_runtime(&bound, "0.2.20", true);
        let newer = runtimes.join("release-newer");
        make_runtime(&newer, "0.2.40", true);

        let imported_cfg = base.join("data/imports/p6/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let missing_py = bound.join(".venv/bin/old-python");
        let profile = make_profile("p6", &bound, &missing_py, &imported_cfg);
        register_pair(&state, &profile, &profile);

        let report = reconcile_profile_with(&state, "p6", &[], false, &fake_python_ok).unwrap();
        assert_eq!(PathBuf::from(&report.profile.install_dir), bound);
        assert_eq!(PathBuf::from(&report.profile.python_path), bound_py);
    }

    #[test]
    fn stale_install_dir_with_no_valid_runtime_returns_structured_bilingual_error() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let gone = base.join("data/runtimes/release-gone");
        let imported_cfg = base.join("data/imports/p7/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile("p7", &gone, &gone.join(".venv/bin/python"), &imported_cfg);
        register_pair(&state, &profile, &profile);

        let error = reconcile_profile_with(&state, "p7", &[], false, &fake_python_ok)
            .err()
            .unwrap();
        let parsed: Value = serde_json::from_str(&error).unwrap();
        assert_eq!(parsed["code"], CODE_RUNTIME_MISSING);
        assert_eq!(parsed["details"]["startupPhase"], "prepare");
        let message = parsed["message"].as_str().unwrap();
        assert!(message.contains("已不存在"), "{message}");
        assert!(message.contains("no longer exists"), "{message}");
        let diag = diagnostics::build("p7", 0, 1, &error, &[], None);
        assert_eq!(diag.category, diagnostics::StartupCategory::Files);
        assert_eq!(diag.confidence, diagnostics::StartupConfidence::Confirmed);
        assert_eq!(diag.code, CODE_RUNTIME_MISSING);
    }

    #[test]
    fn startup_recovery_reconciles_stale_active_profile_and_dangling_selected_runtime() {
        let (_temp, base) = canonical_temp();
        let state = RuntimeState::open(base.join("data")).unwrap();
        let runtimes = base.join("data/runtimes");
        let gone = runtimes.join("release-gone");
        let current = runtimes.join("release-current");
        let current_py = make_runtime(&current, "0.2.38", true);

        let imported_cfg = base.join("data/imports/p8/config.json");
        fs::create_dir_all(imported_cfg.parent().unwrap()).unwrap();
        fs::write(
            &imported_cfg,
            json!({ "exe": "engine/strata", "args": [] }).to_string(),
        )
        .unwrap();

        let profile = make_profile("p8", &gone, &gone.join(".venv/bin/python"), &imported_cfg);
        register_pair(&state, &profile, &profile);
        crate::store_set(&state, "activeLocalInstallation".into(), json!("p8")).unwrap();
        crate::store_set(
            &state,
            installed_runtimes::SELECTED_RUNTIME_KEY.into(),
            json!(gone.to_string_lossy()),
        )
        .unwrap();

        reconcile_active_on_startup_with(&state, &[], false, &fake_python_ok);

        let (saved_profile, _) = read_profile_row(&state, "p8").unwrap();
        assert_eq!(PathBuf::from(&saved_profile.install_dir), current);
        assert_eq!(PathBuf::from(&saved_profile.python_path), current_py);
        let selected =
            crate::store_get(&state, installed_runtimes::SELECTED_RUNTIME_KEY.into()).unwrap();
        assert_eq!(selected, json!(current.to_string_lossy()));
    }
}
