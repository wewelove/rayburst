//! iStore domain models: GitHub API shapes, command DTOs, and request options.
use serde::{Deserialize, Serialize};
use crate::services::istore::matcher::{
    Architecture, CandidateScore, Confidence, MatchResult, PackageFormat, Platform,
};

// ── GitHub REST API shapes (upstream, field names kept as-is) ─────────────

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubOwner {
    pub login: String,
    pub avatar_url: Option<String>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubLicense {
    pub key: Option<String>,
    pub name: Option<String>,
    pub spdx_id: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubRepository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub owner: GitHubOwner,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<GitHubLicense>,
    pub default_branch: String,
    pub stargazers_count: u64,
    pub forks_count: u64,
    pub watchers_count: u64,
    pub open_issues_count: u64,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    pub html_url: String,
    pub private: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubRelease {
    pub id: u64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub published_at: Option<String>,
    pub created_at: Option<String>,
    pub prerelease: bool,
    pub draft: bool,
    pub html_url: String,
    pub assets: Option<Vec<GitHubAsset>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubAsset {
    pub id: u64,
    pub name: String,
    pub label: Option<String>,
    pub content_type: Option<String>,
    pub size: u64,
    pub download_url: Option<String>,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GitHubSearchRepositoriesResponse {
    pub total_count: i64,
    pub incomplete_results: bool,
    pub items: Vec<GitHubRepository>,
}

// ── Proxy settings read from the persisted AppConfig ─────────────────────

#[derive(Debug, Clone, Default, Deserialize)]
pub struct ProxySettings {
    pub mode: Option<String>,
    pub server: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub bypass: Option<String>,
}

// ── Command DTOs (camelCase serialized to the frontend) ───────────────────

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryDTO {
    pub github_repo_id: u64,
    pub full_name: String,
    pub name: String,
    pub owner: String,
    pub owner_avatar: Option<String>,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub default_branch: String,
    pub stars: u64,
    pub forks: u64,
    pub watchers: u64,
    pub open_issues: u64,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    pub html_url: String,
    pub private: bool,
    pub in_library: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseDTO {
    pub github_release_id: u64,
    pub tag_name: String,
    pub version: String,
    pub release_name: Option<String>,
    pub release_url: Option<String>,
    pub published_at: Option<String>,
    pub is_prerelease: bool,
    pub is_draft: bool,
    pub body: Option<String>,
    pub assets: Vec<AssetDTO>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetDTO {
    pub github_asset_id: u64,
    pub name: String,
    pub label: Option<String>,
    pub content_type: Option<String>,
    pub size: u64,
    pub download_url: Option<String>,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositorySearchDTO {
    pub items: Vec<RepositoryDTO>,
    pub total_count: i64,
    pub incomplete_results: bool,
    pub page: u32,
    pub per_page: u32,
    pub etag: Option<String>,
    pub not_modified: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseListDTO {
    pub items: Vec<ReleaseDTO>,
    pub page: u32,
    pub per_page: u32,
    pub etag: Option<String>,
    pub not_modified: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDTO {
    pub id: i64,
    pub github_repo_id: i64,
    pub owner: String,
    pub repo: String,
    pub name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub default_branch: Option<String>,
    pub stars: i64,
    pub forks: i64,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
    /// Owner avatar URL (GitHub owner.avatar_url when available).
    pub owner_avatar: Option<String>,
    /// Version currently installed, if any.
    pub installed_version: Option<String>,
    /// Latest known release tag from cached releases, if any.
    pub latest_version: Option<String>,
    /// Installed application path, when installed by iStore.
    pub install_path: Option<String>,
    /// Installation timestamp, when installed by iStore.
    pub installed_at: Option<String>,
    /// Application lifecycle state (separate from operation progress).
    pub app_status: String,
    /// Whether a newer release is available (filled by check-updates).
    pub is_updatable: bool,
}

// ── Command input params ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRepositoriesParams {
    pub q: String,
    pub page: u32,
    pub per_page: u32,
    pub etag: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListReleasesParams {
    pub page: u32,
    pub per_page: u32,
    pub etag: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddAppInput {
    pub github_repo_id: u64,
    pub owner: String,
    pub repo: String,
    pub name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub default_branch: Option<String>,
    pub stars: u64,
    pub forks: u64,
}
// ── Update check DTOs ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckUpdateParams {
    pub app_id: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckUpdateOutput {
    pub app_id: i64,
    pub has_update: bool,
    pub current_version: Option<String>,
    pub latest_version: String,
    pub latest_tag: String,
    pub release_url: String,
    pub release_notes: Option<String>,
    pub is_prerelease: bool,
}

// ── Update DTOs ─────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAppInput {
    pub app_id: i64,
    pub install_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAppOutput {
    pub app_id: i64,
    pub installed_version: String,
    pub install_path: String,
}

// ── Uninstall DTOs ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallAppInput {
    pub app_id: i64,
    pub keep_data: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallAppOutput {
    pub app_id: i64,
    pub removed: bool,
    pub data_retained: bool,
}
// ── iStore download DTOs ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDTO {
    pub id: String,
    pub app_id: Option<i64>,
    pub release_id: Option<i64>,
    pub asset_id: Option<i64>,
    pub aria2_gid: Option<String>,
    pub file_path: Option<String>,
    pub status: String,
    pub downloaded_bytes: i64,
    pub total_bytes: i64,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
    /// Human-readable application name resolved from iStore_apps.
    pub app_name: Option<String>,
    /// Release tag resolved from cached iStore_releases.
    pub release_tag: Option<String>,
    /// Live download speed in bytes/s from Aria2 (0 when not active).
    pub download_speed: i64,
    /// Estimated remaining time in seconds from Aria2 (None when unknown).
    pub remaining_time: Option<i64>,
}

impl From<&crate::database::DownloadRow> for DownloadDTO {
    fn from(row: &crate::database::DownloadRow) -> Self {
        Self {
            id: row.id.clone(),
            app_id: row.app_id,
            release_id: row.release_id,
            asset_id: row.asset_id,
            aria2_gid: row.aria2_gid.clone(),
            file_path: row.file_path.clone(),
            status: row.status.clone(),
            downloaded_bytes: row.downloaded_bytes,
            total_bytes: row.total_bytes,
            error_message: row.error_message.clone(),
            created_at: row.created_at.clone(),
            updated_at: row.updated_at.clone(),
            completed_at: row.completed_at.clone(),
            app_name: None,
            release_tag: None,
            download_speed: 0,
            remaining_time: None,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadInput {
    pub download_url: String,
    pub file_name: String,
    pub app_id: Option<i64>,
    pub release_id: Option<i64>,
    pub asset_id: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadOutput {
    pub download_id: String,
    pub gid: String,
    pub status: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyDownloadParams {
    pub id: String,
    pub expected_sha256: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyDownloadOutput {
    pub actual_sha256: String,
    pub expected_sha256: Option<String>,
    pub verified: bool,
}

// ── Asset matching command DTOs ───────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchAssetsParams {
    pub owner: String,
    pub repo: String,
    pub tag: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchAssetsOutput {
    pub recommended: Option<CandidateScore>,
    pub matched_platform: Platform,
    pub matched_architecture: Architecture,
    pub matched_format: Option<PackageFormat>,
    pub confidence: Confidence,
    pub reason: String,
    pub alternatives: Vec<CandidateScore>,
    pub needs_manual_selection: bool,
}

impl From<&MatchResult> for MatchAssetsOutput {
    fn from(result: &MatchResult) -> Self {
        Self {
            recommended: result.recommended.clone(),
            matched_platform: result.matched_platform,
            matched_architecture: result.matched_architecture,
            matched_format: result.matched_format,
            confidence: result.confidence,
            reason: result.reason.clone(),
            alternatives: result.alternatives.clone(),
            needs_manual_selection: result.needs_manual_selection,
        }
    }
}

/// A recorded install/update/uninstall operation, serialized to the frontend.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationDTO {
    pub id: String,
    pub app_id: i64,
    pub operation_type: String,
    pub status: String,
    pub current_step: Option<String>,
    pub progress: i64,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub recovery_data: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

impl From<&crate::database::OperationRow> for OperationDTO {
    fn from(row: &crate::database::OperationRow) -> Self {
        Self {
            id: row.id.clone(),
            app_id: row.app_id,
            operation_type: row.operation_type.clone(),
            status: row.status.clone(),
            current_step: row.current_step.clone(),
            progress: row.progress,
            error_code: row.error_code.clone(),
            error_message: row.error_message.clone(),
            recovery_data: row.recovery_data.clone(),
            created_at: row.created_at.clone(),
            updated_at: row.updated_at.clone(),
            completed_at: row.completed_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IStoreSettings {
    pub download_dir: String,
    pub install_dir: String,
    pub default_package_format: String,
}

// ── Install command DTOs ──────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallAppInput {
    pub download_id: String,
    pub install_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallAppOutput {
    pub app_id: i64,
    pub installed_version: String,
    pub install_path: String,
}



