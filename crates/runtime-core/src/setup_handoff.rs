//! Durable setup-to-registration handoff. This module never starts a service.
use crate::{
    discovery::LocalCandidate, disk::dsv41, processes::TaskRecord, types::*, RuntimeState,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS setup_handoffs(task_id TEXT PRIMARY KEY,intent TEXT NOT NULL,commands_succeeded INTEGER NOT NULL DEFAULT 0,result TEXT NOT NULL);";

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupIntent {
    pub profile: ServiceProfile,
    pub family: String,
    pub quant: String,
    pub context: u32,
    pub images: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HandoffResult {
    pub task_id: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<ConfigChoice>,
    /// What differs between the model already in My models and this preparation (#225), so the
    /// page can name it in the user's language instead of a generic list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub differences: Vec<SnapshotDifference>,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDifference {
    /// `model` (model_name), `weights` (weight files), `context` (tokens) or `images` (`true`/`false`).
    pub field: String,
    pub current: String,
    pub prepared: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ConfigChoice {
    pub config_path: String,
    pub name: String,
}

pub struct SetupHook {
    pub state: Arc<RuntimeState>,
    pub intent: SetupIntent,
}

fn result(task_id: &str, status: &str, error: Option<String>) -> HandoffResult {
    HandoffResult {
        task_id: task_id.into(),
        status: status.into(),
        profile_id: None,
        error,
        choices: Vec::new(),
        differences: Vec::new(),
    }
}

fn write_result(connection: &Connection, value: &HandoffResult) -> Result<(), String> {
    connection
        .execute(
            "UPDATE setup_handoffs SET result=?2 WHERE task_id=?1",
            params![
                value.task_id,
                serde_json::to_string(value).map_err(|e| e.to_string())?
            ],
        )
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Both the task and its full setup intent commit before any child is spawned.
pub fn persist_launch(hook: &SetupHook, record: &TaskRecord) -> Result<(), String> {
    let mut database = hook.state.database.lock().map_err(|e| e.to_string())?;
    database.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    let transaction = database.transaction().map_err(|e| e.to_string())?;
    crate::processes::persist_task_connection(&transaction, record)?;
    transaction
        .execute(
            "INSERT INTO setup_handoffs(task_id,intent,result) VALUES(?1,?2,?3)",
            params![
                record.status.id,
                serde_json::to_string(&hook.intent).map_err(|e| e.to_string())?,
                serde_json::to_string(&result(&record.status.id, "pending", None))
                    .map_err(|e| e.to_string())?
            ],
        )
        .map_err(|e| e.to_string())?;
    transaction.commit().map_err(|e| e.to_string())
}

fn read_entry(
    state: &RuntimeState,
    task_id: &str,
) -> Result<(SetupIntent, bool, HandoffResult), String> {
    let database = state.database.lock().map_err(|e| e.to_string())?;
    let (intent, succeeded, value): (String, bool, String) = database
        .query_row(
            "SELECT intent,commands_succeeded,result FROM setup_handoffs WHERE task_id=?1",
            [task_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|e| format!("模型准备任务未登记: {e}"))?;
    Ok((
        serde_json::from_str(&intent).map_err(|e| e.to_string())?,
        succeeded,
        serde_json::from_str(&value).map_err(|e| e.to_string())?,
    ))
}

/// Serialize against cancellation until the durable command-success point and
/// registration have completed. No request can cancel after this commit point.
pub fn commands_completed(hook: &SetupHook, task_id: &str) -> Result<(), String> {
    let _operation = hook
        .state
        .runtime_operations
        .lock()
        .map_err(|e| e.to_string())?;
    let mut tasks = hook.state.tasks.lock().map_err(|e| e.to_string())?;
    let record = tasks.get_mut(task_id).ok_or("模型准备任务不存在")?;
    if record.cancelled {
        return Err("任务已取消；没有自动登记模型".into());
    }
    record.status.state = "completed".into();
    record.status.finished_at = Some(now());
    record.status.message = "模型文件准备完成，正在验证并登记".into();
    {
        let mut database = hook.state.database.lock().map_err(|e| e.to_string())?;
        let transaction = database.transaction().map_err(|e| e.to_string())?;
        transaction
            .execute(
                "UPDATE setup_handoffs SET commands_succeeded=1 WHERE task_id=?1",
                [task_id],
            )
            .map_err(|e| e.to_string())?;
        crate::processes::persist_task_connection(&transaction, record)?;
        transaction.commit().map_err(|e| e.to_string())?;
    }
    let value = resolve_locked(&hook.state, task_id, None)?;
    record.status.message = match value.status.as_str() {
        "registered" => "模型准备完成并已加入本机模型；可选择使用".into(),
        _ => format!(
            "模型文件准备完成；{}",
            value.error.as_deref().unwrap_or("登记需要处理")
        ),
    };
    crate::processes::persist_task(&hook.state.database, record)?;
    Ok(())
}

pub fn terminated(hook: &SetupHook, task: &TaskStatus) -> Result<(), String> {
    if task.state == "completed" {
        return Ok(());
    }
    let (_, succeeded, _) = read_entry(&hook.state, &task.id)?;
    if succeeded {
        return Ok(());
    }
    let value = result(
        &task.id,
        if task.state == "cancelled" {
            "cancelled"
        } else {
            "failed"
        },
        Some(task.message.clone()),
    );
    write_result(
        &*hook.state.database.lock().map_err(|e| e.to_string())?,
        &value,
    )
}

pub fn list(state: &RuntimeState) -> Result<Vec<HandoffResult>, String> {
    let database = state.database.lock().map_err(|e| e.to_string())?;
    database.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    let mut query = database.prepare("SELECT h.result FROM setup_handoffs h JOIN tasks t ON t.id=h.task_id ORDER BY t.rowid DESC LIMIT 100").map_err(|e|e.to_string())?;
    let values = query
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .map(|row| {
            serde_json::from_str(&row.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        })
        .collect();
    values
}

pub fn resolve(
    state: &RuntimeState,
    task_id: &str,
    config_path: Option<&str>,
) -> Result<HandoffResult, String> {
    let _operation = state.runtime_operations.lock().map_err(|e| e.to_string())?;
    let (intent, _, previous) = read_entry(state, task_id)?;
    if previous.status == "registered" || previous.status == "cancelled" {
        return Ok(previous);
    }
    let root = dunce::canonicalize(&intent.profile.install_dir).map_err(|e| e.to_string())?;
    if state
        .tasks
        .lock()
        .map_err(|e| e.to_string())?
        .values()
        .any(|task| task.status.state == "running" && task.runtime_path.as_ref() == Some(&root))
    {
        return Err("该运行环境仍在准备文件，请等待当前任务结束再重新检测".into());
    }
    resolve_locked(state, task_id, config_path)
}

fn resolve_locked(
    state: &RuntimeState,
    task_id: &str,
    config_path: Option<&str>,
) -> Result<HandoffResult, String> {
    let (intent, succeeded, previous) = read_entry(state, task_id)?;
    if previous.status == "registered" || previous.status == "cancelled" {
        return Ok(previous);
    }
    if !succeeded {
        return Err("准备命令尚未成功结束；不会登记失败或取消任务的文件".into());
    }
    let value = match find_and_register(state, &intent, config_path) {
        Ok(profile_id) => HandoffResult {
            task_id: task_id.into(),
            status: "registered".into(),
            profile_id: Some(profile_id),
            error: None,
            choices: Vec::new(),
            differences: Vec::new(),
        },
        Err((status, profile_id, error, choices, differences)) => HandoffResult {
            task_id: task_id.into(),
            status: status.into(),
            profile_id,
            error: Some(error),
            choices,
            differences,
        },
    };
    write_result(&*state.database.lock().map_err(|e| e.to_string())?, &value)?;
    Ok(value)
}

type RegistrationError = (
    &'static str,
    Option<String>,
    String,
    Vec<ConfigChoice>,
    Vec<SnapshotDifference>,
);
fn failure(error: impl Into<String>) -> RegistrationError {
    ("failed", None, error.into(), Vec::new(), Vec::new())
}

fn family_name(family: &str) -> Option<&'static str> {
    match family {
        "qwen" => Some("qwen3.8-flash-next"),
        "swift" => Some("swift-1.5"),
        "coder" => Some("qwen3.8-flash-next-coder"),
        "unsloth" => Some("qwen3.8-flash-next-unsloth"),
        "qwen36" => Some("qwen3.6-35b-a3b"), // setup.py OWN_PATH_FAMILIES name
        "nvfp4" => Some(crate::disk::nvfp4::MODEL_NAME), // setup.py FAMILIES["nvfp4"]["name"]
        "qwen4" => Some(crate::disk::qwen4::UPSTREAM_FAMILY), // strata_control/qwen4_family.py FAMILY
        "ling32" => Some(crate::disk::ling32::UPSTREAM_FAMILY), // strata_control/ling32_family.py FAMILY
        "nemochonk" => Some(crate::disk::nemochonk::UPSTREAM_FAMILY), // strata_control/nemochonk_family.py FAMILY
        "glimmer" => Some(crate::disk::glimmer::UPSTREAM_FAMILY), // strata_control/glimmer_family.py FAMILY
        // Manager's ORCA.md import (orca_import.rs), not a setup.py family.
        "orca" => Some("orcarouter-qwen3.8-flash-next-uncensored"),
        _ => None,
    }
}

/// The model_name a finished setup task registers: setup.py's `<family name>-<quant>`, or Manager's
/// `community-<slug>-<quant>` for a community model (community_model.rs renames the config to it) and
/// `local-<slug>-<quant>` for a renamed local copy (local_model.rs RenamedCopy).
fn expected_model_name(intent: &SetupIntent) -> Option<String> {
    if let Some(slug) = intent
        .family
        .strip_prefix(crate::community_model::FAMILY_PREFIX)
    {
        return Some(crate::community_model::model_name(slug, &intent.quant));
    }
    if let Some(slug) = intent
        .family
        .strip_prefix(crate::local_model::RENAMED_FAMILY_PREFIX)
    {
        return Some(crate::local_model::renamed_model_name(slug, &intent.quant));
    }
    // setup.py MULTI_FILE_FAMILIES: one model_name for every DeepSeek-V4.1-Flash set; the set is in the file name.
    if intent.family == dsv41::FAMILY {
        return Some(dsv41::MODEL_NAME.into());
    }
    family_name(&intent.family).map(|name| format!("{name}-{}", intent.quant.to_ascii_lowercase()))
}

/// The config file a family writes when its filename is pinned to its tag: `strata-<tag lower>.json` (setup.py cfg_path).
fn expected_config_file(intent: &SetupIntent) -> Option<String> {
    if intent.family == dsv41::FAMILY {
        return dsv41::set(&intent.quant)
            .map(|set| format!("strata-{}.json", set.tag().to_lowercase()));
    }
    if intent.family == crate::disk::qwen4::FAMILY {
        return crate::disk::qwen4::set(&intent.quant)
            .map(|set| format!("strata-{}.json", set.tag()));
    }
    if intent.family == crate::disk::ling32::FAMILY {
        return crate::disk::ling32::set(&intent.quant)
            .map(|set| format!("strata-{}.json", set.tag()));
    }
    if intent.family == crate::disk::nemochonk::FAMILY {
        return crate::disk::nemochonk::set(&intent.quant)
            .map(|set| format!("strata-{}.json", set.tag()));
    }
    if intent.family == crate::disk::glimmer::FAMILY {
        return crate::disk::glimmer::set(&intent.quant)
            .map(|set| format!("strata-{}.json", set.tag()));
    }
    None
}

fn context(value: &Value) -> Option<u32> {
    let args = value.get("args")?.as_array()?;
    // Most families write `--max-context`; Ling-3.2-Air writes `--ctx` (`ling32_engine_args`) and
    // the strata-q4-lite shape engine writes `--max-ctx`, so counting only the first two made every
    // Qwen4 q4-lite config read as "no context" and never auto-register. Keep the single-and-unique
    // rule across all three flags: duplicates or mixes stay unreliable (None).
    let indices: Vec<_> = args
        .iter()
        .enumerate()
        .filter(|(_, arg)| matches!(arg.as_str(), Some("--max-context" | "--max-ctx" | "--ctx")))
        .map(|(index, _)| index)
        .collect();
    if indices.len() != 1 {
        return None;
    }
    args.get(indices[0] + 1)?.as_str()?.parse().ok()
}

/// Whether a config turns picture reading on, in either of the two shapes setup.py writes: a
/// top-level `vision` object, or (the Qwen4 strata-q4-lite shape engine) a `--vision <path>` pair in
/// `args`. A following token that is absent, starts with `-`, or is an on/off switch word (DeepSeek-V4.1
/// writes `--vision on|off`) does not count, so an `off` config still reads as images off.
fn images_enabled(value: &Value) -> bool {
    if value.get("vision").is_some_and(Value::is_object) {
        return true;
    }
    let Some(args) = value.get("args").and_then(Value::as_array) else {
        return false;
    };
    args.windows(2).any(|pair| {
        pair[0].as_str() == Some("--vision")
            && pair[1]
                .as_str()
                .is_some_and(|path| !path.is_empty() && !path.starts_with('-'))
            && !matches!(
                pair[1]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase()
                    .as_str(),
                "off" | "no" | "false" | "0"
            )
    })
}

fn checked_config(path: &Path) -> Result<Value, String> {
    if path.is_symlink() {
        return Err("配置文件不能是符号链接".into());
    }
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > 2 * 1024 * 1024 {
        return Err("模型配置不存在或大小异常".into());
    }
    let value: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    crate::storage::validate(&value)?;
    Ok(value)
}

fn compatible(value: &Value, intent: &SetupIntent) -> bool {
    let expected = expected_model_name(intent);
    value
        .get("model_name")
        .and_then(Value::as_str)
        .zip(expected)
        .is_some_and(|(name, expected)| name.eq_ignore_ascii_case(&expected))
        && context(value) == Some(intent.context)
        && images_enabled(value) == intent.images
}

fn context_label(tokens: Option<u32>) -> String {
    match tokens {
        Some(tokens) if tokens >= 1024 && tokens % 1024 == 0 => format!("{}K", tokens / 1024),
        Some(tokens) => tokens.to_string(),
        None => "?".into(),
    }
}

fn file_names(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The fields `compatible` and the weight comparison found different between the model already in
/// My models (`current`) and this preparation (`prepared`, the user's choice for this run).
fn snapshot_differences(
    existing: &Value,
    intent: &SetupIntent,
    current_weights: &[PathBuf],
    prepared_weights: &[PathBuf],
) -> Vec<SnapshotDifference> {
    let mut out = Vec::new();
    let mut push = |field: &str, current: String, prepared: String| {
        out.push(SnapshotDifference {
            field: field.into(),
            current,
            prepared,
        })
    };
    let current_name = existing
        .get("model_name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let expected = expected_model_name(intent).unwrap_or_default();
    if !current_name.eq_ignore_ascii_case(&expected) {
        push("model", current_name.into(), expected);
    }
    if current_weights != prepared_weights {
        let (current, prepared) = (file_names(current_weights), file_names(prepared_weights));
        // Same names in another folder: show the full paths so the two can be told apart.
        let (current, prepared) = if current == prepared {
            let full = |paths: &[PathBuf]| {
                paths
                    .iter()
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            (full(current_weights), full(prepared_weights))
        } else {
            (current, prepared)
        };
        push("weights", current, prepared);
    }
    let current_context = context(existing);
    if current_context != Some(intent.context) {
        push(
            "context",
            context_label(current_context),
            context_label(Some(intent.context)),
        );
    }
    let current_images = images_enabled(existing);
    if current_images != intent.images {
        push(
            "images",
            current_images.to_string(),
            intent.images.to_string(),
        );
    }
    out
}

/// Plain-language task message (the page renders `differences` itself, in the user's language).
fn kept_settings_message(differences: &[SnapshotDifference]) -> String {
    let on_off = |value: &str| if value == "true" { "开启" } else { "关闭" };
    let details = differences
        .iter()
        .map(|item| match item.field.as_str() {
            "model" => format!("型号：现在 {}，这次 {}", item.current, item.prepared),
            "weights" => format!("权重文件：现在 {}，这次 {}", item.current, item.prepared),
            "context" => format!("上下文：现在 {}，这次 {}", item.current, item.prepared),
            _ => format!(
                "图片理解：现在{}，这次{}",
                on_off(&item.current),
                on_off(&item.prepared)
            ),
        })
        .collect::<Vec<_>>()
        .join("；");
    format!(
        "“我的模型”里已有这个模型，但设置和这次准备的不同（{details}）。为了不覆盖你的设置，没有替换它。可以继续用现在的设置，或去改设置后重新检测"
    )
}

fn model_references(value: &Value, root: &Path) -> Result<Vec<PathBuf>, String> {
    let cwd = value
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.into());
    let cwd = if cwd.is_absolute() {
        cwd
    } else {
        root.join(cwd)
    };
    let args = value
        .get("args")
        .and_then(Value::as_array)
        .ok_or("配置没有模型参数")?;
    let mut paths = Vec::new();
    for flag in ["--native", "--model", "-m", "--pack", "--ple-gguf"] {
        for pair in args
            .windows(2)
            .filter(|pair| pair[0].as_str() == Some(flag))
        {
            let path = PathBuf::from(pair[1].as_str().ok_or("模型文件路径无效")?);
            paths.push(
                dunce::canonicalize(if path.is_absolute() {
                    path
                } else {
                    cwd.join(path)
                })
                .map_err(|e| e.to_string())?,
            );
        }
    }
    if paths.is_empty() {
        return Err("配置没有模型权重路径".into());
    }
    Ok(paths)
}

fn asset_check(value: &Value, root: &Path) -> Result<(), String> {
    let cwd = value
        .get("cwd")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.into());
    let cwd = if cwd.is_absolute() {
        cwd
    } else {
        root.join(cwd)
    };
    let resolve = |text: &str| {
        let path = PathBuf::from(text);
        if path.is_absolute() {
            path
        } else {
            cwd.join(path)
        }
    };
    let engine = value
        .get("exe")
        .and_then(Value::as_str)
        .ok_or("配置没有引擎文件")?;
    if crate::component_engine::is_reference(engine) {
        // A Mac setup under Strata Control writes `component:strata-engine`, not a path: the engine is
        // the package Manager installed in `<cwd>/engine` (or one in the user's component folder).
        // `cwd` is made absolute first so the lookup finds the same folder as the checks below.
        let mut config = value.clone();
        config["cwd"] = Value::String(cwd.to_string_lossy().into_owned());
        let package = crate::component_engine::resolve(engine, &config).map_err(|why| {
            format!(
                "模型引擎文件不完整：{}",
                crate::component_engine::explain_component_error(&why)
            )
        })?;
        if !fs::metadata(&package.exe).is_ok_and(|metadata| metadata.len() > 0) {
            return Err("模型引擎文件不完整".into());
        }
    } else if !fs::metadata(resolve(engine))
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
    {
        return Err("模型引擎文件不完整".into());
    }
    let tokenizer = value
        .get("tokenizer")
        .and_then(Value::as_str)
        .ok_or("配置没有tokenizer")?;
    if crate::discovery::requires_bpe_tokenizer_files(value) {
        for name in ["vocab.json", "merges.txt", "token_type.json"] {
            if !resolve(tokenizer).join(name).is_file() {
                return Err(format!("tokenizer缺少{name}"));
            }
        }
    }
    // A Qwen4 q4-lite config carries its picture reader as `--vision <path>` in `args` instead of a
    // top-level `vision` object, so check that file the same way (non-empty regular file). Switch-word
    // values (`--vision off`) are not paths and are skipped.
    {
        let vision_args = value
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for pair in vision_args.windows(2) {
            if pair[0].as_str() != Some("--vision") {
                continue;
            }
            let path = pair[1].as_str().filter(|path| {
                !path.is_empty()
                    && !path.starts_with('-')
                    && !matches!(
                        path.to_ascii_lowercase().as_str(),
                        "off" | "no" | "false" | "0"
                    )
            });
            if let Some(path) = path {
                if !fs::metadata(resolve(path))
                    .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
                {
                    return Err("图片文件不完整".into());
                }
            }
        }
    }
    if let Some(vision) = value.get("vision").and_then(Value::as_object) {
        for field in ["exe", "model", "mmproj"] {
            let path = vision
                .get(field)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("图片配置缺少{field}"))?;
            if !fs::metadata(resolve(path))
                .is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0)
            {
                return Err(format!("图片{field}文件不完整"));
            }
        }
    }
    let args = value
        .get("args")
        .and_then(Value::as_array)
        .ok_or("配置没有引擎参数")?;
    for flag in [
        "--native",
        "--model",
        "-m",
        "--pack",
        "--ple-gguf",
        "--mtp",
        "--expert-profile",
    ] {
        for pair in args
            .windows(2)
            .filter(|pair| pair[0].as_str() == Some(flag))
        {
            let value = pair[1].as_str().ok_or("模型资源路径类型无效")?;
            // Qwen3.6 own-path uses --mtp <count> (drafts per step), not a draft-file path.
            if flag == "--mtp" && value.parse::<u32>().is_ok() {
                continue;
            }
            let path = PathBuf::from(value);
            let path = if path.is_absolute() {
                path
            } else {
                cwd.join(path)
            };
            let metadata =
                fs::metadata(&path).map_err(|_| format!("{flag} 指向的模型资源不完整"))?;
            if metadata.is_file() && metadata.len() == 0 {
                return Err(format!("{flag} 指向的模型资源为空，未登记"));
            }
        }
    }
    Ok(())
}

fn find_and_register(
    state: &RuntimeState,
    intent: &SetupIntent,
    chosen: Option<&str>,
) -> Result<String, RegistrationError> {
    let root =
        dunce::canonicalize(&intent.profile.install_dir).map_err(|e| failure(e.to_string()))?;
    let expected =
        expected_model_name(intent).ok_or_else(|| failure("未知的模型family，未登记"))?;
    let mut candidates = Vec::new();
    let mut incomplete = Vec::new();
    for directory in [root.clone(), root.join("configs")] {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        let paths: Vec<_> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension().and_then(|v| v.to_str()) == Some("json")
                    && !path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .ends_with(".shared-settings.json")
            })
            .filter(|path| {
                expected_config_file(intent).is_none_or(|name| {
                    path.file_name()
                        .is_some_and(|file| file.to_string_lossy().eq_ignore_ascii_case(&name))
                })
            })
            .take(129)
            .collect();
        if paths.len() > 128 {
            return Err(failure("模型配置数量过多，请选择本次准备的配置"));
        }
        for path in paths {
            let Ok(value) = checked_config(&path) else {
                continue;
            };
            if value
                .get("model_name")
                .and_then(Value::as_str)
                .is_some_and(|name| name.eq_ignore_ascii_case(&expected))
            {
                if let Err(error) = asset_check(&value, &root) {
                    incomplete.push(error);
                    continue;
                }
                let path = dunce::canonicalize(&path).map_err(|e| failure(e.to_string()))?;
                if path.starts_with(&root) {
                    candidates.push((path, value));
                }
            }
        }
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    candidates.dedup_by(|a, b| a.0 == b.0);
    let selected = if let Some(chosen) = chosen {
        let chosen = dunce::canonicalize(chosen).map_err(|e| failure(e.to_string()))?;
        candidates
            .into_iter()
            .find(|(path, _)| *path == chosen)
            .ok_or_else(|| failure("所选配置不属于本次准备的模型family/quant"))?
    } else {
        if candidates.len() > 1 {
            let choices = candidates
                .iter()
                .map(|(path, value)| ConfigChoice {
                    config_path: path.to_string_lossy().into(),
                    name: format!(
                        "{} · {} tokens{}",
                        expected,
                        context(value)
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "?".into()),
                        if images_enabled(value) {
                            " · images"
                        } else {
                            ""
                        }
                    ),
                })
                .collect();
            return Err((
                "needs-choice",
                None,
                format!(
                    "找到 {} 份同型号配置，请选择本次准备的配置；当前模型保持不变",
                    candidates.len()
                ),
                choices,
                Vec::new(),
            ));
        }
        candidates.pop().ok_or_else(|| {
            failure(incomplete.into_iter().next().unwrap_or_else(|| {
                "准备命令结束，但没有找到对应family/quant的有效模型配置；请查看任务日志".into()
            }))
        })?
    };
    let (path, value) = selected;
    if !compatible(&value, intent) {
        return Err((
            "needs-choice",
            None,
            "输出配置的上下文或图片能力与本次选择不同；请核对配置，未自动登记".into(),
            Vec::new(),
            Vec::new(),
        ));
    }
    asset_check(&value, &root).map_err(failure)?;
    let candidate = LocalCandidate {
        id: String::new(),
        name: expected,
        install_dir: root.to_string_lossy().into(),
        python_path: String::new(),
        config_path: path.to_string_lossy().into(),
        model_path: String::new(),
        model_bytes: None,
        model_group_key: None,
        config_modified_at: None,
        config: None,
        detected_port: None,
        detected_base_url: None,
        running: None,
        reason: None,
        runtime_version: None,
        release_version: None,
        shape_engine_versions: Default::default(),
        source: None,
        availability: None,
        pid: None,
    };
    let prepared =
        crate::discovery::prepare_import(&candidate, &state.data_dir, None).map_err(failure)?;
    // An existing original-to-managed mapping wins even though discover_local
    // intentionally omits registered configurations. Never replace its snapshot.
    let original = state
        .original_profiles()
        .map_err(failure)?
        .into_iter()
        .find(|original| {
            dunce::canonicalize(&original.config_path).ok() == Some(path.clone())
                && dunce::canonicalize(&original.install_dir).ok() == Some(root.clone())
        });
    let registered = original
        .map(|original| state.registered_profile(&original.id))
        .transpose()
        .map_err(failure)?;
    let profile = registered.as_ref().unwrap_or(&prepared.profile);
    let existing = checked_config(Path::new(&profile.config_path)).map_err(failure)?;
    let current_weights = model_references(&existing, &root).map_err(failure)?;
    let prepared_weights = model_references(&value, &root).map_err(failure)?;
    if !compatible(&existing, intent) || current_weights != prepared_weights {
        let differences =
            snapshot_differences(&existing, intent, &current_weights, &prepared_weights);
        return Err((
            "needs-choice",
            registered.as_ref().map(|profile| profile.id.clone()),
            kept_settings_message(&differences),
            Vec::new(),
            differences,
        ));
    }
    asset_check(&existing, &root).map_err(failure)?;
    if let Some(profile) = registered {
        return Ok(profile.id);
    }
    state
        .register_import(prepared, None)
        .map(|profile| profile.id)
        .map_err(failure)
}

/// A UI restart does not affect registration. A supervisor crash after command
/// success resumes this idempotent step; interrupted downloads remain failed.
pub fn recover(state: &RuntimeState) -> Result<(), String> {
    {
        let database = state.database.lock().map_err(|e| e.to_string())?;
        database.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
    }
    for entry in list(state)? {
        if entry.status != "pending" {
            continue;
        }
        let (_, succeeded, _) = read_entry(state, &entry.task_id)?;
        if succeeded {
            resolve(state, &entry.task_id, None)?;
        } else {
            let status = state
                .tasks
                .lock()
                .map_err(|e| e.to_string())?
                .get(&entry.task_id)
                .map(|task| task.status.clone());
            if let Some(status) = status.filter(|status| status.state != "running") {
                let value = result(
                    &entry.task_id,
                    if status.state == "cancelled" {
                        "cancelled"
                    } else {
                        "failed"
                    },
                    Some(status.message),
                );
                write_result(&*state.database.lock().map_err(|e| e.to_string())?, &value)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processes::Step;
    use serde_json::json;
    use std::time::{Duration, Instant};

    struct Fixture {
        _temp: tempfile::TempDir,
        state: Arc<RuntimeState>,
        intent: SetupIntent,
    }
    fn fixture() -> Fixture {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("runtime");
        for directory in ["serve", "engine", "tokenizer", "configs"] {
            fs::create_dir_all(root.join(directory)).unwrap();
        }
        fs::write(
            root.join("serve/server.py"),
            b"# Never run this server fixture",
        )
        .unwrap();
        fs::write(
            root.join("engine/strata.exe"),
            b"Never execute this fixture engine",
        )
        .unwrap();
        fs::write(root.join("tokenizer/vocab.json"), b"{}").unwrap();
        fs::write(root.join("tokenizer/merges.txt"), b"").unwrap();
        fs::write(root.join("tokenizer/token_type.json"), b"[]").unwrap();
        fs::write(root.join("part-1.gguf"), b"fixture model bytes, never load").unwrap();
        fs::write(
            root.join("part-2.gguf"),
            b"fixture second shard, never load",
        )
        .unwrap();
        fs::write(
            root.join("setup.py"),
            br#"import json,pathlib,sys,time
root=pathlib.Path(__file__).parent
spec=json.loads((root/'fixture-spec.json').read_text())
for name,config in spec.get('configs',[]):
    (root/name).write_text(json.dumps(config),encoding='utf-8')
print('fixture files prepared',flush=True)
time.sleep(spec.get('delay',0))
sys.exit(spec.get('exit',0))
"#,
        )
        .unwrap();
        #[cfg(windows)]
        let programs = ["py", "python"];
        #[cfg(not(windows))]
        let programs = ["python3", "python"];
        let python = programs
            .into_iter()
            .find_map(|program| {
                crate::output(
                    program,
                    &["-I", "-S", "-c", "import sys;print(sys.executable)"],
                )
            })
            .expect("Python3 required for CPU-only setup fixture");
        let state = RuntimeState::open(temp.path().join("manager-data")).unwrap();
        let profile = ServiceProfile {
            id: "setup-fixture".into(),
            name: "Strata".into(),
            base_url: "http://127.0.0.1:19883".into(),
            install_dir: root.to_string_lossy().into(),
            config_path: String::new(),
            python_path: python,
            managed: true,
        };
        Fixture {
            _temp: temp,
            state,
            intent: SetupIntent {
                profile,
                family: "qwen".into(),
                quant: "IQ2_XS".into(),
                context: 8192,
                images: false,
            },
        }
    }
    fn config(context: u32) -> Value {
        json!({"exe":"engine/strata.exe","cwd":".","tokenizer":"tokenizer","model_name":"qwen3.8-flash-next-iq2_xs","port":19883,"args":["--native","part-1.gguf","--ple-gguf","part-2.gguf","--max-context",context.to_string()],"sampling":{"temperature":0.6}})
    }
    fn spec(fixture: &Fixture, configs: Vec<(&str, Value)>, delay: f32, exit: i32) {
        fs::write(
            Path::new(&fixture.intent.profile.install_dir).join("fixture-spec.json"),
            serde_json::to_vec(&json!({"configs":configs,"delay":delay,"exit":exit})).unwrap(),
        )
        .unwrap();
    }
    fn launch(fixture: &Fixture) -> TaskStatus {
        let step = Step {
            program: fixture.intent.profile.python_path.clone(),
            args: vec!["-u".into(), "setup.py".into()],
            cwd: fixture.intent.profile.install_dir.clone().into(),
            env: Default::default(),
        };
        crate::processes::launch_setup_task(
            fixture.state.clone(),
            fixture.intent.clone(),
            vec![step],
        )
        .unwrap()
    }
    fn wait(state: &RuntimeState, id: &str) -> TaskStatus {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let status = state.tasks.lock().unwrap()[id].status.clone();
            if status.state != "running" {
                return status;
            }
            assert!(Instant::now() < deadline, "setup fixture never finished");
            std::thread::sleep(Duration::from_millis(30));
        }
    }
    fn handoff(state: &RuntimeState, id: &str) -> HandoffResult {
        list(state)
            .unwrap()
            .into_iter()
            .find(|entry| entry.task_id == id)
            .unwrap()
    }
    fn saved_record(fixture: &Fixture, id: &str, state: &str) -> SetupHook {
        let hook = SetupHook {
            state: fixture.state.clone(),
            intent: fixture.intent.clone(),
        };
        let record = TaskRecord {
            status: TaskStatus {
                id: id.into(),
                kind: "setup".into(),
                state: state.into(),
                message: "fixture saved task".into(),
                started_at: now(),
                finished_at: None,
            },
            profile_id: Some(fixture.intent.profile.id.clone()),
            runtime_path: Some(PathBuf::from(&fixture.intent.profile.install_dir)),
            cancelled: false,
            process: None,
        };
        persist_launch(&hook, &record).unwrap();
        fixture
            .state
            .tasks
            .lock()
            .unwrap()
            .insert(id.into(), record);
        hook
    }

    #[test]
    fn automatically_registers_without_switching_and_is_repeatable() {
        let fixture = fixture();
        crate::store_set(
            &fixture.state,
            "activeLocalInstallation".into(),
            json!("existing-user-model"),
        )
        .unwrap();
        crate::store_set(&fixture.state, "localServiceDesired".into(), json!(false)).unwrap();
        spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.2, 0);
        let task = launch(&fixture);
        assert_eq!(
            read_entry(&fixture.state, &task.id).unwrap().0.context,
            8192
        );
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let first = handoff(&fixture.state, &task.id);
        assert_eq!(first.status, "registered", "{first:?}");
        let source = Path::new(&fixture.intent.profile.install_dir).join("strata-iq2_xs.json");
        let source_bytes = fs::read(&source).unwrap();
        let asset = Path::new(&fixture.intent.profile.install_dir).join("part-1.gguf");
        let asset_bytes = fs::read(&asset).unwrap();
        assert_eq!(
            resolve(&fixture.state, &task.id, None).unwrap().profile_id,
            first.profile_id
        );
        let profile = fixture.state.registered_profiles().unwrap().pop().unwrap();
        let mut snapshot = checked_config(Path::new(&profile.config_path)).unwrap();
        snapshot["sampling"]["temperature"] = json!(0.2);
        fs::write(&profile.config_path, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        let private_bytes = fs::read(&profile.config_path).unwrap();
        let second = launch(&fixture);
        assert_eq!(wait(&fixture.state, &second.id).state, "completed");
        assert_eq!(
            handoff(&fixture.state, &second.id).profile_id,
            first.profile_id
        );
        assert_eq!(fixture.state.registered_profiles().unwrap().len(), 1);
        assert_eq!(fs::read(&profile.config_path).unwrap(), private_bytes);
        assert_eq!(fs::read(&source).unwrap(), source_bytes);
        assert_eq!(fs::read(&asset).unwrap(), asset_bytes);
        assert!(fixture.state.processes.lock().unwrap().is_empty());
        assert_eq!(
            crate::store_get(&fixture.state, "activeLocalInstallation".into()).unwrap(),
            json!("existing-user-model")
        );
        assert_eq!(
            crate::store_get(&fixture.state, "localServiceDesired".into()).unwrap(),
            json!(false)
        );
    }

    #[test]
    fn orca_import_registers_only_the_orcarouter_config() {
        let mut fixture = fixture();
        fixture.intent.family = "orca".into();
        fixture.intent.quant = "IQ3_XXS".into();
        fixture.intent.context = 32768;
        let mut orca = config(32768);
        orca["model_name"] = json!("orcarouter-qwen3.8-flash-next-uncensored-iq3_xxs");
        let mut official = config(32768);
        official["model_name"] = json!("qwen3.8-flash-next-iq3_xxs");
        spec(
            &fixture,
            vec![
                ("strata-iq3_xxs.json", official),
                ("strata-orca-iq3_xxs.json", orca),
            ],
            0.0,
            0,
        );
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let result = handoff(&fixture.state, &task.id);
        assert_eq!(result.status, "registered", "{result:?}");
        let profiles = fixture.state.registered_profiles().unwrap();
        assert_eq!(profiles.len(), 1);
        let registered = checked_config(Path::new(&profiles[0].config_path)).unwrap();
        assert_eq!(
            registered["model_name"],
            "orcarouter-qwen3.8-flash-next-uncensored-iq3_xxs"
        );
    }

    #[test]
    fn a_renamed_local_copy_registers_its_own_config_not_the_official_one() {
        let mut fixture = fixture();
        fixture.intent.family = "local:qwen3.8-flash-next-gsq-rco-tuned".into();
        let mut renamed = config(8192);
        renamed["model_name"] = json!("local-qwen3.8-flash-next-gsq-rco-tuned-iq2_xs");
        spec(
            &fixture,
            vec![
                ("strata-iq2_xs.json", config(8192)),
                (
                    "strata-local-qwen3.8-flash-next-gsq-rco-tuned-iq2_xs.json",
                    renamed,
                ),
            ],
            0.0,
            0,
        );
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let result = handoff(&fixture.state, &task.id);
        assert_eq!(result.status, "registered", "{result:?}");
        let profiles = fixture.state.registered_profiles().unwrap();
        assert_eq!(profiles.len(), 1);
        let registered = checked_config(Path::new(&profiles[0].config_path)).unwrap();
        assert_eq!(
            registered["model_name"],
            "local-qwen3.8-flash-next-gsq-rco-tuned-iq2_xs"
        );
    }

    #[test]
    fn deepseek41_registers_the_config_of_the_chosen_set_only() {
        let mut fixture = fixture();
        fixture.intent.family = "deepseek41".into();
        fixture.intent.quant = "IST-DAS-2.00bpw".into();
        let mut chosen = config(8192);
        chosen["model_name"] = json!("deepseek-v4.1-flash");
        chosen["arch"] = json!("deepseek41");
        let mut other = chosen.clone();
        other["args"][1] = json!("part-2.gguf");
        spec(
            &fixture,
            vec![
                ("strata-deepseek-v4.1-flash-ist-das-1.75bpw.json", other),
                ("strata-deepseek-v4.1-flash-ist-das-2.00bpw.json", chosen),
            ],
            0.0,
            0,
        );
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let result = handoff(&fixture.state, &task.id);
        assert_eq!(result.status, "registered", "{result:?}");
        let profiles = fixture.state.registered_profiles().unwrap();
        assert_eq!(profiles.len(), 1);
        let registered = checked_config(Path::new(&profiles[0].config_path)).unwrap();
        assert_eq!(registered["args"][1], "part-1.gguf");
        assert_eq!(
            expected_config_file(&fixture.intent).as_deref(),
            Some("strata-deepseek-v4.1-flash-ist-das-2.00bpw.json")
        );
    }

    #[test]
    fn failed_intent_commit_rolls_back_task_and_never_spawns_setup() {
        let fixture = fixture();
        spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.0, 0);
        fixture.state.database.lock().unwrap().execute_batch("CREATE TRIGGER reject_fixture_intent BEFORE INSERT ON setup_handoffs BEGIN SELECT RAISE(ABORT,'fixture rejects intent'); END;").unwrap();
        let step = Step {
            program: fixture.intent.profile.python_path.clone(),
            args: vec!["-u".into(), "setup.py".into()],
            cwd: fixture.intent.profile.install_dir.clone().into(),
            env: Default::default(),
        };
        assert!(crate::processes::launch_setup_task(
            fixture.state.clone(),
            fixture.intent.clone(),
            vec![step]
        )
        .is_err());
        assert!(fixture.state.tasks.lock().unwrap().is_empty());
        let count: i64 = fixture
            .state
            .database
            .lock()
            .unwrap()
            .query_row("SELECT count(*) FROM tasks", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
        assert!(!Path::new(&fixture.intent.profile.install_dir)
            .join("strata-iq2_xs.json")
            .exists());
        assert!(fixture.state.registered_profiles().unwrap().is_empty());
    }

    #[test]
    fn cancelled_and_failed_setup_never_register_even_complete_leftovers() {
        for cancelled in [false, true] {
            let fixture = fixture();
            let path = Path::new(&fixture.intent.profile.install_dir).join("strata-iq2_xs.json");
            fs::write(&path, serde_json::to_vec(&config(8192)).unwrap()).unwrap();
            spec(
                &fixture,
                vec![],
                if cancelled { 2.0 } else { 0.0 },
                if cancelled { 0 } else { 7 },
            );
            let task = launch(&fixture);
            if cancelled {
                crate::cancel_task(&fixture.state, task.id.clone()).unwrap();
            }
            assert_eq!(
                wait(&fixture.state, &task.id).state,
                if cancelled { "cancelled" } else { "failed" }
            );
            assert_eq!(
                handoff(&fixture.state, &task.id).status,
                if cancelled { "cancelled" } else { "failed" }
            );
            assert!(fixture.state.registered_profiles().unwrap().is_empty());
            assert!(resolve(&fixture.state, &task.id, None).is_err() || cancelled);
        }
    }

    #[test]
    fn complete_command_marker_recovers_after_supervisor_reopen() {
        let fixture = fixture();
        let path = Path::new(&fixture.intent.profile.install_dir).join("strata-iq2_xs.json");
        fs::write(&path, serde_json::to_vec(&config(8192)).unwrap()).unwrap();
        let hook = saved_record(&fixture, "crash-between-command-and-import", "completed");
        fixture
            .state
            .database
            .lock()
            .unwrap()
            .execute(
                "UPDATE setup_handoffs SET commands_succeeded=1 WHERE task_id=?1",
                ["crash-between-command-and-import"],
            )
            .unwrap();
        let data_dir = fixture.state.data_dir.clone();
        drop(hook);
        let reopened = RuntimeState::open(data_dir.clone()).unwrap();
        let recovered = handoff(&reopened, "crash-between-command-and-import");
        assert_eq!(recovered.status, "registered", "{recovered:?}");
        assert_eq!(reopened.registered_profiles().unwrap().len(), 1);
        drop(reopened);
        let twice = RuntimeState::open(data_dir).unwrap();
        assert_eq!(
            handoff(&twice, "crash-between-command-and-import").profile_id,
            recovered.profile_id
        );
        assert_eq!(twice.registered_profiles().unwrap().len(), 1);
        assert!(twice.processes.lock().unwrap().is_empty());
    }

    #[test]
    fn interrupted_uncommitted_command_is_not_adopted_on_reopen() {
        let fixture = fixture();
        fs::write(
            Path::new(&fixture.intent.profile.install_dir).join("strata-iq2_xs.json"),
            serde_json::to_vec(&config(8192)).unwrap(),
        )
        .unwrap();
        let hook = saved_record(&fixture, "interrupted-before-command-success", "running");
        drop(hook);
        let reopened = RuntimeState::open(fixture.state.data_dir.clone()).unwrap();
        assert_eq!(
            handoff(&reopened, "interrupted-before-command-success").status,
            "failed"
        );
        assert!(reopened.registered_profiles().unwrap().is_empty());
    }

    #[test]
    fn ambiguous_configs_require_choice_and_external_configs_cannot_be_selected() {
        let fixture = fixture();
        spec(
            &fixture,
            vec![
                ("strata-iq2_xs.json", config(8192)),
                ("configs/another.json", config(8192)),
            ],
            0.0,
            0,
        );
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let ambiguous = handoff(&fixture.state, &task.id);
        assert_eq!(ambiguous.status, "needs-choice");
        assert_eq!(ambiguous.choices.len(), 2);
        assert!(fixture.state.registered_profiles().unwrap().is_empty());
        let outside = fixture._temp.path().join("outside.json");
        fs::write(&outside, serde_json::to_vec(&config(8192)).unwrap()).unwrap();
        assert_eq!(
            resolve(&fixture.state, &task.id, Some(&outside.to_string_lossy()))
                .unwrap()
                .status,
            "failed"
        );
        let selected = resolve(
            &fixture.state,
            &task.id,
            Some(&ambiguous.choices[0].config_path),
        )
        .unwrap();
        assert_eq!(selected.status, "registered", "{selected:?}");
        assert_eq!(fixture.state.registered_profiles().unwrap().len(), 1);
    }

    /// The engine package Manager installs in `<root>/engine` (what a Mac setup under Strata Control
    /// points `component:strata-engine` at), for this host's platform.
    fn managed_engine(root: &Path) {
        let dir = root.join("engine");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("engine-component.json"),
            json!({"id":"strata-engine","version":"0.1.47","platform":crate::component_engine::host_platform(),"backend":"metal","entrypoint":"strata"}).to_string(),
        )
        .unwrap();
        fs::write(dir.join("strata"), b"Never execute this fixture engine").unwrap();
        fs::write(dir.join(".strata-manager-metal.json"), b"{}").unwrap();
    }
    /// What setup.py writes under Strata Control: the engine is a reference and `cwd` is absolute.
    fn component_config(context: u32, root: &Path) -> Value {
        let mut value = config(context);
        value["exe"] = json!("component:strata-engine");
        value["cwd"] = json!(root.to_string_lossy());
        value["backend"] = json!("metal");
        value
    }

    #[test]
    fn a_control_mode_config_registers_when_manager_installed_the_engine() {
        // StarkChan's report (v0.2.26, Mac): setup finished, then "模型引擎文件不完整" because the
        // run config's exe is `component:strata-engine`, which is not a file under cwd.
        let fixture = fixture();
        let root = PathBuf::from(&fixture.intent.profile.install_dir);
        // The leftovers of an older version's failed source build must not matter.
        fs::create_dir_all(root.join("build-metal")).unwrap();
        fs::write(
            root.join("build-metal/build.log"),
            b"the Metal engine did not build",
        )
        .unwrap();
        managed_engine(&root);
        spec(
            &fixture,
            vec![("strata-iq2_xs.json", component_config(8192, &root))],
            0.0,
            0,
        );
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let result = handoff(&fixture.state, &task.id);
        assert_eq!(result.status, "registered", "{result:?}");
        let profile = fixture.state.registered_profiles().unwrap().pop().unwrap();
        let snapshot = checked_config(Path::new(&profile.config_path)).unwrap();
        assert_eq!(snapshot["exe"], "component:strata-engine");
    }

    #[test]
    fn a_control_mode_config_without_an_engine_package_is_not_registered_and_says_why() {
        let fixture = fixture();
        // A backend no real package has, so a component folder on the developer's machine cannot
        // satisfy the reference.
        let mut config = component_config(8192, Path::new(&fixture.intent.profile.install_dir));
        config["backend"] = json!("no-such-backend");
        spec(&fixture, vec![("strata-iq2_xs.json", config)], 0.0, 0);
        let task = launch(&fixture);
        assert_eq!(wait(&fixture.state, &task.id).state, "completed");
        let result = handoff(&fixture.state, &task.id);
        assert_eq!(result.status, "failed", "{result:?}");
        let error = result.error.unwrap_or_default();
        assert!(error.contains("模型引擎文件不完整"), "{error}");
        assert!(error.contains("更新引擎"), "{error}");
        assert!(fixture.state.registered_profiles().unwrap().is_empty());
    }

    #[test]
    fn missing_or_empty_model_assets_do_not_become_usable_models() {
        for empty in [false, true] {
            let fixture = fixture();
            let part = Path::new(&fixture.intent.profile.install_dir).join("part-2.gguf");
            if empty {
                fs::write(&part, b"").unwrap();
            } else {
                fs::remove_file(&part).unwrap();
            }
            spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.0, 0);
            let task = launch(&fixture);
            assert_eq!(wait(&fixture.state, &task.id).state, "completed");
            assert_eq!(handoff(&fixture.state, &task.id).status, "failed");
            assert!(fixture.state.registered_profiles().unwrap().is_empty());
        }
    }

    #[test]
    fn snapshot_differences_name_each_changed_field_in_plain_words() {
        let fixture = fixture();
        let mut intent = fixture.intent.clone();
        intent.context = 163840;
        intent.images = true;
        let mut existing = config(131072);
        existing["model_name"] = json!("qwen3.8-flash-next-iq3_s");
        let root = Path::new("/models");
        let differences = snapshot_differences(
            &existing,
            &intent,
            &[root.join("a/model.gguf")],
            &[root.join("b/model.gguf")],
        );
        let fields: Vec<_> = differences
            .iter()
            .map(|item| {
                (
                    item.field.as_str(),
                    item.current.as_str(),
                    item.prepared.as_str(),
                )
            })
            .collect();
        assert_eq!(
            fields[0],
            (
                "model",
                "qwen3.8-flash-next-iq3_s",
                "qwen3.8-flash-next-iq2_xs"
            )
        );
        assert_eq!(fields[1].0, "weights");
        assert!(
            fields[1].1.contains('a') && fields[1].2.contains('b'),
            "{fields:?}"
        );
        assert_eq!(fields[2], ("context", "128K", "160K"));
        assert_eq!(fields[3], ("images", "false", "true"));
        let message = kept_settings_message(&differences);
        assert!(
            message.contains("上下文：现在 128K，这次 160K"),
            "{message}"
        );
        assert!(
            message.contains("图片理解：现在关闭，这次开启"),
            "{message}"
        );
        assert!(message.contains("继续用现在的设置"), "{message}");
        assert_eq!(context_label(Some(8000)), "8000");
        assert_eq!(context_label(None), "?");
    }

    #[test]
    fn changed_setup_context_never_overwrites_registered_snapshot() {
        let mut fixture = fixture();
        spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.0, 0);
        let first = launch(&fixture);
        assert_eq!(wait(&fixture.state, &first.id).state, "completed");
        let original = fixture.state.registered_profiles().unwrap().pop().unwrap();
        let saved = fs::read(&original.config_path).unwrap();
        fixture.intent.context = 16384;
        spec(
            &fixture,
            vec![("strata-iq2_xs.json", config(16384))],
            0.0,
            0,
        );
        let second = launch(&fixture);
        assert_eq!(wait(&fixture.state, &second.id).state, "completed");
        let conflict = handoff(&fixture.state, &second.id);
        assert_eq!(conflict.status, "needs-choice");
        assert_eq!(conflict.profile_id.as_deref(), Some(original.id.as_str()));
        // #225: name what differs instead of listing every field that could.
        assert_eq!(
            conflict.differences,
            vec![SnapshotDifference {
                field: "context".into(),
                current: "8K".into(),
                prepared: "16K".into(),
            }]
        );
        let error = conflict.error.clone().unwrap_or_default();
        assert!(error.contains("上下文：现在 8K，这次 16K"), "{error}");
        assert!(!error.contains("受管快照"), "{error}");
        let task = fixture.state.tasks.lock().unwrap()[&second.id]
            .status
            .clone();
        assert!(
            task.message.contains("上下文：现在 8K，这次 16K"),
            "{}",
            task.message
        );
        assert_eq!(fs::read(&original.config_path).unwrap(), saved);
        assert_eq!(fixture.state.registered_profiles().unwrap().len(), 1);
    }

    #[test]
    fn retained_snapshot_after_removing_registration_is_not_reapplied_with_wrong_context() {
        let mut fixture = fixture();
        spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.0, 0);
        let first = launch(&fixture);
        let first_status = wait(&fixture.state, &first.id);
        let first_handoff = handoff(&fixture.state, &first.id);
        let profile = fixture
            .state
            .registered_profiles()
            .unwrap()
            .pop()
            .unwrap_or_else(|| {
                panic!(
                    "first preparation did not register: task state={}, message={}; handoff={first_handoff:?}",
                    first_status.state, first_status.message,
                )
            });
        let saved = fs::read(&profile.config_path).unwrap();
        fixture.state.remove_local_installation(profile.id).unwrap();
        fixture.intent.context = 16384;
        spec(
            &fixture,
            vec![("strata-iq2_xs.json", config(16384))],
            0.0,
            0,
        );
        let second = launch(&fixture);
        wait(&fixture.state, &second.id);
        let conflict = handoff(&fixture.state, &second.id);
        assert_eq!(conflict.status, "needs-choice");
        assert_eq!(
            conflict
                .differences
                .iter()
                .map(|item| item.field.as_str())
                .collect::<Vec<_>>(),
            ["context"]
        );
        assert!(fixture.state.registered_profiles().unwrap().is_empty());
        assert_eq!(fs::read(&profile.config_path).unwrap(), saved);
    }

    #[tokio::test]
    async fn run_setup_rpc_uses_durable_handoff_contract() {
        let fixture = fixture();
        // This CPU-only handoff test reuses fixture assets. A fresh 68 GB
        // download/pack estimate must not be charged to a small CI filesystem.
        // Production disk checks remain active; these files are never loaded.
        let root = Path::new(&fixture.intent.profile.install_dir);
        let models = root.join("models/IQ2_XS");
        let pack = root.join("packs/iq2_xs");
        let mtp = root.join("mtp/rt");
        for directory in [&models, &pack, &mtp] {
            fs::create_dir_all(directory).unwrap();
        }
        for shard in [
            "Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-00001-of-00002.gguf",
            "Qwen3.8-Flash-Next-GSQ-RCO-IQ2_XS-00002-of-00002.gguf",
        ] {
            fs::write(models.join(shard), b"CPU-only fixture, never load").unwrap();
        }
        fs::write(pack.join("experts.bin"), b"CPU-only fixture").unwrap();
        fs::write(pack.join("index.txt"), b"CPU-only fixture").unwrap();
        fs::write(mtp.join("experts.bin"), b"CPU-only fixture").unwrap();
        spec(&fixture, vec![("strata-iq2_xs.json", config(8192))], 0.0, 0);
        let task:TaskStatus=serde_json::from_value(fixture.state.clone().dispatch("run_setup",json!({"profile":fixture.intent.profile,"model":"qwen","quant":"IQ2_XS","context":8192,"images":false})).await.unwrap()).unwrap();
        let state = fixture.state.clone();
        let id = task.id.clone();
        let status = tokio::task::spawn_blocking(move || wait(&state, &id))
            .await
            .unwrap();
        assert_eq!(status.state, "completed", "{}", status.message);
        let returned = fixture
            .state
            .clone()
            .dispatch("list_setup_handoffs", json!({}))
            .await
            .unwrap();
        assert_eq!(returned[0]["status"], "registered", "{returned}");
        let resolved = fixture
            .state
            .clone()
            .dispatch("resolve_setup_handoff", json!({"taskId":task.id}))
            .await
            .unwrap();
        assert_eq!(resolved["profileId"], returned[0]["profileId"]);
        assert!(fixture.state.processes.lock().unwrap().is_empty());
    }

    #[test]
    fn qwen4_handoff_recognizes_config_file_and_model_name() {
        assert_eq!(family_name("qwen4"), Some("qwen4-35b-a3b"));
        let base_profile = ServiceProfile {
            id: "p".into(),
            name: "qwen4".into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: "/tmp/strata".into(),
            python_path: String::new(),
            config_path: String::new(),
            managed: true,
        };
        for (quant, expected_file, expected_name) in [
            (
                "Compact",
                "strata-qwen4-35b-a3b-compact.json",
                "qwen4-35b-a3b-compact",
            ),
            (
                "Balanced",
                "strata-qwen4-35b-a3b-balanced.json",
                "qwen4-35b-a3b-balanced",
            ),
            (
                "Ultra",
                "strata-qwen4-35b-a3b-ultra.json",
                "qwen4-35b-a3b-ultra",
            ),
            (
                "UD-Q4_K_XL",
                "strata-qwen4-35b-a3b-ud-q4_k_xl.json",
                "qwen4-35b-a3b-ud-q4_k_xl",
            ),
            (
                "UD-IQ4_XS",
                "strata-qwen4-35b-a3b-ud-iq4_xs.json",
                "qwen4-35b-a3b-ud-iq4_xs",
            ),
            (
                "UD-IQ3_XXS",
                "strata-qwen4-35b-a3b-ud-iq3_xxs.json",
                "qwen4-35b-a3b-ud-iq3_xxs",
            ),
            (
                "GSQ-RCO-IQ2_S",
                "strata-qwen4-35b-a3b-gsq-rco-iq2_s.json",
                "qwen4-35b-a3b-gsq-rco-iq2_s",
            ),
            (
                "GSQ-RCO-IQ3_XXS",
                "strata-qwen4-35b-a3b-gsq-rco-iq3_xxs.json",
                "qwen4-35b-a3b-gsq-rco-iq3_xxs",
            ),
            (
                "GSQ-RCO-IQ3_S",
                "strata-qwen4-35b-a3b-gsq-rco-iq3_s.json",
                "qwen4-35b-a3b-gsq-rco-iq3_s",
            ),
        ] {
            let intent = SetupIntent {
                profile: base_profile.clone(),
                family: "qwen4".into(),
                quant: quant.into(),
                context: 32768,
                images: false,
            };
            assert_eq!(
                expected_config_file(&intent).as_deref(),
                Some(expected_file)
            );
            assert_eq!(expected_model_name(&intent).as_deref(), Some(expected_name));
            // Upstream writes --max-context for most Qwen4 builds; the strata-q4-lite shape engine writes --max-ctx (see context()).
            let cfg = json!({
                "model_name": expected_name,
                "args": ["--max-context", "32768"]
            });
            assert!(compatible(&cfg, &intent), "compatible failed for {quant}");
        }

        // End-to-end config lookup in a directory containing strata-qwen4-35b-a3b-compact.json.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        let tok = root.join("tokenizer");
        fs::create_dir_all(&tok).unwrap();
        for f in ["vocab.json", "merges.txt", "token_type.json"] {
            fs::write(tok.join(f), b"{}").unwrap();
        }
        let model_file = root.join("Qwen4-35B-A3B-Compact.strata");
        fs::write(&model_file, b"stub").unwrap();
        let state = RuntimeState::open(temp.path().join("data")).unwrap();
        let intent = SetupIntent {
            profile: ServiceProfile {
                install_dir: root.to_string_lossy().into(),
                ..base_profile
            },
            family: "qwen4".into(),
            quant: "Compact".into(),
            context: 32768,
            images: false,
        };
        // With upstream component:strata-q4-lite, handoff matches strata-qwen4-35b-a3b-compact.json
        // and surfaces component_engine's existing shape-engine refusal (without modifying component_engine).
        let cfg_path = root.join("strata-qwen4-35b-a3b-compact.json");
        fs::write(
            &cfg_path,
            serde_json::to_vec(&json!({
                "exe": "component:strata-q4-lite/strata-q4-lite",
                "cwd": root,
                "tokenizer": tok,
                "model_name": "qwen4-35b-a3b-compact",
                "args": ["--model", model_file, "--max-context", "32768"],
                "port": 8080
            }))
            .unwrap(),
        )
        .unwrap();
        let err = find_and_register(&state, &intent, None).unwrap_err();
        assert!(
            err.2.contains("strata-q4-lite"),
            "expected shape-engine refusal, got: {}",
            err.2
        );
    }

    #[test]
    fn ling32_handoff_recognizes_config_file_model_name_and_ctx_flag() {
        assert_eq!(family_name("ling32"), Some("ling-3.2-air"));
        let base_profile = ServiceProfile {
            id: "p".into(),
            name: "ling32".into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: "/tmp/strata".into(),
            python_path: String::new(),
            config_path: String::new(),
            managed: true,
        };
        let intent = SetupIntent {
            profile: base_profile.clone(),
            family: "ling32".into(),
            quant: "SQ-96".into(),
            context: 131072,
            images: false,
        };
        assert_eq!(
            expected_config_file(&intent).as_deref(),
            Some("strata-ling-3.2-air-sq-96.json")
        );
        assert_eq!(
            expected_model_name(&intent).as_deref(),
            Some("ling-3.2-air-sq-96")
        );

        // Upstream ling32_engine_args writes `--ctx <n>` (not `--max-context`).
        let cfg = json!({
            "model_name": "ling-3.2-air-sq-96",
            "args": ["--ctx", "131072", "--chunk", "2048"]
        });
        assert_eq!(context(&cfg), Some(131072));
        assert!(compatible(&cfg, &intent));

        // Duplicate `--ctx` or mixed `--ctx` + `--max-context` must be rejected (exactly-one rule).
        assert_eq!(
            context(&json!({ "args": ["--ctx", "131072", "--ctx", "32768"] })),
            None
        );
        assert_eq!(
            context(&json!({ "args": ["--ctx", "131072", "--max-context", "131072"] })),
            None
        );
        let wrong_ctx = json!({
            "model_name": "ling-3.2-air-sq-96",
            "args": ["--ctx", "32768"]
        });
        assert!(!compatible(&wrong_ctx, &intent));

        // End-to-end config lookup in a directory containing strata-ling-3.2-air-sq-96.json.
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        let tok = root.join("tokenizer");
        fs::create_dir_all(&tok).unwrap();
        for f in ["vocab.json", "merges.txt", "token_type.json"] {
            fs::write(tok.join(f), b"{}").unwrap();
        }
        let model_file = root.join("Ling-3.2-Air-SQ-96.strata");
        fs::write(&model_file, b"stub").unwrap();
        let state = RuntimeState::open(temp.path().join("data")).unwrap();
        let intent = SetupIntent {
            profile: ServiceProfile {
                install_dir: root.to_string_lossy().into(),
                ..base_profile
            },
            family: "ling32".into(),
            quant: "SQ-96".into(),
            context: 131072,
            images: false,
        };
        let cfg_path = root.join("strata-ling-3.2-air-sq-96.json");
        fs::write(
            &cfg_path,
            serde_json::to_vec(&json!({
                "exe": "component:strata-ling32/strata-ling32",
                "cwd": root,
                "tokenizer": tok,
                "model_name": "ling-3.2-air-sq-96",
                "args": ["--model", model_file, "--ctx", "131072"],
                "port": 8080
            }))
            .unwrap(),
        )
        .unwrap();
        let err = find_and_register(&state, &intent, None).unwrap_err();
        assert!(
            err.2.contains("strata-ling32"),
            "expected component engine refusal, got: {}",
            err.2
        );
    }

    #[test]
    fn nemochonk_handoff_recognizes_config_file_and_model_name() {
        assert_eq!(family_name("nemochonk"), Some("nemochonk"));
        let base_profile = ServiceProfile {
            id: "p".into(),
            name: "nemochonk".into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: "/tmp/strata".into(),
            python_path: String::new(),
            config_path: String::new(),
            managed: true,
        };
        let ultra = SetupIntent {
            profile: base_profile.clone(),
            family: "nemochonk".into(),
            quant: "Ultra".into(),
            context: 131072,
            images: false,
        };
        assert_eq!(
            expected_config_file(&ultra).as_deref(),
            Some("strata-nemochonk-ultra.json")
        );
        assert_eq!(
            expected_model_name(&ultra).as_deref(),
            Some("nemochonk-ultra")
        );
        let compact = SetupIntent {
            profile: base_profile,
            family: "nemochonk".into(),
            quant: "Compact".into(),
            context: 131072,
            images: false,
        };
        assert_eq!(
            expected_config_file(&compact).as_deref(),
            Some("strata-nemochonk-compact.json")
        );
        assert_eq!(
            expected_model_name(&compact).as_deref(),
            Some("nemochonk-compact")
        );
    }

    #[test]
    fn glimmer_handoff_recognizes_config_file_and_model_name() {
        assert_eq!(family_name("glimmer"), Some("glimmer"));
        let base_profile = ServiceProfile {
            id: "p".into(),
            name: "glimmer".into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: "/tmp/strata".into(),
            python_path: String::new(),
            config_path: String::new(),
            managed: true,
        };
        let iq3s = SetupIntent {
            profile: base_profile.clone(),
            family: "glimmer".into(),
            quant: "GSQ-RCO-IQ3_S".into(),
            context: 131072,
            images: false,
        };
        assert_eq!(
            expected_config_file(&iq3s).as_deref(),
            Some("strata-glimmer-gsq-rco-iq3_s.json")
        );
        assert_eq!(
            expected_model_name(&iq3s).as_deref(),
            Some("glimmer-gsq-rco-iq3_s")
        );
        let meta = SetupIntent {
            profile: base_profile,
            family: "glimmer".into(),
            quant: "INT4-Q4_K".into(),
            context: 131072,
            images: false,
        };
        assert_eq!(
            expected_config_file(&meta).as_deref(),
            Some("strata-glimmer-int4-q4_k.json")
        );
        assert_eq!(
            expected_model_name(&meta).as_deref(),
            Some("glimmer-int4-q4_k")
        );

        // End-to-end asset_check passes for component:strata-nemochonk and component:strata-glimmer
        // with non-BPE tokenizer folders when their shape engine packages are installed (#312).
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        let components = temp.path().join("components");
        let tok = root.join("tokenizer");
        fs::create_dir_all(&tok).unwrap();
        fs::write(tok.join("tekken.json"), b"{}").unwrap();
        fs::write(tok.join("tokenizer.json"), b"{}").unwrap();
        let model_file = root.join("model.strata");
        fs::write(&model_file, b"stub").unwrap();
        let platform = crate::component_engine::host_platform();
        let entry = if cfg!(windows) {
            "strata.exe"
        } else {
            "strata"
        };
        for (shape, id, arch) in [
            ("nemochonk", "strata-nemochonk", "nemochonk"),
            ("glimmer", "strata-glimmer", "muse-glimmer"),
        ] {
            let pkg = components
                .join("shapes")
                .join(shape)
                .join("engine")
                .join(format!("0.1.85-{platform}-cuda"));
            fs::create_dir_all(&pkg).unwrap();
            fs::write(pkg.join(entry), b"engine").unwrap();
            fs::write(
                pkg.join("engine-component.json"),
                json!({
                    "schema_version": 2,
                    "id": id,
                    "name": id,
                    "shape": shape,
                    "version": "0.1.85",
                    "platform": platform,
                    "backend": "cuda",
                    "entrypoint": entry,
                    "build_id": "fixture",
                    "files": []
                })
                .to_string(),
            )
            .unwrap();
            let cfg = json!({
                "arch": arch,
                "exe": format!("component:{id}"),
                "cwd": root,
                "tokenizer": tok,
                "args": ["--model", model_file, "--max-context", "131072"]
            });
            crate::component_engine::with_components_dir(&components, || {
                asset_check(&cfg, &root).unwrap();
            });
        }
    }

    #[test]
    fn qwen4_q4_lite_max_ctx_and_vision_flag_are_recognised() {
        // The strata-q4-lite shape engine writes `--max-ctx <n>` and `--vision <path>` in `args`,
        // with no top-level `vision` object (#291). context()/compatible() must read both forms.
        let base_profile = ServiceProfile {
            id: "p".into(),
            name: "qwen4".into(),
            base_url: "http://127.0.0.1:8080".into(),
            install_dir: "/tmp/strata".into(),
            python_path: String::new(),
            config_path: String::new(),
            managed: true,
        };
        let intent = SetupIntent {
            profile: base_profile.clone(),
            family: "qwen4".into(),
            quant: "Compact".into(),
            context: 262144,
            images: true,
        };
        let with_vision = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "exe": "component:strata-q4-lite/strata-q4-lite",
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata", "--max-ctx", "262144", "--vision", "vision/mmproj.gguf"]
        });
        assert_eq!(context(&with_vision), Some(262144));
        assert!(images_enabled(&with_vision));
        assert!(compatible(&with_vision, &intent));

        // Wrong context value must not be compatible.
        let wrong_ctx = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata", "--max-ctx", "32768", "--vision", "vision/mmproj.gguf"]
        });
        assert!(!compatible(&wrong_ctx, &intent));

        // images=true but no --vision flag: incompatible.
        let no_vision = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata", "--max-ctx", "262144"]
        });
        assert!(!images_enabled(&no_vision));
        assert!(!compatible(&no_vision, &intent));

        // images=false but --vision present: incompatible.
        let mut no_images_intent = intent.clone();
        no_images_intent.images = false;
        assert!(!compatible(&with_vision, &no_images_intent));

        // DeepSeek-V4.1 style `--vision off` switch word must read as images off, not a path.
        let vision_off = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata", "--max-ctx", "262144", "--vision", "off"]
        });
        assert!(!images_enabled(&vision_off));
        let mut off_intent = intent.clone();
        off_intent.images = false;
        assert!(compatible(&vision_off, &off_intent));

        // A value merely containing the substring must not count: --vision must be its own token.
        let substring_only = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata--vision", "--max-ctx", "262144"]
        });
        assert!(!images_enabled(&substring_only));

        // Exactly-one rule across all three spellings: duplicates or mixes stay unreliable.
        assert_eq!(
            context(&json!({ "args": ["--max-ctx", "262144", "--max-ctx", "32768"] })),
            None
        );
        assert_eq!(
            context(&json!({ "args": ["--max-ctx", "262144", "--max-context", "262144"] })),
            None
        );
        assert_eq!(
            context(&json!({ "args": ["--max-ctx", "262144", "--ctx", "262144"] })),
            None
        );

        // Top-level `vision` object form keeps working (regression for the other shape).
        let object_form = json!({
            "model_name": "qwen4-35b-a3b-compact",
            "vision": {"exe": "vision.exe", "model": "m.gguf", "mmproj": "mm.gguf"},
            "args": ["--model", "Qwen4-35B-A3B-Compact.strata", "--max-ctx", "262144"]
        });
        assert!(images_enabled(&object_form));
        assert!(compatible(&object_form, &intent));

        // snapshot_differences uses the same判定: a q4-lite config with --vision shows no images diff
        // against an images=true intent, and context agrees too.
        let diffs = snapshot_differences(&with_vision, &intent, &[], &[]);
        assert!(
            diffs
                .iter()
                .all(|d| d.field != "images" && d.field != "context"),
            "unexpected differences: {diffs:?}"
        );

        // asset_check: a --vision path that does not exist fails registration; an existing
        // non-empty file passes that part (the missing engine/tokenizer errors are not reached
        // first only when those prerequisites are satisfied, so use a full config here).
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("strata");
        let tok = root.join("tokenizer");
        fs::create_dir_all(&tok).unwrap();
        for f in ["vocab.json", "merges.txt", "token_type.json"] {
            fs::write(tok.join(f), b"{}").unwrap();
        }
        let model_file = root.join("Qwen4-35B-A3B-Compact.strata");
        fs::write(&model_file, b"stub").unwrap();
        let vision_file = root.join("vision").join("mmproj.gguf");
        fs::create_dir_all(vision_file.parent().unwrap()).unwrap();
        fs::write(&vision_file, b"stub").unwrap();
        let missing_vision_cfg = json!({
            "exe": "engine/strata.exe",
            "cwd": root,
            "tokenizer": tok,
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", model_file, "--max-ctx", "262144", "--vision", root.join("vision").join("missing.gguf")]
        });
        fs::create_dir_all(root.join("engine")).unwrap();
        fs::write(root.join("engine").join("strata.exe"), b"stub").unwrap();
        let err = asset_check(&missing_vision_cfg, &root).unwrap_err();
        assert!(
            err.contains("图片"),
            "expected vision asset error, got: {err}"
        );
        let ok_vision_cfg = json!({
            "exe": "engine/strata.exe",
            "cwd": root,
            "tokenizer": tok,
            "model_name": "qwen4-35b-a3b-compact",
            "args": ["--model", model_file, "--max-ctx", "262144", "--vision", vision_file]
        });
        assert!(asset_check(&ok_vision_cfg, &root).is_ok());
    }
}
