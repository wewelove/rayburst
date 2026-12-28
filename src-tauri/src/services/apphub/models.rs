use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// AppHub 下载/安装/更新/卸载操作的类型。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(dead_code)]
pub enum OperationType {
    Add,
    Download,
    Verify,
    Install,
    Update,
    Uninstall,
}

/// 操作执行状态。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(Default)]
#[allow(dead_code)]
pub enum OperationStatus {
    #[default]
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
    RollingBack,
}

/// 下载任务状态。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(Default)]
pub enum DownloadStatus {
    #[default]
    Pending,
    Downloading,
    Paused,
    Verifying,
    Completed,
    Failed,
    Cancelled,
}

/// 安装类型（首版优先便携格式）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum InstallType {
    PortableZip,
    PortableAppImage,
    Dmg,
    Msi,
    Pkg,
    Deb,
    Rpm,
    Exe,
    Unknown,
}

/// 包格式。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PackageFormat {
    Zip,
    AppImage,
    Dmg,
    Msi,
    Pkg,
    Deb,
    Rpm,
    Exe,
    TarGz,
    Unknown,
}

/// 平台别名规范化后的目标平台。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TargetPlatform {
    Windows,
    MacOS,
    Linux,
    Unknown,
}

/// 架构别名规范化后的目标架构。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TargetArchitecture {
    X64,
    Arm64,
    X86,
    Universal,
    Unknown,
}

/// AppHub 库中应用的显示状态（与操作进度分开建模）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[allow(dead_code)]
pub enum AppLibraryStatus {
    NotInstalled,
    Installed,
    Updatable,
    UnknownVersion,
    InstallFailed,
}

/// GitHub 仓库搜索结果条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRepository {
    pub id: u64,
    pub owner: GitHubOwner,
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<GitHubLicense>,
    pub default_branch: String,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub language: Option<String>,
    pub html_url: String,
    pub updated_at: Option<String>,
    pub has_releases: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubOwner {
    pub login: String,
    pub html_url: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubLicense {
    pub key: Option<String>,
    pub name: Option<String>,
    pub spdx_id: Option<String>,
}

/// GitHub Release。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubRelease {
    pub id: u64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub published_at: Option<String>,
    pub is_prerelease: bool,
    pub is_draft: bool,
    pub html_url: String,
    pub assets: Vec<GitHubAsset>,
    pub tarball_url: Option<String>,
    pub zipball_url: Option<String>,
}

/// GitHub Release 资产。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubAsset {
    pub id: u64,
    pub name: String,
    pub browser_download_url: String,
    pub content_type: Option<String>,
    pub size: u64,
    pub download_count: Option<u32>,
    pub updated_at: Option<String>,
}

/// AppHub 应用记录（来自 apphub_apps）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppHubApp {
    pub id: i64,
    pub github_repo_id: i64,
    pub owner: String,
    pub repo: String,
    pub name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub default_branch: String,
    pub stars: i32,
    pub forks: i32,
    pub language: Option<String>,
    pub is_favorite: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub avatar_url: Option<String>,
}

/// AppHub 发布记录（来自 apphub_releases）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppHubRelease {
    pub id: i64,
    pub app_id: i64,
    pub tag_name: String,
    pub version: Option<String>,
    pub release_name: Option<String>,
    pub release_url: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub is_prerelease: bool,
    pub is_draft: bool,
    pub body: Option<String>,
    pub etag: Option<String>,
    pub fetched_at: Option<DateTime<Utc>>,
}

/// AppHub 资产记录（来自 apphub_assets）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppHubAsset {
    pub id: i64,
    pub release_id: i64,
    pub github_asset_id: i64,
    pub name: String,
    pub download_url: String,
    pub content_type: Option<String>,
    pub size: i64,
    pub platform: Option<String>,
    pub architecture: Option<String>,
    pub package_format: Option<String>,
    pub checksum_algorithm: Option<String>,
    pub checksum_value: Option<String>,
    pub match_confidence: Option<String>,
    pub downloaded_at: Option<String>,
}

/// AppHub 下载记录（来自 apphub_downloads）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppHubDownload {
    pub id: Uuid,
    pub app_id: i64,
    pub release_id: Option<i64>,
    pub asset_id: Option<i64>,
    pub aria2_gid: Option<String>,
    pub url: String,
    pub file_path: Option<String>,
    pub status: DownloadStatus,
    pub downloaded_bytes: i64,
    pub total_bytes: i64,
    pub error_message: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// AppHub 已安装应用记录（来自 apphub_installed_apps）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppHubInstalledApp {
    pub id: i64,
    pub app_id: i64,
    pub installed_version: Option<String>,
    pub install_type: InstallType,
    pub install_path: String,
    pub data_path: Option<String>,
    pub uninstall_strategy: Option<String>,
    pub source_download_id: Option<Uuid>,
    pub is_managed: bool,
    pub installed_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// AppHub 操作记录（来自 apphub_operations）。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct AppHubOperation {
    pub id: Uuid,
    pub app_id: i64,
    pub operation_type: OperationType,
    pub status: OperationStatus,
    pub current_step: Option<String>,
    pub progress: i32,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub recovery_data: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// AssetMatcher 返回的匹配结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetMatchResult {
    pub recommended: Option<AppHubAsset>,
    pub platform: TargetPlatform,
    pub architecture: TargetArchitecture,
    pub package_format: PackageFormat,
    pub confidence: MatchConfidence,
    pub reason: String,
    pub candidates: Vec<AppHubAsset>,
    pub needs_manual_selection: bool,
}

/// 匹配置信度。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum MatchConfidence {
    High,
    Medium,
    Low,
    #[default]
    None,
}

/// GitHub API 搜索仓库的请求参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRepositoriesParams {
    pub query: String,
    pub page: u32,
    pub per_page: u32,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub license: Option<String>,
    pub language: Option<String>,
}

/// GitHub API 搜索仓库的响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRepositoriesResponse {
    pub total_count: i32,
    pub incomplete_results: bool,
    pub items: Vec<GitHubRepository>,
}

/// 校验结果枚举，区分“仅计算”与“可信验证”。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
pub enum HashVerdict {
    Matched,
    Mismatch,
    NotProvided,
    CalculatedOnly,
}

/// 签名验证结果。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SignatureVerdict {
    Verified,
    Unsupported,
    Invalid,
}

/// 下载完成后的安全验证汇总。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct VerificationResult {
    pub hash: HashVerdict,
    pub signature: SignatureVerdict,
    pub sha256: Option<String>,
    pub expected_sha256: Option<String>,
    pub size: u64,
    pub size_matched: bool,
}

impl AppHubDownload {
    pub fn new_id() -> Uuid {
        Uuid::new_v4()
    }
}

impl AppHubOperation {
    #[allow(dead_code)]
    pub fn new_id() -> Uuid {
        Uuid::new_v4()
    }
}

impl InstallType {
    pub fn as_str(&self) -> &'static str {
        match self {
            InstallType::PortableZip => "PortableZip",
            InstallType::PortableAppImage => "PortableAppImage",
            InstallType::Dmg => "Dmg",
            InstallType::Msi => "Msi",
            InstallType::Pkg => "Pkg",
            InstallType::Deb => "Deb",
            InstallType::Rpm => "Rpm",
            InstallType::Exe => "Exe",
            InstallType::Unknown => "Unknown",
        }
    }
}
