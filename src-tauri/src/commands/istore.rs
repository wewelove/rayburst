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
        emit_istore_event, models::*, AssetMatcher, CancelState, GitHubClient, InstallerKind,
        PortableZipInstaller, Platform, Architecture, PackageFormat, InstallResult,
        installer_for, AssetInfo, InstallPlan,
    },
    services::tasks::TaskServiceState,
};
use crate::commands::fs::{file_checksum, ChecksumAlgorithm};
use tauri_plugin_store::StoreExt;
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use dirs;
use uuid::Uuid;

const GITHUB_TOKEN_ORIGIN: &str = "https://api.github.com";
const ISTORE_SETTINGS_KEY: &str = "istore";

fn default_istore_settings() -> IStoreSettings {
    IStoreSettings {
        download_dir: String::new(),
        install_dir: String::new(),
        default_package_format: "auto".to_string(),
    }
}

fn istore_settings(app: &AppHandle) -> Result<IStoreSettings, AppError> {
    let store = app
        .store("config.json")
        .map_err(|_| AppError::Store("config store is unavailable".into()))?;
    let saved = store
        .get(ISTORE_SETTINGS_KEY)
        .and_then(|value| serde_json::from_value::<IStoreSettings>(value).ok())
        .unwrap_or_else(default_istore_settings);
    Ok(IStoreSettings {
        download_dir: if saved.download_dir.trim().is_empty() {
            istore_download_dir()?
        } else {
            saved.download_dir
        },
        install_dir: if saved.install_dir.trim().is_empty() {
            default_istore_install_dir()?
        } else {
            saved.install_dir
        },
        default_package_format: if saved.default_package_format.trim().is_empty() {
            "auto".to_string()
        } else {
            saved.default_package_format
        },
    })
}

fn default_istore_install_dir() -> Result<String, AppError> {
    let base = dirs::data_dir()
        .ok_or_else(|| AppError::Io("cannot resolve data directory".into()))?
        .join(crate::APP_ID)
        .join("istore")
        .join("apps");
    Ok(base.to_string_lossy().to_string())
}

fn istore_download_dir() -> Result<String, AppError> {
    let base = dirs::data_dir()
        .ok_or_else(|| AppError::Io("cannot resolve data directory".into()))?
        .join(crate::APP_ID)
        .join("istore")
        .join("downloads");
    Ok(base.to_string_lossy().to_string())
}

fn sanitize_file_name(name: &str) -> String {
    let cleaned = name.rsplit(['/', '\\']).next().unwrap_or(name);
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." || cleaned.contains('\0') {
        "download".to_string()
    } else {
        cleaned.to_string()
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

#[tauri::command]
pub async fn istore_check_updates(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    params: CheckUpdateParams,
) -> Result<CommandPayload<CheckUpdateOutput>, AppError> {
    let detail = database
        .0
        .istore_get_app_detail(params.app_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("app {} not found", params.app_id)))?;
    let (app_row, installed) = detail;

    let installed_version = installed.as_ref().map(|i| i.installed_version.clone());

    // Not installed → nothing to update.
    let Some(_) = installed else {
        return Ok(CommandPayload::new(0, CheckUpdateOutput {
            app_id: params.app_id,
            has_update: false,
            current_version: None,
            latest_version: String::new(),
            latest_tag: String::new(),
            release_url: String::new(),
            release_notes: None,
            is_prerelease: false,
        }));
    };

    let request_id = cancel.next_id();
    let client = build_client(&app, &database.0).await?;
    let owner = app_row.owner.clone();
    let repo = app_row.repo.clone();
    let handle = tokio::task::spawn(async move {
        let response = client.get_release(&owner, &repo, "latest").await?;
        let release = match response.data {
            Some(release) => release,
            None => return Err(AppError::NotFound(format!("no releases for {owner}/{repo}"))),
        };
        Ok::<CheckUpdateOutput, AppError>(CheckUpdateOutput {
            app_id: params.app_id,
            has_update: is_newer_version(&installed_version, &release.tag_name),
            current_version: installed_version.clone(),
            latest_version: release.tag_name.clone(),
            latest_tag: release.tag_name.clone(),
            release_url: release.html_url.clone(),
            release_notes: release.body.clone(),
            is_prerelease: release.prerelease,
        })
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await;
    cancel.unregister(request_id).await;
    let data = result.map_err(|_| AppError::Cancelled("check-update task joined unexpectedly".into()))??;
    Ok(CommandPayload::new(request_id, data))
}

/// Compare a currently installed version (optional) with a remote tag.
/// Returns true when the remote tag parses as a newer SemVer than the installed
/// version, or when the installed version cannot be parsed at all.
fn is_newer_version(installed: &Option<String>, remote_tag: &str) -> bool {
    let remote = semver::Version::parse(
        remote_tag.trim_start_matches('v').trim(),
    );
    let Ok(remote) = remote else {
        // Cannot parse remote tag conservatively: report update available.
        return true;
    };
    match installed {
        None => true,
        Some(current) => {
            let current = semver::Version::parse(current.trim_start_matches('v').trim());
            match current {
                Ok(current) => remote > current,
                // Cannot parse installed version: report update available.
                Err(_) => true,
            }
        }
    }
}

#[tauri::command]
pub async fn istore_update(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    cancel: State<'_, CancelState>,
    input: UpdateAppInput,
) -> Result<CommandPayload<UpdateAppOutput>, AppError> {
    if input.install_path.trim().is_empty() {
        return Err(AppError::InvalidInput("install_path is required".into()));
    }

    let detail = database
        .0
        .istore_get_app_detail(input.app_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("app {} not found", input.app_id)))?;
    let (app_row, installed) = detail;
    let installed = installed
        .ok_or_else(|| AppError::InvalidInput("app is not installed".into()))?;
    let install_path = installed.install_path.clone();
    let download_dir = istore_settings(&app)?.download_dir;
    let app_handle = app.clone();

    // Record the update operation.
    let op_id = Uuid::new_v4().to_string();
    let update_op_id = op_id.clone();
    database
        .0
        .istore_record_operation(
            &op_id,
            input.app_id,
            "update",
            "downloading",
            Some("checking remote release"),
            0,
            None,
            None,
            None,
        )
        .await?;

    let request_id = cancel.next_id();
    let client = build_client(&app_handle, &database.0).await?;
    let owner = app_row.owner.clone();
    let repo = app_row.repo.clone();
    let install_path_owned = install_path.clone();
    let db = database.0.clone();
    let handle = tokio::task::spawn(async move {
        // 1. Resolve latest release.
        let response = client.get_release(&owner, &repo, "latest").await?;
        let release = match response.data {
            Some(release) => release,
            None => return Err(AppError::NotFound(format!("no releases for {owner}/{repo}"))),
        };

        // 2. Match the best asset for the current host.
        let assets = release.assets.unwrap_or_default();
        let matcher = AssetMatcher::for_current();
        let match_result = matcher.match_assets(&assets);
        let Some(asset) = match_result.recommended else {
            return Err(AppError::NotFound("no installable asset found for this platform".into()));
        };

        // 3. Download via Aria2 with media: "file".
        let download_id = Uuid::new_v4().to_string();
        let safe_name = sanitize_file_name(&asset.name);
        let dir = download_dir;
        std::fs::create_dir_all(&dir)?;
        let options = serde_json::json!({
            "media": "file", "gid": download_id, "dir": dir, "out": safe_name,
        });
        db.istore_create_download(
            &download_id, &download_id, Some(input.app_id), None,
            Some(asset.github_asset_id as i64),
            &asset.download_url, &safe_name,
        )
        .await?;
        let _gid = submit(
            &app_handle,
            TaskInput::Uris(vec![asset.download_url.clone()]),
            options,
            None,
        )
        .await?;

        // 4. Wait briefly for Aria2 to write the file, then locate it.
        //    In a production flow this would be driven by download-completed
        //    events; here we poll the download record for the file path.
        let mut file_path: Option<String> = None;
        for _ in 0..100 {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            if let Some(rec) = db.istore_get_download(&download_id).await? {
                if let Some(fp) = rec.file_path.clone() {
                    file_path = Some(fp);
                    break;
                }
                if rec.status == "error" {
                    return Err(AppError::Io(format!(
                        "download failed: {}",
                        rec.error_message.unwrap_or_default()
                    )));
                }
            }
        }
        let file_path = file_path.ok_or_else(|| AppError::Io("download did not produce a file".into()))?;

        // 5. Install over the existing install path (ZIP portable).
        let package_format = PackageFormat::from_name(&file_path);
        let installer_kind = installer_for(package_format)
            .ok_or_else(|| AppError::InvalidInput(format!(
                "no installer available for package format {package_format:?}"
            )))?;
        let plan = InstallPlan {
            app_id: input.app_id,
            asset: AssetInfo {
                github_asset_id: asset.github_asset_id,
                name: asset.name.clone(),
                download_url: file_path.clone(),
                size: asset.size,
                platform: Platform::current(),
                architecture: Architecture::current(),
                package_format,
            },
            install_path: install_path_owned.clone(),
            data_path: None,
        };
        let result = dispatch_installer(installer_kind, &plan).await?;

        // 6. Record the updated install version and complete the operation.
        db.istore_record_install(
            result.app_id,
            &result.installed_version,
            &format!("{:?}", installer_kind),
            &result.install_path,
            result.data_path.as_deref(),
            Some(&format!("{:?}", installer_kind)),
            Some(&download_id),
            true,
        )
        .await?;
        db.istore_finish_operation(
            &op_id,
            "completed",
            Some("installed"),
            100,
            None,
            None,
        )
        .await?;

        Ok::<UpdateAppOutput, AppError>(UpdateAppOutput {
            app_id: result.app_id,
            installed_version: result.installed_version,
            install_path: result.install_path,
        })
    });
    cancel.register(request_id, handle.abort_handle()).await;
    let result = handle.await;
    cancel.unregister(request_id).await;
    let data = match result {
        Ok(Ok(data)) => {
            emit_istore_event(
                crate::services::istore::events::OPERATION_CHANGED,
                serde_json::json!({ "appId": input.app_id, "operation": "update", "status": "completed" }),
            );
            data
        }
        Ok(Err(error)) => {
            let message = error.to_string();
            let _ = database
                .0
                .istore_finish_operation(&update_op_id, "failed", Some("update failed"), 0, None, Some(&message))
                .await;
            emit_istore_event(
                crate::services::istore::events::OPERATION_CHANGED,
                serde_json::json!({ "appId": input.app_id, "operation": "update", "status": "failed", "errorMessage": message }),
            );
            return Err(error);
        }
        Err(_) => {
            let _ = database
                .0
                .istore_finish_operation(&update_op_id, "cancelled", Some("update aborted"), 0, None, None)
                .await;
            emit_istore_event(
                crate::services::istore::events::OPERATION_CHANGED,
                serde_json::json!({ "appId": input.app_id, "operation": "update", "status": "cancelled" }),
            );
            return Err(AppError::Cancelled("update task joined unexpectedly".into()));
        }
    };
    Ok(CommandPayload::new(request_id, data))
}

#[tauri::command]
pub async fn istore_uninstall(
    _app: AppHandle,
    database: State<'_, DatabaseState>,
    input: UninstallAppInput,
) -> Result<CommandPayload<UninstallAppOutput>, AppError> {
    let detail = database
        .0
        .istore_get_app_detail(input.app_id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("app {} not found", input.app_id)))?;
    let (_app, installed) = detail;
    let installed = installed
        .ok_or_else(|| AppError::InvalidInput("app is not installed".into()))?;
    if !installed.is_managed {
        return Err(AppError::InvalidInput(
            "app is not managed by iStore; refusing to uninstall".into(),
        ));
    }

    let install_root = std::path::Path::new(&installed.install_path);
    // Verify the canonical path stays inside an iStore-managed install tree.
    let canonical_root = install_root
        .canonicalize()
        .map_err(|_| AppError::InvalidInput("install path does not exist or cannot be resolved".into()))?;
    let allowed_roots = [
        dirs::data_dir().map(|base| base.join(crate::APP_ID).join("istore")),
        Some(default_istore_install_dir().map(std::path::PathBuf::from).unwrap_or_default()),
    ];
    if !allowed_roots.iter().flatten().any(|root| {
        root.canonicalize()
            .map(|canonical| canonical_root.starts_with(canonical))
            .unwrap_or(false)
    }) {
        return Err(AppError::InvalidInput(
            "install path is outside iStore-managed directories".into(),
        ));
    }
    let data_path = installed.data_path.as_deref().map(std::path::Path::new);

    // Record uninstall operation.
    let op_id = Uuid::new_v4().to_string();
    database
        .0
        .istore_record_operation(
            &op_id,
            input.app_id,
            "uninstall",
            "in_progress",
            Some("removing application files"),
            0,
            None,
            None,
            None,
        )
        .await?;

    // Dispatch to the recorded installer strategy; only iStore-managed files are removed.
    let kind = match installed.uninstall_strategy.as_deref() {
        Some("PortableZip") | None => InstallerKind::PortableZip,
        Some("Msi") => InstallerKind::Msi,
        Some("Pkg") => InstallerKind::Pkg,
        Some("Deb") => InstallerKind::Deb,
        Some("Rpm") => InstallerKind::Rpm,
        Some("Exe") => InstallerKind::Exe,
        Some(other) => {
            return Err(AppError::InvalidInput(format!(
                "unknown uninstall strategy: {other}"
            )))
        }
    };
    let _ = dispatch_uninstaller(kind, input.app_id).await?;
    // Portable app removal: delete only the exact install directory under the verified root.
    std::fs::remove_dir_all(&canonical_root)
        .map_err(|error| AppError::Io(format!("cannot remove install directory: {error}")))?;

    // Optionally remove user data, with the same boundary check.
    if !input.keep_data {
        if let Some(dp) = data_path {
            if let Ok(canonical_dp) = dp.canonicalize() {
                if allowed_roots.iter().flatten().any(|root| {
                    root.canonicalize()
                        .map(|canonical| canonical_dp.starts_with(canonical))
                        .unwrap_or(false)
                }) {
                    let _ = std::fs::remove_dir_all(&canonical_dp);
                }
            }
        }
    }

    // Drop the installed-apps record (library entry is kept).
    let removed = database.0.istore_mark_uninstalled(input.app_id).await?;

    database
        .0
        .istore_finish_operation(
            &op_id,
            if removed { "completed" } else { "failed" },
            Some("removed installed-apps record"),
            100,
            None,
            None,
        )
        .await?;

    Ok(CommandPayload::new(0, UninstallAppOutput {
        app_id: input.app_id,
        removed,
        data_retained: input.keep_data,
    }))
}

impl AppDTO {
    fn from_enriched(
        row: &AppRow,
        installed: Option<&crate::database::InstalledAppRow>,
        latest_version: Option<String>,
    ) -> Self {
        let installed_version = installed.map(|i| i.installed_version.clone());
        let app_status = if installed.is_none() {
            "NOT_INSTALLED"
        } else {
            match (&installed_version, &latest_version) {
                (Some(current), Some(latest)) => {
                    match (
                        semver::Version::parse(current.trim_start_matches('v').trim()),
                        semver::Version::parse(latest.trim_start_matches('v').trim()),
                    ) {
                        (Ok(c), Ok(l)) if l > c => "UPDATABLE",
                        (Ok(_), Ok(_)) => "INSTALLED",
                        _ => "UNKNOWN_VERSION",
                    }
                }
                _ => "UNKNOWN_VERSION",
            }
        };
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
            owner_avatar: None,
            installed_version,
            latest_version,
            install_path: installed.map(|i| i.install_path.clone()),
            installed_at: installed.map(|i| i.installed_at.clone()),
            app_status: app_status.to_string(),
            is_updatable: false,
        }
    }
}

impl From<&AppRow> for AppDTO {
    fn from(row: &AppRow) -> Self {
        Self::from_enriched(row, None, None)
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
    let rows = database.0.istore_list_apps_enriched().await?;
    Ok(CommandPayload::new(
        0,
        rows.iter()
            .map(|(app, installed, latest)| {
                AppDTO::from_enriched(app, installed.as_ref(), latest.clone())
            })
            .collect(),
    ))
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
pub async fn istore_get_settings(
    app: AppHandle,
) -> Result<CommandPayload<IStoreSettings>, AppError> {
    Ok(CommandPayload::new(0, istore_settings(&app)?))
}

#[tauri::command]
pub async fn istore_set_settings(
    app: AppHandle,
    settings: IStoreSettings,
) -> Result<CommandPayload<IStoreSettings>, AppError> {
    if !settings.default_package_format.is_empty()
        && !["auto", "zip", "exe", "msi", "dmg", "pkg", "appimage", "deb", "rpm", "tar.gz"]
            .contains(&settings.default_package_format.to_ascii_lowercase().as_str())
    {
        return Err(AppError::InvalidInput(
            "invalid default package format".into(),
        ));
    }
    let store = app
        .store("config.json")
        .map_err(|_| AppError::Store("config store is unavailable".into()))?;
    let saved = IStoreSettings {
        download_dir: settings.download_dir.trim().to_string(),
        install_dir: settings.install_dir.trim().to_string(),
        default_package_format: settings
            .default_package_format
            .trim()
            .to_ascii_lowercase(),
    };
    store.set(ISTORE_SETTINGS_KEY, serde_json::to_value(&saved)?);
    store
        .save()
        .map_err(|error| AppError::Store(format!("failed to persist iStore settings: {error}")))?;
    Ok(CommandPayload::new(0, istore_settings(&app)?))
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
    let dir = istore_settings(&app)?.download_dir;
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
        let _ = crate::commands::aria2::aria2_pause(app, engine.clone(), gid.clone()).await;
        let _ = crate::commands::aria2::aria2_force_remove(engine, gid).await;
    }
    let _ = database.0.istore_update_download_status(&id, "cancelled").await;
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_pause_download(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    engine: State<'_, TaskServiceState>,
    id: String,
) -> Result<CommandPayload<()>, AppError> {
    let record = database.0.istore_get_download(&id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {id} not found")))?;
    if let Some(gid) = record.aria2_gid {
        crate::commands::aria2::aria2_pause(app, engine, gid).await?;
    }
    let _ = database.0.istore_update_download_status(&id, "paused").await;
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_resume_download(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    engine: State<'_, TaskServiceState>,
    id: String,
) -> Result<CommandPayload<()>, AppError> {
    let record = database.0.istore_get_download(&id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {id} not found")))?;
    if let Some(gid) = record.aria2_gid {
        crate::commands::aria2::aria2_unpause(app, engine, gid).await?;
    }
    let _ = database.0.istore_update_download_status(&id, "downloading").await;
    Ok(CommandPayload::new(0, ()))
}

#[tauri::command]
pub async fn istore_remove_download(
    database: State<'_, DatabaseState>,
    id: String,
) -> Result<CommandPayload<()>, AppError> {
    let removed = database.0.istore_remove_download(&id).await?;
    if !removed {
        return Err(AppError::NotFound(format!("download {id} not found")));
    }
    Ok(CommandPayload::new(0, ()))
}

/// Build a DownloadDTO with live speed/ETA read directly from Aria2 (no schema change).
async fn build_download_dto(
    row: &crate::database::DownloadRow,
    labels: &std::collections::HashMap<String, (String, Option<String>)>,
    engine: &crate::services::tasks::TaskService,
) -> DownloadDTO {
    let mut dto = DownloadDTO::from(row);
    if let Some((app_name, release_tag)) = labels.get(&row.id) {
        dto.app_name = Some(app_name.clone());
        dto.release_tag = release_tag.clone();
    }
    if matches!(row.status.as_str(), "downloading" | "paused" | "waiting") {
        if let Ok(task) = engine.tell_status(&row.aria2_gid.clone().unwrap_or(row.id.clone())).await {
            dto.download_speed = task.download_speed.parse::<i64>().unwrap_or(0);
            let remaining = task.total_length.parse::<i64>().unwrap_or(0)
                - task.completed_length.parse::<i64>().unwrap_or(0);
            dto.remaining_time = if dto.download_speed > 0 && remaining > 0 {
                Some(remaining / dto.download_speed)
            } else {
                None
            };
            dto.downloaded_bytes = task.completed_length.parse::<i64>().unwrap_or(dto.downloaded_bytes);
            dto.total_bytes = task.total_length.parse::<i64>().unwrap_or(dto.total_bytes);
        }
    }
    dto
}

#[tauri::command]
pub async fn istore_list_downloads(
    app: AppHandle,
    database: State<'_, DatabaseState>,
) -> Result<CommandPayload<Vec<DownloadDTO>>, AppError> {
    let rows = database.0.istore_get_downloads().await?;
    let labels = database.0.istore_download_labels().await?;
    let engine = app.state::<TaskServiceState>().0.clone();
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(build_download_dto(row, &labels, &engine).await);
    }
    Ok(CommandPayload::new(0, items))
}

#[tauri::command]
pub async fn istore_get_download(
    app: AppHandle,
    database: State<'_, DatabaseState>,
    id: String,
) -> Result<CommandPayload<DownloadDTO>, AppError> {
    let row = database.0.istore_get_download(&id).await?
        .ok_or_else(|| AppError::NotFound(format!("download {id} not found")))?;
    let labels = database.0.istore_download_labels().await?;
    let engine = app.state::<TaskServiceState>().0.clone();
    Ok(CommandPayload::new(0, build_download_dto(&row, &labels, &engine).await))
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
    _app: AppHandle,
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

    let package_format = PackageFormat::from_name(&file_path);
    let installer_kind = installer_for(package_format)
        .ok_or_else(|| AppError::InvalidInput(format!(
            "no installer available for package format {package_format:?}"
        )))?;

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
            package_format,
        },
        install_path: input.install_path.clone(),
        data_path: None,
    };
    let result = dispatch_installer(installer_kind, &plan).await?;
    database
        .0
        .istore_record_install(
            result.app_id,
            &result.installed_version,
            &format!("{:?}", installer_kind),
            &result.install_path,
            result.data_path.as_deref(),
            Some(&format!("{:?}", installer_kind)),
            Some(&input.download_id),
            true,
        )
        .await?;
    Ok(CommandPayload::new(0, InstallAppOutput {
        app_id: result.app_id,
        installed_version: result.installed_version,
        install_path: result.install_path,
    }))
}

/// Platform-specific installer dispatch. Each platform only sees the
/// installer structs that exist on that platform, keeping the match
/// exhaustive without importing unavailable types.
#[cfg(target_os = "windows")]
async fn dispatch_installer(
    kind: InstallerKind,
    plan: &InstallPlan,
) -> Result<InstallResult, AppError> {
    use crate::services::istore::{ExeInstaller, MsiInstaller};
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().install(plan).await,
        InstallerKind::Msi => MsiInstaller::new().install(plan).await,
        InstallerKind::Exe => ExeInstaller::new().install(plan).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(target_os = "macos")]
async fn dispatch_installer(
    kind: InstallerKind,
    plan: &InstallPlan,
) -> Result<InstallResult, AppError> {
    use crate::services::istore::PkgInstaller;
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().install(plan).await,
        InstallerKind::Pkg => PkgInstaller::new().install(plan).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(target_os = "linux")]
async fn dispatch_installer(
    kind: InstallerKind,
    plan: &InstallPlan,
) -> Result<InstallResult, AppError> {
    use crate::services::istore::{DebInstaller, RpmInstaller};
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().install(plan).await,
        InstallerKind::Deb => DebInstaller::new().install(plan).await,
        InstallerKind::Rpm => RpmInstaller::new().install(plan).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "macos",
    target_os = "linux"
)))]
async fn dispatch_installer(
    kind: InstallerKind,
    plan: &InstallPlan,
) -> Result<InstallResult, AppError> {
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().install(plan).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

/// Read recorded install/update/uninstall operations for an app, newest first.
#[tauri::command]
pub async fn istore_get_operation_history(
    database: State<'_, DatabaseState>,
    app_id: i64,
) -> Result<CommandPayload<Vec<OperationDTO>>, AppError> {
    let rows = database.0.istore_get_operations(app_id).await?;
    Ok(CommandPayload::new(
        0,
        rows.iter().map(OperationDTO::from).collect(),
    ))
}

/// Platform-specific installer uninstall dispatch.
#[cfg(target_os = "windows")]
async fn dispatch_uninstaller(
    kind: InstallerKind,
    app_id: i64,
) -> Result<crate::services::istore::UninstallResult, AppError> {
    use crate::services::istore::{ExeInstaller, MsiInstaller};
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().uninstall(app_id).await,
        InstallerKind::Msi => MsiInstaller::new().uninstall(app_id).await,
        InstallerKind::Exe => ExeInstaller::new().uninstall(app_id).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(target_os = "macos")]
async fn dispatch_uninstaller(
    kind: InstallerKind,
    app_id: i64,
) -> Result<crate::services::istore::UninstallResult, AppError> {
    use crate::services::istore::PkgInstaller;
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().uninstall(app_id).await,
        InstallerKind::Pkg => PkgInstaller::new().uninstall(app_id).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(target_os = "linux")]
async fn dispatch_uninstaller(
    kind: InstallerKind,
    app_id: i64,
) -> Result<crate::services::istore::UninstallResult, AppError> {
    use crate::services::istore::{DebInstaller, RpmInstaller};
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().uninstall(app_id).await,
        InstallerKind::Deb => DebInstaller::new().uninstall(app_id).await,
        InstallerKind::Rpm => RpmInstaller::new().uninstall(app_id).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "macos",
    target_os = "linux"
)))]
async fn dispatch_uninstaller(
    kind: InstallerKind,
    app_id: i64,
) -> Result<crate::services::istore::UninstallResult, AppError> {
    match kind {
        InstallerKind::PortableZip => PortableZipInstaller::new().uninstall(app_id).await,
        _ => Err(AppError::InvalidInput(
            "installer not available on this platform".into(),
        )),
    }
}
