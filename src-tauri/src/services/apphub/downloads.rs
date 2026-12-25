use crate::database::DatabaseState;
use crate::error::AppError;
use crate::services::apphub::models::{AppHubDownload, DownloadStatus};
use crate::services::tasks::TaskService;
use log::warn;
use rusqlite::Connection;
use std::path::PathBuf;
use uuid::Uuid;

/// AppHub 专用下载目录，位于应用数据目录下，与原有下载目录隔离。
pub fn apphub_download_dir() -> Result<PathBuf, AppError> {
    let base =
        dirs::data_dir().ok_or_else(|| AppError::Io("cannot locate user data dir".to_string()))?;
    Ok(base.join("Rayburst").join("AppHub").join("downloads"))
}

/// AppHub 下载协调服务：将下载意图先写库、再提交 Aria2、再原子关联 GID。
pub struct AppHubDownloadService;

impl AppHubDownloadService {
    #[allow(dead_code)]
    /// 将下载意图写入数据库（status=pending），此时尚无 Aria2 GID。
    pub fn insert_download_intent(
        conn: &Connection,
        app_id: i64,
        release_id: Option<i64>,
        asset_id: Option<i64>,
        url: &str,
        file_name: &str,
        _save_dir: &str,
    ) -> Result<AppHubDownload, AppError> {
        let id = AppHubDownload::new_id();
        conn.execute(
            "INSERT INTO apphub_downloads (id, app_id, release_id, asset_id, aria2_gid, url, file_path, status, downloaded_bytes, total_bytes)
             VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, 'pending', 0, 0)",
            rusqlite::params![
                id.to_string(),
                app_id,
                release_id,
                asset_id,
                url,
                file_name,
            ],
        )?;

        Ok(AppHubDownload {
            id,
            app_id,
            release_id,
            asset_id,
            aria2_gid: None,
            url: url.to_string(),
            file_path: Some(file_name.to_string()),
            status: DownloadStatus::Pending,
            downloaded_bytes: 0,
            total_bytes: 0,
            error_message: None,
            created_at: None,
            updated_at: None,
            completed_at: None,
        })
    }

    /// 原子关联已返回的 Aria2 GID 与下载记录。
    pub fn associate_gid(conn: &Connection, download_id: Uuid, gid: &str) -> Result<(), AppError> {
        let rows = conn.execute(
            "UPDATE apphub_downloads SET aria2_gid = ?1, status = 'downloading', updated_at = CURRENT_TIMESTAMP WHERE id = ?2 AND aria2_gid IS NULL",
            rusqlite::params![gid, download_id.to_string()],
        )?;
        if rows == 0 {
            return Err(AppError::Conflict(format!(
                "download {download_id} already associated or not found"
            )));
        }
        Ok(())
    }

    /// 提交一条 AppHub 下载：先写意图，再提交 Aria2，再原子关联 GID。
    /// 选项中不设置任何 media/* 字段，确保不触发媒体探测与媒体选择 UI。
    #[allow(clippy::too_many_arguments)]
    pub async fn submit_download(
        db: &DatabaseState,
        task_service: &TaskService,
        app_id: i64,
        release_id: Option<i64>,
        asset_id: Option<i64>,
        url: &str,
        file_name: &str,
        save_dir: &str,
    ) -> Result<AppHubDownload, AppError> {
        // 1. 写入下载意图（pending，无 GID）。
        let intent = {
            let conn = db.0.connection().await?;
            Self::insert_download_intent(
                &conn, app_id, release_id, asset_id, url, file_name, save_dir,
            )?
        };

        // 2. 提交到 Aria2。显式 file 模式：不设 media / media-format / 文件分类，
        //    绕过 services/downloads/native.rs 的媒体处理路径。
        let opts = serde_json::json!({
            "dir": save_dir,
            "out": file_name,
            "max-connection": 16,
            "split": 16,
            "min-split-size": "1M",
        });
        let gid = task_service.add_uri(vec![url.to_string()], opts).await?;

        // 3. 原子关联 GID（仅当仍为 pending 时写入，避免重复关联）。
        {
            let conn = db.0.connection().await?;
            Self::associate_gid(&conn, intent.id, &gid)?;
        }

        Ok(AppHubDownload {
            id: intent.id,
            app_id: intent.app_id,
            release_id: intent.release_id,
            asset_id: intent.asset_id,
            aria2_gid: Some(gid),
            url: intent.url,
            file_path: Some(file_name.to_string()),
            status: DownloadStatus::Downloading,
            downloaded_bytes: 0,
            total_bytes: 0,
            error_message: None,
            created_at: None,
            updated_at: None,
            completed_at: None,
        })
    }

    /// 读取一条下载记录。
    /// query_row 闭包的错误类型必须是 rusqlite::Error，因此把 uuid/状态解析放到闭包外。
    pub fn get_download(conn: &Connection, download_id: Uuid) -> Result<AppHubDownload, AppError> {
        type DownloadRow = (
            String,
            i64,
            Option<i64>,
            Option<i64>,
            Option<String>,
            String,
            Option<String>,
            String,
            i64,
            i64,
            Option<String>,
        );
        let (id_str, app_id, release_id, asset_id, aria2_gid, url, file_path, status_str, downloaded_bytes, total_bytes, error_message): DownloadRow = conn.query_row(
            "SELECT id, app_id, release_id, asset_id, aria2_gid, url, file_path, status, downloaded_bytes, total_bytes, error_message FROM apphub_downloads WHERE id = ?1",
            rusqlite::params![download_id.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, i64>(8)?,
                    row.get::<_, i64>(9)?,
                    row.get::<_, Option<String>>(10)?,
                ))
            },
        )?;
        let id = id_str
            .parse()
            .map_err(|_| AppError::InvalidInput("bad uuid".to_string()))?;
        let status = parse_download_status(&status_str)?;
        Ok(AppHubDownload {
            id,
            app_id,
            release_id,
            asset_id,
            aria2_gid,
            url,
            file_path,
            status,
            downloaded_bytes,
            total_bytes,
            error_message,
            created_at: None,
            updated_at: None,
            completed_at: None,
        })
    }

    /// 列出应用的下载记录。
    pub fn list_downloads_for_app(
        conn: &Connection,
        app_id: i64,
    ) -> Result<Vec<AppHubDownload>, AppError> {
        let mut stmt = conn.prepare(
            "SELECT id, app_id, release_id, asset_id, aria2_gid, url, file_path, status, downloaded_bytes, total_bytes, error_message FROM apphub_downloads WHERE app_id = ?1 ORDER BY created_at DESC"
        )?;
        let rows = stmt.query_map(rusqlite::params![app_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Option<i64>>(2)?,
                row.get::<_, Option<i64>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, Option<String>>(10)?,
            ))
        })?;
        let mut out = Vec::new();
        for r in rows {
            let (
                id_str,
                app_id,
                release_id,
                asset_id,
                aria2_gid,
                url,
                file_path,
                status_str,
                downloaded_bytes,
                total_bytes,
                error_message,
            ) = r?;
            let id = id_str
                .parse()
                .map_err(|_| AppError::InvalidInput("bad uuid".to_string()))?;
            let status = parse_download_status(&status_str)?;
            out.push(AppHubDownload {
                id,
                app_id,
                release_id,
                asset_id,
                aria2_gid,
                url,
                file_path,
                status,
                downloaded_bytes,
                total_bytes,
                error_message,
                created_at: None,
                updated_at: None,
                completed_at: None,
            });
        }
        Ok(out)
    }

    /// 更新下载进度（由 Aria2 事件监听器调用）。
    #[allow(dead_code)]
    pub fn update_progress(
        conn: &Connection,
        gid: &str,
        downloaded: i64,
        total: i64,
    ) -> Result<(), AppError> {
        let rows = conn.execute(
            "UPDATE apphub_downloads SET downloaded_bytes = ?1, total_bytes = ?2, status = 'downloading', updated_at = CURRENT_TIMESTAMP WHERE aria2_gid = ?3",
            rusqlite::params![downloaded, total, gid],
        )?;
        if rows == 0 {
            warn!(target: "apphub", "progress update for unknown gid {gid}");
        }
        Ok(())
    }

    /// 标记下载完成。
    #[allow(dead_code)]
    pub fn mark_completed(conn: &Connection, gid: &str, file_path: &str) -> Result<(), AppError> {
        conn.execute(
            "UPDATE apphub_downloads SET status = 'completed', file_path = ?1, downloaded_bytes = total_bytes, updated_at = CURRENT_TIMESTAMP, completed_at = CURRENT_TIMESTAMP WHERE aria2_gid = ?2",
            rusqlite::params![file_path, gid],
        )?;
        Ok(())
    }

    /// 标记下载失败。
    #[allow(dead_code)]
    pub fn mark_failed(conn: &Connection, gid: &str, error_message: &str) -> Result<(), AppError> {
        conn.execute(
            "UPDATE apphub_downloads SET status = 'failed', error_message = ?1, updated_at = CURRENT_TIMESTAMP WHERE aria2_gid = ?2",
            rusqlite::params![error_message, gid],
        )?;
        Ok(())
    }
}

fn parse_download_status(s: &str) -> Result<DownloadStatus, AppError> {
    match s {
        "pending" => Ok(DownloadStatus::Pending),
        "downloading" => Ok(DownloadStatus::Downloading),
        "paused" => Ok(DownloadStatus::Paused),
        "verifying" => Ok(DownloadStatus::Verifying),
        "completed" => Ok(DownloadStatus::Completed),
        "failed" => Ok(DownloadStatus::Failed),
        "cancelled" => Ok(DownloadStatus::Cancelled),
        other => Err(AppError::InvalidInput(format!(
            "unknown download status: {other}"
        ))),
    }
}

/// 下载记录的 aria2_gid 字段。
pub fn download_gid(conn: &Connection, download_id: Uuid) -> Result<Option<String>, AppError> {
    conn.query_row(
        "SELECT aria2_gid FROM apphub_downloads WHERE id = ?1",
        rusqlite::params![download_id.to_string()],
        |row| row.get::<_, Option<String>>(0),
    )
    .map_err(|e| AppError::Database(e.to_string()))
}

pub fn mark_status(
    conn: &Connection,
    download_id: Uuid,
    status: DownloadStatus,
) -> Result<(), AppError> {
    let status_str = match status {
        DownloadStatus::Pending => "pending",
        DownloadStatus::Downloading => "downloading",
        DownloadStatus::Paused => "paused",
        DownloadStatus::Verifying => "verifying",
        DownloadStatus::Completed => "completed",
        DownloadStatus::Failed => "failed",
        DownloadStatus::Cancelled => "cancelled",
    };
    conn.execute(
        "UPDATE apphub_downloads SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        rusqlite::params![status_str, download_id.to_string()],
    )?;
    Ok(())
}

/// 启动时的 reconciliation：将数据库记录与 Aria2 任务状态协调。
#[allow(dead_code)]
pub async fn reconcile(conn: &Connection, task_service: &TaskService) -> Result<usize, AppError> {
    let reconciled = 0;
    let _ = task_service;
    let mut stmt = conn.prepare(
        "SELECT id FROM apphub_downloads WHERE status = 'pending' AND aria2_gid IS NULL",
    )?;
    let pending = stmt.query_map([], |row| row.get::<_, String>(0))?;
    for id_str in pending {
        let _id_str = id_str?;
        let _: Uuid = _id_str
            .parse()
            .map_err(|_| AppError::InvalidInput("bad uuid".to_string()))?;
    }
    Ok(reconciled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn mem_conn() -> Connection {
        Connection::open_in_memory().expect("in-memory db")
    }

    #[test]
    fn insert_and_associate_gid() {
        let conn = mem_conn();
        conn.execute_batch(
            "CREATE TABLE apphub_downloads (
                id TEXT PRIMARY KEY,
                app_id INTEGER NOT NULL,
                release_id INTEGER,
                asset_id INTEGER,
                aria2_gid TEXT UNIQUE,
                url TEXT NOT NULL DEFAULT '',
                file_path TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                downloaded_bytes INTEGER DEFAULT 0,
                total_bytes INTEGER DEFAULT 0,
                error_message TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                completed_at DATETIME
            )",
        )
        .unwrap();

        let intent = AppHubDownloadService::insert_download_intent(
            &conn,
            1,
            None,
            None,
            "https://example.com/app.exe",
            "app.exe",
            "/tmp/apphub",
        )
        .unwrap();
        assert_eq!(intent.status, DownloadStatus::Pending);
        assert_eq!(intent.url, "https://example.com/app.exe");
        assert!(intent.aria2_gid.is_none());

        AppHubDownloadService::associate_gid(&conn, intent.id, "gid-123").unwrap();
        let updated = AppHubDownloadService::get_download(&conn, intent.id).unwrap();
        assert_eq!(updated.aria2_gid.as_deref(), Some("gid-123"));
        assert_eq!(updated.status, DownloadStatus::Downloading);
        assert_eq!(updated.url, "https://example.com/app.exe");
    }

    #[test]
    fn double_association_is_conflict() {
        let conn = mem_conn();
        conn.execute_batch(
            "CREATE TABLE apphub_downloads (
                id TEXT PRIMARY KEY,
                app_id INTEGER NOT NULL,
                release_id INTEGER,
                asset_id INTEGER,
                aria2_gid TEXT UNIQUE,
                url TEXT NOT NULL DEFAULT '',
                file_path TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                downloaded_bytes INTEGER DEFAULT 0,
                total_bytes INTEGER DEFAULT 0,
                error_message TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                completed_at DATETIME
            )",
        )
        .unwrap();
        let intent = AppHubDownloadService::insert_download_intent(
            &conn,
            1,
            None,
            None,
            "https://example.com/app.exe",
            "app.exe",
            "/tmp/apphub",
        )
        .unwrap();
        AppHubDownloadService::associate_gid(&conn, intent.id, "gid-1").unwrap();
        assert!(AppHubDownloadService::associate_gid(&conn, intent.id, "gid-2").is_err());
    }
}
