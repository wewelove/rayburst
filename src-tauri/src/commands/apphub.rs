use crate::error::AppError;
use crate::services::apphub::downloads::apphub_download_dir;
use crate::services::apphub::{
    download_gid,
    installer::portable::app_install_root,
    installer::InstallerRegistry,
    mark_status,
    models::{
        AppHubApp, AppHubAsset, AppHubDownload, AppHubInstalledApp, AppHubRelease, DownloadStatus,
        SearchRepositoriesParams,
    },
    AppHubDownloadService, AssetMatcher, GitHubClient,
};
use crate::services::tasks::TaskServiceState;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

/// GitHub 仓库搜索请求。
#[derive(Debug, Deserialize)]
pub struct SearchRepositoriesInput {
    pub query: String,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub license: Option<String>,
    pub language: Option<String>,
    /// 可选 ETag，用于条件请求；前端持久化后下次回传。
    pub etag: Option<String>,
}

/// GitHub 仓库搜索响应。
#[derive(Debug, Serialize)]
pub struct SearchRepositoriesOutput {
    pub items: Vec<AppHubApp>,
    pub total_count: i32,
    pub incomplete_results: bool,
    pub page: u32,
    pub per_page: u32,
    pub etag: Option<String>,
    pub not_modified: bool,
}

/// 搜索 GitHub 开源仓库。
#[tauri::command]
pub async fn apphub_search_repositories(
    app: AppHandle,
    _state: State<'_, crate::database::DatabaseState>,
    input: SearchRepositoriesInput,
) -> Result<SearchRepositoriesOutput, AppError> {
    let page = input.page.unwrap_or(1);
    let per_page = input.per_page.unwrap_or(20).clamp(1, 100);

    // 从偏好设置读取 GitHub Token 与代理。
    let (token, proxy) = read_github_credentials(&app)?;

    let mut client = GitHubClient::new(token, proxy, input.etag.clone())?;
    let params = SearchRepositoriesParams {
        query: input.query,
        page,
        per_page,
        sort: input.sort,
        order: input.order,
        license: input.license,
        language: input.language,
    };
    let (resp, etag, not_modified) = client.search_repositories(&params).await?;

    let items: Vec<AppHubApp> = resp
        .items
        .into_iter()
        .map(|r| AppHubApp {
            id: r.id as i64,
            github_repo_id: r.id as i64,
            owner: r.owner.login,
            repo: r.name,
            name: r.full_name,
            description: r.description,
            homepage: r.homepage,
            license: r.license.and_then(|l| l.name),
            default_branch: r.default_branch,
            stars: r.stargazers_count as i32,
            forks: r.forks_count as i32,
            language: r.language,
            is_favorite: false,
            created_at: r
                .updated_at
                .as_ref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.with_timezone(&chrono::Utc)),
            updated_at: r
                .updated_at
                .as_ref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.with_timezone(&chrono::Utc)),
            avatar_url: r.owner.avatar_url,
        })
        .collect();

    Ok(SearchRepositoriesOutput {
        items,
        total_count: resp.total_count,
        incomplete_results: resp.incomplete_results,
        page,
        per_page,
        etag: client.etag().or(etag),
        not_modified,
    })
}

/// 获取仓库详情。
#[tauri::command]
pub async fn apphub_get_repository(
    app: AppHandle,
    state: State<'_, crate::database::DatabaseState>,
    owner: String,
    repo: String,
) -> Result<AppHubApp, AppError> {
    let (token, proxy) = read_github_credentials(&app)?;
    let mut client = GitHubClient::new(token, proxy, None)?;
    let (r, _etag, _nm) = client.get_repository(&owner, &repo).await?;
    let github_repo_id = r.id as i64;

    // 从本地库读取是否已收藏及数据库行 ID（用于删除等操作）。
    let db_row = {
        let mut conn = state.0.connection().await?;
        find_app_by_github_id(&mut conn, github_repo_id)?
    };

    Ok(AppHubApp {
        id: db_row.as_ref().map_or(github_repo_id, |a| a.id),
        github_repo_id: r.id as i64,
        owner: r.owner.login,
        repo: r.name,
        name: r.full_name,
        description: r.description,
        homepage: r.homepage,
        license: r.license.and_then(|l| l.name),
        default_branch: r.default_branch,
        stars: r.stargazers_count as i32,
        forks: r.forks_count as i32,
        language: r.language,
        is_favorite: db_row.as_ref().is_some_and(|a| a.is_favorite),
        created_at: r
            .updated_at
            .as_ref()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&chrono::Utc)),
        updated_at: r
            .updated_at
            .as_ref()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.with_timezone(&chrono::Utc)),
        avatar_url: r.owner.avatar_url,
    })
}

/// 列出 Release。
#[derive(Debug, Deserialize)]
pub struct GetReleasesInput {
    pub owner: String,
    pub repo: String,
    pub etag: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GetReleasesOutput {
    pub releases: Vec<AppHubRelease>,
    pub etag: Option<String>,
    pub not_modified: bool,
}

#[tauri::command]
pub async fn apphub_get_releases(
    app: AppHandle,
    _state: State<'_, crate::database::DatabaseState>,
    input: GetReleasesInput,
) -> Result<GetReleasesOutput, AppError> {
    let (token, proxy) = read_github_credentials(&app)?;
    let mut client = GitHubClient::new(token, proxy, input.etag.clone())?;
    let (releases, etag, not_modified) = client.get_releases(&input.owner, &input.repo).await?;
    let out: Vec<AppHubRelease> = releases
        .into_iter()
        .map(|r| AppHubRelease {
            id: r.id as i64,
            app_id: 0, // 填充由调用方在入库时设定
            tag_name: r.tag_name.clone(),
            version: Some(r.tag_name.clone()),
            release_name: r.name,
            release_url: Some(r.html_url),
            published_at: r
                .published_at
                .as_ref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|d| d.with_timezone(&chrono::Utc)),
            is_prerelease: r.is_prerelease,
            is_draft: r.is_draft,
            body: r.body,
            etag: etag.clone(),
            fetched_at: Some(chrono::Utc::now()),
        })
        .collect();
    Ok(GetReleasesOutput {
        releases: out,
        etag: client.etag().or(etag),
        not_modified,
    })
}

/// 获取 Release 资产。
#[derive(Debug, Deserialize)]
pub struct GetReleaseAssetsInput {
    pub release_id: u64,
    pub etag: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GetReleaseAssetsOutput {
    pub assets: Vec<AppHubAsset>,
    pub etag: Option<String>,
    pub not_modified: bool,
}

#[tauri::command]
pub async fn apphub_get_release_assets(
    app: AppHandle,
    _state: State<'_, crate::database::DatabaseState>,
    input: GetReleaseAssetsInput,
) -> Result<GetReleaseAssetsOutput, AppError> {
    let (token, proxy) = read_github_credentials(&app)?;
    let mut client = GitHubClient::new(token, proxy, input.etag.clone())?;
    let (assets, etag, not_modified) = client.get_release_assets(input.release_id).await?;
    let out: Vec<AppHubAsset> = assets
        .into_iter()
        .map(|a| AppHubAsset {
            id: a.id as i64,
            release_id: 0,
            github_asset_id: a.id as i64,
            name: a.name,
            download_url: a.browser_download_url,
            content_type: a.content_type,
            size: a.size as i64,
            platform: None,
            architecture: None,
            package_format: None,
            checksum_algorithm: None,
            checksum_value: None,
            match_confidence: None,
            downloaded_at: None,
        })
        .collect();
    Ok(GetReleaseAssetsOutput {
        assets: out,
        etag: client.etag().or(etag),
        not_modified,
    })
}

/// 将 GitHub 仓库添加到本地应用库（幂等：已存在则返回现有记录）。
#[derive(Debug, Deserialize)]
pub struct AddAppInput {
    pub github_repo_id: i64,
    pub owner: String,
    pub repo: String,
    pub name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub default_branch: Option<String>,
    pub stars: Option<i32>,
    pub forks: Option<i32>,
}

#[tauri::command]
pub async fn apphub_add_app(
    state: State<'_, crate::database::DatabaseState>,
    input: AddAppInput,
) -> Result<AppHubApp, AppError> {
    let mut conn = state.0.connection().await?;
    // 幂等：按 github_repo_id 查找现有记录。
    if let Some(existing) = find_app_by_github_id(&mut conn, input.github_repo_id)? {
        return Ok(existing);
    }
    let github_repo_id = input.github_repo_id;
    let owner = input.owner.clone();
    let repo = input.repo.clone();
    let name = input.name.clone();
    let description = input.description.clone();
    let homepage = input.homepage.clone();
    let license = input.license.clone();
    let default_branch = input
        .default_branch
        .clone()
        .unwrap_or_else(|| "main".to_string());
    let stars = input.stars.unwrap_or(0);
    let forks = input.forks.unwrap_or(0);
    conn.execute(
        "INSERT INTO apphub_apps (github_repo_id, owner, repo, name, description, homepage, license, default_branch, stars, forks)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            github_repo_id,
            owner,
            repo,
            name,
            description,
            homepage,
            license,
            default_branch,
            stars,
            forks,
        ],
    )?;
    let id = conn.last_insert_rowid();
    Ok(AppHubApp {
        id,
        github_repo_id,
        owner,
        repo,
        name,
        description,
        homepage,
        license,
        default_branch,
        stars,
        forks,
        is_favorite: false,
        created_at: None,
        updated_at: None,
        language: None,
        avatar_url: None,
    })
}

/// 列出应用库。
#[derive(Debug, Serialize)]
pub struct LibraryItem {
    pub app: AppHubApp,
    pub latest_release: Option<AppHubRelease>,
    pub library_status: String,
    pub installed_version: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListLibraryInput {
    pub filter: Option<String>, // all|installed|updatable|favorite
}

#[tauri::command]
pub async fn apphub_list_library(
    state: State<'_, crate::database::DatabaseState>,
    input: ListLibraryInput,
) -> Result<Vec<LibraryItem>, AppError> {
    let conn = state.0.connection().await?;
    let filter = input.filter.as_deref().unwrap_or("all");
    let mut query = String::from(
        "SELECT id, github_repo_id, owner, repo, name, description, homepage, license, default_branch, stars, forks, is_favorite, created_at, updated_at FROM apphub_apps"
    );
    match filter {
        "installed" => {
            query.push_str(" WHERE id IN (SELECT app_id FROM apphub_installed_apps)");
        }
        "updatable" => {
            // 简化：有安装记录即视为可更新判断交由前端比较版本
            query.push_str(" WHERE id IN (SELECT app_id FROM apphub_installed_apps)");
        }
        "favorite" => {
            query.push_str(" WHERE is_favorite = 1");
        }
        _ => {}
    }
    query.push_str(" ORDER BY updated_at DESC");
    let mut stmt = conn.prepare(&query)?;
    let rows = stmt.query_map(rusqlite::params![], |row| {
        let is_fav: i64 = row.get(11)?;
        Ok(AppHubApp {
            id: row.get(0)?,
            github_repo_id: row.get(1)?,
            owner: row.get(2)?,
            repo: row.get(3)?,
            name: row.get(4)?,
            description: row.get(5)?,
            homepage: row.get(6)?,
            license: row.get(7)?,
            default_branch: row.get(8)?,
            stars: row.get(9)?,
            forks: row.get(10)?,
            is_favorite: is_fav == 1,
            created_at: None,
            updated_at: None,
            language: None,
            avatar_url: None,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        let app = r?;
        out.push(LibraryItem {
            latest_release: None,
            library_status: if app.is_favorite {
                "installed".to_string()
            } else {
                "not_installed".to_string()
            },
            installed_version: None,
            app,
        });
    }
    Ok(out)
}

/// 切换收藏。
#[derive(Debug, Deserialize)]
pub struct ToggleFavoriteInput {
    pub app_id: i64,
    pub favorite: bool,
}

#[tauri::command]
pub async fn apphub_toggle_favorite(
    state: State<'_, crate::database::DatabaseState>,
    input: ToggleFavoriteInput,
) -> Result<(), AppError> {
    let conn = state.0.connection().await?;
    let fav: i64 = if input.favorite { 1 } else { 0 };
    conn.execute(
        "UPDATE apphub_apps SET is_favorite = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        rusqlite::params![fav, input.app_id],
    )?;
    Ok(())
}

/// 从库中移除应用。
#[tauri::command]
pub async fn apphub_remove_app(
    state: State<'_, crate::database::DatabaseState>,
    app_id: i64,
) -> Result<(), AppError> {
    let conn = state.0.connection().await?;
    conn.execute(
        "DELETE FROM apphub_apps WHERE id = ?1",
        rusqlite::params![app_id],
    )?;
    Ok(())
}

/// AssetMatcher 匹配请求。
#[derive(Debug, Deserialize)]
pub struct MatchAssetsInput {
    pub platform: Option<String>,     // windows|macos|linux
    pub architecture: Option<String>, // x64|arm64|x86|universal
    pub assets: Vec<AppHubAsset>,
}

#[tauri::command]
pub fn apphub_match_assets(
    input: MatchAssetsInput,
) -> Result<crate::services::apphub::models::AssetMatchResult, AppError> {
    let platform = input
        .platform
        .as_deref()
        .map(parse_platform)
        .unwrap_or_else(|| AssetMatcher::current().platform());
    let architecture = input
        .architecture
        .as_deref()
        .map(parse_architecture)
        .unwrap_or_else(|| AssetMatcher::current().architecture());
    let matcher = AssetMatcher::for_target(platform, architecture);
    Ok(matcher.match_assets(&input.assets))
}

/// 开始下载。
#[derive(Debug, Deserialize)]
pub struct StartDownloadInput {
    pub app_id: i64,
    pub release_id: Option<i64>,
    pub asset_id: Option<i64>,
    pub url: String,
    pub file_name: String,
    #[serde(default)]
    pub save_dir: Option<String>,
}

#[tauri::command]
pub async fn apphub_start_download(
    db: State<'_, crate::database::DatabaseState>,
    task_service: State<'_, TaskServiceState>,
    input: StartDownloadInput,
) -> Result<AppHubDownload, AppError> {
    let save_dir = input.save_dir.clone().unwrap_or_else(|| {
        apphub_download_dir()
            .unwrap_or_else(|_| std::env::temp_dir().join("rayburst-apphub"))
            .to_string_lossy()
            .to_string()
    });
    // 确保目录存在。
    std::fs::create_dir_all(&save_dir)
        .map_err(|e| AppError::Io(format!("failed to create apphub download dir: {e}")))?;

    AppHubDownloadService::submit_download(
        &db,
        &task_service.0,
        input.app_id,
        input.release_id,
        input.asset_id,
        &input.url,
        &input.file_name,
        &save_dir,
    )
    .await
}

/// 取消下载。
#[derive(Debug, Deserialize)]
pub struct DownloadIdInput {
    pub download_id: String,
}

#[tauri::command]
pub async fn apphub_cancel_download(
    db: State<'_, crate::database::DatabaseState>,
    task_service: State<'_, TaskServiceState>,
    input: DownloadIdInput,
) -> Result<(), AppError> {
    let id = Uuid::parse_str(&input.download_id)
        .map_err(|_| AppError::InvalidInput("invalid download id".to_string()))?;
    // 先读取 GID 并释放 DB 锁，再调用 Aria2（保证 future 可 Send）。
    let gid = {
        let conn = db.0.connection().await?;
        download_gid(&conn, id)?
            .ok_or_else(|| AppError::NotFound(format!("download {id} has no aria2 gid")))?
    };
    let _ = task_service.0.force_pause(&gid).await;
    // 重新获取 DB 锁，标记 cancelled。
    {
        let conn = db.0.connection().await?;
        mark_status(&conn, id, DownloadStatus::Cancelled)?;
    }
    Ok(())
}

/// 暂停下载。
#[tauri::command]
pub async fn apphub_pause_download(
    db: State<'_, crate::database::DatabaseState>,
    task_service: State<'_, TaskServiceState>,
    input: DownloadIdInput,
) -> Result<(), AppError> {
    let id = Uuid::parse_str(&input.download_id)
        .map_err(|_| AppError::InvalidInput("invalid download id".to_string()))?;
    let gid = {
        let conn = db.0.connection().await?;
        download_gid(&conn, id)?
            .ok_or_else(|| AppError::NotFound(format!("download {id} has no aria2 gid")))?
    };
    task_service.0.force_pause(&gid).await?;
    {
        let conn = db.0.connection().await?;
        mark_status(&conn, id, DownloadStatus::Paused)?;
    }
    Ok(())
}

/// 恢复下载。
#[derive(Debug, Deserialize)]
pub struct ResumeDownloadInput {
    pub download_id: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub save_dir: Option<String>,
}

#[tauri::command]
pub async fn apphub_resume_download(
    db: State<'_, crate::database::DatabaseState>,
    task_service: State<'_, TaskServiceState>,
    input: ResumeDownloadInput,
) -> Result<AppHubDownload, AppError> {
    let id = Uuid::parse_str(&input.download_id)
        .map_err(|_| AppError::InvalidInput("invalid download id".to_string()))?;
    let gid = {
        let conn = db.0.connection().await?;
        download_gid(&conn, id)?
            .ok_or_else(|| AppError::NotFound(format!("download {id} has no aria2 gid")))?
    };
    task_service.0.unpause(&gid).await?;
    let result = {
        let conn = db.0.connection().await?;
        mark_status(&conn, id, DownloadStatus::Downloading)?;
        AppHubDownloadService::get_download(&conn, id)
    };
    result
}

/// 列出应用下载记录。
#[tauri::command]
pub async fn apphub_get_downloads(
    db: State<'_, crate::database::DatabaseState>,
    app_id: i64,
) -> Result<Vec<AppHubDownload>, AppError> {
    let conn = db.0.connection().await?;
    AppHubDownloadService::list_downloads_for_app(&conn, app_id)
}

/// 从偏好设置读取 GitHub Token 与代理。
fn read_github_credentials(app: &AppHandle) -> Result<(Option<String>, Option<String>), AppError> {
    let store = app
        .store("config.json")
        .map_err(|e| AppError::Store(format!("failed to open config store: {e}")))?;
    let prefs = store.get("preferences");
    let token = prefs
        .as_ref()
        .and_then(|p| p.get("githubToken"))
        .and_then(|v| v.as_str())
        .map(String::from);
    // 复用现有 proxy 字符串（若有）。
    let proxy = prefs
        .as_ref()
        .and_then(|p| p.get("proxy"))
        .and_then(|v| v.as_str());
    let proxy_uri = proxy.filter(|s| !s.is_empty()).map(String::from);
    Ok((token, proxy_uri))
}

fn find_app_by_github_id(
    conn: &mut Connection,
    github_repo_id: i64,
) -> Result<Option<AppHubApp>, AppError> {
    let row = conn.query_row(
        "SELECT id, github_repo_id, owner, repo, name, description, homepage, license, default_branch, stars, forks, is_favorite FROM apphub_apps WHERE github_repo_id = ?1",
        rusqlite::params![github_repo_id],
        |row| Ok(AppHubApp {
            id: row.get(0)?,
            github_repo_id: row.get(1)?,
            owner: row.get(2)?,
            repo: row.get(3)?,
            name: row.get(4)?,
            description: row.get(5)?,
            homepage: row.get(6)?,
            license: row.get(7)?,
            default_branch: row.get(8)?,
            stars: row.get(9)?,
            forks: row.get(10)?,
            is_favorite: row.get::<_, i64>(11)? == 1,
            created_at: None,
            updated_at: None,
            language: None,
            avatar_url: None,
        }),
    ).optional()?;
    Ok(row)
}

fn parse_platform(s: &str) -> crate::services::apphub::models::TargetPlatform {
    match s.to_lowercase().as_str() {
        "windows" => crate::services::apphub::models::TargetPlatform::Windows,
        "macos" | "mac" | "darwin" => crate::services::apphub::models::TargetPlatform::MacOS,
        "linux" => crate::services::apphub::models::TargetPlatform::Linux,
        _ => crate::services::apphub::models::TargetPlatform::Unknown,
    }
}

fn parse_architecture(s: &str) -> crate::services::apphub::models::TargetArchitecture {
    match s.to_lowercase().as_str() {
        "x64" | "x86_64" | "amd64" => crate::services::apphub::models::TargetArchitecture::X64,
        "arm64" | "aarch64" => crate::services::apphub::models::TargetArchitecture::Arm64,
        "x86" | "i686" | "i386" => crate::services::apphub::models::TargetArchitecture::X86,
        "universal" => crate::services::apphub::models::TargetArchitecture::Universal,
        _ => crate::services::apphub::models::TargetArchitecture::Unknown,
    }
}

// ── 安装 / 卸载 命令 ─────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct StartInstallInput {
    pub app_id: i64,
    pub download_id: String,
    /// 可选：覆盖从 Release 推断的版本号。
    pub version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InstallResultOutput {
    pub install_path: String,
    pub installed_version: String,
    pub installed_files: Vec<String>,
    pub is_fresh_install: bool,
    pub install_type: String,
}

#[derive(Debug, Deserialize)]
pub struct UninstallInput {
    pub app_id: i64,
}

#[derive(Debug, Serialize)]
pub struct UninstallResultOutput {
    pub removed_files: Vec<String>,
    pub removed_dirs: Vec<String>,
    pub user_data_preserved: bool,
}

/// 安装类型与包格式的双向映射。
fn install_type_from_format(fmt: crate::services::apphub::models::PackageFormat) -> String {
    match fmt {
        crate::services::apphub::models::PackageFormat::Zip => "PortableZip".to_string(),
        crate::services::apphub::models::PackageFormat::AppImage => "PortableAppImage".to_string(),
        _ => format!("{fmt:?}"),
    }
}

fn format_from_install_type(
    install_type: &str,
) -> Option<crate::services::apphub::models::PackageFormat> {
    match install_type {
        "PortableZip" => Some(crate::services::apphub::models::PackageFormat::Zip),
        "PortableAppImage" => Some(crate::services::apphub::models::PackageFormat::AppImage),
        _ => None,
    }
}

#[tauri::command]
pub async fn apphub_install(
    db: State<'_, crate::database::DatabaseState>,
    input: StartInstallInput,
) -> Result<InstallResultOutput, AppError> {
    let download_id = Uuid::parse_str(&input.download_id)
        .map_err(|_| AppError::InvalidInput("invalid download id".to_string()))?;

    // 1. 从数据库读取下载记录、资产、应用（释放 DB 锁后再做文件操作）。
    let (download, asset, _app) = {
        let conn = db.0.connection().await?;
        let download = AppHubDownloadService::get_download(&conn, download_id)
            .map_err(|e| AppError::NotFound(format!("download not found: {e}")))?;
        if download.status != crate::services::apphub::models::DownloadStatus::Completed {
            return Err(AppError::InvalidInput(format!(
                "download {} is not completed (status={:?})",
                download_id, download.status
            )));
        }
        let file_path = download
            .file_path
            .clone()
            .ok_or_else(|| AppError::InvalidInput("download has no file path".to_string()))?;
        if !std::path::Path::new(&file_path).exists() {
            return Err(AppError::NotFound(format!(
                "downloaded file missing: {file_path}"
            )));
        }
        let asset_id = download
            .asset_id
            .ok_or_else(|| AppError::InvalidInput("download has no asset".to_string()))?;
        let asset = conn.query_row(
            "SELECT id, release_id, github_asset_id, name, download_url, content_type, size, platform, architecture, package_format, checksum_algorithm, checksum_value, match_confidence, downloaded_at FROM apphub_assets WHERE id = ?1",
            rusqlite::params![asset_id],
            |row| Ok(AppHubAsset {
                id: row.get(0)?,
                release_id: row.get(1)?,
                github_asset_id: row.get(2)?,
                name: row.get(3)?,
                download_url: row.get(4)?,
                content_type: row.get(5)?,
                size: row.get(6)?,
                platform: row.get(7)?,
                architecture: row.get(8)?,
                package_format: row.get::<_, Option<String>>(9)?,
                checksum_algorithm: row.get(10)?,
                checksum_value: row.get(11)?,
                match_confidence: row.get(12)?,
                downloaded_at: row.get(13)?,
            }),
        ).map_err(|e| AppError::NotFound(format!("asset not found: {e}")))?;
        let app = conn.query_row(
            "SELECT id, github_repo_id, owner, repo, name, description, homepage, license, default_branch, stars, forks, is_favorite FROM apphub_apps WHERE id = ?1",
            rusqlite::params![download.app_id],
            |row| Ok(AppHubApp {
                id: row.get(0)?,
                github_repo_id: row.get(1)?,
                owner: row.get(2)?,
                repo: row.get(3)?,
                name: row.get(4)?,
                description: row.get(5)?,
                homepage: row.get(6)?,
                license: row.get(7)?,
                default_branch: row.get(8)?,
                stars: row.get(9)?,
                forks: row.get(10)?,
                is_favorite: row.get::<_, i64>(11)? == 1,
                created_at: None,
                updated_at: None,
                language: None,
                avatar_url: None,
            }),
        ).map_err(|e| AppError::NotFound(format!("app not found: {e}")))?;
        (download, asset, app)
    };

    if download.app_id != input.app_id {
        return Err(AppError::InvalidInput(
            "download does not belong to the specified app".to_string(),
        ));
    }

    let version = input.version.as_deref().unwrap_or("1.0.0");

    // 2. 按包格式选安装器。
    let registry = InstallerRegistry::default();
    let package_format_str = asset
        .package_format
        .as_deref()
        .ok_or_else(|| AppError::InvalidInput("asset has no package format".to_string()))?;
    let package_format = parse_package_format(Some(package_format_str));
    let installer = registry.for_format(package_format.clone()).ok_or_else(|| {
        AppError::InvalidInput(format!("no installer for format {package_format:?}"))
    })?;

    let app_install_root = app_install_root()?;
    let file_path = download
        .file_path
        .clone()
        .ok_or_else(|| AppError::InvalidInput("download has no file path".to_string()))?;
    let plan = installer.inspect(
        &asset,
        std::path::Path::new(&file_path),
        version,
        &app_install_root,
    )?;

    // 3. 执行安装（同步，不跨 await 持有 DB 锁）。
    let result = installer.install(plan)?;

    // 4. 写入安装记录。
    let conn = db.0.connection().await?;
    let install_type = install_type_from_format(package_format);
    let data_path =
        crate::services::apphub::installer::portable::user_data_dir(&result.install_dir)
            .to_string_lossy()
            .to_string();
    conn.execute(
        "INSERT INTO apphub_installed_apps (app_id, installed_version, install_type, install_path, data_path, uninstall_strategy, source_download_id, is_managed)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)",
        rusqlite::params![
            input.app_id,
            result.installed_version,
            install_type,
            result.install_dir.to_string_lossy().to_string(),
            data_path,
            "portable",
            download_id.to_string(),
        ],
    )?;

    Ok(InstallResultOutput {
        install_path: result.install_dir.to_string_lossy().to_string(),
        installed_version: result.installed_version,
        installed_files: result
            .installed_files
            .into_iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        is_fresh_install: result.is_fresh_install,
        install_type,
    })
}

#[tauri::command]
pub async fn apphub_uninstall(
    db: State<'_, crate::database::DatabaseState>,
    input: UninstallInput,
) -> Result<UninstallResultOutput, AppError> {
    // 1. 读取安装记录（释放 DB 锁后再做文件操作）。
    let installation = {
        let conn = db.0.connection().await?;
        type InstalledAppRow = Option<(i64, i64, String, String, String, String, String, String)>;
        let row: InstalledAppRow = conn.query_row(
            "SELECT id, app_id, installed_version, install_type, install_path, data_path, uninstall_strategy, source_download_id FROM apphub_installed_apps WHERE id = ?1",
            rusqlite::params![input.app_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?)),
        ).optional()?;
        let (
            id,
            app_id,
            installed_version,
            install_type,
            install_path,
            data_path,
            uninstall_strategy,
            source_download_id,
        ) = row.ok_or_else(|| {
            AppError::NotFound(format!("installed app {} not found", input.app_id))
        })?;
        if app_id != input.app_id {
            return Err(AppError::InvalidInput("app id mismatch".to_string()));
        }
        AppHubInstalledApp {
            id,
            app_id,
            installed_version: Some(installed_version),
            install_type: parse_install_type(&install_type),
            install_path,
            data_path: Some(data_path),
            uninstall_strategy: Some(uninstall_strategy),
            source_download_id: Uuid::parse_str(&source_download_id).ok(),
            is_managed: true,
            installed_at: None,
            updated_at: None,
        }
    };

    // 2. 按安装器卸载（同步，不跨 await 持有 DB 锁）。
    let fmt = format_from_install_type(installation.install_type.as_str()).ok_or_else(|| {
        AppError::InvalidInput(format!(
            "unknown install type: {}",
            installation.install_type.as_str()
        ))
    })?;
    let registry = InstallerRegistry::default();
    let installer = registry
        .for_format(fmt.clone())
        .ok_or_else(|| AppError::InvalidInput(format!("no installer for format {fmt:?}")))?;
    let uninstall_result = installer.uninstall(&installation)?;

    // 3. 删除安装记录。
    {
        let conn = db.0.connection().await?;
        conn.execute(
            "DELETE FROM apphub_installed_apps WHERE id = ?1",
            rusqlite::params![input.app_id],
        )?;
    }

    Ok(UninstallResultOutput {
        removed_files: uninstall_result
            .removed_files
            .into_iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        removed_dirs: uninstall_result
            .removed_dirs
            .into_iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        user_data_preserved: uninstall_result.user_data_preserved,
    })
}

fn parse_package_format(s: Option<&str>) -> crate::services::apphub::models::PackageFormat {
    // ── 更新检查命令 ─────────────────────────────────────────────

    #[allow(dead_code)]
    #[derive(Debug, Deserialize)]
    pub struct CheckUpdateInput {
        pub app_id: i64,
    }

    #[derive(Debug, Serialize)]
    pub struct CheckUpdateOutput {
        pub has_update: bool,
        pub current_version: String,
        pub latest_version: String,
        pub latest_release: Option<AppHubRelease>,
        pub update_available: bool,
    }

    #[allow(dead_code, non_local_definitions)]
    #[tauri::command]
    pub async fn apphub_check_updates(
        app_handle: AppHandle,
        db: State<'_, crate::database::DatabaseState>,

        input: CheckUpdateInput,
    ) -> Result<CheckUpdateOutput, AppError> {
        let conn = db.0.connection().await?;
        let installation: Option<(String, String, String, i64)> = conn.query_row(
        "SELECT installed_version, install_type, install_path, app_id FROM apphub_installed_apps WHERE id = ?1",
        rusqlite::params![input.app_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    ).optional()?;
        let (installed_version, _install_type, _install_path, app_id) =
            installation.ok_or_else(|| {
                AppError::NotFound(format!("installed app {} not found", input.app_id))
            })?;
        if app_id != input.app_id {
            return Err(AppError::InvalidInput("app id mismatch".to_string()));
        }

        let app: Option<(String, String)> = conn
            .query_row(
                "SELECT owner, repo FROM apphub_apps WHERE id = ?1",
                rusqlite::params![input.app_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let (owner, repo) =
            app.ok_or_else(|| AppError::NotFound(format!("app {} not found", input.app_id)))?;

        let (token, proxy) = read_github_credentials(&app_handle)?;
        let mut client = GitHubClient::new(token, proxy, None)?;
        let (releases, _etag, _nm) = client.get_releases(&owner, &repo).await?;
        let latest = releases
            .into_iter()
            .next()
            .ok_or_else(|| AppError::NotFound(format!("no releases found for {owner}/{repo}")))?;

        let latest_version = latest.tag_name.clone();
        let has_update = latest_version != installed_version;

        Ok(CheckUpdateOutput {
            has_update,
            current_version: installed_version,
            latest_version,
            latest_release: None,
            update_available: has_update,
        })
    }

    // UPDATE_COMMANDS_PLACEHOLDER
    match s.unwrap_or("") {
        "Zip" => crate::services::apphub::models::PackageFormat::Zip,
        "AppImage" => crate::services::apphub::models::PackageFormat::AppImage,
        "Dmg" => crate::services::apphub::models::PackageFormat::Dmg,
        "Msi" => crate::services::apphub::models::PackageFormat::Msi,
        "Pkg" => crate::services::apphub::models::PackageFormat::Pkg,
        "Deb" => crate::services::apphub::models::PackageFormat::Deb,
        "Rpm" => crate::services::apphub::models::PackageFormat::Rpm,
        "Exe" => crate::services::apphub::models::PackageFormat::Exe,
        "TarGz" => crate::services::apphub::models::PackageFormat::TarGz,
        _ => crate::services::apphub::models::PackageFormat::Unknown,
    }
}

fn parse_install_type(s: &str) -> crate::services::apphub::models::InstallType {
    match s {
        "PortableZip" => crate::services::apphub::models::InstallType::PortableZip,
        "PortableAppImage" => crate::services::apphub::models::InstallType::PortableAppImage,
        "Dmg" => crate::services::apphub::models::InstallType::Dmg,
        "Msi" => crate::services::apphub::models::InstallType::Msi,
        "Pkg" => crate::services::apphub::models::InstallType::Pkg,
        "Deb" => crate::services::apphub::models::InstallType::Deb,
        "Rpm" => crate::services::apphub::models::InstallType::Rpm,
        "Exe" => crate::services::apphub::models::InstallType::Exe,
        _ => crate::services::apphub::models::InstallType::Unknown,
    }
}

// ─── 批量更新命令 ─────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct UpdateAllInput {}

#[derive(Debug, Serialize)]
pub struct AppHubUpdateResult {
    pub app_id: i64,
    pub app_name: String,
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub download_started: bool,
}

#[derive(Debug, Serialize)]
pub struct UpdateAllOutput {
    pub total_checked: i64,
    pub updates_found: i64,
    pub updates_started: i64,
    pub results: Vec<AppHubUpdateResult>,
}

#[tauri::command]
pub async fn apphub_update_all(
    app_handle: AppHandle,
    db: State<'_, crate::database::DatabaseState>,
    task_service: State<'_, crate::services::tasks::TaskServiceState>,
) -> Result<UpdateAllOutput, AppError> {
    let conn = db.0.connection().await?;

    // 查出所有已安装应用及其仓库信息
    let installed_apps: Vec<(i64, String, String, String, String)> = {
        let mut stmt = conn.prepare(
            "SELECT ia.id, a.owner, a.repo, a.name, ia.installed_version
             FROM apphub_installed_apps ia
             JOIN apphub_apps a ON ia.app_id = a.id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    let (token, proxy) = read_github_credentials(&app_handle)?;
    let mut client = GitHubClient::new(token, proxy, None)?;

    let matcher = AssetMatcher::for_target(
        AssetMatcher::current().platform(),
        AssetMatcher::current().architecture(),
    );

    let mut results: Vec<AppHubUpdateResult> = Vec::new();
    let mut updates_found: i64 = 0;
    let mut updates_started: i64 = 0;

    for (app_id, owner, repo, name, installed_version) in installed_apps.clone().into_iter() {
        let (releases, _etag, _nm) = client.get_releases(&owner, &repo).await?;
        let latest = releases.into_iter().next();

        let latest_version = latest
            .as_ref()
            .map(|r| r.tag_name.clone())
            .unwrap_or_default();
        let update_available = latest
            .as_ref()
            .is_some_and(|r| r.tag_name != installed_version);

        if !update_available {
            results.push(AppHubUpdateResult {
                app_id,
                app_name: name,
                current_version: installed_version,
                latest_version,
                update_available: false,
                download_started: false,
            });
            continue;
        }

        updates_found += 1;

        // 获取该 release 的资产，匹配最适合当前平台的安装包
        let release_id: u64 = latest.expect("release should exist").id;
        let (assets, _etag, _nm) = client.get_release_assets(release_id).await?;

        let apphub_assets: Vec<crate::services::apphub::models::AppHubAsset> = assets
            .into_iter()
            .map(|a| crate::services::apphub::models::AppHubAsset {
                id: a.id as i64,
                release_id: release_id as i64,
                github_asset_id: a.id as i64,
                name: a.name,
                download_url: a.browser_download_url,
                content_type: a.content_type,
                size: a.size as i64,
                platform: None,
                architecture: None,
                package_format: None,
                checksum_algorithm: None,
                checksum_value: None,
                match_confidence: None,
                downloaded_at: None,
            })
            .collect();

        let match_result = matcher.match_assets(&apphub_assets);

        let mut download_started = false;
        if let Some(best_asset) = match_result.recommended.as_ref() {
            let file_name = best_asset.name.clone();
            let save_dir = apphub_download_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("rayburst-apphub"))
                .to_string_lossy()
                .to_string();

            let download_result =
                crate::services::apphub::downloads::AppHubDownloadService::submit_download(
                    &db,
                    &task_service.0,
                    app_id,
                    Some(release_id as i64),
                    Some(best_asset.id),
                    &best_asset.download_url,
                    &file_name,
                    &save_dir,
                )
                .await;

            if download_result.is_ok() {
                updates_started += 1;
                download_started = true;
            }
        }

        results.push(AppHubUpdateResult {
            app_id,
            app_name: name,
            current_version: installed_version,
            latest_version,
            update_available: true,
            download_started,
        });
    }

    Ok(UpdateAllOutput {
        total_checked: installed_apps.len() as i64,
        updates_found,
        updates_started,
        results,
    })
}
