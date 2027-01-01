//! 插件目录、发行版与下载统一读取官网，官方包保持可信签名校验。

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub(crate) use super::packages::MAX_PACK_BYTES;

use crate::server::core::update::{compare_versions, is_prerelease_version, website, UpdateError};

pub const INDEX_SOURCE: &str = website::PLUGIN_BASE;
pub const FALLBACK_REPO: &str = "ProvidersPlugin/Agent2Providers";
const QUERY_TIMEOUT_MS: u64 = 30_000;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PackAsset {
    pub version: String,
    pub name: String,
    pub url: String,
    pub size: u64,
    pub page: String,
    pub require_signed: bool,
    #[serde(default)]
    pub sha256: Option<String>,
}

pub fn asset_name(pack_id: &str, version: &str, target: &str) -> String {
    format!("{pack_id}-{version}-{target}.zip")
}

#[derive(Clone, Debug)]
pub struct IndexEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub require_signed: bool,
    pub manifest: String,
    pub icon: String,
    pub repo: String,
}

#[derive(Clone, Debug)]
pub struct PluginDetail {
    pub protocol: u32,
    pub repo: String,
    pub tag_template: String,
    pub asset_template: String,
    pub homepage: String,
    pub require_signed: bool,
}

#[derive(Clone, Debug)]
pub struct ReleaseAssets {
    pub version: String,
    pub page: String,
    pub notes: String,
    pub published_at: String,
    pub prerelease: bool,
    pub platforms: Vec<(String, String, u64)>,
    pub digests: std::collections::HashMap<String, String>,
    pub require_signed: bool,
}

impl ReleaseAssets {
    pub fn asset(&self, id: &str, target: &str) -> Option<PackAsset> {
        let (platform, url, size) = self
            .platforms
            .iter()
            .find(|(platform, _, _)| platform == target || platform == super::wasm::manifest::TARGET)?;
        Some(PackAsset {
            version: self.version.clone(),
            name: asset_name(id, &self.version, platform),
            url: url.clone(),
            size: *size,
            page: self.page.clone(),
            require_signed: self.require_signed,
            sha256: self.digests.get(url).cloned(),
        })
    }
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

pub(super) fn waiting_message(state: &crate::server::core::task_state::TaskState) -> String {
    state.waiting_message()
}

pub fn clear_cooldown() {
    super::catalog::clear_cooldown();
}

pub async fn read_index_result() -> Result<Vec<IndexEntry>, UpdateError> {
    let fallback_url = format!("{INDEX_SOURCE}/index.json");
    let response = website::fetch_json_with_fallback(website::CDN_PLUGIN_CATALOG_URL, &fallback_url, QUERY_TIMEOUT_MS).await?;
    if !response.status.is_success() {
        return Err(UpdateError::new(format!(
            "读取插件索引失败：HTTP {}",
            response.status.as_u16()
        )));
    }
    let require_signed = true;
    let document = response.value;
    if document["schema"] != 1 { return Err(UpdateError::new("官网插件目录版本不受支持")); }
    let items = document
        .get("plugins")
        .and_then(Value::as_array)
        .ok_or_else(|| UpdateError::new("插件索引缺少 plugins 数组"))?;
    if items.len() > 200 { return Err(UpdateError::new("官网插件目录过大")); }
    Ok(items
        .iter()
        .filter_map(|item| {
            let id = text(item, "id");
            if id.is_empty()
                || !id
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
            {
                return None;
            }
            let name = text(item, "name");
            let manifest = text(item, "manifest");
            Some(IndexEntry {
                name: if name.is_empty() { id.clone() } else { name },
                manifest: if manifest.is_empty() { format!("{id}/manifest.json") } else { manifest },
                id,
                description: text(item, "description"),
                require_signed,
                icon: text(item, "icon"),
                repo: item
                    .get("detail")
                    .and_then(|detail| detail.get("release"))
                    .map(|release| text(release, "repo"))
                    .filter(|repo| !repo.is_empty())
                    .or_else(|| item.get("source").map(|source| text(source, "repo")))
                    .unwrap_or_default(),
            })
        })
        .collect())
}

pub async fn read_index() -> Vec<IndexEntry> {
    read_index_result().await.unwrap_or_default()
}

fn index_path(path: &str) -> Option<String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.split('/').any(|part| part == "..")
    {
        return None;
    }
    Some(format!("{INDEX_SOURCE}/{path}"))
}

pub async fn read_detail(path: &str) -> Option<PluginDetail> {
    let response = website::fetch_json(&index_path(path)?, QUERY_TIMEOUT_MS)
        .await.ok()?;
    if !response.status.is_success() {
        return None;
    }
    let document = response.value;
    let release = document.get("release");
    Some(PluginDetail {
        protocol: document
            .get("protocol")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32,
        repo: release.map(|value| text(value, "repo")).unwrap_or_default(),
        tag_template: release
            .map(|value| text(value, "tag"))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "v{version}".to_string()),
        asset_template: release
            .map(|value| text(value, "asset"))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "{id}-{version}-{target}.zip".to_string()),
        homepage: text(&document, "homepage"),
        require_signed: true,
    })
}

pub async fn read_store_icon(path: &str) -> Option<String> {
    let is_cdn = path.starts_with(&format!("{}/advertisements/", website::CDN_ORIGIN))
        || path.starts_with(&format!("{}/advertisements/", website::MAGPIE_CDN_ORIGIN));
    if !is_cdn && !path.starts_with("/plugin-assets/") && !path.starts_with("/api/media/") { return None; }
    if path.contains("..") || path.contains(['?', '#', '\\']) { return None; }
    let mime = match path.rsplit('.').next()?.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "webp" => "image/webp",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" if path.starts_with("/plugin-assets/") => "image/svg+xml",
        _ => return None,
    };
    let target = if is_cdn {
        path.to_string()
    } else if path.starts_with("/plugin-assets/") && !website::site_configured() {
        format!("{}{path}", website::MAGPIE_ORIGIN)
    } else {
        format!("{}{path}", website::ORIGIN)
    };
    let bytes = website::fetch_bytes(&target, 2 * 1024 * 1024).await.ok()?;
    if bytes.len() > 2 * 1024 * 1024 {
        return None;
    }
    let (mime, bytes) = super::icon_store::shrink_raster_icon(mime, bytes);
    use base64::Engine;
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

fn valid_repo(repo: &str) -> bool {
    let parts: Vec<_> = repo.split('/').collect();
    parts.len() == 2
        && parts.iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        })
}

fn release_version(release: &Value, template: &str) -> Option<String> {
    let tag = text(release, "tag_name");
    let (prefix, suffix) = template.split_once("{version}")?;
    let version = tag.strip_prefix(prefix)?.strip_suffix(suffix)?;
    compare_versions(version, version)?;
    Some(version.to_string())
}

pub(super) fn pick_release_assets(
    release: &Value,
    id: &str,
    detail: Option<&PluginDetail>,
) -> Option<ReleaseAssets> {
    let default_tag;
    let tag = if let Some(detail) = detail {
        detail.tag_template.as_str()
    } else if let Some(provider) = id.strip_prefix("agent2api-wasm-") {
        default_tag = format!("wasm-{provider}-v{{version}}");
        &default_tag
    } else {
        "v{version}"
    };
    let version = release_version(release, tag)?;
    let template = detail
        .map(|detail| detail.asset_template.as_str())
        .unwrap_or("{id}-{version}-{target}.zip")
        .replace("{id}", id)
        .replace("{version}", &version);
    let (prefix, suffix) = template.split_once("{target}")?;
    let mut platforms: Vec<_> = release
        .get("assets")?
        .as_array()?
        .iter()
        .filter_map(|item| {
            let name = item.get("name")?.as_str()?;
            let target = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
            if target != super::wasm::manifest::TARGET
                && target != crate::server::core::task_plugins::types::TASK_SCRIPT_TARGET
            {
                return None;
            }
            let url = text(item, "browser_download_url");
            if url.is_empty() {
                return None;
            }
            Some((
                target.to_string(),
                url,
                item.get("size").and_then(Value::as_u64).unwrap_or(0),
            ))
        })
        .collect();
    platforms.sort_by(|left, right| left.0.cmp(&right.0));
    if platforms.is_empty() {
        return None;
    }
    let digests = release.get("assets").and_then(Value::as_array).into_iter().flatten().filter_map(|asset| {
        let value = asset.get("digest")?.as_str()?.strip_prefix("sha256:")?;
        (value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then(|| (text(asset, "browser_download_url"), value.to_ascii_lowercase()))
    }).collect();
    Some(ReleaseAssets {
        prerelease: release.get("prerelease").and_then(Value::as_bool) == Some(true)
            || is_prerelease_version(&version),
        version,
        page: website::release_page(&text(release, "html_url")),
        notes: text(release, "body").chars().take(32_000).collect(),
        published_at: text(release, "published_at"),
        platforms,
        digests,
        require_signed: false,
    })
}

pub(super) fn validate_release_urls(release: &Value, assets: &ReleaseAssets, id: &str) -> Result<(), UpdateError> {
    let tag = text(release, "tag_name");
    for (platform, url, _) in &assets.platforms {
        let name = asset_name(id, &assets.version, platform);
        if !website::plugin_url(url, id, &tag, &name) {
            return Err(UpdateError::new("官网插件下载地址与包或版本不一致"));
        }
    }
    Ok(())
}

// 上游产品版本号与本项目独立。按实际支持的 ABI 和能力过滤目录，
// 不能以目录元数据代替解包后的权限清单校验、摘要校验或签名复验。
fn compatible_provider(release: &Value) -> bool {
    use super::wasm::manifest::{ABI, CAPABILITIES};
    release["abi"].as_u64() == Some(u64::from(ABI))
        && release["requires"].as_array().is_some_and(|items| {
            items.len() <= CAPABILITIES.len() && items.iter().all(|item| {
                item.as_str().is_some_and(|name| CAPABILITIES.contains(&name))
            })
        })
}

#[derive(Default)]
struct Selection {
    best: Option<ReleaseAssets>,
    incompatible: Option<String>,
}

impl Selection {
    fn consider(&mut self, candidate: ReleaseAssets) {
        if self.best.as_ref().is_none_or(|best| compare_versions(&candidate.version, &best.version) == Some(1)) {
            self.best = Some(candidate);
        }
    }

    fn needs_history(&self) -> bool {
        self.incompatible.as_ref().is_some_and(|newest| {
            self.best.as_ref().is_none_or(|best| compare_versions(newest, &best.version) == Some(1))
        })
    }

    fn finish(self) -> Option<ReleaseAssets> {
        let mut best = self.best?;
        if let Some(version) = self.incompatible.filter(|v| compare_versions(v, &best.version) == Some(1)) {
            best.notes = format!(
                "兼容版 v{}：上游 v{version} 需要当前主程序尚未支持的接口或能力。\n\n{}",
                best.version, best.notes,
            );
        }
        Some(best)
    }
}

fn select_releases(
    releases: &[Value], id: &str, detail: Option<&PluginDetail>,
    channels: crate::server::config::UpdateChannels, installed: bool,
) -> Result<Selection, UpdateError> {
    let mut selected = Selection::default();
    let mut error = None;
    for release in releases {
        if release.is_null() || release["draft"] == true { continue; }
        let Some(mut assets) = pick_release_assets(release, id, detail) else {
            error = Some(UpdateError::new("官网插件版本或附件格式无效"));
            continue;
        };
        if !channels.accepts(assets.prerelease) { continue; }
        if let Err(reason) = validate_release_urls(release, &assets, id) {
            error = Some(reason);
            continue;
        }
        let wasm = super::wasm::manifest::TARGET;
        if installed && !assets.platforms.iter().any(|(target, _, _)| target == wasm || *target == super::host_target()) {
            continue;
        }
        if id.starts_with("agent2api-wasm-") {
            if !matches!(assets.platforms.as_slice(), [(target, url, size)]
                if target == wasm && *size <= MAX_PACK_BYTES as u64 && assets.digests.contains_key(url))
            {
                error = Some(UpdateError::new("官网 Wasm 插件缺少唯一的跨平台包或有效的 SHA-256"));
                continue;
            }
            if !compatible_provider(release) {
                if selected.incompatible.as_ref().is_none_or(|v| compare_versions(&assets.version, v) == Some(1)) {
                    selected.incompatible = Some(assets.version);
                }
                continue;
            }
        }
        assets.require_signed = true;
        selected.consider(assets);
    }
    if selected.best.is_none() && selected.incompatible.is_none() {
        if let Some(error) = error { return Err(error); }
    }
    Ok(selected)
}

/// CDN 一般每个通道只列最新版。仅当新版不兼容时，才向同一官方源查询历史版本。
pub(super) async fn catalog_release(
    entry: &Value, id: &str, detail: Option<&PluginDetail>,
    channels: crate::server::config::UpdateChannels, installed: bool,
) -> Result<Option<ReleaseAssets>, UpdateError> {
    let releases = entry["releases"].as_array().map(Vec::as_slice)
        .unwrap_or_else(|| std::slice::from_ref(&entry["release"]));
    let mut selected = select_releases(releases, id, detail, channels, installed)?;
    if selected.needs_history() {
        let history = query_releases(id, "?per_page=100", true).await.and_then(|response| {
            let Some(response) = response else { return Ok(None) };
            let items = response.value.as_array().ok_or_else(|| UpdateError::new("官网插件历史版本格式无效"))?;
            select_releases(items, id, detail, channels, installed).map(|selection| selection.best)
        });
        match history {
            Ok(Some(candidate)) => selected.consider(candidate),
            Err(error) if selected.best.is_none() => return Err(error),
            _ => {}
        }
    }
    Ok(selected.finish())
}

pub async fn release_for(
    repo: &str,
    id: &str,
    detail: Option<&PluginDetail>,
    current: Option<&str>,
) -> Result<Option<ReleaseAssets>, UpdateError> {
    release_for_channels(repo, id, detail, current, super::settings::current().channels()).await
}

pub(super) async fn release_for_channels(
    repo: &str,
    id: &str,
    detail: Option<&PluginDetail>,
    current: Option<&str>,
    channels: crate::server::config::UpdateChannels,
) -> Result<Option<ReleaseAssets>, UpdateError> {
    if !valid_repo(repo) {
        return Err(UpdateError::new("插件发布仓库必须是 owner/repo"));
    }
    if let Ok(feed) = website::fetch_json(website::CDN_PLUGIN_CATALOG_URL, QUERY_TIMEOUT_MS).await {
        if feed.status.is_success() && feed.value["schema"] == 1 {
            if let Some(entry) = feed.value["plugins"].as_array()
                .and_then(|items| items.iter().find(|item| item["id"].as_str() == Some(id)))
            {
                return catalog_release(entry, id, detail, channels, current.is_some()).await;
            }
        }
    }
    let listed = channels.beta || id.starts_with("agent2api-wasm-")
        || detail.is_some_and(|detail| detail.tag_template != "v{version}");
    let suffix = if listed { "?per_page=100" } else { "/latest" };
    let Some(response) = query_releases(id, suffix, listed).await? else {
        return Ok(None);
    };
    let releases = response.value.as_array().map(Vec::as_slice)
        .unwrap_or_else(|| std::slice::from_ref(&response.value));
    Ok(select_releases(releases, id, detail, channels, current.is_some())?.finish())
}

async fn query_releases(
    id: &str,
    suffix: &str,
    listed: bool,
) -> Result<Option<website::JsonResponse>, UpdateError> {
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-') {
        return Err(UpdateError::new("插件标识无效"));
    }
    let url = format!("{INDEX_SOURCE}/{id}/releases{suffix}");
    let response = website::fetch_json(&url, QUERY_TIMEOUT_MS).await?;
    if response.status.as_u16() == 404 {
        return Ok(None);
    }
    if !response.status.is_success() {
        return Err(UpdateError::new(format!(
            "查询插件更新失败：官网返回 HTTP {}",
            response.status.as_u16()
        )));
    }
    if (listed && !response.value.is_array()) || (!listed && response.value.get("tag_name").and_then(Value::as_str).is_none()) {
        return Err(UpdateError::new("官网插件版本信息格式无效"));
    }
    Ok(Some(response))
}

pub async fn latest(pack_id: &str, target: &str) -> Result<Option<PackAsset>, String> {
    latest_in(FALLBACK_REPO, pack_id, target).await
}

pub async fn latest_in(
    repo: &str,
    pack_id: &str,
    target: &str,
) -> Result<Option<PackAsset>, String> {
    Ok(release_for(repo, pack_id, None, None)
        .await.map_err(|error| error.message)?
        .and_then(|release| release.asset(pack_id, target)))
}

pub async fn release_assets_in(repo: &str, id: &str) -> Result<Option<ReleaseAssets>, UpdateError> {
    release_for(repo, id, None, None).await
}

#[derive(Debug)]
pub(super) enum TransferError {
    Interrupted(String),
    Rejected(String),
}

impl From<String> for TransferError {
    fn from(message: String) -> Self {
        Self::Rejected(message)
    }
}

impl From<&str> for TransferError {
    fn from(message: &str) -> Self {
        Self::Rejected(message.to_owned())
    }
}

impl TransferError {
    pub(super) fn message(self) -> String {
        match self {
            Self::Interrupted(message) | Self::Rejected(message) => message,
        }
    }

    // 只重试可重复的 GET 传输。包身份、内容范围、大小和完整性检查失败时不得重试。
    pub(super) async fn retry(self, retries: &mut usize) -> Result<(), String> {
        if let Self::Interrupted(_) = &self {
            if let Some(&delay_ms) = [500, 1500].get(*retries) {
                *retries += 1;
                tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                return Ok(());
            }
        }
        Err(self.message())
    }
}

/// progress 的 total 是已知包大小（未知时为 0），不是硬上限；
/// 元数据、响应声明与逐块累计均受 MAX_PACK_BYTES 限制。
pub async fn download(
    asset: &PackAsset,
    mut progress: impl FnMut(u64, u64),
) -> Result<Vec<u8>, String> {
    if !website::plugin_download_url(&asset.url) {
        return Err("官方插件只能从官网下载，请重新刷新插件列表".to_string());
    }
    crate::server::core::update::assert_downloadable(&asset.url).map_err(|error| error.message)?;
    if asset.size > MAX_PACK_BYTES as u64 {
        return Err(format!("插件包超过 {} MiB 上限", MAX_PACK_BYTES / (1024 * 1024)));
    }
    let headers = vec![
        ("User-Agent".to_string(), "huzfapi-plugin".to_string()),
        ("Accept".to_string(), "application/octet-stream".to_string()),
    ];
    let version_marker = format!("-{}-", asset.version);
    let pack_id = asset.name.strip_suffix(".zip").and_then(|name| {
        name.split_once(version_marker.as_str())
            .map(|(id, _)| id.to_string())
    });
    let mut retries = 0;
    let buffer = loop {
        let result = match website::request(&asset.url, &headers, None).await {
            Ok(response) if response.status() == reqwest::StatusCode::OK => {
                read_download(response, asset, &mut progress).await
            }
            Ok(response) => return Err(format!("下载插件包失败：官网返回 HTTP {}", response.status().as_u16())),
            Err(error) => Err(TransferError::Interrupted(error.message)),
        };
        match result {
            Ok(bytes) => break bytes,
            Err(error) => error.retry(&mut retries).await?,
        }
    };
    if let Some(expected) = asset.sha256.as_ref() {
        if super::install::sha256_hex(&buffer) != *expected {
            return Err("官网下载的插件包 SHA-256 不一致，已拒绝使用".to_string());
        }
    }
    let verify = buffer.clone();
    let version = asset.version.clone();
    tokio::task::spawn_blocking(move || {
        super::packages::prepare_detailed(&verify, pack_id.as_deref(), Some(&version), true)
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(format_download_prepare_error)?;
    Ok(buffer)
}

fn format_download_prepare_error(error: super::packages::PrepareFailure) -> String {
    match error {
        super::packages::PrepareFailure::Signature(detail) => {
            format!("官网下载的插件未通过可信签名校验：{detail}")
        }
        super::packages::PrepareFailure::Validation(detail) => {
            format!("官网下载的插件未通过安全或兼容性校验：{detail}")
        }
    }
}

async fn read_download(
    response: reqwest::Response,
    asset: &PackAsset,
    progress: &mut impl FnMut(u64, u64),
) -> Result<Vec<u8>, TransferError> {
    let declared = response.content_length().unwrap_or(0);
    let total = if asset.size > 0 { asset.size } else { declared };
    if total > MAX_PACK_BYTES as u64 || declared > MAX_PACK_BYTES as u64 {
        return Err(format!("插件包超过 {} MiB 上限", MAX_PACK_BYTES / (1024 * 1024)).into());
    }
    use futures::StreamExt;
    let mut stream = response.bytes_stream();
    let mut buffer = Vec::new();
    progress(0, total);
    loop {
        let chunk = tokio::time::timeout(std::time::Duration::from_secs(30), stream.next())
            .await
            .map_err(|_| TransferError::Interrupted("插件下载长时间没有数据".into()))?;
        let Some(chunk) = chunk else { break };
        let chunk = chunk.map_err(|error| TransferError::Interrupted(format!("下载中断：{error}")))?;
        if buffer.len().saturating_add(chunk.len()) > MAX_PACK_BYTES {
            return Err(format!("插件包超过 {} MiB 上限", MAX_PACK_BYTES / (1024 * 1024)).into());
        }
        buffer.extend_from_slice(&chunk);
        progress(buffer.len() as u64, total);
    }
    let received = buffer.len() as u64;
    if received == 0 || received < declared || received < asset.size {
        return Err(TransferError::Interrupted("下载到的插件包不完整，已拒绝使用".into()));
    }
    if (declared > 0 && received != declared) || (asset.size > 0 && received != asset.size) {
        return Err("插件包长度不一致，已拒绝使用".into());
    }
    Ok(buffer)
}

pub fn check_result(
    id: &str,
    current: &str,
    release: Option<&ReleaseAssets>,
    error: Option<&str>,
) -> Value {
    let asset = release.and_then(|release| release.asset(id, &super::host_target()));
    let available = error.is_none() && asset
        .as_ref()
        .is_some_and(|asset| compare_versions(&asset.version, current) == Some(1));
    json!({
        "id": id, "available": available, "checked": true, "current": current,
        "latest": release.map(|release| &release.version),
        "notes": release.map(|release| &release.notes),
        "publishedAt": release.map(|release| &release.published_at),
        "prerelease": release.map(|release| release.prerelease).unwrap_or(false),
        "page": release.map(|release| &release.page),
        "asset": asset.map(|asset| json!({ "name": asset.name, "url": asset.url, "size": asset.size, "page": asset.page })),
        "error": error.is_some(),
        "reason": error.map(str::to_string).or_else(|| {
            if available { None } else if release.is_some() { Some("已经是最新版本".to_string()) }
            else { Some("当前通道暂无可安装的版本".to_string()) }
        }),
    })
}

#[cfg(test)]
fn pick_asset(release: &Value, id: &str, target: &str) -> Option<PackAsset> {
    pick_release_assets(release, id, None)?.asset(id, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn transfer_retries_interruptions_but_does_not_retry_rejections() {
        let id = "agent2api-wasm-demo";
        let mut asset = pick_asset(&provider_release("0.4.0", &[]), id, super::super::wasm::manifest::TARGET).unwrap();
        asset.size = 3;
        let response = |body: &[u8]| reqwest::Response::from(
            axum::http::Response::builder().status(200).body(body.to_vec()).unwrap()
        );
        let mut retries = 0;
        let mut progress = |_, _| {};
        let truncated = read_download(response(b"ab"), &asset, &mut progress).await.unwrap_err();
        truncated.retry(&mut retries).await.unwrap();
        assert_eq!(retries, 1);
        assert_eq!(read_download(response(b"abc"), &asset, &mut progress).await.unwrap(), b"abc");
        let rejected = read_download(response(b"abcd"), &asset, &mut progress).await.unwrap_err();
        assert!(rejected.retry(&mut retries).await.is_err());
        assert_eq!(retries, 1);
        retries = 2;
        assert!(TransferError::Interrupted("interrupted".into()).retry(&mut retries).await.is_err());
    }

    fn provider_release(version: &str, requires: &[&str]) -> Value {
        let id = "agent2api-wasm-demo";
        let tag = format!("wasm-demo-v{version}");
        let name = asset_name(id, version, super::super::wasm::manifest::TARGET);
        json!({
            "tag_name": tag, "abi": 1, "requires": requires, "body": "original release notes",
            "assets": [{
                "name": name, "size": 42, "digest": format!("sha256:{}", "a".repeat(64)),
                "browser_download_url": format!("{}/downloads/plugins/{id}/{tag}/{name}", website::MAGPIE_ORIGIN)
            }]
        })
    }

    #[test]
    fn selects_highest_supported_signed_release_by_abi_and_capabilities() {
        let id = "agent2api-wasm-demo";
        let mut newer_abi = provider_release("0.4.0", &[]);
        newer_abi["abi"] = json!(2);
        let mut draft = provider_release("0.6.0", &[]);
        draft["draft"] = json!(true);
        let mut releases = vec![
            provider_release("0.5.0", &["login.webview-capture.v1"]),
            provider_release("0.3.0", &["http.v1"]), provider_release("0.2.0", &[]),
            newer_abi, draft, provider_release("0.6.0-beta.1", &["clock.v1"]),
        ];
        let choose = |values: &[Value]| select_releases(values, id, None, Default::default(), false)
            .unwrap().finish().unwrap();
        let release = choose(&releases);
        let asset = release.asset(id, &super::super::host_target()).unwrap();
        assert_eq!(asset.version, "0.3.0");
        assert!(asset.require_signed && asset.sha256 == Some("a".repeat(64)));
        assert!(website::plugin_url(&asset.url, id, "wasm-demo-v0.3.0", &asset.name));
        assert!(release.notes.contains("兼容版") && release.notes.contains("original release notes"));
        assert_eq!(check_result(id, "0.4.0", Some(&release), None)["available"], false);
        assert_eq!(check_result(id, "0.2.0", Some(&release), None)["available"], true);
        assert_eq!(check_result(id, "0.2.0", Some(&release), Some("stale"))["available"], false);
        let beta = crate::server::config::UpdateChannels { stable: false, beta: true };
        let preview = select_releases(&releases, id, None, beta, true).unwrap().finish().unwrap();
        assert_eq!(preview.version, "0.6.0-beta.1");
        releases.push(provider_release("0.7.0", &["clock.v1"]));
        let newer = choose(&releases);
        assert_eq!(newer.version, "0.7.0");
        assert_eq!(newer.notes, "original release notes");
    }

    #[test]
    fn unusable_provider_metadata_never_yields_an_installable_asset() {
        let id = "agent2api-wasm-demo";
        let pick = |value: Value| select_releases(&[value], id, None, Default::default(), false);
        for requires in [json!(["future.v1"]), json!([12]), json!("http.v1"), Value::Null] {
            let mut value = provider_release("0.9.0", &[]);
            value["requires"] = requires;
            assert!(pick(value).unwrap().finish().is_none());
        }
        for key in ["digest", "browser_download_url"] {
            let mut value = provider_release("0.9.0", &[]);
            value["assets"][0][key] = json!("invalid");
            assert!(pick(value).is_err());
        }
        let mut oversized = provider_release("0.9.0", &[]);
        oversized["assets"][0]["size"] = json!(MAX_PACK_BYTES + 1);
        assert!(pick(oversized).is_err());
        let mut duplicate = provider_release("0.9.0", &[]);
        let assets = duplicate["assets"].as_array_mut().unwrap();
        assets.push(assets[0].clone());
        assert!(pick(duplicate).is_err());
    }

    /// 资产名必须与打包脚本的产出名逐字一致（两处任一处改了命名，
    /// 更新就会变成「找不到对应平台的包」）。
    #[test]
    fn asset_name_matches_pack_script() {
        assert_eq!(
            asset_name("huzfapi-providers", "0.1.0", "x86_64-pc-windows-msvc"),
            "huzfapi-providers-0.1.0-x86_64-pc-windows-msvc.zip"
        );
    }

    #[test]
    fn picks_asset_by_exact_name() {
        let release = json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/x/y/releases/tag/v0.2.0",
            "assets": [
                { "name": "huzfapi-providers-0.2.0-wasm32-unknown-unknown.zip",
                  "browser_download_url": "https://example.com/a.zip", "size": 100 },
                { "name": "huzfapi-providers-0.2.0-aarch64-apple-darwin.zip",
                  "browser_download_url": "https://example.com/b.zip", "size": 200 }
            ]
        });
        let asset = pick_asset(&release, "huzfapi-providers", crate::server::core::plugin_host::wasm::manifest::TARGET)
            .expect("应当挑到 Wasm 包");
        assert_eq!(asset.version, "0.2.0");
        assert_eq!(asset.size, 100);
        assert_eq!(asset.url, "https://example.com/a.zip");
    }

    /// 找不到 Wasm 包（例如只有旧平台二进制）时返回 None。
    #[test]
    fn skips_other_platforms() {
        let release = json!({
            "tag_name": "v0.2.0",
            "assets": [
                { "name": "huzfapi-providers-0.2.0-aarch64-apple-darwin.zip",
                  "browser_download_url": "https://example.com/b.zip" }
            ]
        });
        assert!(pick_asset(&release, "huzfapi-providers", crate::server::core::plugin_host::wasm::manifest::TARGET).is_none());
    }

    /// tag 带 `v` 前缀也要认。
    #[test]
    fn strips_v_prefix_from_tag() {
        let release = json!({
            "tag_name": "v1.2.3",
            "assets": [
                { "name": "huzfapi-providers-1.2.3-wasm32-unknown-unknown.zip",
                  "browser_download_url": "https://example.com/a.zip" }
            ]
        });
        let asset = pick_asset(&release, "huzfapi-providers", crate::server::core::plugin_host::wasm::manifest::TARGET)
            .expect("应当挑到 Wasm 包");
        assert_eq!(asset.version, "1.2.3");
    }

    fn build_wasm_zip(pack_json: &Value, wasm_json: &Value) -> Vec<u8> {
        use std::io::Write;
        let mut cursor = std::io::Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        writer.start_file("pack.json", options).expect("pack.json");
        writer
            .write_all(pack_json.to_string().as_bytes())
            .expect("write pack.json");
        writer.start_file("wasm.json", options).expect("wasm.json");
        writer
            .write_all(wasm_json.to_string().as_bytes())
            .expect("write wasm.json");
        writer.start_file("plugin.wasm", options).expect("plugin.wasm");
        writer
            .write_all(b"\0asm\x01\0\0\0")
            .expect("write plugin.wasm");
        writer.finish().expect("finish zip");
        cursor.into_inner()
    }

    fn demo_pack_json(provider: &str, signature: Option<Value>) -> Value {
        let mut pack = json!({
            "id": format!("huzfapi-wasm-{provider}"),
            "name": provider,
            "version": "0.1.0",
            "protocol": 1,
            "providers": [{ "id": provider, "label": provider, "order": 1, "default_enabled": true }],
            "entry": { "wasm32-unknown-unknown": "plugin.wasm" }
        });
        if let Some(sig) = signature {
            pack["signature"] = sig;
        }
        pack
    }

    #[test]
    fn download_prepare_error_keeps_signature_prefix_for_unsigned_and_invalid_sig() {
        let wasm = json!({ "abi": 1, "requires": ["http.v1"], "origins": ["https://example.com"] });

        let unsigned_zip = build_wasm_zip(&demo_pack_json("demo", None), &wasm);
        let unsigned_err = super::super::packages::prepare_detailed(
            &unsigned_zip,
            Some("huzfapi-wasm-demo"),
            Some("0.1.0"),
            true,
        )
        .err()
        .map(format_download_prepare_error)
        .expect("未签名官方包应拒绝");
        assert!(
            unsigned_err.starts_with("官网下载的插件未通过可信签名校验："),
            "unexpected error: {unsigned_err}"
        );

        let invalid_sig = json!({
            "algorithm": "ed25519",
            "keyId": "official-2026",
            "target": "wasm32-unknown-unknown",
            "value": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=="
        });
        let tampered_zip = build_wasm_zip(&demo_pack_json("demo", Some(invalid_sig)), &wasm);
        let tampered_err = super::super::packages::prepare_detailed(
            &tampered_zip,
            Some("huzfapi-wasm-demo"),
            Some("0.1.0"),
            true,
        )
        .err()
        .map(format_download_prepare_error)
        .expect("验签失败包应拒绝");
        assert!(
            tampered_err.starts_with("官网下载的插件未通过可信签名校验："),
            "unexpected error: {tampered_err}"
        );
    }

    #[test]
    fn download_prepare_error_uses_validation_prefix_for_non_signature_checks() {
        // Issue #51 场景：托管授权页来源与主程序不匹配，不应误报为签名校验失败
        let old_trae_wasm = json!({
            "abi": 1,
            "requires": [
                "http.v1", "accounts.cas.v1", "accounts.identity.v1", "clock.v1", "random.v1",
                "locks.v1", "state.v1", "login.forms.v1", "login.interaction.v1",
                "login.managed.v1", "login.loopback.v1"
            ],
            "managed_login": {
                "methods": [0],
                "loopback_profiles": ["trae.pkce.v1"],
                "authorization_origins": ["https://api.trae.cn"]
            },
            "origins": ["https://www.trae.cn"]
        });
        let trae_zip = build_wasm_zip(&demo_pack_json("trae", None), &old_trae_wasm);
        let trae_err = super::super::packages::prepare_detailed(
            &trae_zip,
            Some("huzfapi-wasm-trae"),
            Some("0.1.0"),
            true,
        )
        .err()
        .map(format_download_prepare_error)
        .expect("旧托管授权来源应拒绝");
        assert!(
            trae_err.starts_with("官网下载的插件未通过安全或兼容性校验："),
            "unexpected error: {trae_err}"
        );
        assert!(
            trae_err.contains("托管授权页必须使用主程序批准的精确 HTTPS 来源"),
            "unexpected error: {trae_err}"
        );
        assert!(
            !trae_err.contains("未通过可信签名校验"),
            "非签名校验失败不应误报签名错误: {trae_err}"
        );

        // 下线能力不兼容同样走非签名校验前缀
        let retired_wasm = json!({
            "abi": 1,
            "requires": ["http.v1", "credential.codearts-refresh.v1"],
            "origins": ["https://example.com"]
        });
        let retired_zip = build_wasm_zip(&demo_pack_json("codearts", None), &retired_wasm);
        let retired_err = super::super::packages::prepare_detailed(
            &retired_zip,
            Some("huzfapi-wasm-codearts"),
            Some("0.1.0"),
            true,
        )
        .err()
        .map(format_download_prepare_error)
        .expect("下线能力包应拒绝");
        assert!(
            retired_err.starts_with("官网下载的插件未通过安全或兼容性校验："),
            "unexpected error: {retired_err}"
        );
        assert!(
            !retired_err.contains("未通过可信签名校验"),
            "下线能力不兼容不应误报签名错误: {retired_err}"
        );
    }
}
