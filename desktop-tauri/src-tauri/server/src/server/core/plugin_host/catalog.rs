//! 插件商店和更新检查共用官网目录与持久化缓存。

use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

use futures::{stream, StreamExt};
use serde_json::{json, Value};
use tokio::sync::Notify;

use super::{settings, update};
use crate::server::core::task_state::{self, Claim, ManualBackoff};
use crate::server::core::update::UpdateError;
use crate::server::logging;

const GATEWAY_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn key() -> String {
    key_for(settings::current().channels())
}

fn key_for(channels: crate::server::config::UpdateChannels) -> String {
    catalog_key(channels.key())
}

fn catalog_key(channel: &str) -> String {
    // 老缓存没有按 Wasm 能力筛选，主程序版本号不变时也必须重新选择可安装包。
    format!("pluginCatalog:{}:wasm-v2:{channel}", update::INDEX_SOURCE)
}

fn signal() -> &'static Notify {
    static SIGNAL: OnceLock<Notify> = OnceLock::new();
    SIGNAL.get_or_init(Notify::new)
}

pub fn wake() {
    signal().notify_one();
}

pub fn clear_cooldown() {
    for channel in ["stable", "beta", "both"] {
        let _ = task_state::clear_cooldown(&catalog_key(channel));
    }
    wake();
}

pub fn invalidate_channel() {
    let _ = task_state::store_value(&key(), json!({ "plugins": [], "invalidated": true }));
}

pub fn schedule_now() {
    let _ = task_state::schedule_now(&key());
    wake();
}

pub fn reschedule(interval_ms: i64) {
    for channel in ["stable", "beta", "both"] {
        let _ = task_state::reschedule(&catalog_key(channel), interval_ms);
    }
    wake();
}

pub fn snapshot() -> Value {
    snapshot_for(settings::current().channels())
}

fn snapshot_for(channels: crate::server::config::UpdateChannels) -> Value {
    let state = task_state::read(&key_for(channels)).unwrap_or_default();
    snapshot_from_state(channels, &state)
}

pub fn snapshot_with_states(states: &HashMap<String, task_state::TaskState>) -> Value {
    let channels = settings::current().channels();
    let default = task_state::TaskState::default();
    let state = states.get(&key_for(channels)).unwrap_or(&default);
    snapshot_from_state(channels, state)
}

fn retain_wasm_platforms(item: &mut Value) {
    let expected = if item["category"].as_str() == Some("scheduled_task") {
        crate::server::core::task_plugins::types::TASK_SCRIPT_TARGET
    } else {
        super::wasm::manifest::TARGET
    };
    if let Some(platforms) = item["platforms"].as_array_mut() {
        let had_assets = !platforms.is_empty();
        platforms.retain(|platform| platform["target"] == expected);
        if had_assets && platforms.is_empty() && item["error"] != true {
            item["reason"] = json!(super::support::LEGACY_REASON);
        }
    }
}

fn snapshot_from_state(channels: crate::server::config::UpdateChannels, state: &task_state::TaskState) -> Value {
    let mut result = state
        .value
        .clone()
        .unwrap_or_else(|| json!({ "plugins": [] }));
    let invalidated = result["invalidated"] == true || result.get("channels") != Some(&json!(channels));
    if invalidated {
        result["plugins"] = json!([]);
    }
    if let Some(object) = result.as_object_mut() {
        object.remove("gatewayVersion");
    }
    result["channels"] = json!(channels);
    if let Some(items) = result["plugins"].as_array_mut() {
        for item in items.iter_mut() {
            retain_wasm_platforms(item);
            if let Some(object) = item.as_object_mut() {
                object.remove("official");
                if let Some(Value::String(name)) = object.get_mut("name") {
                    *name = super::pack_view::display_name(name).to_string();
                }
                if let Some(Value::String(icon)) = object.get_mut("icon") {
                    *icon = super::icon_store::shrink_data_uri(icon);
                }
            }
        }
        items.sort_by(|left, right| left["order"].as_u64().unwrap_or(100).cmp(&right["order"].as_u64().unwrap_or(100))
            .then_with(|| left["id"].as_str().cmp(&right["id"].as_str())));
    }
    let stale = state.last_error.is_some() || invalidated;
    result["checked"] = json!(state.last_success_at > 0 && !invalidated);
    result["checkedAt"] = json!(state.last_success_at);
    result["lastAttemptAt"] = json!(state.last_attempt_at);
    result["retryAt"] = json!(state.retry_at);
    result["checking"] = json!(state.running());
    result["stale"] = json!(stale);
    result["current"] = json!(super::host_target());
    result["reason"] = json!(state.last_error);
    result["error"] = json!(state.last_error.is_some());
    result["available"] = json!(result["plugins"]
        .as_array()
        .is_some_and(|items| !items.is_empty()));
    let failure = result["plugins"].as_array().and_then(|items| items.iter().find(|item| item["error"] == true)).cloned();
    if let Some(failure) = failure.filter(|_| !stale) {
        result["error"] = json!(true);
        result["reason"] = failure.get("reason").cloned().unwrap_or(Value::Null);
    }
    result
}

pub(crate) fn claim_refresh(
    manual: bool,
) -> Result<(String, crate::server::config::UpdateChannels, Claim), String> {
    let settings = settings::current();
    let channels = settings.channels();
    let channel_key = key_for(channels);
    let interval = settings.interval * 60_000;
    let backoff = if manual { ManualBackoff::Bypass } else { ManualBackoff::Respect };
    let claim = task_state::claim(&channel_key, interval, manual, backoff, 0)?;
    Ok((channel_key, channels, claim))
}

fn channel_label(channels: crate::server::config::UpdateChannels) -> &'static str {
    match (channels.stable, channels.beta) {
        (true, true) => "正式版 + beta 版",
        (false, true) => "仅 beta 版",
        _ => "仅正式版",
    }
}

pub(crate) async fn run_claimed_refresh(
    channel_key: String,
    channels: crate::server::config::UpdateChannels,
    manual: bool,
    guard: task_state::RunGuard,
    recorder: Option<crate::server::core::maintenance::storage::Recorder>,
) -> Result<Value, String> {
    let started = std::time::Instant::now();
    let outcome = fetch_catalog(channels).await;
    let current_settings = settings::current();
    let interval = current_settings.interval * 60_000;
    if channel_key != key() {
        drop(guard);
        schedule_now();
        if let Some(recorder) = recorder {
            let raw = json!({
                "provider": "pluginCatalog",
                "providerLabel": "官网社区插件目录",
                "accountName": channel_label(channels),
                "status": "skipped",
                "changeLabel": "已切换通道",
                "message": "更新通道已切换，即将按新通道重新检查",
                "durationMs": started.elapsed().as_millis().min(i64::MAX as u128) as i64,
            });
            let item = crate::server::core::maintenance::types::item(&raw, 0, &HashMap::new());
            let _ = recorder.finish(vec![item], None);
        }
        return Ok(snapshot());
    }
    match outcome {
        Ok(mut value) => {
            value["channels"] = json!(channels);
            value["gatewayVersion"] = json!(GATEWAY_VERSION);
            let _ = task_state::store_value(&channel_key, value.clone());
            let upgrades = if !manual && current_settings.auto_check && current_settings.auto_update {
                apply_automatic_tracked(&value, channels).await
            } else {
                HashMap::new()
            };
            let partial = value["plugins"].as_array().is_some_and(|items| items.iter().any(|item| item["error"] == true));
            let summary = if partial { "插件列表已刷新，部分版本查询失败" } else { "插件检查完成" };
            guard.finish(true, summary.to_string(), Some(value.clone()), 0, interval)?;
            if let Some(recorder) = recorder {
                finish_maintenance_success(recorder, &value, channels, current_settings.auto_update, manual, &upgrades, started);
            }
            Ok(snapshot())
        }
        Err(error) => {
            let value = task_state::read(&channel_key)?.value.filter(Value::is_object)
                .unwrap_or_else(|| json!({ "plugins": [] }));
            let state = guard.finish(false, error.message.clone(), Some(value), 0, interval)?;
            if let Some(recorder) = recorder {
                let raw = json!({
                    "provider": "pluginCatalog",
                    "providerLabel": "官网社区插件目录",
                    "accountName": channel_label(channels),
                    "status": "failed",
                    "changeLabel": "检查失败",
                    "message": error.message,
                    "retryAt": state.retry_at,
                    "durationMs": started.elapsed().as_millis().min(i64::MAX as u128) as i64,
                });
                let item = crate::server::core::maintenance::types::item(&raw, 0, &HashMap::new());
                let _ = recorder.finish(vec![item], None);
            }
            Err(error.message)
        }
    }
}

pub async fn refresh(manual: bool) -> Result<Value, String> {
    let (channel_key, channels, claim) = claim_refresh(manual)?;
    let guard = match claim {
        Claim::Acquired(guard) => guard,
        Claim::Deferred(mut state) => {
            let started = logging::now_ms();
            while state.running() && logging::now_ms() - started < 75_000 {
                tokio::time::sleep(Duration::from_millis(200)).await;
                state = task_state::read(&channel_key)?;
            }
            if state.running() { return Err(update::waiting_message(&state)); }
            if state.last_run_at > 0 { return Ok(snapshot()); }
            return Err(update::waiting_message(&state));
        }
    };
    let recorder = crate::server::core::maintenance::storage::Recorder::start(
        crate::server::core::maintenance::PLUGIN_CATALOG,
        if manual { "manual" } else { "automatic" },
        None,
    )
    .ok();
    run_claimed_refresh(channel_key, channels, manual, guard, recorder).await
}

async fn fetch_catalog(channels: crate::server::config::UpdateChannels) -> Result<Value, UpdateError> {
    let fallback_url = format!("{}/catalog?stable={}&beta={}", update::INDEX_SOURCE, u8::from(channels.stable), u8::from(channels.beta));
    let response = crate::server::core::update::website::fetch_json_with_fallback(
        crate::server::core::update::website::CDN_PLUGIN_CATALOG_URL,
        &fallback_url,
        30_000,
    ).await?;
    if !response.status.is_success() || response.value["schema"] != 1 {
        return Err(UpdateError::new("官网插件目录暂不可用"));
    }
    let entries = response.value["plugins"].as_array().filter(|items| items.len() <= 200)
        .ok_or_else(|| UpdateError::new("官网插件目录格式无效"))?;
    let cached = snapshot_for(channels);
    let mut icons = HashMap::new();
    let icon_jobs: Vec<_> = entries.iter().filter_map(|entry| {
        let id = entry["id"].as_str()?;
        let icon = entry["icon"].as_str().unwrap_or("");
        let old = cached["plugins"].as_array().and_then(|items| items.iter().find(|item| item["id"] == id));
        (old.is_none_or(|item| item["iconSource"] != entry["icon"] || item["icon"].is_null()))
            .then(|| (id.to_string(), icon.to_string()))
    }).collect();
    let mut fetched = stream::iter(icon_jobs.into_iter().map(|(id, icon)| async move {
        (id, update::read_store_icon(&icon).await)
    })).buffer_unordered(6);
    while let Some((id, icon)) = fetched.next().await { icons.insert(id, json!(icon)); }
    let current = super::host_target();
    let mut plugins = Vec::new();
    // 历史版本只在当前版本缺少宿主能力时查询，限制并发，避免串行阻塞整个目录。
    let jobs: Vec<_> = entries.iter().filter_map(|entry| {
        let id = entry["id"].as_str().filter(|id| !id.is_empty() && id.len() <= 64
            && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'))?;
        Some(async move {
            let detail = update::PluginDetail {
                protocol: entry["detail"]["protocol"].as_u64().unwrap_or(0) as u32,
                repo: entry["detail"]["release"]["repo"].as_str().unwrap_or("").to_string(),
                tag_template: entry["detail"]["release"]["tag"].as_str().unwrap_or("v{version}").to_string(),
                asset_template: entry["detail"]["release"]["asset"].as_str().unwrap_or("{id}-{version}-{target}.zip").to_string(),
                homepage: entry["detail"]["homepage"].as_str().unwrap_or("").to_string(),
                require_signed: true,
            };
            let selected = update::catalog_release(entry, id, Some(&detail), channels, false).await;
            (entry, id, detail, selected)
        })
    }).collect();
    let mut selections = stream::iter(jobs).buffer_unordered(4);
    while let Some((entry, id, detail, selected)) = selections.next().await {
        let text = |key: &str| entry[key].as_str().unwrap_or("");
        let repo = &detail.repo;
        let old = cached["plugins"]
            .as_array()
            .and_then(|items| items.iter().find(|item| item["id"] == id));
        let icon = old
            .and_then(|item| item.get("icon"))
            .filter(|value| !value.is_null())
            .cloned()
            .unwrap_or_else(|| Value::Null);
        let icon = icons.remove(id).unwrap_or(icon);
        let icon = match icon {
            Value::String(raw) => Value::String(super::icon_store::shrink_data_uri(&raw)),
            other => other,
        };
        let downloads = entry["downloads"].as_u64().unwrap_or(0);
        let mut value = json!({
            "id": id, "name": super::pack_view::display_name(text("name")), "description": text("description"),
            "order": entry["order"], "category": entry["category"],
            "downloads": downloads,
            "providers": entry.get("providers").cloned().unwrap_or_else(|| json!([])),
            "repository": repo,
            "homepage": detail.homepage,
            "protocol": detail.protocol, "icon": icon, "iconSource": entry["icon"],
            "requireSigned": true,
            "version": Value::Null, "page": Value::Null, "notes": "", "prerelease": false,
            "platforms": [], "error": false, "reason": Value::Null,
        });
        match selected {
            Ok(Some(release)) => {
                let compatibility_error = (detail.protocol != huzfapi_provider_protocol::PROTOCOL_VERSION)
                    .then(|| format!("插件要求协议 {}，当前网关支持 {}", detail.protocol, huzfapi_provider_protocol::PROTOCOL_VERSION));
                let require_signed = value["requireSigned"] == true || release.require_signed;
                value["requireSigned"] = json!(require_signed);
                value["version"] = json!(release.version);
                value["page"] = json!(release.page);
                value["notes"] = json!(release.notes);
                value["publishedAt"] = json!(release.published_at);
                value["prerelease"] = json!(release.prerelease);
                let digests = release.digests.clone();
                value["platforms"] = json!(release.platforms.into_iter().map(|(target, url, size)| {
                    let digest = digests.get(&url).cloned();
                    json!({ "current": target == current || target == super::wasm::manifest::TARGET, "target": target, "url": url, "size": size, "requireSigned": true, "sha256": digest })
                }).collect::<Vec<_>>());
                if let Some(reason) = compatibility_error {
                    value["error"] = json!(true);
                    value["reason"] = json!(reason);
                }
            }
            Ok(None) => value["reason"] = json!("当前通道暂无可安装的版本"),
            Err(error) => {
                // 失败保留上次发行版，但必须标明不是本轮取得的新结果。
                if let Some(old) = old {
                    for field in [
                        "version",
                        "page",
                        "notes",
                        "publishedAt",
                        "prerelease",
                        "platforms",
                    ] {
                        if let Some(previous) = old.get(field) {
                            value[field] = previous.clone();
                        }
                    }
                }
                value["error"] = json!(true);
                value["reason"] = json!(error.message);
            }
        }
        retain_wasm_platforms(&mut value);
        value["checkedAt"] = json!(logging::now_ms());
        plugins.push(value);
    }
    plugins.sort_by(|left, right| left["order"].as_u64().unwrap_or(100).cmp(&right["order"].as_u64().unwrap_or(100))
        .then_with(|| left["id"].as_str().cmp(&right["id"].as_str())));
    Ok(json!({ "plugins": plugins }))
}

#[cfg(test)]
#[tokio::test]
#[ignore = "fetches the live catalog, downloads signed providers and installs them in an empty isolated home"]
async fn official_provider_catalog_installs_in_isolation() {
    let home = crate::server::config::config_dir();
    assert!(home.is_absolute() && home.file_name().unwrap().to_string_lossy().starts_with("isolated-"));
    assert_eq!(std::env::var_os("HUZFAPI_PROXY_HOME").as_deref(), Some(home.as_os_str()));
    assert!(super::list_packs().is_empty());
    let catalog = fetch_catalog(Default::default()).await.unwrap();
    let mut count = 0;
    for entry in catalog["plugins"].as_array().unwrap() {
        let id = entry["id"].as_str().unwrap();
        if !id.starts_with("agent2api-wasm-") { continue; }
        assert_eq!(entry["error"], false, "{id}: {}", entry["reason"]);
        let platform = &entry["platforms"][0];
        let version = entry["version"].as_str().expect("no compatible stable version");
        let asset = update::PackAsset {
            version: version.into(),
            name: update::asset_name(id, version, super::wasm::manifest::TARGET),
            url: platform["url"].as_str().unwrap().into(),
            size: platform["size"].as_u64().unwrap(),
            page: String::new(),
            require_signed: platform["requireSigned"] == true,
            sha256: platform["sha256"].as_str().map(str::to_owned),
        };
        assert!(asset.require_signed && asset.sha256.is_some());
        let bytes = update::download(&asset, |_, _| {}).await.unwrap_or_else(|error| panic!("{id}: {error}"));
        let pack = super::install_zip(&bytes).unwrap();
        assert!(pack.signed && pack.entry_present && pack.compatibility_error.is_none());
        assert_eq!((pack.id.as_str(), pack.version.as_str()), (id, version));
        count += 1;
        let variant = if entry["notes"].as_str().is_some_and(|text| text.starts_with("兼容版 v")) {
            "compatible"
        } else { "current" };
        println!("verified {id} {version} {variant}");
    }
    assert!(count > 0);
    let mut packs = super::list_packs();
    assert_eq!(packs.len(), count);
    let updates = updates_with_packs(&packs, &catalog);
    assert!(updates["updates"].as_array().unwrap().iter().all(|item| {
        item["current"] == item["latest"] && item["available"] == false && item["error"] == false
    }));
    // 对每个已选包模拟旧版状态，不安装新包或启动插件。
    for pack in &mut packs { pack.version = "0.0.0".into(); }
    let updates = updates_with_packs(&packs, &catalog);
    for item in updates["updates"].as_array().unwrap() {
        assert_eq!(item["available"], true, "{}", item["id"]);
        assert!(item["asset"]["sha256"].is_string());
    }
}

pub fn updates() -> Value {
    let catalog = snapshot();
    updates_with_packs(&super::list_packs(), &catalog)
}

pub fn updates_with_packs(packs: &[super::PackSummary], catalog: &Value) -> Value {
    let items = catalog["plugins"].as_array();
    let updates: Vec<Value> = packs.iter().map(|pack| {
        let entry = items.and_then(|items| items.iter().find(|entry| entry["id"] == pack.id));
        let platform = entry.and_then(|entry| entry["platforms"].as_array())
            .and_then(|items| items.iter().find(|item| item["target"] == super::wasm::manifest::TARGET));
        let version = entry.and_then(|item| item["version"].as_str());
        let supported = pack.support_state == super::PackSupportState::Supported;
        let catalog_error = catalog["stale"] == true;
        let item_error = entry.and_then(|item| item["error"].as_bool()).unwrap_or(false);
        let error = item_error || catalog_error;
        let available = !error && supported && version.is_some_and(|version| {
            crate::server::core::update::compare_versions(version, &pack.version) == Some(1)
        }) && platform.is_some();
        let failure = if catalog_error { catalog }
            else { entry.filter(|item| item["error"] == true).unwrap_or(catalog) };
        json!({
            "id": pack.id, "current": pack.version, "latest": version,
            "available": available, "checked": catalog["checked"], "checkedAt": catalog["checkedAt"],
            "notes": entry.map(|entry| &entry["notes"]), "page": entry.map(|entry| &entry["page"]),
            "publishedAt": entry.map(|entry| &entry["publishedAt"]),
            "prerelease": entry.map(|entry| entry["prerelease"] == true).unwrap_or(false),
            "asset": platform, "error": error, "catalogError": catalog_error,
            "reason": if !supported { Some(super::support::LEGACY_REASON.to_string()) }
            else if error {
                failure["reason"].as_str().map(str::to_string)
            } else if entry.is_none() && catalog["checked"] == true {
                Some("插件不在官网目录中，暂无可用更新".to_string())
            } else if available { None }
            else if catalog["checked"] != true { Some("尚未检查更新".to_string()) }
            else if version.is_none() || platform.is_none() { Some("当前通道暂无可安装的版本".to_string()) }
            else { Some("已经是最新版本".to_string()) },
        })
    }).collect();
    json!({ "updates": updates, "checkedAt": catalog["checkedAt"],
        "checking": catalog["checking"], "error": catalog["error"], "reason": catalog["reason"] })
}

fn finish_maintenance_success(
    recorder: crate::server::core::maintenance::storage::Recorder,
    catalog: &Value,
    channels: crate::server::config::UpdateChannels,
    auto_update: bool,
    manual: bool,
    upgrades: &HashMap<String, Result<String, String>>,
    started: std::time::Instant,
) {
    let packs = super::list_packs();
    let entries = catalog["plugins"].as_array();
    let total_plugins = entries.map(Vec::len).unwrap_or(0);
    let empty_snapshots = HashMap::new();
    let items: Vec<_> = packs
        .iter()
        .enumerate()
        .map(|(index, pack)| {
            let entry = entries.and_then(|list| list.iter().find(|item| item["id"] == pack.id));
            let platform = entry
                .and_then(|item| item["platforms"].as_array())
                .and_then(|list| list.iter().find(|item| item["target"] == super::wasm::manifest::TARGET));
            let latest = entry.and_then(|item| item["version"].as_str());
            let supported = pack.support_state == super::PackSupportState::Supported;
            let available = supported
                && latest.is_some_and(|version| {
                    crate::server::core::update::compare_versions(version, &pack.version) == Some(1)
                })
                && platform.is_some();
            let display = super::pack_view::display_name(&pack.name);
            let (status, change_label, message, latest_version) = match upgrades.get(&pack.id) {
                Some(Ok(version)) => (
                    "refreshed",
                    format!("已升至 v{version}"),
                    format!("已自动更新到 v{version}"),
                    Some(version.clone()),
                ),
                Some(Err(error)) => (
                    "failed",
                    "自动更新失败".to_string(),
                    format!("自动更新失败：{error}"),
                    latest.map(str::to_string),
                ),
                None if !supported => (
                    "skipped",
                    "已停止支持".to_string(),
                    super::support::LEGACY_REASON.to_string(),
                    latest.map(str::to_string),
                ),
                None if entry.is_some_and(|item| item["error"] == true) => (
                    "failed",
                    "信息异常".to_string(),
                    entry.and_then(|item| item["reason"].as_str()).unwrap_or("插件更新检查失败").to_string(),
                    latest.map(str::to_string),
                ),
                None if available => {
                    let next = latest.unwrap_or("");
                    let reason = if manual {
                        "发现新版本，手动检查不自动升级"
                    } else if !auto_update {
                        "发现新版本，未开启自动更新"
                    } else if !pack.enabled {
                        "发现新版本，插件当前已停用"
                    } else if !pack.signed {
                        "发现新版本，未签名插件需手动更新"
                    } else {
                        "发现新版本，可前往插件页更新"
                    };
                    ("skipped", format!("可更新 v{next}"), reason.to_string(), Some(next.to_string()))
                }
                None if entry.is_none() => (
                    "skipped",
                    "未在目录中".to_string(),
                    "插件不在官网目录中，暂无可用更新".to_string(),
                    None,
                ),
                None => (
                    "skipped",
                    "已是最新".to_string(),
                    "已经是最新版本".to_string(),
                    latest.map(str::to_string),
                ),
            };
            let raw = json!({
                "provider": pack.id,
                "providerLabel": display,
                "accountName": format!("v{}", pack.version),
                "status": status,
                "message": message,
                "currentVersion": format!("v{}", pack.version),
                "latestVersion": latest_version.map(|v| format!("v{v}")),
                "changeLabel": change_label,
            });
            crate::server::core::maintenance::types::item(&raw, index, &empty_snapshots)
        })
        .collect();
    let partial = entries.is_some_and(|list| list.iter().any(|item| item["error"] == true));
    let meta_raw = json!({
        "provider": "pluginCatalog",
        "providerLabel": "官网社区插件目录",
        "accountName": channel_label(channels),
        "status": "refreshed",
        "count": total_plugins as u64,
        "message": if partial {
            format!("目录已刷新（{total_plugins} 个插件），部分条目存在异常")
        } else {
            format!("目录已刷新（共 {total_plugins} 个插件）")
        },
        "durationMs": started.elapsed().as_millis().min(i64::MAX as u128) as i64,
    });
    let metadata = crate::server::core::maintenance::types::item(&meta_raw, 0, &empty_snapshots);
    let _ = recorder.finish(items, Some(metadata));
}

async fn apply_automatic_tracked(
    catalog: &Value,
    channels: crate::server::config::UpdateChannels,
) -> HashMap<String, Result<String, String>> {
    let mut outcomes = HashMap::new();
    let Some(items) = catalog["plugins"].as_array() else {
        return outcomes;
    };
    for entry in items {
        let settings = settings::current();
        if !settings.auto_check || !settings.auto_update || settings.channels() != channels {
            return outcomes;
        }
        let Some(id) = entry["id"].as_str() else {
            continue;
        };
        if entry["error"] == true
            || super::operations::active(id)
            || entry["version"].as_str().is_none()
        {
            continue;
        }
        if entry["category"].as_str() == Some("scheduled_task") {
            let should_update = crate::server::core::task_plugins::store::get_plugin(id)
                .ok()
                .flatten()
                .is_some_and(|pack| {
                    pack.enabled
                        && pack.signed
                        && matches!(pack.effective_source(), super::install::PackInstallSource::Official)
                        && entry["version"].as_str().is_some_and(|version| {
                            crate::server::core::update::compare_versions(version, &pack.version) == Some(1)
                        })
                });
            if should_update {
                let version = entry["version"].as_str().unwrap_or("").to_string();
                let outcome = match crate::server::core::task_plugins::store_remote::install_from_store(id).await {
                    Ok(_) => Ok(version),
                    Err(error) => Err(error),
                };
                outcomes.insert(id.to_string(), outcome);
            }
            continue;
        }
        if entry["protocol"].as_u64().is_some_and(|protocol| {
            protocol != huzfapi_provider_protocol::PROTOCOL_VERSION as u64
        }) {
            continue;
        }
        let packs = super::list_packs();
        let installed = packs.iter().find(|pack| pack.id == id);
        let should_update = installed.is_some_and(|pack| {
            pack.support_state == super::PackSupportState::Supported
                && pack.enabled
                && pack.signed
                && matches!(pack.source, super::install::PackInstallSource::Official)
                && entry["version"].as_str().is_some_and(|version| {
                    crate::server::core::update::compare_versions(version, &pack.version) == Some(1)
                })
        });
        if !should_update {
            continue;
        }
        let target = super::host_target();
        let Some(asset) = entry["platforms"]
            .as_array()
            .and_then(|items| items.iter().find(|item| item["target"] == super::wasm::manifest::TARGET))
        else {
            continue;
        };
        let version = entry["version"].as_str().unwrap_or("").to_string();
        match super::operations::start_cached_with_wait(id, "update", &target, &version, asset, true) {
            Ok((_, handle)) => {
                let outcome = match handle.await {
                    Ok(Ok(value)) => match value["hostError"].as_str() {
                        Some(host_err) if !host_err.is_empty() => Err(host_err.to_string()),
                        _ => Ok(version),
                    },
                    Ok(Err(error)) => Err(error),
                    Err(error) => Err(format!("自动更新任务中断：{error}")),
                };
                outcomes.insert(id.to_string(), outcome);
            }
            Err(error) => {
                logging::verbose("[Plugin]", &format!("自动处理 {id}：{error}"));
                outcomes.insert(id.to_string(), Err(error));
            }
        }
    }
    outcomes
}

/// 主程序升级后首次启动时，若存在因接口不兼容而无法加载的已启用插件，
/// 立即排期检查插件目录（开启自动更新时会直接升级到兼容版本），避免等到下一轮周期。
fn schedule_for_incompatible_packs() {
    if !settings::current().auto_check {
        return;
    }
    let incompatible: Vec<_> = super::list_packs()
        .into_iter()
        .filter(|pack| {
            pack.enabled
                && pack.support_state == super::PackSupportState::Supported
                && pack.update_required
        })
        .collect();
    if incompatible.is_empty() {
        return;
    }
    let state = task_state::read(&key()).unwrap_or_default();
    let checked_on_current_gateway = state
        .value
        .as_ref()
        .and_then(|value| value["gatewayVersion"].as_str())
        == Some(GATEWAY_VERSION);
    if checked_on_current_gateway {
        return;
    }
    logging::log(
        "[Plugin]",
        &format!(
            "检测到 {} 个已启用插件与当前软件版本不兼容，立即检查插件更新",
            incompatible.len()
        ),
    );
    schedule_now();
    for pack in &incompatible {
        super::third_party::catalog::schedule_now_for_source(&pack.source);
    }
}

pub fn spawn() {
    crate::spawn_task(async move {
        reschedule(settings::current().interval * 60_000);
        schedule_for_incompatible_packs();
        loop {
            let settings = settings::current();
            let state = task_state::read(&key()).unwrap_or_default();
            let network_enabled = settings.auto_check;
            if network_enabled && !state.running() && logging::now_ms() >= state.due_at() {
                if let Err(error) = refresh(false).await {
                    logging::verbose("[Plugin]", &format!("插件自动检查：{error}"));
                }
                super::third_party::catalog::refresh_all(false).await;
            }
            tokio::select! {
                _ = signal().notified() => {},
                _ = tokio::time::sleep(Duration::from_secs(10)) => {},
            }
        }
    });
}
