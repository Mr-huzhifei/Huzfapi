use futures::StreamExt;
use reqwest::StatusCode;
use sha2::{Digest, Sha256};

use super::super::update::TransferError;

pub(super) enum FetchError {
    NotFound(Option<String>),
    Other(String),
}

const BUN_LIMIT: usize = 200 * 1024 * 1024;
const BUN_PART: usize = 8 * 1024 * 1024;

// 部分出口能迅速返回响应头，但会中断几十 MiB 的整包传输。只对托管 Bun 分段，
// 已完成的段始终保留在内存中，所有段合并并核验内置摘要后才能交给解压器。
pub(super) async fn managed_bun(url: &str, checksum: &str) -> Result<Vec<u8>, String> {
    tokio::time::timeout(std::time::Duration::from_secs(600), async {
        let mut archive = Vec::new();
        let mut total = None;
        loop {
            let start = archive.len();
            let end = (start + BUN_PART).min(total.unwrap_or(BUN_LIMIT)) - 1;
            let mut retries = 0;
            let (part, size) = loop {
                let result = match super::website::bun_range(url, start, end).await {
                    Ok(response) => read_bun_part(response, start, end, total).await,
                    Err(error) => Err(TransferError::Interrupted(error)),
                };
                match result {
                    Ok(part) => break part,
                    Err(error) => error.retry(&mut retries).await?,
                }
            };
            archive.extend_from_slice(&part);
            if archive.len() == size {
                return verify_sha256(archive, checksum);
            }
            total = Some(size);
        }
    }).await.map_err(|_| "下载 Bun 运行时超时".to_string())?
}

async fn read_bun_part(
    response: reqwest::Response, start: usize, end: usize, total: Option<usize>,
) -> Result<(Vec<u8>, usize), TransferError> {
    if !response.status().is_success() {
        let status = response.status();
        return Err(format_http_error(status, read_error_message(response).await).into());
    }
    // 允许不支持 Range 的镜像对首次请求直接返回完整文件。
    if start == 0 && response.status() == StatusCode::OK {
        let bytes = read_at(response, BUN_LIMIT, Some(0)).await?;
        let size = bytes.len();
        return Ok((bytes, size));
    }
    let invalid = "Bun 下载分段与请求不一致，未安装或运行";
    if response.status() != StatusCode::PARTIAL_CONTENT {
        return Err(invalid.into());
    }
    let header = response.headers().get(reqwest::header::CONTENT_RANGE)
        .and_then(|value| value.to_str().ok()).ok_or(invalid)?;
    let size = header.split_once('/').and_then(|(_, n)| n.parse::<usize>().ok())
        .filter(|&n| n > start && n <= BUN_LIMIT && total.is_none_or(|old| old == n))
        .ok_or(invalid)?;
    let last = end.min(size - 1);
    if header != format!("bytes {start}-{last}/{size}") {
        return Err(invalid.into());
    }
    let expected = last - start + 1;
    let bytes = read_at(response, expected, Some(start)).await?;
    if bytes.len() != expected {
        return Err(TransferError::Interrupted("Bun 下载分段不完整，未安装或运行".into()));
    }
    Ok((bytes, size))
}

fn verify_sha256(bytes: Vec<u8>, checksum: &str) -> Result<Vec<u8>, String> {
    if format!("{:x}", Sha256::digest(&bytes)) != checksum {
        return Err("下载文件校验失败，未安装或运行".into());
    }
    Ok(bytes)
}

pub async fn bytes(
    url: &str,
    limit: usize,
    expected_sha256: Option<&str>,
) -> Result<Vec<u8>, String> {
    let response = super::website::request(url, None).await?;
    read(response, limit, expected_sha256).await
}

pub(super) async fn npm_metadata(url: &str) -> Result<Option<Vec<u8>>, String> {
    npm_metadata_with_mode(url, false).await
}

pub(super) async fn npm_metadata_live(url: &str) -> Result<Option<Vec<u8>>, String> {
    npm_metadata_with_mode(url, true).await
}

async fn npm_metadata_with_mode(url: &str, live: bool) -> Result<Option<Vec<u8>>, String> {
    let response = if live {
        super::website::request_live(url, None).await?
    } else {
        super::website::request(url, None).await?
    };
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    read(response, 4 * 1024 * 1024, None).await.map(Some)
}

pub(super) async fn github_bytes(url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let response = super::website::request(url, None).await?;
    read(response, limit, None).await
}

pub(super) async fn github_metadata(url: &str, limit: usize) -> Result<Vec<u8>, FetchError> {
    github_metadata_with_mode(url, limit, false).await
}

pub(super) async fn github_metadata_live(url: &str, limit: usize) -> Result<Vec<u8>, FetchError> {
    github_metadata_with_mode(url, limit, true).await
}

async fn github_metadata_with_mode(url: &str, limit: usize, live: bool) -> Result<Vec<u8>, FetchError> {
    let response = if live {
        super::website::request_live(url, None)
            .await
            .map_err(FetchError::Other)?
    } else {
        super::website::request(url, None)
            .await
            .map_err(FetchError::Other)?
    };
    if response.status() == StatusCode::NOT_FOUND {
        let server_error = read_error_message(response).await;
        return Err(FetchError::NotFound(server_error));
    }
    read(response, limit, None).await.map_err(FetchError::Other)
}

fn extract_error_message(body: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(body).ok()?;
    let text = value.get("error").and_then(|v| v.as_str())?.trim();
    if text.is_empty() || text.chars().count() > 240 {
        return None;
    }
    Some(text.to_string())
}

async fn read_error_message(response: reqwest::Response) -> Option<String> {
    let mut result = Vec::new();
    let mut stream = response.bytes_stream();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    while let Ok(Some(Ok(chunk))) = tokio::time::timeout_at(deadline, stream.next()).await {
        let remain = 4096usize.saturating_sub(result.len());
        if remain == 0 {
            break;
        }
        result.extend_from_slice(&chunk[..chunk.len().min(remain)]);
        if result.len() >= 4096 {
            break;
        }
    }
    extract_error_message(&result)
}

fn format_http_error(status: StatusCode, server_error: Option<String>) -> String {
    if let Some(message) = server_error.filter(|msg| msg != "社区插件资料不存在") {
        return message;
    }
    match status {
        StatusCode::NOT_FOUND => "插件资源不存在或已被移除（HTTP 404）".into(),
        StatusCode::TOO_MANY_REQUESTS => "请求过于频繁，暂时被限流，请稍后重试".into(),
        StatusCode::FORBIDDEN => "没有权限访问该资源或请求被限制（HTTP 403）".into(),
        s if s.is_server_error() => {
            format!("远端服务暂时不可用（HTTP {}），请稍后重试", s.as_u16())
        }
        s => format!("请求失败（HTTP {}）", s.as_u16()),
    }
}

async fn read(
    response: reqwest::Response,
    limit: usize,
    expected_sha256: Option<&str>,
) -> Result<Vec<u8>, String> {
    let bytes = read_at(response, limit, None).await.map_err(TransferError::message)?;
    match expected_sha256 {
        Some(checksum) => verify_sha256(bytes, checksum),
        None => Ok(bytes),
    }
}

async fn read_at(
    response: reqwest::Response, limit: usize, bun_offset: Option<usize>,
) -> Result<Vec<u8>, TransferError> {
    if !response.status().is_success() {
        let status = response.status();
        let server_error = read_error_message(response).await;
        return Err(format_http_error(status, server_error).into());
    }
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Err("下载文件超过允许大小".into());
    }
    let mut result = Vec::new();
    let mut stream = response.bytes_stream();
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(600);
    loop {
        // 仅 Bun 按段重试。保留其他社区下载原有的总超时。
        let timeout = if bun_offset.is_some() {
            deadline.min(tokio::time::Instant::now() + std::time::Duration::from_secs(30))
        } else { deadline };
        let Some(chunk) = tokio::time::timeout_at(timeout, stream.next())
            .await.map_err(|_| TransferError::Interrupted("下载等待超时".into()))?
        else { break };
        let chunk = chunk.map_err(|error| TransferError::Interrupted(format!("读取下载内容失败：{error}")))?;
        if result.len().saturating_add(chunk.len()) > limit {
            return Err("下载文件超过允许大小".into());
        }
        result.extend_from_slice(&chunk);
        super::operations::download_progress(bun_offset.unwrap_or(0) + result.len());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(status: u16, range: Option<&str>, bytes: &[u8]) -> reqwest::Response {
        let mut builder = axum::http::Response::builder().status(status);
        if let Some(range) = range {
            builder = builder.header("content-range", range);
        }
        reqwest::Response::from(builder.body(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn bun_accepts_contiguous_parts_or_an_initial_full_response_and_verifies_the_whole_zip() {
        let (mut first, total) = read_bun_part(
            response(206, Some("bytes 0-2/5"), b"abc"), 0, 2, None,
        ).await.unwrap();
        let (last, size) = read_bun_part(
            response(206, Some("bytes 3-4/5"), b"de"), 3, 5, Some(total),
        ).await.unwrap();
        assert_eq!((total, size), (5, 5));
        first.extend(last);
        let (full, size) = read_bun_part(response(200, None, b"abcde"), 0, 2, None).await.unwrap();
        assert_eq!(size, 5);
        let hash = format!("{:x}", Sha256::digest(&full));
        assert_eq!(verify_sha256(first, &hash).unwrap(), full);
        assert!(verify_sha256(b"abcdX".to_vec(), &hash).is_err());
    }

    #[tokio::test]
    async fn bun_rejects_shifted_truncated_oversized_and_inconsistent_ranges() {
        for invalid in [
            response(206, None, b"de"),
            response(206, Some("bytes 2-3/5"), b"de"),
            response(206, Some("bytes 3-4/5"), b"d"),
            response(206, Some("bytes 3-4/5"), b"def"),
            response(206, Some("bytes 3-4/6"), b"de"),
            response(206, Some("bytes 3-4/*"), b"de"),
            response(200, None, b"abcde"),
            response(416, None, b""),
        ] {
            assert!(read_bun_part(invalid, 3, 4, Some(5)).await.is_err());
        }
        let huge = format!("bytes 0-2/{}", BUN_LIMIT + 1);
        assert!(read_bun_part(response(206, Some(&huge), b"abc"), 0, 2, None).await.is_err());
    }

    #[test]
    fn formats_friendly_http_errors() {
        assert_eq!(
            format_http_error(StatusCode::NOT_FOUND, Some("社区插件资料不存在".into())),
            "插件资源不存在或已被移除（HTTP 404）"
        );
        assert_eq!(
            format_http_error(StatusCode::NOT_FOUND, Some("这个插件仓库已隐藏或不存在".into())),
            "这个插件仓库已隐藏或不存在"
        );
        assert_eq!(
            format_http_error(StatusCode::TOO_MANY_REQUESTS, None),
            "请求过于频繁，暂时被限流，请稍后重试"
        );
        assert_eq!(
            format_http_error(StatusCode::BAD_GATEWAY, None),
            "远端服务暂时不可用（HTTP 502），请稍后重试"
        );
    }

    #[test]
    fn extracts_json_error_field() {
        assert_eq!(
            extract_error_message(r#"{"success":false,"error":"社区插件来源暂时限流，请稍后再试"}"#.as_bytes()),
            Some("社区插件来源暂时限流，请稍后再试".into())
        );
        assert_eq!(extract_error_message(b"not json"), None);
    }
}
