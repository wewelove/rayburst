//! Store domain commands backed by the native SQLite store tables.

use crate::database::{DatabaseState, StoreInstalled, StoreRelease, StoreRepo};
use crate::error::AppError;
use tauri::State;

/// Upsert repository metadata into the store cache.
#[tauri::command]
pub async fn store_upsert_repo(
    state: State<'_, DatabaseState>,
    repo: StoreRepo,
) -> Result<(), AppError> {
    state.0.upsert_store_repo(&repo).await
}

/// Read a single cached repository by owner and name.
#[tauri::command]
pub async fn store_get_repo(
    state: State<'_, DatabaseState>,
    owner: String,
    name: String,
) -> Result<Option<StoreRepo>, AppError> {
    state.0.get_store_repo(&owner, &name).await
}

/// List recently fetched cached repositories.
#[tauri::command]
pub async fn store_list_repos(
    state: State<'_, DatabaseState>,
    limit: Option<i64>,
) -> Result<Vec<StoreRepo>, AppError> {
    state.0.list_store_repos(limit.unwrap_or(50)).await
}

/// Upsert a release into the store release cache.
#[tauri::command]
pub async fn store_upsert_release(
    state: State<'_, DatabaseState>,
    release: StoreRelease,
) -> Result<(), AppError> {
    state.0.upsert_store_release(&release).await
}

/// List cached releases for a repository row id.
#[tauri::command]
pub async fn store_list_releases(
    state: State<'_, DatabaseState>,
    repo_id: i64,
) -> Result<Vec<StoreRelease>, AppError> {
    state.0.list_store_releases(repo_id).await
}

/// Upsert an acquired application record, returning its row id.
#[tauri::command]
pub async fn store_upsert_installed(
    state: State<'_, DatabaseState>,
    installed: StoreInstalled,
) -> Result<i64, AppError> {
    state.0.upsert_store_installed(&installed).await
}

/// List all acquired application records.
#[tauri::command]
pub async fn store_list_installed(
    state: State<'_, DatabaseState>,
) -> Result<Vec<StoreInstalled>, AppError> {
    state.0.list_store_installed().await
}

/// Remove an acquired application record by id.
#[tauri::command]
pub async fn store_remove_installed(
    state: State<'_, DatabaseState>,
    id: i64,
) -> Result<(), AppError> {
    state.0.remove_store_installed(id).await
}

/// Append a search-history entry.
#[tauri::command]
pub async fn store_add_search_history(
    state: State<'_, DatabaseState>,
    query: String,
) -> Result<(), AppError> {
    if query.trim().is_empty() {
        return Err(AppError::InvalidInput("query must not be empty".into()));
    }
    state.0.add_store_search_history(query.trim()).await
}

/// List recent search-history entries.
#[tauri::command]
pub async fn store_list_search_history(
    state: State<'_, DatabaseState>,
    limit: Option<i64>,
) -> Result<Vec<String>, AppError> {
    state.0.list_store_search_history(limit.unwrap_or(20)).await
}

/// Clear search history.
#[tauri::command]
pub async fn store_clear_search_history(state: State<'_, DatabaseState>) -> Result<(), AppError> {
    state.0.clear_store_search_history().await
}

/// Save or replace a per-forge host token.
#[tauri::command]
pub async fn store_save_host_token(
    state: State<'_, DatabaseState>,
    host: String,
    token: String,
    display_name: Option<String>,
) -> Result<(), AppError> {
    state
        .0
        .save_host_token(&host, &token, display_name.as_deref())
        .await
}

/// Read a saved host token (host key only; returns token).
#[tauri::command]
pub async fn store_host_token(
    state: State<'_, DatabaseState>,
    host: String,
) -> Result<Option<String>, AppError> {
    state.0.host_token(&host).await
}

/// List saved hosts without exposing tokens (for the tweaks UI).
#[tauri::command]
pub async fn store_list_host_tokens(
    state: State<'_, DatabaseState>,
) -> Result<Vec<(String, String, String)>, AppError> {
    state.0.list_host_tokens().await
}

/// Remove a saved host token.
#[tauri::command]
pub async fn store_remove_host_token(
    state: State<'_, DatabaseState>,
    host: String,
) -> Result<(), AppError> {
    state.0.remove_host_token(&host).await
}

/// Persist the current user session, replacing any prior session.
#[tauri::command]
pub async fn store_save_user_session(
    state: State<'_, DatabaseState>,
    login: String,
    avatar_url: Option<String>,
    token: String,
    token_id: String,
    method: String,
    expires_at: Option<i64>,
) -> Result<(), AppError> {
    state
        .0
        .save_user_session(
            &login,
            avatar_url.as_deref(),
            &token,
            &token_id,
            &method,
            expires_at,
        )
        .await
}

/// Read the current session; by default the token is not returned to the frontend.
#[tauri::command]
pub async fn store_user_session(
    state: State<'_, DatabaseState>,
    include_token: Option<bool>,
) -> Result<Option<(String, String, String, String, String, Option<i64>)>, AppError> {
    state.0.user_session(include_token.unwrap_or(false)).await
}

/// Clear the current user session (logout).
#[tauri::command]
pub async fn store_clear_user_session(state: State<'_, DatabaseState>) -> Result<(), AppError> {
    state.0.clear_user_session().await
}
