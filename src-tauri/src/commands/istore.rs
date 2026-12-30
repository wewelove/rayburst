//! iStore Tauri commands: GitHub discovery, application library, and downloads.
//!
//! Every command validates input, delegates to the service/database layer,
//! and returns a structured DTO. Long-running GitHub requests carry a
//! `request_id` so the frontend can abort them via `istore_abort_request`.
//! Downloads route through the existing Aria2 link path with an explicit
//! `media: "file"` so no media probing is triggered.
use crate::{
    database::{AppRow, Database, DatabaseState},
    error::AppError,
    services::downloads::{submit, TaskInput},
    services::istore::{
        models::*, AssetMatcher, CancelState, GitHubClient, InstallerKind, MatchResult,
        PortableZipInstaller, Platform, Architecture, PackageFormat, installer_for,
        CandidateScore, Confidence, AssetInfo, InstallPlan,
    },
    services::tasks::TaskServiceState,
};
use crate::commands::fs::{file_checksum, ChecksumAlgorithm};
use tauri_plugin_store::StoreExt;
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, State};
use dirs;
use uuid::Uuid;

const GITHUB_TOKEN_ORIGIN: &str = "https://api.github.com";

fn istore_download_dir() -> Result<String, AppError> {
    let base = dirs::data_dir()
        .ok_or_else(|| AppError::Io("cannot resolve data directory".into()))?
        .join(crate::APP_ID)
        .join("istore")
        .join("downloads");
    Ok(base.to_string_lossy().to_string())
}

fn sanitize_file_name(name: &str) -> String {
    let cleaned = name
        .split(|c: char| matches!(c, '/' | '\\'))
        .last()
        .unwrap_or(name)
        .to_string();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." || cleaned.contains('\0') {
        "download".to_string()
    } else {
        cleaned
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandPayload<T: Serialize> {
    pub request_id: u64,
    pub data: T,
}

impl<T: Serialize> CommandPayload<T> {
    fn new(request_id: u64, data: T) -> Self {
        Self { request_id, data }
    }
}

async fn read_token(database: &Arc<Database>) -> Result<Option<String>, AppError> {
    Ok(database
        .credential_for_url(GITHUB_TOKEN_ORIGIN)
        .await?
        .map(|credential| credential.password))
}

fn read_proxy_settings(app: &AppHandle) -> Result<Option<ProxySettings>, AppError> {
    let store = app
        .store("config.json")
        .map_err(|_error| AppError::Store("config store is unavailable".into()))?;
    let preferences = store.get("preferences");
    match preferences.and_then(|value| value.get("proxy").cloned()) {
        Some(value) => serde_json::from_value(value)
            .map(Some)
            .map_err(|error| AppError::InvalidInput(format!("invalid proxy config: {error}"))),
        None => Ok(None),
    }
}

async fn build_client(app: &AppHandle, database: &Arc<Database>) -> Result<GitHubClient, AppError> {
    let token = read_token(database).await?;
    let proxy = read_proxy_settings(app)?;
    GitHubClient::new(token.as_deref(), proxy.as_ref())
}

impl From<&GitHubRepository> for RepositoryDTO {
    fn from(repository: &GitHubRepository) -> Self {
        Self {
            github_repo_id: repository.id,
            full_name: repository.full_name.clone(),
            name: repository.name.clone(),
            owner: repository.owner.login.clone(),
            owner_avatar: repository.owner.avatar_url.clone(),
            description: repository.description.clone(),
            homepage: repository.homepage.clone(),
            license: repository.license.as_ref().and_then(|l| l.name.clone()),
            default_branch: repository.default_branch.clone(),
            stars: repository.stargazers_count,
            forks: repository.forks_count,
            watchers: repository.watchers_count,
            open_issues: repository.open_issues_count,
            pushed_at: repository.pushed_at.clone(),
            updated_at: repository.updated_at.clone(),
            html_url: repository.html_url.clone(),
            private: repository.private,
            in_library: false,
        }
    }
}

impl From<&AppRow> for AppDTO {
    fn from(row: &AppRow) -> Self {
        Self {
            id: row.id,
            github_repo_id: row.github_repo_id,
            owner: row.owner.clone(),
            repo: row.repo.clone(),
            name: row.name.clone(),
            description: row.description.clone(),
            homepage: row.homepage.clone(),
            license: row.license.clone(),
            default_branch: row.default_branch.clone(),
            stars: row.stars,
            forks: row.forks,
            is_favorite: row.is_favorite,
            created_at: row.created_at.clone(),
            updated_at: row.updated_at.clone(),
        }
    }
}

fn release_to_dto(release: GitHubRelease) -> ReleaseDTO {
    ReleaseDTO {
        github_release_id: release.id,
        tag_name: release.tag_name.clone(),
        version: release.tag_name.clone(),
        release_name: release.name,
        release_url: Some(release.html_url),
        published_at: release.published_at,
        is_prerelease: release.prerelease,
        is_draft: release.draft,
        body: release.body,
        assets: release.assets.unwrap_or_default().into_iter().map(asset_to_dto).collect(),
    }
}

fn asset_to_dto(asset: GitHubAsset) -> AssetDTO {
    AssetDTO {
        github_asset_id: asset.id,
        name: asset.name,
        label: asset.label,
        content_type: asset.content_type,
        size: asset.size,
        download_url: asset.download_url,
        browser_download_url: asset.browser_download_url,
    }
}

#[tauri::command]
pub async fn istore_search_repositories(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    params: SearchRepositoriesParams,
) -> Result<CommandPayload<RepositorySearchDTO>, AppError> {
    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let query = params.q.clone();
    let page = params.page;
    let per_page = params.per_page;
    let etag = params.etag.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.search_repositories(&query, page, per_page, etag.as_deref()).await?;
        let search = response.data.unwrap_or_else(|| GitHubSearchRepositoriesResponse {
            total_count: 0, incomplete_results: false, items: Vec::new(),
        });
        let items: Vec<RepositoryDTO> = search.items.into_iter().map(|repository| {
            let mut dto: RepositoryDTO = (&repository).into();
            dto.in_library = false;
            dto
        }).collect();
        Ok::<RepositorySearchDTO, AppError>(RepositorySearchDTO {
            items, total_count: search.total_count, incomplete_results: search.incomplete_results,
            page, per_page, etag: response.etag, not_modified: response.not_modified,
        })
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await;
    cancel.unregister(request_id).await;
    let RepositorySearchDTO { mut items, total_count, incomplete_results, etag, not_modified, .. } =
        result.map_err(|_| AppError::Cancelled("search task joined unexpectedly".into()))??;
    for item in &mut items {
        item.in_library = database.0.istore_get_app_by_github_id(item.github_repo_id as i64)
            .await?.is_some();
    }
    Ok(CommandPayload::new(request_id, RepositorySearchDTO {
        items, total_count, incomplete_results, page, per_page, etag, not_modified,
    }))
}

#[tauri::command]
pub async fn istore_get_repository(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    owner: String,
    repo: String,
) -> Result<CommandPayload<RepositoryDTO>, AppError> {
    if owner.trim().is_empty() || repo.trim().is_empty() {
        return Err(AppError::InvalidInput("owner and repo are required".into()));
    }
    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let owner = owner.clone(); let repo = repo.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.get_repository(&owner, &repo).await?;
        Ok::<RepositoryDTO, AppError>(match response.data {
            Some(repository) => { let mut dto: RepositoryDTO = (&repository).into();
                dto.in_library = false; dto }
            None => return Err(AppError::NotFound(format!("repository {owner}/{repo} not found"))),
        })
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await; cancel.unregister(request_id).await;
    let mut dto = result.map_err(|_| AppError::Cancelled("repository task joined unexpectedly".into()))??;
    dto.in_library = database.0.istore_get_app_by_github_id(dto.github_repo_id as i64)
        .await?.is_some();
    Ok(CommandPayload::new(request_id, dto))
}

#[tauri::command]
pub async fn istore_list_releases(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    owner: String,
    repo: String,
    params: ListReleasesParams,
) -> Result<CommandPayload<ReleaseListDTO>, AppError> {
    if owner.trim().is_empty() || repo.trim().is_empty() {
        return Err(AppError::InvalidInput("owner and repo are required".into()));
    }
    if params.page < 1 {
        return Err(AppError::InvalidInput("page must start at 1".into()));
    }
    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let owner = owner.clone(); let repo = repo.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.list_releases(&owner, &repo, params.page, params.per_page, params.etag.as_deref()).await?;
        let releases = match response.data {
            Some(items) => items.into_iter().map(release_to_dto).collect(),
            None => Vec::new(),
        };
        Ok::<ReleaseListDTO, AppError>(ReleaseListDTO {
            items: releases, page: params.page, per_page: params.per_page,
            etag: response.etag, not_modified: response.not_modified,
        })
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await; cancel.unregister(request_id).await;
    let data = result.map_err(|_| AppError::Cancelled("releases task joined unexpectedly".into()))??;
    Ok(CommandPayload::new(request_id, data))
}

#[tauri::command]
pub async fn istore_get_release(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    owner: String,
    repo: String,
    tag: String,
) -> Result<CommandPayload<ReleaseDTO>, AppError> {
    if owner.trim().is_empty() || repo.trim().is_empty() || tag.trim().is_empty() {
        return Err(AppError::InvalidInput("owner, repo and tag are required".into()));
    }
    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let owner = owner.clone(); let repo = repo.clone(); let tag = tag.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.get_release(&owner, &repo, &tag).await?;
        let release = match response.data {
            Some(release) => release,
            None => return Err(AppError::NotFound(format!("release {owner}/{repo}@{tag} not found"))),
        };
        Ok::<ReleaseDTO, AppError>(release_to_dto(release))
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await; cancel.unregister(request_id).await;
    let data = result.map_err(|_| AppError::Cancelled("release task joined unexpectedly".into()))??;
    Ok(CommandPayload::new(request_id, data))
}

#[tauri::command]
pub async fn istore_add_app(
    database: State<'_, DatabaseState>,
    input: AddAppInput,
) -> Result<CommandPayload<AppDTO>, AppError> {
    if input.owner.trim().is_empty() || input.repo.trim().is_empty() || input.name.trim().is_empty() {
        return Err(AppError::InvalidInput("owner, repo and name are required".into()));
    }
    let id = database.0.istore_add_app(
        input.github_repo_id as i64, &input.owner, &input.repo, &input.name,
        input.description.as_deref(), input.homepage.as_deref(), input.license.as_deref(),
        input.default_branch.as_deref(), input.stars as i64, input.forks as i64,
    ).await?;
    let row = database.0.istore_get_app(id).await?
        .ok_or_else(|| AppError::NotFound(format!("iStore app {id} not found after insert")))?;
    Ok(CommandPayload::new(0, AppDTO::from(&row)))
}

#[tauri::command]
pub async fn istore_remove_app(
    database: State<'_, DatabaseState>,
    id: i64,
) -> Result<CommandPayload<()>, AppError> {
    let removed = database.0.istore_remove_app(id).await?;
    if !removed {
        return Err(AppError::NotFound(format!("iStore app {id} not found")));
    }
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_list_library(
    database: State<'_, DatabaseState>,
) -> Result<CommandPayload<Vec<AppDTO>>, AppError> {
    let rows = database.0.istore_list_apps().await?;
    Ok(CommandPayload::new(0, rows.iter().map(AppDTO::from).collect()))
}

#[tauri::command]
pub async fn istore_toggle_favorite(
    database: State<'_, DatabaseState>,
    id: i64,
) -> Result<CommandPayload<bool>, AppError> {
    let next = database.0.istore_toggle_favorite(id).await?;
    Ok(CommandPayload::new(0, next))
}

#[tauri::command]
pub async fn istore_github_token_set(
    database: State<'_, DatabaseState>,
    token: String,
) -> Result<CommandPayload<()>, AppError> {
    if token.trim().is_empty() {
        return Err(AppError::InvalidInput("token is required".into()));
    }
    database.0.save_credential(GITHUB_TOKEN_ORIGIN, "token", &token).await?;
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_github_token_get(
    database: State<'_, DatabaseState>,
) -> Result<CommandPayload<Option<String>>, AppError> {
    let token = read_token(&database.0).await?;
    Ok(CommandPayload::new(0, token.map(|_| "****".into())))
}

#[tauri::command]
pub async fn istore_abort_request(
    cancel: State<'_, CancelState>,
    request_id: u64,
) -> Result<CommandPayload<()>, AppError> {
    let aborted = cancel.abort(request_id).await;
    if !aborted {
        return Err(AppError::NotFound(format!(
            "request {request_id} not found or already finished")));
    }
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_start_download(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    input: StartDownloadInput,
) -> Result<CommandPayload<StartDownloadOutput>, AppError> {
    if input.download_url.trim().is_empty() || input.file_name.trim().is_empty() {
        return Err(AppError::InvalidInput("download_url and file_name are required".into()));
    }
    let id = Uuid::new_v4().to_string();
    let safe_name = sanitize_file_name(&input.file_name);
    database.0.istore_create_download(
        &id, &id, input.app_id, input.release_id, input.asset_id,
        &input.download_url, &safe_name,
    ).await?;
    let dir = istore_download_dir()?;
    std::fs::create_dir_all(&dir)?;
    let options = serde_json::json!({
        "media": "file", "gid": id, "dir": dir, "out": safe_name,
    });
    let gid = submit(
        &app, TaskInput::Uris(vec![input.download_url.clone()]), options, None,
    ).await?;
    Ok(CommandPayload::new(0, StartDownloadOutput {
        download_id: id, gid, status: "downloading".into(),
    }))
}

#[tauri::command]
pub async fn istore_cancel_download(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    engine: State<'_, TaskServiceState>,
    id: String,
) -> Result<CommandPayload<()>, AppError> {
    let record = database.0.istore_get_download(&id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {id} not found")))?;
    if let Some(gid) = record.aria2_gid {
        let _ = crate::commands::aria2::aria2_pause(app.clone(), engine, gid).await;
    }
    let _ = database.0.istore_update_download_status(&id, "cancelled").await;
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_list_downloads(
    database: State<'_, DatabaseState>,
) -> Result<CommandPayload<Vec<DownloadDTO>>, AppError> {
    let rows = database.0.istore_get_downloads().await?;
    Ok(CommandPayload::new(0, rows.iter().map(DownloadDTO::from).collect()))
}

#[tauri::command]
pub async fn istore_get_download(
    database: State<'_, DatabaseState>,
    id: String,
) -> Result<CommandPayload<DownloadDTO>, AppError> {
    let row = database.0.istore_get_download(&id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {id} not found")))?;
    Ok(CommandPayload::new(0, DownloadDTO::from(&row)))
}

#[tauri::command]
pub async fn istore_verify_download(
    database: State<'_, DatabaseState>,
    params: VerifyDownloadParams,
) -> Result<CommandPayload<VerifyDownloadOutput>, AppError> {
    let record = database.0.istore_get_download(&params.id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {} not found", params.id)))?;
    let file_path = record.file_path
        .ok_or_else(|| AppError::NotFound(format!("download {} has no file path", params.id)))?;
    let actual = file_checksum(file_path, ChecksumAlgorithm::Sha256).await?;
    let verified = params.expected_sha256.as_ref()
        .map(|expected| expected.eq_ignore_ascii_case(&actual)).unwrap_or(false);
    Ok(CommandPayload::new(0, VerifyDownloadOutput {
        actual_sha256: actual, expected_sha256: params.expected_sha256, verified,
    }))
}

#[tauri::command]
pub async fn istore_match_assets(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    params: MatchAssetsParams,
) -> Result<CommandPayload<MatchAssetsOutput>, AppError> {
    if params.owner.trim().is_empty() || params.repo.trim().is_empty() || params.tag.trim().is_empty() {
        return Err(AppError::InvalidInput("owner, repo and tag are required".into()));
    }
    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let owner = params.owner.clone();
    let repo = params.repo.clone();
    let tag = params.tag.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.get_release(&owner, &repo, &tag).await?;
        let release = match response.data {
            Some(release) => release,
            None => return Err(AppError::NotFound(format!("release {owner}/{repo}@{tag} not found"))),
        };
        let assets = release.assets.unwrap_or_default();
        let matcher = AssetMatcher::for_current();
        let result = matcher.match_assets(&assets);
        Ok::<MatchAssetsOutput, AppError>(MatchAssetsOutput::from(&result))
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await;
    cancel.unregister(request_id).await;
    let data = result.map_err(|_| AppError::Cancelled("match assets task joined unexpectedly".into()))??;
    Ok(CommandPayload::new(request_id, data))
}

#[tauri::command]
pub async fn istore_install(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    input: InstallAppInput,
) -> Result<CommandPayload<InstallAppOutput>, AppError> {
    if input.download_id.trim().is_empty() || input.install_path.trim().is_empty() {
        return Err(AppError::InvalidInput("download_id and install_path are required".into()));
    }
    let record = database.0.istore_get_download(&input.download_id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {} not found", input.download_id)))?;
    let app_id = record.app_id
        .ok_or_else(|| AppError::InvalidInput("download is not linked to an app".into()))?;
    let file_path = record.file_path
        .ok_or_else(|| AppError::NotFound(format!("download {} has no file path", input.download_id)))?;

    let installer_kind = installer_for(PackageFormat::Zip)
        .ok_or_else(|| AppError::InvalidInput("no installer available for this package format".into()))?;

    match installer_kind {
        InstallerKind::PortableZip => {
            let installer = PortableZipInstaller::new();
            let plan = InstallPlan {
                app_id,
                asset: AssetInfo {
                    github_asset_id: record.asset_id.unwrap_or(0) as u64,
                    name: std::path::Path::new(&file_path)
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    download_url: file_path.clone(),
                    size: 0,
                    platform: Platform::current(),
                    architecture: Architecture::current(),
                    package_format: PackageFormat::Zip,
                },
                install_path: input.install_path.clone(),
                data_path: None,
            };
            let result = installer.install(&plan).await?;
            Ok(CommandPayload::new(0, InstallAppOutput {
                app_id: result.app_id,
                installed_version: result.installed_version,
                install_path: result.install_path,
            }))
        }
    }
}
