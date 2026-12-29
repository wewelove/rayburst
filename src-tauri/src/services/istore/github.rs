//! GitHub REST API client for iStore.
//!
//! All requests go through `reqwest` on the Rust side; the WebView is never
//! allowed to contact api.github.com directly (CSP `connect-src 'self'`).
//! Supports ETag/If-None-Match conditional requests, rate-limit header
//! parsing, optional authentication, and proxy reuse from AppConfig.
use crate::{error::AppError, services::istore::models::*};
use reqwest::{Client, Proxy, StatusCode, Url};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use std::time::Duration;

const GITHUB_API_BASE: &str = "https://api.github.com";
const REQUEST_TIMEOUT_SECS: u64 = 30;

/// Conditional GET result.
#[derive(Debug, Clone)]
pub struct GitHubResponse<T> {
    pub data: Option<T>,
    pub etag: Option<String>,
    pub not_modified: bool,
}

pub struct GitHubClient {
    client: Client,
    base: Url,
    token: Option<String>,
}

impl GitHubClient {
    pub fn new(token: Option<&str>, proxy: Option<&ProxySettings>) -> Result<Self, AppError> {
        let base =
            Url::parse(GITHUB_API_BASE).map_err(|error| {
                AppError::Upstream(format!("invalid GitHub API base URL: {error}"))
            })?;
        Self::with_base(base, token, proxy)
    }

    pub fn with_base(
        base: Url,
        token: Option<&str>,
        proxy: Option<&ProxySettings>,
    ) -> Result<Self, AppError> {
        let mut builder = Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .user_agent(format!(
                "Rayburst-iStore/{} (+https://github.com/AnInsomniacy/rayburst)",
                env!("CARGO_PKG_VERSION")
            ));
        if let Some(proxy) = proxy.filter(|p| !is_direct(&p.mode)) {
            if let Some(server) = &proxy.server {
                let proxy_url = normalize_proxy_url(server);
                let proxy = Proxy::all(&proxy_url)
                    .map_err(|error| AppError::Upstream(format!("invalid proxy URL: {error}")))?;
                builder = builder.proxy(proxy);
            }
        }
        Ok(Self {
            client: builder.build().map_err(|error| {
                AppError::Upstream(format!("failed to build HTTP client: {error}"))
            })?,
            base,
            token: token.map(|t| t.to_string()),
        })
    }

    fn url(&self, path: &str) -> Result<Url, AppError> {
        self.base
            .join(path)
            .map_err(|error| AppError::Upstream(format!("invalid GitHub API path {path}: {error}")))
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        etag: Option<&str>,
    ) -> Result<GitHubResponse<T>, AppError> {
        let url = self.url(path)?;
        let mut request = self.client.get(url);
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        if let Some(etag) = etag.filter(|e| !e.is_empty()) {
            request = request.header(reqwest::header::IF_NONE_MATCH, etag);
        }
        let response = request
            .send()
            .await
            .map_err(|error| AppError::Upstream(format!("GitHub request failed: {error}")))?;

        let status = response.status();
        let etag_header = response
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|value| value.to_str().ok().map(String::from));
        let body_text = response.text().await.unwrap_or_default();

        match status {
            StatusCode::NOT_MODIFIED => Ok(GitHubResponse {
                data: None,
                etag: etag_header,
                not_modified: true,
            }),
            StatusCode::OK => {
                let data = serde_json::from_str(&body_text)
                    .map_err(|error| AppError::Upstream(format!("unexpected GitHub response: {error}")))?;
                Ok(GitHubResponse {
                    data: Some(data),
                    etag: etag_header,
                    not_modified: false,
                })
            }
            StatusCode::NOT_FOUND => Err(AppError::NotFound(format!(
                "GitHub resource not found: {path}"
            ))),
            StatusCode::UNAUTHORIZED => Err(AppError::InvalidInput(
                "GitHub token is invalid or missing".into(),
            )),
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS => {
                let message = extract_github_message(&body_text).unwrap_or_default();

                Err(AppError::Upstream(format!(
                    "GitHub API rejected the request: {message}"
                )))
            }
            s if s.is_client_error() => Err(AppError::InvalidInput(format!(
                "GitHub request failed ({status})"
            ))),
            _ => Err(AppError::Upstream(format!(
                "GitHub API error ({status:?})"
            ))),
        }
    }

    pub async fn search_repositories(
        &self,
        q: &str,
        page: u32,
        per_page: u32,
        etag: Option<&str>,
    ) -> Result<GitHubResponse<GitHubSearchRepositoriesResponse>, AppError> {
        if q.trim().is_empty() {
            return Err(AppError::InvalidInput("search query is required".into()));
        }
        if page < 1 {
            return Err(AppError::InvalidInput("page must start at 1".into()));
        }
        let per_page = per_page.clamp(1, 100);
        let mut url = self.url("search/repositories")?;
        url.query_pairs_mut()
            .append_pair("q", q.trim())
            .append_pair("page", &page.to_string())
            .append_pair("per_page", &per_page.to_string());
        self.get(&url.to_string(), etag).await
    }

    pub async fn get_repository(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<GitHubResponse<GitHubRepository>, AppError> {
        self.get(&format!("repos/{owner}/{repo}"), None).await
    }

    pub async fn list_releases(
        &self,
        owner: &str,
        repo: &str,
        page: u32,
        per_page: u32,
        etag: Option<&str>,
    ) -> Result<GitHubResponse<Vec<GitHubRelease>>, AppError> {
        if page < 1 {
            return Err(AppError::InvalidInput("page must start at 1".into()));
        }
        let per_page = per_page.clamp(1, 100);
        let path = format!(
            "repos/{owner}/{repo}/releases?page={page}&per_page={per_page}"
        );
        self.get(&path, etag).await
    }

    pub async fn get_release(
        &self,
        owner: &str,
        repo: &str,
        tag: &str,
    ) -> Result<GitHubResponse<GitHubRelease>, AppError> {
        self.get(&format!("repos/{owner}/{repo}/releases/tags/{tag}"), None).await
    }
}

fn is_direct(mode: &Option<String>) -> bool {
    mode.as_deref() == Some("direct")
}

/// Normalizes a proxy server value that may or may not carry a scheme.
/// reqwest `CONNECT`-based proxies need an explicit scheme; http is used by
/// default and works for both http and https targets via tunneling.
fn normalize_proxy_url(server: &str) -> String {
    if server.contains("://") {
        server.to_string()
    } else {
        format!("http://{server}")
    }
}

fn extract_github_message(body: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct GitHubErrorBody {
        message: Option<String>,
    }
    serde_json::from_str::<GitHubErrorBody>(body)
        .ok()
        .and_then(|parsed| parsed.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_mode_skips_proxy() {
        assert!(is_direct(&Some("direct".into())));
        assert!(!is_direct(&Some("manual".into())));
        assert!(!is_direct(&None));
    }

    #[test]
    fn proxy_url_normalization_adds_scheme() {
        assert_eq!(normalize_proxy_url("127.0.0.1:7890"), "http://127.0.0.1:7890");
        assert_eq!(
            normalize_proxy_url("http://127.0.0.1:7890"),
            "http://127.0.0.1:7890"
        );
    }

    #[test]
    fn extract_github_message_parses_error_body() {
        assert_eq!(
            extract_github_message(r#"{"message":"Not Found","documentation_url":"x"}"#),
            Some("Not Found".into())
        );
        assert_eq!(extract_github_message("not json at all"), None);
    }
}
