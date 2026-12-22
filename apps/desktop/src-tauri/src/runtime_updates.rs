//! Read-only update metadata remains available while an older supervisor keeps
//! the current service running. Installation and ZIP updates still belong to it.
use crate::supervisor_client::SupervisorClient;
use serde_json::{json, Value};

const UPDATE_INFO_KEY: &str = "strataUpstreamUpdateInfo";

pub async fn update_info(ipc: &SupervisorClient, force: bool) -> Result<Value, String> {
    match ipc
        .request("runtime_update_info", json!({"force": force}))
        .await
    {
        Ok(info) => return Ok(info),
        Err(error) if error.code == "unknown_method" => {}
        Err(error) => return Err(error.to_string()),
    }
    let cached = ipc
        .request("store_get", json!({"key": UPDATE_INFO_KEY}))
        .await
        .map_err(|error| error.to_string())?;
    let info = strata_runtime_core::runtime_upgrade::update_info_with_cache(cached, force).await?;
    let info = serde_json::to_value(info).map_err(|error| error.to_string())?;
    ipc.request("store_set", json!({"key": UPDATE_INFO_KEY, "value": info}))
        .await
        .map_err(|error| error.to_string())?;
    Ok(info)
}

/// Resolve the matching official engine package without starting or replacing a
/// running supervisor. When a running service keeps an older supervisor alive,
/// compute the match locally from read-only IPC snapshots so newer engine-path
/// rules (e.g. concrete shape/component engine paths) apply immediately.
pub async fn resolve_asset(
    ipc: &SupervisorClient,
    install_dir: String,
    asset_name: Option<String>,
    target_version: Option<String>,
) -> Result<Value, String> {
    resolve_asset_with_components(ipc, install_dir, asset_name, target_version, None).await
}

async fn resolve_asset_with_components(
    ipc: &SupervisorClient,
    install_dir: String,
    asset_name: Option<String>,
    target_version: Option<String>,
    components: Option<std::path::PathBuf>,
) -> Result<Value, String> {
    let hello = strata_local_ipc::call(&ipc.data_dir, "hello", json!({})).await;
    if let Ok(status) = hello {
        if matches!(ipc.matches_package(&status), Ok(false)) {
            let profiles_value =
                strata_local_ipc::call(&ipc.data_dir, "local_installations", json!({}))
                    .await
                    .map_err(|error| error.to_string())?;
            let profiles: Vec<strata_runtime_core::types::ServiceProfile> =
                serde_json::from_value(profiles_value).map_err(|error| error.to_string())?;
            let cached =
                strata_local_ipc::call(&ipc.data_dir, "store_get", json!({"key": UPDATE_INFO_KEY}))
                    .await
                    .map_err(|error| error.to_string())?;
            let asset = match components {
                Some(dir) => {
                    strata_runtime_core::runtime_upgrade::resolve_release_download_asset_with_inputs_in(
                        profiles,
                        cached,
                        Some(dir),
                        &install_dir,
                        asset_name.as_deref(),
                        target_version.as_deref(),
                    )
                    .await?
                }
                None => {
                    strata_runtime_core::runtime_upgrade::resolve_release_download_asset_with_inputs(
                        profiles,
                        cached,
                        &install_dir,
                        asset_name.as_deref(),
                        target_version.as_deref(),
                    )
                    .await?
                }
            };
            return serde_json::to_value(asset).map_err(|error| error.to_string());
        }
    }
    match strata_local_ipc::call(
        &ipc.data_dir,
        "resolve_runtime_zip_asset_v1",
        json!({"installDir": install_dir, "assetName": asset_name, "targetVersion": target_version}),
    )
    .await
    {
        Ok(result) => Ok(result),
        Err(error) if error.code == "unknown_method" => {
            Err("当前后台不支持自动匹配更新包，请更新管理器后台或手动选择包".into())
        }
        Err(error) if error.code == "runtime_operation" => Err(error.message),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use sha2::Digest;
    use std::{
        path::Path,
        sync::{Arc, Mutex},
        time::Duration,
    };
    use strata_local_ipc::{Request, RpcError};
    use tokio_util::sync::CancellationToken;

    struct Legacy {
        cached: Value,
        methods: Vec<String>,
        response: Result<Value, RpcError>,
    }

    fn cached_release() -> Value {
        json!({
            "checkedAt": strata_runtime_core::types::now(),
            "supportedVersion": strata_runtime_core::runtime_upgrade::VERSION,
            "supportedRevision": strata_runtime_core::installation::SOURCE_REVISION,
            "latestVersion": "0.1.42",
            "releaseName": "Strata 0.1.42",
            "releaseUrl": "https://github.com/Niko1221/Strata/releases/tag/v0.1.42",
            "notes": "Cached official release notes",
            "publishedAt": "2026-10-10T16:10:01Z",
            "assets": [],
            "sourceRevision": "a".repeat(40),
            "sourceArchiveUrl": format!("https://codeload.github.com/Niko1221/Strata/zip/{}", "a".repeat(40)),
            "updateAvailable": true,
            "installable": false,
            "error": null,
        })
    }

    async fn legacy_server(
        data: &Path,
        state: Arc<Mutex<Legacy>>,
    ) -> (
        CancellationToken,
        tokio::task::JoinHandle<Result<(), RpcError>>,
    ) {
        let stop = CancellationToken::new();
        let token = stop.clone();
        let directory = data.to_owned();
        let server = tokio::spawn(async move {
            strata_local_ipc::serve(&directory, token, move |request: Request| {
                let state = state.clone();
                async move {
                    let mut state = state.lock().unwrap();
                    state.methods.push(request.method.clone());
                    match request.method.as_str() {
                        "hello" => Ok(json!({
                            "pid": 123, "activeServices": 1,
                            "version": "legacy-fixture", "executableHash": "legacy-fixture",
                            "health": {"fixture": {"pid": 456, "loaded": true}},
                        })),
                        "runtime_update_info" => state.response.clone(),
                        "store_get" => {
                            assert_eq!(request.params["key"], UPDATE_INFO_KEY);
                            Ok(state.cached.clone())
                        }
                        "store_set" => {
                            assert_eq!(request.params["key"], UPDATE_INFO_KEY);
                            state.cached = request.params["value"].clone();
                            Ok(Value::Null)
                        }
                        _ => panic!("Read-only compatibility sent {}", request.method),
                    }
                }
            })
            .await
        });
        for _ in 0..100 {
            if strata_local_ipc::call(data, "hello", json!({}))
                .await
                .is_ok()
            {
                return (stop, server);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("isolated legacy RPC server failed to start");
    }

    fn client(data: &Path) -> SupervisorClient {
        // A readable package identity is sufficient: the busy fixture must never
        // execute it or ask to replace the existing background.
        std::fs::write(
            data.join("strata-supervisor.exe"),
            "never execute this fixture",
        )
        .unwrap();
        SupervisorClient::new(data.to_owned(), data.to_owned())
    }

    #[tokio::test]
    async fn legacy_unknown_method_uses_cached_notes_without_service_or_background_changes() {
        let temp = tempfile::tempdir().unwrap();
        let cached = cached_release();
        let state = Arc::new(Mutex::new(Legacy {
            cached: cached.clone(),
            methods: Vec::new(),
            response: Err(RpcError::new("unknown_method", "unsupported legacy method")),
        }));
        let (stop, server) = legacy_server(temp.path(), state.clone()).await;
        let before = strata_local_ipc::call(temp.path(), "hello", json!({}))
            .await
            .unwrap();
        let result = update_info(&client(temp.path()), false).await.unwrap();
        assert_eq!(result["checkedAt"], cached["checkedAt"]);
        assert_eq!(result["notes"], cached["notes"]);
        assert_eq!(result["latestVersion"], "0.1.42");
        let after = strata_local_ipc::call(temp.path(), "hello", json!({}))
            .await
            .unwrap();
        assert_eq!(after, before);
        {
            let state = state.lock().unwrap();
            assert_eq!(state.cached, result);
            assert!(state.methods.iter().all(|method| matches!(
                method.as_str(),
                "hello" | "runtime_update_info" | "store_get" | "store_set"
            )));
        }
        stop.cancel();
        server.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn real_backend_errors_do_not_fall_back_or_change_cached_release() {
        let temp = tempfile::tempdir().unwrap();
        let cached = cached_release();
        let state = Arc::new(Mutex::new(Legacy {
            cached: cached.clone(),
            methods: Vec::new(),
            response: Err(RpcError::new("service_busy", "controlled backend refusal")),
        }));
        let (stop, server) = legacy_server(temp.path(), state.clone()).await;
        let error = update_info(&client(temp.path()), false).await.unwrap_err();
        assert!(error.contains("service_busy"));
        {
            let state = state.lock().unwrap();
            assert_eq!(state.cached, cached);
            assert!(!state
                .methods
                .iter()
                .any(|method| method == "store_get" || method == "store_set"));
        }
        stop.cancel();
        server.await.unwrap().unwrap();
    }

    #[tokio::test]
    #[ignore = "explicit live legacy metadata verification; writes only the release-info cache"]
    async fn live_legacy_update_metadata_and_runtime_detection_keep_service_identity() {
        let data = std::env::var_os("STRATA_METADATA_READONLY_DATA_DIR")
            .map(std::path::PathBuf::from)
            .expect("set the explicit existing supervisor data directory");
        assert!(data.is_absolute());
        let before = strata_local_ipc::call(&data, "hello", json!({}))
            .await
            .unwrap();
        assert!(
            before["activeServices"]
                .as_u64()
                .is_some_and(|count| count > 0),
            "Run this acceptance only while the existing background has an active service"
        );
        // Reuse the verified running package as the package identity, so this
        // test never stages a new supervisor or attempts package replacement.
        let executable = std::path::PathBuf::from(
            before["executablePath"]
                .as_str()
                .expect("existing supervisor package path"),
        );
        let hash = format!(
            "{:x}",
            sha2::Sha256::digest(std::fs::read(&executable).unwrap())
        );
        assert_eq!(before["executableHash"], hash);
        assert_eq!(before["version"], env!("CARGO_PKG_VERSION"));
        if let Some(override_path) = std::env::var_os("STRATA_MANAGER_SUPERVISOR") {
            assert_eq!(
                dunce::canonicalize(override_path).unwrap(),
                dunce::canonicalize(&executable).unwrap(),
                "Remove a development package override before this live read-only acceptance"
            );
        }
        let client = SupervisorClient::new(data.clone(), executable.parent().unwrap().into());
        let unsupported =
            strata_local_ipc::call(&data, "runtime_update_info", json!({"force": false}))
                .await
                .expect_err(
                    "This acceptance specifically targets the legacy unknown_method response",
                );
        assert_eq!(unsupported.code, "unknown_method");
        let release = update_info(&client, false).await.unwrap();
        assert!(
            release["error"].is_null(),
            "Metadata check failed: {}",
            release["error"]
        );
        assert!(release["latestVersion"].is_string());
        assert!(release["notes"].is_string());
        let installation = crate::runtime_detection::installation_status(&client)
            .await
            .unwrap();
        assert!(installation["detectedRuntimes"]
            .as_array()
            .is_some_and(|runtimes| !runtimes.is_empty()));
        let models = crate::runtime_detection::local_models(&client, None)
            .await
            .unwrap();
        let running = models
            .as_array()
            .unwrap()
            .iter()
            .find(|model| model["running"].as_bool() == Some(true))
            .expect("native discovery must identify the already running service");
        assert!(running["pid"].as_u64().is_some_and(|pid| pid > 0));
        assert!(running["detectedPort"]
            .as_u64()
            .is_some_and(|port| port > 0));
        assert!(std::path::Path::new(running["configPath"].as_str().unwrap()).is_file());
        println!(
            "Native discovery: runtime {}, config {}, API port {}, process {}",
            running["installDir"], running["configPath"], running["detectedPort"], running["pid"]
        );
        let after = strata_local_ipc::call(&data, "hello", json!({}))
            .await
            .unwrap();
        for key in ["pid", "executableHash", "activeServices"] {
            assert_eq!(after[key], before[key], "Changed live background {key}");
        }
        println!("Legacy release metadata and runtime detection passed; supervisor PID {}, {} active service(s), release {}",
            after["pid"], after["activeServices"], release["latestVersion"]);
    }

    #[tokio::test]
    async fn stale_supervisor_resolves_concrete_shape_engine_asset_locally_without_calling_old_rpc()
    {
        let temp = tempfile::tempdir().unwrap();
        let runtime = temp.path().join("terminal");
        let components = temp.path().join("components");
        let pkg = components.join("shapes/q4_lite/engine/0.1.77-windows-x86_64-cuda-cuda13");
        std::fs::create_dir_all(&runtime).unwrap();
        std::fs::create_dir_all(&pkg).unwrap();
        let exe = pkg.join("strata.exe");
        std::fs::write(&exe, b"engine").unwrap();
        std::fs::write(
            pkg.join("BUILD.json"),
            json!({"version": "0.1.77", "cuda": "13.0", "archs": [75, 86, 89, 120]}).to_string(),
        )
        .unwrap();
        std::fs::write(
            pkg.join("engine-component.json"),
            json!({
                "schema_version": 2,
                "id": "strata-q4-lite",
                "name": "strata-q4-lite",
                "version": "0.1.77",
                "platform": "windows-x86_64",
                "backend": "cuda",
                "shape": "q4_lite",
                "variant": "cuda13",
                "entrypoint": "strata.exe",
            })
            .to_string(),
        )
        .unwrap();
        let config_path = temp.path().join("config.json");
        std::fs::write(
            &config_path,
            json!({
                "cwd": runtime,
                "exe": exe,
            })
            .to_string(),
        )
        .unwrap();
        let profile = strata_runtime_core::types::ServiceProfile {
            id: "q4-profile".into(),
            name: "qwen4".into(),
            base_url: "http://127.0.0.1:18081".into(),
            install_dir: runtime.to_string_lossy().into(),
            python_path: "never-executed.exe".into(),
            config_path: config_path.to_string_lossy().into(),
            managed: true,
        };
        let asset_name = "strata-engine-0.1.84-windows-x86_64-cuda-cuda13.tar.gz";
        let cached = json!({
            "checkedAt": strata_runtime_core::types::now(),
            "supportedVersion": strata_runtime_core::runtime_upgrade::VERSION,
            "supportedRevision": strata_runtime_core::installation::SOURCE_REVISION,
            "latestVersion": "0.2.38",
            "releaseName": "Strata 0.2.38",
            "releaseUrl": "https://github.com/Niko1221/Strata/releases/tag/v0.2.38",
            "notes": "Cached official release notes",
            "publishedAt": "2026-12-20T00:00:00Z",
            "assets": [{
                "name": asset_name,
                "url": format!("https://github.com/Niko1221/Strata/releases/download/v0.2.34/{asset_name}"),
                "size": 1024,
                "sha256": "a".repeat(64),
                "variant": "cuda13",
                "engineVersion": "0.1.84",
            }],
            "sourceRevision": "b".repeat(40),
            "sourceArchiveUrl": format!("https://codeload.github.com/Niko1221/Strata/zip/{}", "b".repeat(40)),
            "updateAvailable": true,
            "installable": true,
            "error": null,
        });
        let methods = Arc::new(Mutex::new(Vec::<String>::new()));
        let recorded = methods.clone();
        let stop = CancellationToken::new();
        let token = stop.clone();
        let directory = temp.path().to_owned();
        let cached_reply = cached.clone();
        let server = tokio::spawn(async move {
            strata_local_ipc::serve(&directory, token, move |request: Request| {
                let recorded = recorded.clone();
                let profile = profile.clone();
                let cached_reply = cached_reply.clone();
                async move {
                    recorded.lock().unwrap().push(request.method.clone());
                    match request.method.as_str() {
                        "hello" => Ok(json!({
                            "pid": 123,
                            "activeServices": 1,
                            "version": "0.2.66",
                            "executableHash": "stale-hash",
                        })),
                        "local_installations" => Ok(json!([profile])),
                        "store_get" => {
                            assert_eq!(request.params["key"], UPDATE_INFO_KEY);
                            Ok(cached_reply)
                        }
                        other => panic!("Unexpected RPC to stale supervisor: {other}"),
                    }
                }
            })
            .await
        });
        for _ in 0..100 {
            if strata_local_ipc::call(temp.path(), "hello", json!({}))
                .await
                .is_ok()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let resolved = resolve_asset_with_components(
            &client(temp.path()),
            runtime.to_string_lossy().into(),
            None,
            None,
            Some(components),
        )
        .await
        .unwrap();
        assert_eq!(resolved["name"], asset_name);
        assert_eq!(resolved["variant"], "cuda13");
        let called = methods.lock().unwrap().clone();
        assert!(!called.iter().any(|m| m == "resolve_runtime_zip_asset_v1"));
        stop.cancel();
        server.await.unwrap().unwrap();
    }

    #[tokio::test]
    #[ignore = "explicit live read-only check against the running stale supervisor"]
    async fn live_stale_supervisor_resolves_cuda13_asset_readonly() {
        let data = std::path::PathBuf::from(
            std::env::var_os("STRATA_LIVE_DATA_DIR").expect("set STRATA_LIVE_DATA_DIR"),
        );
        let runtime =
            std::env::var("STRATA_LIVE_RUNTIME_DIR").expect("set STRATA_LIVE_RUNTIME_DIR");
        let release_dir = std::path::PathBuf::from(
            std::env::var_os("STRATA_PACKAGED_RELEASE_DIR")
                .expect("set STRATA_PACKAGED_RELEASE_DIR"),
        );
        let before = strata_local_ipc::call(&data, "hello", json!({}))
            .await
            .unwrap();
        println!(
            "live before: version={} pid={} active={} hash={}",
            before["version"], before["pid"], before["activeServices"], before["executableHash"]
        );
        let client = SupervisorClient::new(data.clone(), release_dir);
        let resolved = resolve_asset(&client, runtime, None, None).await.unwrap();
        println!("live resolved: {}", resolved);
        assert_eq!(resolved["variant"], "cuda13");
        let after = strata_local_ipc::call(&data, "hello", json!({}))
            .await
            .unwrap();
        for key in ["pid", "version", "executableHash", "activeServices"] {
            assert_eq!(after[key], before[key], "Live supervisor {key} changed");
        }
    }

    #[tokio::test]
    #[ignore = "explicit isolated real 0.2.66 -> packaged 0.2.70 supervisor handoff check"]
    async fn isolated_real_0266_to_packaged_0270_supervisor_handoff() {
        let old_exe = std::path::PathBuf::from(
            std::env::var_os("STRATA_OLD_SUPERVISOR_EXE").expect("set STRATA_OLD_SUPERVISOR_EXE"),
        );
        let release_dir = std::path::PathBuf::from(
            std::env::var_os("STRATA_PACKAGED_RELEASE_DIR")
                .expect("set STRATA_PACKAGED_RELEASE_DIR"),
        );
        let expected_hash = format!(
            "{:x}",
            sha2::Sha256::digest(std::fs::read(release_dir.join("strata-supervisor.exe")).unwrap())
        );
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path().join("data");
        let old_dir = data.join("supervisor").join("0.2.66-test");
        std::fs::create_dir_all(&old_dir).unwrap();
        let staged_old = old_dir.join("strata-supervisor.exe");
        std::fs::copy(&old_exe, &staged_old).unwrap();

        let mut command = std::process::Command::new(&staged_old);
        command
            .args(["--data-dir"])
            .arg(&data)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command.spawn().unwrap();
        let mut old_hello = Value::Null;
        for _ in 0..100 {
            if let Ok(status) = strata_local_ipc::call(&data, "hello", json!({})).await {
                old_hello = status;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(old_hello["version"], "0.2.66", "old hello: {old_hello}");
        assert_eq!(old_hello["activeServices"], 0, "old hello: {old_hello}");
        let old_pid = old_hello["pid"].as_u64().unwrap();
        println!(
            "isolated old: pid={old_pid} version={} hash={}",
            old_hello["version"], old_hello["executableHash"]
        );

        let client = SupervisorClient::new(data.clone(), release_dir);
        client.ensure_current_background().await.unwrap();

        let new_hello = strata_local_ipc::call(&data, "hello", json!({}))
            .await
            .unwrap();
        println!(
            "isolated new: pid={} version={} hash={}",
            new_hello["pid"], new_hello["version"], new_hello["executableHash"]
        );
        assert_eq!(new_hello["version"], env!("CARGO_PKG_VERSION"));
        assert_ne!(new_hello["pid"].as_u64().unwrap(), old_pid);
        assert_eq!(new_hello["executableHash"], expected_hash);

        let _ = strata_local_ipc::call(&data, "shutdown_supervisor", json!({})).await;
        let _ = child.wait();
        for _ in 0..100 {
            if strata_local_ipc::call(&data, "hello", json!({}))
                .await
                .is_err()
            {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}
