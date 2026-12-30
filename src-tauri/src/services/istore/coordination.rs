//! iStore Aria2 download coordination: native event handling and startup reconciliation.
//!
//! iStore download intents are inserted into `iStore_downloads` with `id == gid` before
//! submitting to Aria2, so events may arrive before the caller receives a GID. This
//! module updates the iStore download rows directly from Aria2 lifecycle events and
//! reconciles unfinished rows against Aria2 state whenever the event socket connects.
use crate::aria2::types::Aria2Task;
use crate::database::DatabaseState;
use crate::error::AppError;
use crate::services::istore::{emit_istore_event, events};
use crate::services::tasks::TaskService;
use tauri::{AppHandle, Manager};

/// Update an iStore download row from an Aria2 task snapshot.
/// Returns `true` when the GID belonged to an iStore download.
pub async fn sync_task(database: &crate::database::Database, task: &Aria2Task) -> Result<bool, AppError> {
    let gid = task.gid.as_str();
    let Some(record) = database.istore_get_download(gid).await? else {
        return Ok(false);
    };
    // Respect a user-initiated cancellation.
    if record.status == "cancelled" {
        return Ok(true);
    }
    let downloaded = task.completed_length.parse::<i64>().unwrap_or(0);
    let total = task.total_length.parse::<i64>().unwrap_or(0);
    match task.status.as_str() {
        "active" | "waiting" | "paused" => {
            let status = if task.status == "paused" { "paused" } else { "downloading" };
            database
                .istore_update_download_status(gid, status)
                .await?;
            database
                .istore_update_download_progress(gid, downloaded, total)
                .await?;
        }
        "complete" => {
            let path = task
                .files
                .first()
                .map(|file| file.path.clone())
                .filter(|path| !path.is_empty());
            if let Some(path) = path {
                database.istore_complete_download(gid, &path).await?;
            } else {
                database
                    .istore_update_download_status(gid, "complete")
                    .await?;
            }
            emit_istore_event(
                events::DOWNLOAD_COMPLETED,
                serde_json::json!({ "id": gid, "gid": gid }),
            );
        }
        "error" => {
            let message = task
                .error_message
                .clone()
                .or_else(|| task.error_code.clone())
                .unwrap_or_else(|| "Aria2 download failed".to_string());
            database.istore_fail_download(gid, &message).await?;
            emit_istore_event(
                events::DOWNLOAD_FAILED,
                serde_json::json!({ "id": gid, "gid": gid, "errorMessage": message }),
            );
        }
        "removed" => {
            database.istore_update_download_status(gid, "cancelled").await?;
        }
        _ => {}
    }
    Ok(true)
}

/// Reconcile unfinished iStore download rows with Aria2 at listener startup.
/// Handles events that arrived before registration, fast completions, and engine restarts.
pub async fn reconcile(app: &AppHandle, aria2: &TaskService) -> Result<usize, AppError> {
    let Some(db_state) = app.try_state::<DatabaseState>() else {
        return Ok(0);
    };
    let database = &db_state.0;
    if !database.is_ready().await {
        return Ok(0);
    }
    let rows = database.istore_get_downloads().await?;
    let active = aria2.tell_active().await.unwrap_or_default();
    let active_gids: std::collections::HashSet<&str> =
        active.iter().map(|task| task.gid.as_str()).collect();
    let mut reconciled = 0usize;
    for row in rows {
        if !matches!(row.status.as_str(), "downloading" | "paused" | "waiting") {
            continue;
        }
        let gid = row.aria2_gid.unwrap_or(row.id);
        match aria2.tell_status(&gid).await {
            Ok(task) => {
                if sync_task(database, &task).await? {
                    reconciled += 1;
                }
            }
            Err(_) if active_gids.contains(gid.as_str()) => {
                // Active in tell_active but tell_status transiently failed; leave for the next event.
            }
            Err(_) => {
                // Task no longer exists in Aria2 (engine restart / quick completion / removal).
                database
                    .istore_update_download_status(&gid, "error")
                    .await?;
                database
                    .istore_fail_download(&gid, "Aria2 task is no longer available")
                    .await?;
                reconciled += 1;
            }
        }
    }
    Ok(reconciled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aria2::types::Aria2File;
    use crate::database::Database;

    fn aria2_task(gid: &str, status: &str, completed: &str, total: &str, path: &str) -> Aria2Task {
        Aria2Task {
            gid: gid.to_string(),
            status: status.to_string(),
            total_length: total.to_string(),
            completed_length: completed.to_string(),
            files: vec![Aria2File {
                index: "1".to_string(),
                path: path.to_string(),
                length: total.to_string(),
                completed_length: completed.to_string(),
                selected: "true".to_string(),
                priority: None,
                uris: Vec::new(),
            }],
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn sync_ignores_unrelated_gid() {
        let db = Database::open_in_memory().unwrap();
        let task = aria2_task("other-gid", "complete", "100", "100", "/tmp/a.zip");
        assert!(!sync_task(&db, &task).await.unwrap());
    }

    #[tokio::test]
    async fn sync_complete_records_file_path() {
        let db = Database::open_in_memory().unwrap();
        db.istore_create_download("g1", "g1", None, None, None, "https://example.com/a.zip", "a.zip")
            .await
            .unwrap();
        let task = aria2_task("g1", "complete", "100", "100", "/tmp/iStore/downloads/a.zip");
        assert!(sync_task(&db, &task).await.unwrap());
        let row = db.istore_get_download("g1").await.unwrap().unwrap();
        assert_eq!(row.status, "complete");
        assert_eq!(row.file_path.as_deref(), Some("/tmp/iStore/downloads/a.zip"));
    }

    #[tokio::test]
    async fn sync_error_records_message() {
        let db = Database::open_in_memory().unwrap();
        db.istore_create_download("g2", "g2", None, None, None, "https://example.com/b.zip", "b.zip")
            .await
            .unwrap();
        let mut task = aria2_task("g2", "error", "0", "100", "/tmp/b.zip");
        task.error_message = Some("HTTP 404".to_string());
        assert!(sync_task(&db, &task).await.unwrap());
        let row = db.istore_get_download("g2").await.unwrap().unwrap();
        assert_eq!(row.status, "error");
        assert_eq!(row.error_message.as_deref(), Some("HTTP 404"));
    }

    #[tokio::test]
    async fn sync_preserves_user_cancellation() {
        let db = Database::open_in_memory().unwrap();
        db.istore_create_download("g3", "g3", None, None, None, "https://example.com/c.zip", "c.zip")
            .await
            .unwrap();
        db.istore_update_download_status("g3", "cancelled").await.unwrap();
        let task = aria2_task("g3", "complete", "100", "100", "/tmp/c.zip");
        assert!(sync_task(&db, &task).await.unwrap());
        let row = db.istore_get_download("g3").await.unwrap().unwrap();
        assert_eq!(row.status, "cancelled");
    }
}
