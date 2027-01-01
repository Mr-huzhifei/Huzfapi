use std::time::Duration;

use serde_json::Value;

use crate::server::core::egress;

use super::{client, UpdateError};

// 独立站及 CDN 尚未部署。保留离线 URL 解析和校验规则，绝不向占位地址发请求。
// 软件更新和安装包始终可使用下方限定到本项目的 GitHub 地址。
pub const ORIGIN: &str = "https://huzfapi.invalid";
/// 更新检查直接走 GitHub Releases API（原官网 /api/updates 代理已不再作为更新来源）。
pub const API_BASE: &str = "https://api.github.com";
pub const GITHUB_ORIGIN: &str = "https://github.com";
pub const GITHUB_API_ORIGIN: &str = "https://api.github.com";
pub const GITHUB_RAW_ORIGIN: &str = "https://raw.githubusercontent.com";
pub const GITHUB_ASSETS_ORIGIN: &str = "https://release-assets.githubusercontent.com";
pub const GITHUB_OBJECTS_ORIGIN: &str = "https://objects.githubusercontent.com";
pub const RELEASES_REPO: &str = "Mr-huzhifei/Huzfapi";
pub const PLUGIN_BASE: &str = "https://agent2api.dev/api/plugins";
pub const CDN_ORIGIN: &str = "https://cdn.huzfapi.invalid";
pub const CDN_FEEDS_BASE: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds";
/// 更新索引由本仓库维护（updates/app.json），经 GitHub raw 分发。
pub const CDN_APP_INDEX_URL: &str = "https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/updates/app.json";
/// 备用入口走 github.com 的 /raw/ 路径，会 302 到上面的 raw 域名；用于 raw 域名临时不可达时。
pub const APP_INDEX_FALLBACK_URL: &str = "https://github.com/Mr-huzhifei/Huzfapi/raw/main/updates/app.json";
/// 发布列表直接取 GitHub Releases API；数组形态不会被当作官网 feed 采用，随后走标准 API 分支。
pub const CDN_RELEASES_URL: &str = "https://api.github.com/repos/Mr-huzhifei/Huzfapi/releases?per_page=30";
// Huzfapi 独立站尚未部署时，提供商目录复用兼容的 Agent2API 公开清单。
// 清单与插件下载仍经过下方 URL 白名单校验；独立站就绪后可切回 Huzfapi 自有源。
pub const CDN_PLUGIN_CATALOG_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/plugins/catalog.json";
pub const CDN_COMMUNITY_WASM_CATALOG_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/plugins/community-wasm.json";
pub const API_COMMUNITY_WASM_CATALOG_URL: &str = "https://agent2api.dev/api/plugins/community-wasm/catalog";
pub const CDN_COMMUNITY_PLUGINS_CATALOG_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/plugins/community-plugins.json";
pub const API_COMMUNITY_PLUGINS_CATALOG_URL: &str = "https://agent2api.dev/api/plugins/community-plugins/catalog";
pub const CDN_COMMUNITY_CATALOG_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/community/catalog.json";
pub const CDN_COMMUNITY_DISTRIBUTION_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/community/distribution.json";
pub const CDN_COMMUNITY_REGISTRY_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/community/registry.json";
pub const CDN_UPSTREAM_VERSIONS_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/providers/upstream-versions.json";
pub const API_UPSTREAM_VERSIONS_URL: &str = "https://huzfapi.invalid/api/providers/upstream-versions";
pub const CDN_MODELS_METADATA_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/providers/models-metadata.json";
pub const API_MODELS_METADATA_URL: &str = "https://huzfapi.invalid/api/providers/models-metadata";
pub const CDN_MODELS_CATALOG_URL: &str = "https://cdn.huzfapi.invalid/huzfapi/feeds/providers/models-catalog.json";
pub const API_MODELS_CATALOG_URL: &str = "https://huzfapi.invalid/api/providers/models-catalog";

// Magpie 插件目录复用 Agent2API 的公开源，不改变 Huzfapi 自己的软件更新源。
pub const MAGPIE_ORIGIN: &str = "https://agent2api.dev";
pub const MAGPIE_CDN_ORIGIN: &str = "https://cdn.agent2api.dev";
pub const MAGPIE_PLUGIN_BASE: &str = "https://agent2api.dev/api/plugins/community";
pub const MAGPIE_CATALOG_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/community/catalog.json";
pub const MAGPIE_LEGACY_CATALOG_URL: &str = "https://agent2api.dev/api/plugins/community/catalog";
pub const MAGPIE_REGISTRY_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/community/registry.json";
pub const MAGPIE_LEGACY_REGISTRY_URL: &str = "https://agent2api.dev/api/plugins/community/registry";
pub const MAGPIE_DISTRIBUTION_URL: &str = "https://cdn.agent2api.dev/agent2api/feeds/community/distribution.json";
pub const MAGPIE_LEGACY_DISTRIBUTION_URL: &str = "https://agent2api.dev/api/plugins/community/distribution";

pub fn site_configured() -> bool {
    !ORIGIN.ends_with(".invalid") && !CDN_ORIGIN.ends_with(".invalid")
}

fn unavailable_site(url: &url::Url) -> bool {
    let origin = url.origin().ascii_serialization();
    (origin == ORIGIN || origin == CDN_ORIGIN) && !site_configured()
}

pub struct JsonResponse {
    pub value: Value,
    pub status: reqwest::StatusCode,
}

fn is_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn decoded_segments(url: &url::Url) -> Option<Vec<String>> {
    url.path_segments().map(|segments| {
        segments
            .map(|part| percent_decode_segment(part))
            .collect::<Option<Vec<_>>>()
    })?
}

fn percent_decode_segment(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut idx = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'%' {
            let hi = (*bytes.get(idx + 1)? as char).to_digit(16)?;
            let lo = (*bytes.get(idx + 2)? as char).to_digit(16)?;
            out.push((hi * 16 + lo) as u8);
            idx += 3;
        } else {
            out.push(bytes[idx]);
            idx += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn magpie_url_parts(url: &url::Url) -> bool {
    let origin = url.origin().ascii_serialization();
    (origin == MAGPIE_ORIGIN
        && (url.path().starts_with("/api/plugins/")
            || url.path().starts_with("/downloads/plugins/")
            || bun_path(url)
            || url.path().starts_with("/plugin-assets/")))
        || (origin == MAGPIE_CDN_ORIGIN
            && (url.path().starts_with("/agent2api/feeds/community/")
                || url.path().starts_with("/agent2api/feeds/plugins/")
                || url.path().starts_with("/agent2api/plugins/")
                || url.path().starts_with("/agent2api/community-icons/")))
}

/// 判断是否为 Agent2API 提供的 Magpie 插件目录或资源地址。
pub fn magpie_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|url| {
        magpie_url_parts(&url)
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    })
}

/// 判断是否为可交给 Magpie 插件安装流程的下载地址。
pub fn magpie_download_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|url| {
        magpie_url(value)
            && ((url.origin().ascii_serialization() == MAGPIE_ORIGIN
                && (url.path().starts_with("/api/plugins/") || url.path().starts_with("/downloads/plugins/")))
                || (url.origin().ascii_serialization() == MAGPIE_CDN_ORIGIN
                    && url.path().starts_with("/agent2api/plugins/")))
    })
}

fn bun_path(url: &url::Url) -> bool {
    let Some((version, asset)) = url.path().strip_prefix("/downloads/runtimes/bun/").and_then(|path| path.split_once('/')) else { return false; };
    url.query().is_none() && !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
        && asset.starts_with("bun-") && asset.ends_with(".zip")
        && asset.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.'))
}

pub fn bun_download_url(value: &str) -> bool {
    magpie_url(value) && url::Url::parse(value).is_ok_and(|url| url.origin().ascii_serialization() == MAGPIE_ORIGIN && bun_path(&url))
}

pub fn trusted_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        let github_cdn = origin == GITHUB_ASSETS_ORIGIN || origin == GITHUB_OBJECTS_ORIGIN;
        let allowed_origin = origin == ORIGIN
            || (origin == CDN_ORIGIN && (url.path().starts_with("/huzfapi/") || url.path().starts_with("/advertisements/")))
            || (origin == MAGPIE_CDN_ORIGIN && url.path().starts_with("/advertisements/"))
            || magpie_url_parts(&url)
            || (origin == GITHUB_ORIGIN && url.path().starts_with(&format!("/{RELEASES_REPO}/")))
            || (origin == GITHUB_API_ORIGIN && url.path().starts_with(&format!("/repos/{RELEASES_REPO}/")))
            || (origin == GITHUB_RAW_ORIGIN && url.path().starts_with(&format!("/{RELEASES_REPO}/")))
            || github_cdn;
        allowed_origin
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    })
}

pub fn api_url(value: &str) -> bool {
    trusted_url(value) && url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        if origin == ORIGIN {
            url.path().starts_with("/api/updates/")
                || url.path().starts_with("/api/plugins/")
                || url.path().starts_with("/api/providers/")
        } else if origin == CDN_ORIGIN {
            url.path().starts_with("/huzfapi/feeds/") && url.query().is_none()
        } else if origin == GITHUB_API_ORIGIN {
            url.path().starts_with(&format!("/repos/{RELEASES_REPO}/releases"))
        } else if origin == GITHUB_RAW_ORIGIN {
            // systemd 升级校验禁用重定向，用 ?fallback=1 在同一地址上做第二次尝试。
            url.path() == format!("/{RELEASES_REPO}/main/updates/app.json")
                && (url.query().is_none() || url.query() == Some("fallback=1"))
        } else if origin == GITHUB_ORIGIN {
            url.path() == format!("/{RELEASES_REPO}/raw/main/updates/app.json") && url.query().is_none()
        } else if origin == MAGPIE_ORIGIN {
            url.path().starts_with("/api/plugins/")
        } else if origin == MAGPIE_CDN_ORIGIN {
            (url.path().starts_with("/agent2api/feeds/community/")
                || url.path().starts_with("/agent2api/feeds/plugins/"))
                && url.query().is_none()
        } else {
            false
        }
    })
}

pub fn download_url(value: &str) -> bool {
    trusted_url(value) && url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        let github_cdn = origin == GITHUB_ASSETS_ORIGIN || origin == GITHUB_OBJECTS_ORIGIN;
        let valid_path = if origin == ORIGIN {
            url.path().starts_with("/downloads/")
        } else if origin == CDN_ORIGIN {
            url.path().starts_with("/huzfapi/installers/") || url.path().starts_with("/huzfapi/plugins/")
        } else if origin == GITHUB_ORIGIN {
            url.path().starts_with(&format!("/{RELEASES_REPO}/releases/download/"))
        } else if origin == MAGPIE_ORIGIN {
            url.path().starts_with("/downloads/plugins/")
                || url.path().starts_with("/api/plugins/")
        } else if origin == MAGPIE_CDN_ORIGIN {
            url.path().starts_with("/agent2api/plugins/")
        } else {
            github_cdn
        };
        valid_path && (url.query().is_none() || github_cdn)
    })
}

pub fn plugin_download_url(value: &str) -> bool {
    trusted_url(value) && url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        let valid_path = (origin == ORIGIN && url.path().starts_with("/downloads/plugins/"))
            || (origin == CDN_ORIGIN && url.path().starts_with("/huzfapi/plugins/"))
            || (origin == MAGPIE_ORIGIN
                && (url.path().starts_with("/downloads/plugins/") || url.path().starts_with("/api/plugins/")))
            || (origin == MAGPIE_CDN_ORIGIN && url.path().starts_with("/agent2api/plugins/"));
        valid_path && url.query().is_none()
    })
}

pub fn community_wasm_download_url(value: &str) -> bool {
    trusted_url(value) && url::Url::parse(value).is_ok_and(|url| {
        (url.origin().ascii_serialization() == ORIGIN || url.origin().ascii_serialization() == MAGPIE_ORIGIN)
            && url.path() == "/api/plugins/community-wasm/download"
    })
}

pub fn community_plugins_download_url(value: &str) -> bool {
    trusted_url(value) && url::Url::parse(value).is_ok_and(|url| {
        (url.origin().ascii_serialization() == ORIGIN || url.origin().ascii_serialization() == MAGPIE_ORIGIN)
            && matches!(
                url.path(),
                "/api/plugins/community-plugins/download" | "/api/plugins/community-wasm/download"
            )
    })
}

pub fn release_page(value: &str) -> String {
    let allowed = url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        let trusted = (origin == GITHUB_ORIGIN
            && url.path().starts_with(&format!("/{RELEASES_REPO}/releases/")))
            || (origin == ORIGIN && site_configured())
            || (origin == MAGPIE_ORIGIN && url.path().starts_with("/plugins"));
        trusted
            && url.username().is_empty()
            && url.password().is_none()
            && url.fragment().is_none()
    });
    if allowed { value.to_string() }
    else { format!("{GITHUB_ORIGIN}/{RELEASES_REPO}/releases") }
}

pub fn plugin_url(value: &str, id: &str, tag: &str, name: &str) -> bool {
    if !download_url(value) || id.is_empty() || name.is_empty() { return false; }
    let Ok(url) = url::Url::parse(value) else { return false; };
    if url.origin().ascii_serialization() == CDN_ORIGIN {
        let Some(parts) = decoded_segments(&url) else { return false; };
        return matches!(
            parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice(),
            ["huzfapi", "plugins", pid, ptag, hash, pname]
                if *pid == id && *ptag == tag && is_sha256_hex(hash) && *pname == name
        );
    }
    if url.origin().ascii_serialization() == MAGPIE_CDN_ORIGIN {
        let Some(parts) = decoded_segments(&url) else { return false; };
        return matches!(
            parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice(),
            ["agent2api", "plugins", pid, ptag, hash, pname]
                if *pid == id && *ptag == tag && is_sha256_hex(hash) && *pname == name
        );
    }
    if url.origin().ascii_serialization() == MAGPIE_ORIGIN {
        let component = |text: &str| url::form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>();
        return url.path() == format!("/downloads/plugins/{}/{}/{}", component(id), component(tag), component(name));
    }
    let component = |text: &str| url::form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>();
    url.path() == format!("/downloads/plugins/{}/{}/{}", component(id), component(tag), component(name))
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstallerTarget {
    pub repository: String,
    pub tag: String,
    pub name: String,
    pub cdn_sha256: Option<String>,
}

fn valid_repo_part(part: &str) -> bool {
    !part.is_empty()
        && part != "."
        && part != ".."
        && part.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn valid_path_component(part: &str) -> bool {
    !part.is_empty() && part != "." && part != ".." && !part.contains('/') && !part.contains('\\')
}

pub fn parse_installer_url(value: &str) -> Option<InstallerTarget> {
    if !download_url(value) {
        return None;
    }
    let url = url::Url::parse(value).ok()?;
    let origin = url.origin().ascii_serialization();
    let parts = decoded_segments(&url)?;
    let (owner, repo, tag, name, cdn_sha256) = if origin == CDN_ORIGIN {
        match parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            ["huzfapi", "installers", owner, repo, ptag, hash, pname] if is_sha256_hex(hash) => {
                (*owner, *repo, *ptag, *pname, Some(hash.to_ascii_lowercase()))
            }
            _ => return None,
        }
    } else if origin == ORIGIN {
        match parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            ["downloads", owner, repo, ptag, pname] => (*owner, *repo, *ptag, *pname, None),
            _ => return None,
        }
    } else if origin == GITHUB_ORIGIN {
        let (owner, repo) = RELEASES_REPO.split_once('/').unwrap_or(("", ""));
        match parts.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
            [o, r, "releases", "download", ptag, pname] if *o == owner && *r == repo => {
                (*o, *r, *ptag, *pname, None)
            }
            _ => return None,
        }
    } else {
        return None;
    };
    if !valid_repo_part(owner) || !valid_repo_part(repo)
        || !valid_path_component(tag) || !valid_path_component(name)
    {
        return None;
    }
    Some(InstallerTarget {
        repository: format!("{owner}/{repo}"),
        tag: tag.to_string(),
        name: name.to_string(),
        cdn_sha256,
    })
}

pub fn release_tag_api_url(repository: &str, tag: &str) -> String {
    let encoded_tag: String = url::form_urlencoded::byte_serialize(tag.as_bytes()).collect();
    format!("{API_BASE}/repos/{repository}/releases/tags/{encoded_tag}")
}

pub fn installer_url(value: &str, repository: &str, tag: &str, name: &str) -> bool {
    parse_installer_url(value).is_some_and(|target| {
        target.repository == repository && target.tag == tag && target.name == name
    })
}

fn community_download_redirect_url(value: &str) -> bool {
    community_plugins_download_url(value) || plugin_download_url(value)
}

/// 每次跳转均检查官网与资源类型，避免由可信入口跳到外部下载站。
pub async fn request(
    value: &str,
    headers: &[(String, String)],
    timeout_ms: Option<u64>,
) -> Result<reqwest::Response, UpdateError> {
    if url::Url::parse(value).is_ok_and(|url| unavailable_site(&url)) {
        return Err(UpdateError::new("Huzfapi 尚未配置独立站或 CDN，请使用本地资源或自定义插件源"));
    }
    if !trusted_url(value) { return Err(UpdateError::new("更新只允许访问 Huzfapi 官网或 GitHub Releases")); }
    let download = download_url(value) || bun_download_url(value) || community_plugins_download_url(value);
    let valid: fn(&str) -> bool = if community_plugins_download_url(value) { community_download_redirect_url }
        else if api_url(value) { api_url }
        else if bun_download_url(value) { bun_download_url }
        else if magpie_download_url(value) { magpie_download_url }
        else if plugin_download_url(value) { plugin_download_url }
        else if download_url(value) { download_url }
        else { trusted_url };
    let mut last_error = "无法连接官网更新服务".to_string();
    for (_, target) in client::resolve_egress_candidates().map_err(UpdateError::new)? {
        let http = egress::resolved_client(target.proxy(), target.system_proxy(), "", &[]).map_err(UpdateError::new)?;
        let attempt = async {
            let mut target = url::Url::parse(value).map_err(|_| UpdateError::new("官网更新地址无效"))?;
            for _ in 0..10 {
                if unavailable_site(&target) {
                    return Err(UpdateError::new("更新重定向到了未配置的站点"));
                }
                let mut builder = http.get(target.clone())
                    .header(reqwest::header::USER_AGENT, super::USER_AGENT);
                if download { builder = builder.header(reqwest::header::ACCEPT_ENCODING, "identity"); }
                if let Some(ms) = timeout_ms { builder = builder.timeout(Duration::from_millis(ms)); }
                for (name, value) in headers {
                    if !name.eq_ignore_ascii_case("authorization") {
                        builder = builder.header(name.as_str(), value.as_str());
                    }
                }
                let response = tokio::time::timeout(Duration::from_secs(12), builder.send()).await
                    .map_err(|_| UpdateError::new("连接官网更新服务超时"))?
                    .map_err(|error| UpdateError::new(format!("无法连接官网更新服务：{}", egress::describe_error_detail(&error))))?;
                if !response.status().is_redirection() { return Ok(response); }
                let location = response.headers().get(reqwest::header::LOCATION).and_then(|value| value.to_str().ok())
                    .ok_or_else(|| UpdateError::new("官网更新跳转缺少地址"))?;
                let next = target.join(location).map_err(|_| UpdateError::new("官网更新跳转地址无效"))?;
                if !valid(next.as_str()) { return Err(UpdateError::new("官网更新请求跳转到未允许的地址")); }
                target = next;
            }
            Err(UpdateError::new("官网更新跳转次数过多"))
        };
        let result = tokio::time::timeout(Duration::from_millis(timeout_ms.unwrap_or(120_000)), attempt).await
            .unwrap_or_else(|_| Err(UpdateError::new("连接官网更新服务超时")));
        match result {
            Ok(response) if !response.status().is_server_error() => return Ok(response),
            Ok(response) => last_error = format!("官网更新服务返回 HTTP {}", response.status().as_u16()),
            Err(error) => last_error = error.message,
        }
    }
    Err(UpdateError::new(last_error))
}

pub async fn fetch_bytes(value: &str, limit: usize) -> Result<Vec<u8>, UpdateError> {
    if !trusted_url(value) || !url::Url::parse(value).is_ok_and(|url| {
        let origin = url.origin().ascii_serialization();
        if origin == ORIGIN {
            url.path().starts_with("/plugin-assets/") || url.path().starts_with("/api/media/")
        } else if origin == CDN_ORIGIN {
            (url.path().starts_with("/advertisements/") || url.path().starts_with("/huzfapi/community-icons/"))
                && url.query().is_none()
        } else if origin == MAGPIE_ORIGIN {
            url.path().starts_with("/plugin-assets/") && url.query().is_none()
        } else if origin == MAGPIE_CDN_ORIGIN {
            (url.path().starts_with("/agent2api/community-icons/")
                || url.path().starts_with("/advertisements/"))
                && url.query().is_none()
        } else {
            false
        }
    }) { return Err(UpdateError::new("官网插件图标地址无效")); }
    let response = request(value, &[], Some(8_000)).await?;
    if !response.status().is_success() { return Err(UpdateError::new("官网插件图标不可用")); }
    read_bytes(response, limit, 8_000).await
}

async fn read_bytes(mut response: reqwest::Response, limit: usize, timeout_ms: u64) -> Result<Vec<u8>, UpdateError> {
    tokio::time::timeout(Duration::from_millis(timeout_ms), async {
        if response.content_length().is_some_and(|size| size > limit as u64) {
            return Err(UpdateError::new("官网更新信息过大"));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| UpdateError::new("读取官网更新信息失败"))? {
            if bytes.len().saturating_add(chunk.len()) > limit { return Err(UpdateError::new("官网更新信息过大")); }
            bytes.extend_from_slice(&chunk);
        }
        Ok(bytes)
    }).await.map_err(|_| UpdateError::new("读取官网更新信息超时"))?
}

pub async fn fetch_json_limit(value: &str, timeout_ms: u64, limit: usize) -> Result<JsonResponse, UpdateError> {
    if !api_url(value) { return Err(UpdateError::new("官网更新地址无效")); }
    let headers = vec![("Accept".to_string(), "application/json".to_string())];
    let response = request(value, &headers, Some(timeout_ms)).await?;
    let status = response.status();
    if !status.is_success() { return Ok(JsonResponse { status, value: Value::Null }); }
    // GitHub raw 把 app.json 当 text/plain 发，API 可能回 application/vnd.github+json；
    // 两种都按 JSON 解析，真正的格式校验交给下面的 serde_json::from_slice。
    if !response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json")
            || value.starts_with("application/vnd.github+json")
            || value.starts_with("text/plain")) {
        return Err(UpdateError::new("官网更新信息不是 JSON"));
    }
    let bytes = read_bytes(response, limit, timeout_ms).await?;
    let value = serde_json::from_slice(&bytes).map_err(|_| UpdateError::new("官网更新信息格式无效"))?;
    Ok(JsonResponse { value, status })
}

pub async fn fetch_json(value: &str, timeout_ms: u64) -> Result<JsonResponse, UpdateError> {
    fetch_json_limit(value, timeout_ms, 4 * 1024 * 1024).await
}

pub async fn fetch_json_with_fallback(
    primary_cdn_url: &str,
    fallback_api_url: &str,
    timeout_ms: u64,
) -> Result<JsonResponse, UpdateError> {
    if let Ok(response) = fetch_json(primary_cdn_url, timeout_ms).await {
        if response.status.is_success() {
            return Ok(response);
        }
    }
    fetch_json(fallback_api_url, timeout_ms).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_updates_work_without_a_separate_distribution_site() {
        assert!(api_url(CDN_APP_INDEX_URL));
        assert!(api_url(CDN_RELEASES_URL));
        let asset = format!("{GITHUB_ORIGIN}/{RELEASES_REPO}/releases/download/v1.0.0/Huzfapi.apk");
        assert!(download_url(&asset));
        assert!(!unavailable_site(&url::Url::parse(&asset).unwrap()));
        assert!(!download_url("https://github.com/other/project/releases/download/v1.0.0/Huzfapi.apk"));
        assert!(api_url(&format!("{PLUGIN_BASE}/index.json")));
    }

    #[test]
    fn agent2api_provider_catalog_and_assets_are_allowed() {
        assert!(api_url(CDN_PLUGIN_CATALOG_URL));
        assert!(api_url(CDN_COMMUNITY_WASM_CATALOG_URL));
        assert!(api_url(CDN_COMMUNITY_PLUGINS_CATALOG_URL));
        assert!(api_url(API_COMMUNITY_WASM_CATALOG_URL));
        assert!(api_url(API_COMMUNITY_PLUGINS_CATALOG_URL));
        assert!(download_url(
            "https://agent2api.dev/downloads/plugins/agent2api-wasm-commandcode/wasm-commandcode-v0.1.3/agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip"
        ));
        assert!(plugin_url(
            "https://agent2api.dev/downloads/plugins/agent2api-wasm-commandcode/wasm-commandcode-v0.1.3/agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip",
            "agent2api-wasm-commandcode",
            "wasm-commandcode-v0.1.3",
            "agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip",
        ));
        assert!(community_plugins_download_url(
            "https://agent2api.dev/api/plugins/community-plugins/download?repo=owner%2Frepo&tag=v1&asset=demo.zip"
        ));
        assert!(trusted_url("https://agent2api.dev/plugin-assets/demo.png"));
        assert!(magpie_download_url(
            "https://agent2api.dev/downloads/plugins/demo/v1/demo-wasm32-unknown-unknown.zip"
        ));
        assert!(bun_download_url(
            "https://agent2api.dev/downloads/runtimes/bun/1.4.2/bun-linux-x64-baseline.zip"
        ));
        assert!(!bun_download_url("https://agent2api.dev/downloads/plugins/demo/bun-linux.zip"));
        assert!(!bun_download_url("https://agent2api.dev/downloads/runtimes/bun/1.4.2/sub/bun-linux.zip"));
        assert!(magpie_download_url(
            "https://agent2api.dev/api/plugins/community-plugins/download?repo=owner%2Frepo&tag=v1&asset=demo.zip"
        ));
        assert!(trusted_url(
            "https://cdn.agent2api.dev/agent2api/community-icons/demo.png"
        ));
        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let cdn_plugin = format!(
            "https://cdn.agent2api.dev/agent2api/plugins/agent2api-wasm-commandcode/wasm-commandcode-v0.1.3/{hash}/agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip"
        );
        assert!(download_url(&cdn_plugin));
        assert!(plugin_download_url(&cdn_plugin));
        assert!(super::super::assert_downloadable(&cdn_plugin).is_ok());
        assert!(plugin_url(
            &cdn_plugin,
            "agent2api-wasm-commandcode",
            "wasm-commandcode-v0.1.3",
            "agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip",
        ));
        assert!(!plugin_url(
            &cdn_plugin,
            "agent2api-wasm-other",
            "wasm-commandcode-v0.1.3",
            "agent2api-wasm-commandcode-0.1.3-wasm32-unknown-unknown.zip",
        ));
        assert!(community_download_redirect_url(&cdn_plugin));
        assert!(community_download_redirect_url(
            "https://agent2api.dev/api/plugins/community-plugins/download?repo=owner%2Frepo&tag=v1&asset=demo.zip"
        ));
        assert!(!community_download_redirect_url("https://example.com/demo.zip"));
        assert!(trusted_url("https://cdn.agent2api.dev/advertisements/banner.png"));
        assert!(!download_url("https://cdn.agent2api.dev/advertisements/banner.png"));
    }

    #[test]
    fn plugin_download_url_matches_official_and_cdn_plugin_paths_only() {
        assert!(plugin_download_url(
            "https://cdn.huzfapi.invalid/huzfapi/plugins/huzfapi-task-newapi-login-checkin/task-newapi-login-checkin-v1.0.0-beta.1/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef/huzfapi-task-newapi-login-checkin-1.0.0-beta.1-task-script.zip"
        ));
        assert!(plugin_download_url(
            "https://huzfapi.invalid/downloads/plugins/huzfapi-task-newapi-login-checkin/task-newapi-login-checkin-v1.0.0-beta.1/huzfapi-task-newapi-login-checkin-1.0.0-beta.1-task-script.zip"
        ));
        assert!(!plugin_download_url(
            "https://cdn.huzfapi.invalid/huzfapi/installers/aimod-cc/Huzfapi/v3.6.0/abc/app.dmg"
        ));
        assert!(!plugin_download_url(
            "https://huzfapi.invalid/plugin-assets/demo.png"
        ));
        assert!(!plugin_download_url(
            "https://cdn.huzfapi.invalid/advertisements/banner.png"
        ));
        assert!(!plugin_download_url(
            "https://huzfapi.invalid/downloads/plugins/demo/v1/demo.zip?foo=1"
        ));
        assert!(!plugin_download_url(
            "https://example.com/downloads/plugins/demo/v1/demo.zip"
        ));
    }

    #[test]
    fn magpie_catalog_uses_agent2api_without_enabling_huzfapi_site() {
        assert!(magpie_url(MAGPIE_CATALOG_URL));
        assert!(api_url(MAGPIE_CATALOG_URL));
        assert!(api_url(MAGPIE_LEGACY_CATALOG_URL));
        assert!(magpie_download_url(
            "https://cdn.agent2api.dev/agent2api/plugins/demo/v1/demo.tgz"
        ));
        assert!(!magpie_url("https://agent2api.dev/api/updates/app.json"));
        assert!(api_url(CDN_PLUGIN_CATALOG_URL));
        assert!(!unavailable_site(&url::Url::parse(CDN_PLUGIN_CATALOG_URL).unwrap()));
    }

    #[test]
    fn parse_installer_url_supports_cdn_and_website_downloads_uniformly() {
        let hash = "b3992422bdf545d629f9cb43ea943b605f87eb12e0185375de946ec58bf5d26f";
        let cdn = format!(
            "https://cdn.huzfapi.invalid/huzfapi/installers/Mr-huzhifei/Huzfapi/v3.6.10/{hash}/Huzfapi_3.6.10_x64-setup.exe"
        );
        let site = "https://huzfapi.invalid/downloads/Mr-huzhifei/Huzfapi/v3.6.10/Huzfapi_3.6.10_x64-setup.exe";

        let cdn_target = parse_installer_url(&cdn).expect("cdn url should parse");
        assert_eq!(cdn_target.repository, "Mr-huzhifei/Huzfapi");
        assert_eq!(cdn_target.tag, "v3.6.10");
        assert_eq!(cdn_target.name, "Huzfapi_3.6.10_x64-setup.exe");
        assert_eq!(cdn_target.cdn_sha256.as_deref(), Some(hash));

        let site_target = parse_installer_url(site).expect("website download url should parse");
        assert_eq!(site_target.repository, cdn_target.repository);
        assert_eq!(site_target.tag, cdn_target.tag);
        assert_eq!(site_target.name, cdn_target.name);
        assert_eq!(site_target.cdn_sha256, None);

        assert!(installer_url(
            "https://huzfapi.invalid/downloads/Mr-huzhifei/Huzfapi/v3.6.10%2Bbuild1/Huzfapi_3.6.10_x64-setup.exe",
            "Mr-huzhifei/Huzfapi",
            "v3.6.10+build1",
            "Huzfapi_3.6.10_x64-setup.exe",
        ));
        assert!(parse_installer_url(
            "https://huzfapi.invalid/downloads/Mr-huzhifei/Huzfapi/v3.6.10/file%2Fevil.exe"
        ).is_none());
        assert!(parse_installer_url(
            "https://huzfapi.invalid/downloads/Mr-huzhifei/Huzfapi/..%2F/file.exe"
        ).is_none());
    }
}
