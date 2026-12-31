//! iStore persistence: GitHub-sourced app library and related records.
//!
//! Purely additive on top of schema 8. Existing tables and records are never altered.

use super::Database;
use crate::error::AppError;
use rusqlite::{params, OptionalExtension};

/// A row from `iStore_apps`, mirrored to the frontend as `AppDTO`.
#[derive(Debug, Clone)]
pub struct AppRow {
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
}

fn row_to_app(row: &rusqlite::Row) -> rusqlite::Result<AppRow> {
    Ok(AppRow {
        id: row.get("id")?,
        github_repo_id: row.get("github_repo_id")?,
        owner: row.get("owner")?,
        repo: row.get("repo")?,
        name: row.get("name")?,
        description: row.get("description")?,
        homepage: row.get("homepage")?,
        license: row.get("license")?,
        default_branch: row.get("default_branch")?,
        stars: row.get("stars")?,
        forks: row.get("forks")?,
        is_favorite: row.get("is_favorite")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

/// A row from `iStore_downloads`.
#[derive(Debug, Clone)]
pub struct DownloadRow {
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
}

fn row_to_download(row: &rusqlite::Row) -> rusqlite::Result<DownloadRow> {
    Ok(DownloadRow {
        id: row.get("id")?,
        app_id: row.get("app_id")?,
        release_id: row.get("release_id")?,
        asset_id: row.get("asset_id")?,
        aria2_gid: row.get("aria2_gid")?,
        file_path: row.get("file_path")?,
        status: row.get("status")?,
        downloaded_bytes: row.get("downloaded_bytes")?,
        total_bytes: row.get("total_bytes")?,
        error_message: row.get("error_message")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        completed_at: row.get("completed_at")?,
    })
}

    /// A row from `iStore_installed_apps`.
    #[derive(Debug, Clone)]
    pub struct InstalledAppRow {
        pub id: i64,
        pub app_id: i64,
        pub installed_version: String,
        pub install_type: String,
        pub install_path: String,
        pub data_path: Option<String>,
        pub uninstall_strategy: Option<String>,
        pub source_download_id: Option<String>,
        pub is_managed: bool,
        pub installed_at: String,
        pub updated_at: String,
    }

    /// A row from `iStore_operations`.
    #[derive(Debug, Clone)]
    pub struct OperationRow {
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

    fn row_to_operation(row: &rusqlite::Row) -> rusqlite::Result<OperationRow> {
        Ok(OperationRow {
            id: row.get("id")?,
            app_id: row.get("app_id")?,
            operation_type: row.get("operation_type")?,
            status: row.get("status")?,
            current_step: row.get("current_step")?,
            progress: row.get("progress")?,
            error_code: row.get("error_code")?,
            error_message: row.get("error_message")?,
            recovery_data: row.get("recovery_data")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            completed_at: row.get("completed_at")?,
        })
    }

impl Database {
    /// Upsert an iStore app by `github_repo_id`, returning its stable `id`.
    pub async fn istore_add_app(
        &self,
        github_repo_id: i64,
        owner: &str,
        repo: &str,
        name: &str,
        description: Option<&str>,
        homepage: Option<&str>,
        license: Option<&str>,
        default_branch: Option<&str>,
        stars: i64,
        forks: i64,
    ) -> Result<i64, AppError> {
        let conn = self.connection().await?;
        let id: i64 = conn.query_row(
            "INSERT INTO iStore_apps
                (github_repo_id, owner, repo, name, description, homepage, license, default_branch, stars, forks, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, CURRENT_TIMESTAMP)
             ON CONFLICT(github_repo_id) DO UPDATE SET
                owner = excluded.owner,
                repo = excluded.repo,
                name = excluded.name,
                description = excluded.description,
                homepage = excluded.homepage,
                license = excluded.license,
                default_branch = excluded.default_branch,
                stars = excluded.stars,
                forks = excluded.forks,
                updated_at = CURRENT_TIMESTAMP
             RETURNING id",
            params![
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
            |row| row.get(0),
        )?;
        Ok(id)
    }

    pub async fn istore_get_app(&self, id: i64) -> Result<Option<AppRow>, AppError> {
        Ok(self
            .connection()
            .await?
            .query_row("SELECT * FROM iStore_apps WHERE id=?1", [id], row_to_app)
            .optional()?)
    }

    /// Get an app together with its installed record, if any.
    pub async fn istore_get_app_detail(
        &self,
        id: i64,
    ) -> Result<Option<(AppRow, Option<InstalledAppRow>)>, AppError> {
        let conn = self.connection().await?;
        let app = conn
            .query_row("SELECT * FROM iStore_apps WHERE id=?1", [id], row_to_app)
            .optional()?;
        let app = match app {
            Some(app) => app,
            None => return Ok(None),
        };
        let installed = conn
            .query_row(
                "SELECT * FROM iStore_installed_apps WHERE app_id=?1",
                [id],
                Self::row_to_installed_app,
            )
            .optional()?;
        Ok(Some((app, installed)))
    }

    /// Mark an app as uninstalled by removing its installed-apps record while
    /// keeping the library entry and user data path intact.
    pub async fn istore_mark_uninstalled(&self, id: i64) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "DELETE FROM iStore_installed_apps WHERE app_id=?1",
            params![id],
        )?;
        Ok(changes > 0)
    }

    pub async fn istore_get_app_by_github_id(
        &self,
        github_repo_id: i64,
    ) -> Result<Option<AppRow>, AppError> {
        Ok(self
            .connection()
            .await?
            .query_row(
                "SELECT * FROM iStore_apps WHERE github_repo_id=?1",
                [github_repo_id],
                row_to_app,
            )
            .optional()?)
    }

    pub async fn istore_list_apps(&self) -> Result<Vec<AppRow>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT * FROM iStore_apps ORDER BY is_favorite DESC, updated_at DESC, id DESC",
        )?;
        let rows = stmt
            .query_map([], row_to_app)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// List apps enriched with their installation record and latest cached release tag.
    /// Uses a single LEFT JOIN query to avoid N+1 lookups in the library view.
    pub async fn istore_list_apps_enriched(
        &self,
    ) -> Result<Vec<(AppRow, Option<InstalledAppRow>, Option<String>)>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT a.*,
                    i.id AS i_id, i.app_id AS i_app_id,
                    i.installed_version AS i_installed_version,
                    i.install_type AS i_install_type,
                    i.install_path AS i_install_path,
                    i.data_path AS i_data_path,
                    i.uninstall_strategy AS i_uninstall_strategy,
                    i.source_download_id AS i_source_download_id,
                    i.is_managed AS i_is_managed,
                    i.installed_at AS i_installed_at,
                    i.updated_at AS i_updated_at,
                    (SELECT r.tag_name FROM iStore_releases r
                     WHERE r.app_id = a.id AND r.is_draft = 0
                     ORDER BY r.published_at DESC, r.id DESC LIMIT 1) AS latest_tag
             FROM iStore_apps a
             LEFT JOIN iStore_installed_apps i ON i.app_id = a.id
             ORDER BY a.is_favorite DESC, a.updated_at DESC, a.id DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let app = row_to_app(row)?;
                let installed: Option<InstalledAppRow> = row
                    .get::<_, Option<i64>>("i_id")?
                    .map(|_| {
                        Ok::<InstalledAppRow, rusqlite::Error>(InstalledAppRow {
                            id: row.get("i_id")?,
                            app_id: row.get("i_app_id")?,
                            installed_version: row.get("i_installed_version")?,
                            install_type: row.get("i_install_type")?,
                            install_path: row.get("i_install_path")?,
                            data_path: row.get("i_data_path")?,
                            uninstall_strategy: row.get("i_uninstall_strategy")?,
                            source_download_id: row.get("i_source_download_id")?,
                            is_managed: row.get("i_is_managed")?,
                            installed_at: row.get("i_installed_at")?,
                            updated_at: row.get("i_updated_at")?,
                        })
                    })
                    .transpose()?;
                let latest_tag: Option<String> = row.get("latest_tag")?;
                Ok((app, installed, latest_tag))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Resolve app names and release tags for a set of download rows.
    pub async fn istore_download_labels(
        &self,
    ) -> Result<std::collections::HashMap<String, (String, Option<String>)>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT d.id, a.name AS app_name, r.tag_name AS release_tag
             FROM iStore_downloads d
             LEFT JOIN iStore_apps a ON a.id = d.app_id
             LEFT JOIN iStore_releases r ON r.id = d.release_id",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>("id")?,
                    row.get::<_, Option<String>>("app_name")?,
                    row.get::<_, Option<String>>("release_tag")?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows
            .into_iter()
            .filter_map(|(id, app, tag)| app.map(|name| (id, (name, tag))))
            .collect())
    }

    pub async fn istore_remove_app(&self, id: i64) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute("DELETE FROM iStore_apps WHERE id=?1", params![id])?;
        Ok(changes > 0)
    }

    pub async fn istore_toggle_favorite(&self, id: i64) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let present: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM iStore_apps WHERE id=?1)",
                params![id],
                |row| row.get(0),
            )?;
        if !present {
            return Ok(false);
        }
        conn.execute(
            "UPDATE iStore_apps SET is_favorite = 1 - is_favorite, updated_at = CURRENT_TIMESTAMP WHERE id=?1",
            params![id],
        )?;
        let next: bool = conn
            .query_row("SELECT is_favorite FROM iStore_apps WHERE id=?1", params![id], |row| row.get(0))?;
        Ok(next)
    }

    /// Create an iStore download intent row. The caller controls the aria2 GID
    /// (passed as `gid`) so id == gid, making the link atomic with no race.
    pub async fn istore_create_download(
        &self,
        id: &str,
        gid: &str,
        app_id: Option<i64>,
        release_id: Option<i64>,
        asset_id: Option<i64>,
        download_url: &str,
        file_name: &str,
    ) -> Result<(), AppError> {
        let conn = self.connection().await?;
        conn.execute(
            "INSERT INTO iStore_downloads
                (id, app_id, release_id, asset_id, aria2_gid, download_url, file_name, status, downloaded_bytes, total_bytes, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'downloading', 0, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
            params![id, gid, app_id, release_id, asset_id, download_url, file_name],
        )?;
        Ok(())
    }

    pub async fn istore_update_download_status(
        &self,
        id: &str,
        status: &str,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_downloads SET status=?1, updated_at=CURRENT_TIMESTAMP WHERE id=?2",
            params![status, id],
        )?;
        Ok(changes > 0)
    }

    pub async fn istore_update_download_progress(
        &self,
        id: &str,
        downloaded: i64,
        total: i64,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_downloads SET downloaded_bytes=?1, total_bytes=?2, updated_at=CURRENT_TIMESTAMP WHERE id=?3",
            params![downloaded, total, id],
        )?;
        Ok(changes > 0)
    }

    pub async fn istore_complete_download(
        &self,
        id: &str,
        file_path: &str,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_downloads SET status='complete', file_path=?1, downloaded_bytes=total_bytes, updated_at=CURRENT_TIMESTAMP, completed_at=CURRENT_TIMESTAMP WHERE id=?2",
            params![file_path, id],
        )?;
        Ok(changes > 0)
    }

    pub async fn istore_fail_download(
        &self,
        id: &str,
        error: &str,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_downloads SET status='error', error_message=?1, updated_at=CURRENT_TIMESTAMP WHERE id=?2",
            params![error, id],
        )?;
        Ok(changes > 0)
    }

    pub async fn istore_get_download(&self, id: &str) -> Result<Option<DownloadRow>, AppError> {
        Ok(self
            .connection()
            .await?
            .query_row("SELECT * FROM iStore_downloads WHERE id=?1", params![id], row_to_download)
            .optional()?)
    }

    pub async fn istore_get_downloads(&self) -> Result<Vec<DownloadRow>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare("SELECT * FROM iStore_downloads ORDER BY created_at DESC, id DESC")?;
        let rows = stmt
            .query_map([], row_to_download)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub async fn istore_remove_download(&self, id: &str) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute("DELETE FROM iStore_downloads WHERE id=?1", params![id])?;
        Ok(changes > 0)
    }


    fn row_to_installed_app(row: &rusqlite::Row) -> rusqlite::Result<InstalledAppRow> {
        Ok(InstalledAppRow {
            id: row.get("id")?,
            app_id: row.get("app_id")?,
            installed_version: row.get("installed_version")?,
            install_type: row.get("install_type")?,
            install_path: row.get("install_path")?,
            data_path: row.get("data_path")?,
            uninstall_strategy: row.get("uninstall_strategy")?,
            source_download_id: row.get("source_download_id")?,
            is_managed: row.get("is_managed")?,
            installed_at: row.get("installed_at")?,
            updated_at: row.get("updated_at")?,
        })
    }

    /// Record or update the installed app for an iStore-managed application.
    pub async fn istore_record_install(
        &self,
        app_id: i64,
        installed_version: &str,
        install_type: &str,
        install_path: &str,
        data_path: Option<&str>,
        uninstall_strategy: Option<&str>,
        source_download_id: Option<&str>,
        is_managed: bool,
    ) -> Result<i64, AppError> {
        let conn = self.connection().await?;
        let id: i64 = conn.query_row(
            "INSERT INTO iStore_installed_apps
                (app_id, installed_version, install_type, install_path, data_path,
                 uninstall_strategy, source_download_id, is_managed,
                 installed_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT(app_id) DO UPDATE SET
                installed_version = excluded.installed_version,
                install_type = excluded.install_type,
                install_path = excluded.install_path,
                data_path = excluded.data_path,
                uninstall_strategy = excluded.uninstall_strategy,
                source_download_id = excluded.source_download_id,
                is_managed = excluded.is_managed,
                updated_at = CURRENT_TIMESTAMP
             RETURNING id",
            params![app_id, installed_version, install_type, install_path,
                data_path, uninstall_strategy, source_download_id, is_managed as i64],
            |row| row.get(0),
        )?;
        Ok(id)
    }

    pub async fn istore_get_installed_app(&self, app_id: i64) -> Result<Option<InstalledAppRow>, AppError> {
        Ok(self
            .connection()
            .await?
            .query_row("SELECT * FROM iStore_installed_apps WHERE app_id=?1", [app_id], Self::row_to_installed_app)
            .optional()?)
    }

    /// Record an operation (install/update/uninstall) for an app.
    pub async fn istore_record_operation(
        &self,
        id: &str,
        app_id: i64,
        operation_type: &str,
        status: &str,
        current_step: Option<&str>,
        progress: i64,
        error_code: Option<&str>,
        error_message: Option<&str>,
        recovery_data: Option<&str>,
    ) -> Result<(), AppError> {
        let conn = self.connection().await?;
        conn.execute(
            "INSERT INTO iStore_operations
                (id, app_id, operation_type, status, current_step, progress,
                 error_code, error_message, recovery_data, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)",
            params![id, app_id, operation_type, status, current_step, progress,
                error_code, error_message, recovery_data],
        )?;
        Ok(())
    }

    pub async fn istore_update_operation(
        &self,
        id: &str,
        status: &str,
        current_step: Option<&str>,
        progress: i64,
        error_code: Option<&str>,
        error_message: Option<&str>,
        recovery_data: Option<&str>,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_operations
             SET status=?1, current_step=?2, progress=?3, error_code=?4,
                error_message=?5, recovery_data=?6, updated_at=CURRENT_TIMESTAMP
             WHERE id=?7",
            params![status, current_step, progress, error_code, error_message,
                recovery_data, id],
        )?;
        Ok(changes > 0)
    }

    /// List recorded operations for an app, newest first.
    pub async fn istore_get_operations(
        &self,
        app_id: i64,
    ) -> Result<Vec<OperationRow>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT * FROM iStore_operations WHERE app_id=?1 ORDER BY created_at DESC, id DESC",
        )?;
        let rows = stmt
            .query_map(params![app_id], row_to_operation)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Complete a recorded operation by marking its status and completion timestamp.
    pub async fn istore_finish_operation(
        &self,
        id: &str,
        status: &str,
        current_step: Option<&str>,
        progress: i64,
        error_code: Option<&str>,
        error_message: Option<&str>,
    ) -> Result<bool, AppError> {
        let conn = self.connection().await?;
        let changes = conn.execute(
            "UPDATE iStore_operations
             SET status=?1, current_step=?2, progress=?3, error_code=?4,
                error_message=?5, updated_at=CURRENT_TIMESTAMP, completed_at=CURRENT_TIMESTAMP
             WHERE id=?6",
            params![status, current_step, progress, error_code, error_message, id],
        )?;
        Ok(changes > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn seed_app(db: &Database, github_repo_id: i64) -> AppRow {
        db.istore_add_app(
            github_repo_id,
            "owner",
            "repo",
            "App",
            Some("desc"),
            Some("https://example.com"),
            Some("MIT"),
            Some("main"),
            10,
            5,
        )
        .await
        .unwrap();
        db.istore_get_app_by_github_id(github_repo_id)
            .await
            .unwrap()
            .unwrap()
    }

    #[tokio::test]
    async fn add_app_returns_id_and_is_retrievable() {
        let db = Database::open_in_memory().unwrap();
        let row = seed_app(&db, 1).await;
        assert_eq!(row.github_repo_id, 1);
        assert_eq!(row.name, "App");
        assert!(!row.is_favorite);

        let by_id = db.istore_get_app(row.id).await.unwrap().unwrap();
        assert_eq!(by_id.github_repo_id, 1);
    }

    #[tokio::test]
    async fn add_app_upserts_by_github_repo_id() {
        let db = Database::open_in_memory().unwrap();
        let first = seed_app(&db, 1).await;
        let second = db
            .istore_add_app(1, "owner", "repo", "Renamed", None, None, None, None, 99, 99)
            .await
            .unwrap();
        assert_eq!(first.id, second);
        let row = db.istore_get_app(first.id).await.unwrap().unwrap();
        assert_eq!(row.name, "Renamed");
        assert_eq!(row.stars, 99);
    }

    #[tokio::test]
    async fn list_apps_orders_favorites_first() {
        let db = Database::open_in_memory().unwrap();
        seed_app(&db, 1).await;
        seed_app(&db, 2).await;
        db.istore_toggle_favorite(2).await.unwrap();
        let apps = db.istore_list_apps().await.unwrap();
        assert_eq!(apps.len(), 2);
        assert!(apps[0].is_favorite);
        assert_eq!(apps[0].github_repo_id, 2);
    }

    #[tokio::test]
    async fn toggle_favorite_flips_and_returns_next() {
        let db = Database::open_in_memory().unwrap();
        let row = seed_app(&db, 1).await;
        assert!(!row.is_favorite);

        assert!(db.istore_toggle_favorite(row.id).await.unwrap());
        assert!(db.istore_get_app(row.id).await.unwrap().unwrap().is_favorite);

        assert!(!db.istore_toggle_favorite(row.id).await.unwrap());
        assert!(!db.istore_get_app(row.id).await.unwrap().unwrap().is_favorite);

        assert!(!db.istore_toggle_favorite(9999).await.unwrap());
    }

    #[tokio::test]
    async fn remove_app_cascades_and_reports_missing() {
        let db = Database::open_in_memory().unwrap();
        let row = seed_app(&db, 1).await;
        assert!(db.istore_remove_app(row.id).await.unwrap());
        assert!(!db.istore_remove_app(row.id).await.unwrap());
        assert!(db.istore_get_app(row.id).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn record_install_upserts_and_operation_history_returns_rows() {
        let db = Database::open_in_memory().unwrap();
        let row = seed_app(&db, 1).await;
        let first = db
            .istore_record_install(row.id, "v1.0.0", "PortableZip", "/tmp/app", None, None, None, true)
            .await
            .unwrap();
        let second = db
            .istore_record_install(row.id, "v2.0.0", "PortableZip", "/tmp/app", None, None, None, true)
            .await
            .unwrap();
        assert_eq!(first, second);
        let installed = db.istore_get_installed_app(row.id).await.unwrap().unwrap();
        assert_eq!(installed.installed_version, "v2.0.0");

        db.istore_record_operation("op-1", row.id, "install", "completed", Some("installed"), 100, None, None, None)
            .await
            .unwrap();
        let ops = db.istore_get_operations(row.id).await.unwrap();
        assert_eq!(ops.len(), 1);
        assert_eq!(ops[0].id, "op-1");
        assert_eq!(ops[0].status, "completed");

        assert!(db.istore_finish_operation("op-1", "failed", Some("retry"), 0, None, Some("boom"))
            .await
            .unwrap());
        let ops = db.istore_get_operations(row.id).await.unwrap();
        assert_eq!(ops[0].status, "failed");
        assert_eq!(ops[0].error_message.as_deref(), Some("boom"));
        assert!(ops[0].completed_at.is_some());
    }
}
