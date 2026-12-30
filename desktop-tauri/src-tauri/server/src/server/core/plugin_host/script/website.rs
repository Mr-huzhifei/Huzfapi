use crate::server::core::update::website as official;

pub(super) const CATALOG: &str = official::MAGPIE_CATALOG_URL;
pub(super) const LEGACY_CATALOG: &str = official::MAGPIE_LEGACY_CATALOG_URL;
pub(super) const REGISTRY: &str = official::MAGPIE_REGISTRY_URL;
pub(super) const LEGACY_REGISTRY: &str = official::MAGPIE_LEGACY_REGISTRY_URL;
pub(super) const DISTRIBUTION: &str = official::MAGPIE_DISTRIBUTION_URL;
pub(super) const LEGACY_DISTRIBUTION: &str = official::MAGPIE_LEGACY_DISTRIBUTION_URL;
const BASE: &str = official::MAGPIE_PLUGIN_BASE;

pub(super) fn bun_url(version: &str, target: &str) -> String {
    format!("{}/downloads/runtimes/bun/{version}/{target}.zip", official::MAGPIE_ORIGIN)
}

pub(super) async fn bun_range(url: &str, start: usize, end: usize) -> Result<reqwest::Response, String> {
    if !official::bun_download_url(url) {
        return Err("托管 Bun 运行时下载地址无效".into());
    }
    let headers = [
        ("User-Agent".into(), "Huzfapi-CommunityPlugins/1".into()),
        ("Range".into(), format!("bytes={start}-{end}")),
    ];
    official::request(url, &headers, None).await.map_err(|error| error.message)
}

pub(super) fn url(kind: &str, parameters: &[(&str, &str)]) -> Result<String, String> {
    let mut url = url::Url::parse(&format!("{BASE}/{kind}")).map_err(|_| "官网插件地址无效")?;
    url.query_pairs_mut().extend_pairs(parameters.iter().copied());
    Ok(url.to_string())
}

fn convert(value: &str) -> Result<String, String> {
    let original = url::Url::parse(value).map_err(|_| "插件来源地址无效")?;
    if official::magpie_url(value) && (original.path().starts_with("/api/plugins/community/")
        || original.path().starts_with("/agent2api/feeds/community/")
        || official::magpie_download_url(value)) { return Ok(value.to_string()); }
    let parts: Vec<_> = original.path_segments().ok_or("插件来源缺少路径")?.collect();
    let decode = |value: &str| url::form_urlencoded::parse(format!("value={value}").as_bytes()).next().map(|(_, value)| value.into_owned()).unwrap_or_default();
    match original.host_str().unwrap_or("") {
        "raw.githubusercontent.com" => {
            if let ["magpie-community", "plugins", "main", "registry.json"] = parts.as_slice() { return url("registry", &[]); }
            if let ["magpie-community", "plugins", "dist", "index.json"] = parts.as_slice() { return url("distribution", &[]); }
            if let ["magpie-community", "plugins", "dist", "tgz", file] = parts.as_slice() {
                return url("magpie-file", &[("file", &format!("tgz/{file}"))]);
            }
            let [owner, repo, reference, path @ ..] = parts.as_slice() else { return Err("插件仓库文件地址不完整".into()); };
            let repository = format!("{owner}/{repo}");
            url("github-file", &[("repo", &repository), ("ref", &decode(reference)), ("path", &path.join("/"))])
        }
        "api.github.com" => {
            if parts.as_slice() == ["search", "repositories"] {
                let page = original.query_pairs().find(|(key, _)| key == "page").map(|(_, value)| value.into_owned()).unwrap_or_else(|| "1".into());
                return url("github-search", &[("page", &page)]);
            }
            let ["repos", owner, repo, rest @ ..] = parts.as_slice() else { return Err("插件仓库接口无效".into()); };
            let repository = format!("{owner}/{repo}");
            if rest.is_empty() { return url("github-repository", &[("repo", &repository)]); }
            if rest.first() == Some(&"commits") {
                let reference = rest[1..].iter().map(|part| decode(part)).collect::<Vec<_>>().join("/");
                return url("github-commits", &[("repo", &repository), ("ref", &reference)]);
            }
            Err("插件仓库接口不受官网支持".into())
        }
        "codeload.github.com" => {
            let [owner, repo, "tar.gz", commit] = parts.as_slice() else { return Err("插件归档地址无效".into()); };
            url("github-archive", &[("repo", &format!("{owner}/{repo}")), ("commit", commit)])
        }
        "registry.npmjs.org" => {
            if parts.iter().any(|part| *part == "-") {
                let name = if parts.first().is_some_and(|part| part.starts_with('@')) {
                    format!("{}/{}", parts[0], parts.get(1).ok_or("npm 包名无效")?)
                } else { decode(parts.first().ok_or("npm 包名无效")?) };
                let file = parts.last().ok_or("npm 文件名无效")?;
                let base = name.rsplit('/').next().unwrap_or(&name);
                let version = file.strip_prefix(&format!("{base}-")).and_then(|file| file.strip_suffix(".tgz")).ok_or("npm 文件版本无法识别")?;
                return url("npm-file", &[("name", &name), ("version", version)]);
            }
            let (name, version) = if parts.first().is_some_and(|part| part.starts_with('@')) && parts.len() >= 3 {
                (format!("{}/{}", parts[0], parts[1]), decode(parts[2]))
            } else if parts.len() >= 2 { (decode(parts[0]), decode(parts[1])) }
            else { return Err("npm 插件信息地址无效".into()); };
            url("npm", &[("name", &name), ("version", &version)])
        }
        _ => Err("社区插件来源不属于官网受控分发范围".into()),
    }
}

pub(super) async fn request(value: &str, timeout_ms: Option<u64>) -> Result<reqwest::Response, String> {
    request_with_mode(value, timeout_ms, Mode::Normal).await
}

pub(super) async fn request_live(value: &str, timeout_ms: Option<u64>) -> Result<reqwest::Response, String> {
    request_with_mode(value, timeout_ms, Mode::Live).await
}

enum Mode {
    Normal,
    Live,
    Feed,
}

async fn request_with_mode(value: &str, timeout_ms: Option<u64>, mode: Mode) -> Result<reqwest::Response, String> {
    let mut url = convert(value)?;
    if matches!(mode, Mode::Live) {
        if let Ok(mut parsed) = url::Url::parse(&url) {
            if parsed.origin().ascii_serialization() == official::MAGPIE_ORIGIN
                && parsed.path().starts_with("/api/plugins/community/")
            {
                parsed.query_pairs_mut().append_pair("live", "1");
                url = parsed.to_string();
            }
        }
    }
    let mut headers = vec![("User-Agent".to_string(), "Huzfapi-CommunityPlugins/1".to_string())];
    // 仅对目录、注册表和分发索引协商压缩，不改变插件归档的字节和校验方式。
    if matches!(mode, Mode::Feed) {
        headers.push(("Accept-Encoding".into(), "gzip".into()));
    }
    let response = official::request(&url, &headers, timeout_ms).await.map_err(|error| error.message)?;
    if !official::trusted_url(response.url().as_str()) { return Err("官网插件请求跳转到外部地址，已拒绝".into()); }
    Ok(response)
}

fn feed_timeout_ms(value: &str) -> u64 {
    // 分发索引含所有历史版本，远大于目录。共享请求层的 12 秒响应头超时仍生效。
    match value {
        DISTRIBUTION | LEGACY_DISTRIBUTION => 120_000,
        _ => 30_000,
    }
}

fn decompress_feed(bytes: &[u8], limit: usize) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let mut decoded = Vec::new();
    flate2::read::MultiGzDecoder::new(bytes)
        .take((limit as u64).saturating_add(1))
        .read_to_end(&mut decoded)
        .map_err(|_| "插件清单 gzip 解压失败")?;
    if decoded.len() > limit { return Err("官网插件资源过大".into()); }
    Ok(decoded)
}

async fn read_feed(mut response: reqwest::Response, limit: usize) -> Result<Vec<u8>, String> {
    if !response.status().is_success() { return Err(format!("官网插件资源返回 HTTP {}", response.status().as_u16())); }
    if response.content_length().is_some_and(|length| length > limit as u64) { return Err("官网插件资源过大".into()); }
    // 桌面端启用 reqwest 自动解压时，响应头已移除，不能再次解压。
    let gzip = match response.headers().get(reqwest::header::CONTENT_ENCODING) {
        None => false,
        Some(v) if v.as_bytes().eq_ignore_ascii_case(b"identity") => false,
        Some(v) if v.as_bytes().eq_ignore_ascii_case(b"gzip") => true,
        _ => return Err("插件清单使用了不支持的压缩格式".into()),
    };
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "官网插件资源读取中断")? {
        if bytes.len().saturating_add(chunk.len()) > limit { return Err("官网插件资源过大".into()); }
        bytes.extend_from_slice(&chunk);
    }
    if !gzip { return Ok(bytes); }
    tokio::task::spawn_blocking(move || decompress_feed(&bytes, limit))
        .await.map_err(|_| "插件清单解压任务中断")?
}

async fn fetch_feed(value: &str, limit: usize) -> Result<Vec<u8>, String> {
    let response = request_with_mode(value, Some(feed_timeout_ms(value)), Mode::Feed).await?;
    read_feed(response, limit).await
}

pub(super) async fn bytes_with_fallback(primary: &str, fallback: &str, limit: usize) -> Result<Vec<u8>, String> {
    match fetch_feed(primary, limit).await {
        Ok(data) => Ok(data),
        Err(_) => fetch_feed(fallback, limit).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn managed_bun_uses_the_runtime_source_not_the_app_update_site() {
        let url = bun_url(super::super::bun::VERSION, "bun-linux-x64-baseline");
        assert!(official::bun_download_url(&url));
        assert!(convert(&url).is_err());
        assert!(official::trusted_url(&url));
        assert!(!official::magpie_download_url(&url));
        assert!(!official::bun_download_url(&url.replace("agent2api.dev", "example.org")));
        assert!(!official::bun_download_url(&format!("{url}?mirror=other")));
    }

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn only_distribution_gets_the_longer_body_timeout() {
        for url in [DISTRIBUTION, LEGACY_DISTRIBUTION] {
            assert_eq!(feed_timeout_ms(url), 120_000);
        }
        for url in [CATALOG, LEGACY_CATALOG, REGISTRY, LEGACY_REGISTRY] {
            assert_eq!(feed_timeout_ms(url), 30_000);
        }
    }

    #[test]
    fn gzip_limit_applies_across_members_and_rejects_truncated_data() {
        let mut encoded = gzip(b"abc");
        encoded.extend(gzip(b"def"));
        assert_eq!(decompress_feed(&encoded, 6).unwrap(), b"abcdef");
        assert!(decompress_feed(&encoded, 5).is_err());
        encoded.pop();
        assert!(decompress_feed(&encoded, 6).is_err());
        assert!(decompress_feed(b"bad gzip", 100).is_err());
    }

    #[tokio::test]
    async fn feed_accepts_plain_or_gzip_and_bounds_both_sizes() {
        let response = |encoding: Option<&str>, body: Vec<u8>| {
            let mut builder = axum::http::Response::builder();
            if let Some(value) = encoding {
                builder = builder.header("content-encoding", value);
            }
            reqwest::Response::from(builder.body(body).unwrap())
        };
        let data = vec![b'x'; 1024];
        for encoding in [None, Some("identity")] {
            let plain = response(encoding, data.clone());
            assert_eq!(read_feed(plain, data.len()).await.unwrap(), data);
        }
        let compressed = || response(Some("GZip"), gzip(&data));
        assert_eq!(read_feed(compressed(), data.len()).await.unwrap(), data);
        assert!(read_feed(compressed(), data.len() - 1).await.is_err());
        assert!(read_feed(response(None, data.clone()), 100).await.is_err());
        assert!(read_feed(response(Some("unknown"), data), 1024).await.is_err());
    }
}
