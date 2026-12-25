use crate::error::AppError;
use crate::services::apphub::models::{
    GitHubAsset, GitHubRelease, GitHubRepository, SearchRepositoriesParams,
    SearchRepositoriesResponse,
};
use log::{debug, info};
use reqwest::{header, Client, StatusCode};
use std::time::Duration;
use url::Url;

/// GitHub REST API 根端点。
const GITHUB_API_BASE: &str = "https://api.github.com";

/// 单次请求超时。
const REQUEST_TIMEOUT_SECS: u64 = 30;

/// GitHub 无 Token 认证时的每小时速率限制（供日志与错误提示参考）。
const UNAUTHENTICATED_RATE_LIMIT_PER_HOUR: u32 = 60;

/// 解析自 GitHub 响应头的速率限制信息。
#[derive(Debug, Clone, Default)]
#[allow(dead_code)]
pub struct RateLimitInfo {
    pub limit: Option<u32>,
    pub remaining: Option<u32>,
    pub reset: Option<u64>,
    pub retry_after_secs: Option<u64>,
}

/// GitHub API 客户端。所有请求均经 Rust 发出，前端 WebView 不直接连 api.github.com。
#[allow(dead_code)]
pub struct GitHubClient {
    client: Client,
    base_url: String,
    token: Option<String>,
    etag: Option<String>,
    proxy_uri: Option<String>,
}

impl GitHubClient {
    /// 创建客户端。
    ///
    /// - `token`: 可选 GitHub 访问令牌，未提供时按未认证配额（60 req/h）工作。
    /// - `proxy_uri`: 可选代理地址，与现有系统代理复用。
    /// - `etag`: 可用于 If-None-Match 条件请求的上一次 ETag。
    pub fn new(
        token: Option<String>,
        proxy_uri: Option<String>,
        etag: Option<String>,
    ) -> Result<Self, AppError> {
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/vnd.github+json"),
        );
        headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static("Rayburst-AppHub/1.0"),
        );
        if let Some(t) = &token {
            let auth_value = format!("Bearer {}", t);
            headers.insert(
                header::AUTHORIZATION,
                header::HeaderValue::from_str(&auth_value)
                    .map_err(|e| AppError::InvalidInput(format!("invalid github token: {e}")))?,
            );
        }

        let mut builder = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(5));

        if let Some(proxy) = &proxy_uri {
            let parsed = Url::parse(proxy)
                .map_err(|e| AppError::InvalidInput(format!("invalid proxy uri: {e}")))?;
            let proxy = reqwest::Proxy::all(parsed)
                .map_err(|e| AppError::InvalidInput(format!("invalid proxy: {e}")))?;
            builder = builder.proxy(proxy);
        }

        let client = builder
            .build()
            .map_err(|e| AppError::Io(format!("failed to build http client: {e}")))?;

        Ok(Self {
            client,
            base_url: GITHUB_API_BASE.to_string(),
            token,
            etag,
            proxy_uri,
        })
    }

    /// 返回当前配置的 ETag（用于外部持久化与复用）。
    pub fn etag(&self) -> Option<String> {
        self.etag.clone()
    }

    /// 更新 ETag（在收到 304 / 200 响应后由调用方持久化）。
    #[allow(dead_code)]
    pub fn set_etag(&mut self, etag: Option<String>) {
        self.etag = etag;
    }

    /// 构建完整 API 路径。
    fn api_url(&self, path: &str) -> Result<Url, AppError> {
        let url = Url::parse(&format!("{}{}", self.base_url, path))
            .map_err(|e| AppError::InvalidInput(format!("invalid api path {path}: {e}")))?;
        Ok(url)
    }

    /// 解析速率限制响应头。
    fn parse_rate_limit(response: &reqwest::Response) -> RateLimitInfo {
        let info = RateLimitInfo {
            limit: response
                .headers()
                .get(header::HeaderName::from_static("x-ratelimit-limit"))
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok()),
            remaining: response
                .headers()
                .get(header::HeaderName::from_static("x-ratelimit-remaining"))
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok()),
            reset: response
                .headers()
                .get(header::HeaderName::from_static("x-ratelimit-reset"))
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok()),
            retry_after_secs: response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse().ok()),
        };
        info
    }

    /// 将 reqwest / HTTP 错误转换为 AppError，并附带速率限制上下文。
    fn to_app_error(&self, status: Option<StatusCode>, rate: &RateLimitInfo) -> AppError {
        match status {
            Some(StatusCode::NOT_FOUND) => {
                AppError::NotFound("github resource not found".to_string())
            }
            Some(StatusCode::FORBIDDEN) | Some(StatusCode::TOO_MANY_REQUESTS) => {
                let reset_msg = rate
                    .reset
                    .map(|r| format!(" reset_at={r}"))
                    .unwrap_or_default();
                let remaining = rate.remaining.unwrap_or(0);
                AppError::Io(format!(
                    "github rate limited or forbidden (remaining={remaining}{reset_msg}); consider adding a GitHub token (unauthenticated limit ~{}/h)",
                    UNAUTHENTICATED_RATE_LIMIT_PER_HOUR
                ))
            }
            Some(StatusCode::UNPROCESSABLE_ENTITY) => {
                AppError::InvalidInput("github request unprocessable entity".to_string())
            }
            Some(s) => AppError::Io(format!("github api error http {s}")),
            None => AppError::Io("github request failed".to_string()),
        }
    }

    /// 带 ETag 条件请求的 GET，返回 (可选反序列化 JSON, ETag, 是否 304 未修改)。
    async fn get_json<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<(Option<T>, Option<String>, bool), AppError> {
        let url = self.api_url(path)?;
        let mut request = self.client.get(url);

        // 查询参数。
        if !query.is_empty() {
            let mut pairs = Vec::new();
            for (k, v) in query {
                pairs.push((k.to_string(), v.clone()));
            }
            request = request.query(&pairs);
        }

        // 条件请求：仅在 ETag 变化时下载全量体。
        if let Some(etag) = &self.etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }

        debug!("github:get {path} etag={:?}", self.etag);
        let response = match request.send().await {
            Ok(response) => response,
            Err(e) => return Err(AppError::Io(format!("github request failed: {e}"))),
        };

        let rate = Self::parse_rate_limit(&response);
        let status = response.status();

        // 304 Not Modified：本地缓存仍然有效。
        if status == StatusCode::NOT_MODIFIED {
            info!("github:get {path} 304 not modified");
            return Ok((None, self.etag.clone(), true));
        }

        if !status.is_success() {
            return Err(self.to_app_error(Some(status), &rate));
        }

        let etag_header = response
            .headers()
            .get(header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(String::from);

        let body: T = response
            .json()
            .await
            .map_err(|e| AppError::Io(format!("failed to parse github response: {e}")))?;

        Ok((Some(body), etag_header, false))
    }

    /// 搜索 GitHub 开源仓库。支持分页与 ETag 缓存。
    pub async fn search_repositories(
        &mut self,
        params: &SearchRepositoriesParams,
    ) -> Result<(SearchRepositoriesResponse, Option<String>, bool), AppError> {
        let mut q = params.query.clone();
        if let Some(license) = &params.license {
            if !license.is_empty() {
                q.push_str(&format!(" license:{}", license));
            }
        }
        if let Some(language) = &params.language {
            if !language.is_empty() {
                q.push_str(&format!(" language:{}", language));
            }
        }
        let mut query = vec![
            ("q", q),
            ("page", params.page.to_string()),
            ("per_page", params.per_page.to_string()),
        ];
        if let Some(sort) = &params.sort {
            query.push(("sort", sort.clone()));
        }
        if let Some(order) = &params.order {
            query.push(("order", order.clone()));
        }
        let (resp, etag, not_modified) = self.get_json("/search/repositories", &query).await?;
        let resp = resp.unwrap_or(SearchRepositoriesResponse {
            total_count: 0,
            incomplete_results: false,
            items: vec![],
        });
        Ok((resp, etag, not_modified))
    }

    /// 获取仓库详情。
    pub async fn get_repository(
        &mut self,
        owner: &str,
        repo: &str,
    ) -> Result<(GitHubRepository, Option<String>, bool), AppError> {
        let path = format!("/repos/{owner}/{repo}");
        let (resp, etag, not_modified) = self.get_json(&path, &[]).await?;
        let resp = resp.ok_or_else(|| AppError::NotFound("repository not found".to_string()))?;
        Ok((resp, etag, not_modified))
    }

    /// 列出仓库的所有 Release（含预发布与草稿）。
    pub async fn get_releases(
        &mut self,
        owner: &str,
        repo: &str,
    ) -> Result<(Vec<GitHubRelease>, Option<String>, bool), AppError> {
        let path = format!("/repos/{owner}/{repo}/releases");
        let (resp, etag, not_modified) = self.get_json::<Vec<GitHubRelease>>(&path, &[]).await?;
        match resp {
            Some(items) => Ok((items, etag, not_modified)),
            None => Ok((Vec::new(), etag, not_modified)),
        }
    }

    /// 获取单个 Release 的资产列表。
    pub async fn get_release_assets(
        &mut self,
        release_id: u64,
    ) -> Result<(Vec<GitHubAsset>, Option<String>, bool), AppError> {
        let path = format!("/releases/{release_id}/assets");
        let (resp, etag, not_modified) = self.get_json::<Vec<GitHubAsset>>(&path, &[]).await?;
        match resp {
            Some(items) => Ok((items, etag, not_modified)),
            None => Ok((Vec::new(), etag, not_modified)),
        }
    }
}

/// 针对搜索接口的分页迭代辅助：根据 total_count 计算可请求的最大页数（GitHub 最多 1000 条）。
#[allow(dead_code)]
pub fn max_search_pages(total_count: i32, per_page: u32) -> u32 {
    let capped = total_count.min(1000);
    (capped as u32).div_ceil(per_page)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn max_search_pages_caps_at_1000() {
        assert_eq!(max_search_pages(5, 10), 1);
        assert_eq!(max_search_pages(1000, 100), 10);
        assert_eq!(max_search_pages(5000, 100), 10); // github caps search at 1000
        assert_eq!(max_search_pages(0, 10), 0);
    }

    #[test]
    fn rate_limit_defaults_are_none() {
        let info = RateLimitInfo::default();
        assert!(info.limit.is_none());
        assert!(info.remaining.is_none());
        assert!(info.reset.is_none());
        assert!(info.retry_after_secs.is_none());
    }
}
