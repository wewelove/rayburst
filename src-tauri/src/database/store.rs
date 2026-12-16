//! Store domain persistence: repository cache, release cache, acquired app
//! records, search history, per-forge tokens and mirror configuration.
//!
//! This module is the single owner of every `store_*` table. The frontend
//! never executes SQL; it talks to the named operations exposed here through
//! the Tauri commands in [`crate::commands::store`].

use super::Database;
use crate::error::AppError;
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

/// Repository metadata cache entry.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoreRepo {
    pub id: i64,
    pub owner: String,
    pub name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub stars: i64,
    pub forks: i64,
    pub license: Option<String>,
    pub tags: Option<String>,
    pub rating_summary: Option<String>,
}

/// Release cache entry; assets are stored as a JSON document.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoreRelease {
    pub repo_id: i64,
    pub tag: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub assets: Option<String>,
}

/// Acquired application record ("install" equivalent on desktop).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct StoreInstalled {
    pub id: i64,
    pub owner: String,
    pub name: String,
    pub release_tag: Option<String>,
    pub asset_name: Option<String>,
    pub checksum_ok: Option<bool>,
    pub acquired_at: Option<String>,
    pub source: Option<String>,
}

impl Database {
    // ── Store repositories ────────────────────────────────────────────

    pub async fn upsert_store_repo(&self, repo: &StoreRepo) -> Result<(), AppError> {
        self.connection().await?.execute(
            "INSERT INTO store_repos
                (owner, name, description, language, stars, forks, license, tags, rating_summary)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(owner, name) DO UPDATE SET
                description=excluded.description,
                language=excluded.language,
                stars=excluded.stars,
                forks=excluded.forks,
                license=excluded.license,
                tags=excluded.tags,
                rating_summary=excluded.rating_summary,
                fetched_at=CURRENT_TIMESTAMP",
            params![
                repo.owner,
                repo.name,
                repo.description,
                repo.language,
                repo.stars,
                repo.forks,
                repo.license,
                repo.tags,
                repo.rating_summary,
            ],
        )?;
        Ok(())
    }

    pub async fn get_store_repo(
        &self,
        owner: &str,
        name: &str,
    ) -> Result<Option<StoreRepo>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT id, owner, name, description, language, stars, forks, license, tags, rating_summary
             FROM store_repos WHERE owner=?1 AND name=?2",
        )?;
        let mut rows = stmt.query_map(params![owner, name], |row| {
            Ok(StoreRepo {
                id: row.get(0)?,
                owner: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                language: row.get(4)?,
                stars: row.get(5)?,
                forks: row.get(6)?,
                license: row.get(7)?,
                tags: row.get(8)?,
                rating_summary: row.get(9)?,
            })
        })?;
        rows.next().transpose().map_err(AppError::from)
    }

    pub async fn list_store_repos(&self, limit: i64) -> Result<Vec<StoreRepo>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT id, owner, name, description, language, stars, forks, license, tags, rating_summary
             FROM store_repos ORDER BY fetched_at DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit], |row| {
                Ok(StoreRepo {
                    id: row.get(0)?,
                    owner: row.get(1)?,
                    name: row.get(2)?,
                    description: row.get(3)?,
                    language: row.get(4)?,
                    stars: row.get(5)?,
                    forks: row.get(6)?,
                    license: row.get(7)?,
                    tags: row.get(8)?,
                    rating_summary: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // ── Store releases ────────────────────────────────────────────────

    pub async fn upsert_store_release(&self, release: &StoreRelease) -> Result<(), AppError> {
        self.connection().await?.execute(
            "INSERT INTO store_releases
                (repo_id, tag, name, body, prerelease, published_at, assets)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(repo_id, tag) DO UPDATE SET
                name=excluded.name,
                body=excluded.body,
                prerelease=excluded.prerelease,
                published_at=excluded.published_at,
                assets=excluded.assets,
                fetched_at=CURRENT_TIMESTAMP",
            params![
                release.repo_id,
                release.tag,
                release.name,
                release.body,
                release.prerelease,
                release.published_at,
                release.assets,
            ],
        )?;
        Ok(())
    }

    pub async fn list_store_releases(&self, repo_id: i64) -> Result<Vec<StoreRelease>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT repo_id, tag, name, body, prerelease, published_at, assets
             FROM store_releases WHERE repo_id=?1 ORDER BY published_at DESC",
        )?;
        let rows = stmt
            .query_map(params![repo_id], |row| {
                Ok(StoreRelease {
                    repo_id: row.get(0)?,
                    tag: row.get(1)?,
                    name: row.get(2)?,
                    body: row.get(3)?,
                    prerelease: row.get::<_, i64>(4)? != 0,
                    published_at: row.get(5)?,
                    assets: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    // ── Acquired applications ─────────────────────────────────────────

    pub async fn upsert_store_installed(
        &self,
        installed: &StoreInstalled,
    ) -> Result<i64, AppError> {
        self.connection().await?.execute(
            "INSERT INTO store_installed
                (owner, name, release_tag, asset_name, checksum_ok, source)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(owner, name) DO UPDATE SET
                release_tag=excluded.release_tag,
                asset_name=excluded.asset_name,
                checksum_ok=excluded.checksum_ok,
                acquired_at=CURRENT_TIMESTAMP,
                source=excluded.source",
            params![
                installed.owner,
                installed.name,
                installed.release_tag,
                installed.asset_name,
                installed.checksum_ok,
                installed.source,
            ],
        )?;
        self.connection()
            .await?
            .query_row(
                "SELECT id FROM store_installed WHERE owner=?1 AND name=?2",
                params![installed.owner, installed.name],
                |row| row.get(0),
            )
            .map_err(AppError::from)
    }

    pub async fn list_store_installed(&self) -> Result<Vec<StoreInstalled>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT id, owner, name, release_tag, asset_name, checksum_ok, acquired_at, source
             FROM store_installed ORDER BY acquired_at DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(StoreInstalled {
                    id: row.get(0)?,
                    owner: row.get(1)?,
                    name: row.get(2)?,
                    release_tag: row.get(3)?,
                    asset_name: row.get(4)?,
                    checksum_ok: row.get(5)?,
                    acquired_at: row.get(6)?,
                    source: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub async fn remove_store_installed(&self, id: i64) -> Result<(), AppError> {
        self.connection()
            .await?
            .execute("DELETE FROM store_installed WHERE id=?1", params![id])?;
        Ok(())
    }

    // ── Search history ────────────────────────────────────────────────

    pub async fn add_store_search_history(&self, query: &str) -> Result<(), AppError> {
        self.connection().await?.execute(
            "INSERT INTO store_search_history(query) VALUES (?1)",
            params![query],
        )?;
        Ok(())
    }

    pub async fn list_store_search_history(&self, limit: i64) -> Result<Vec<String>, AppError> {
        let conn = self.connection().await?;
        let mut stmt =
            conn.prepare("SELECT query FROM store_search_history ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt
            .query_map(params![limit], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub async fn clear_store_search_history(&self) -> Result<(), AppError> {
        self.connection()
            .await?
            .execute("DELETE FROM store_search_history", [])?;
        Ok(())
    }

    // ── Per-forge host tokens ─────────────────────────────────────────

    /// Saves a token for a forge host, replacing any existing entry.
    pub async fn save_host_token(
        &self,
        host: &str,
        token: &str,
        display_name: Option<&str>,
    ) -> Result<(), AppError> {
        if host.trim().is_empty() || token.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "host and token must not be empty".into(),
            ));
        }
        self.connection().await?.execute(
            "INSERT INTO store_host_tokens(host, token, display_name)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(host) DO UPDATE SET
                token=excluded.token,
                display_name=excluded.display_name,
                created_at=CURRENT_TIMESTAMP",
            params![host.trim(), token.trim(), display_name],
        )?;
        Ok(())
    }

    /// Returns the token for a host, if one is saved.
    pub async fn host_token(&self, host: &str) -> Result<Option<String>, AppError> {
        Ok(self
            .connection()
            .await?
            .query_row(
                "SELECT token FROM store_host_tokens WHERE host=?1",
                params![host],
                |row| row.get::<_, String>(0),
            )
            .optional()?)
    }

    /// Lists saved hosts (without tokens) for the tweaks UI.
    pub async fn list_host_tokens(&self) -> Result<Vec<(String, String, String)>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT host, COALESCE(display_name,''), created_at FROM store_host_tokens ORDER BY created_at DESC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub async fn remove_host_token(&self, host: &str) -> Result<(), AppError> {
        self.connection()
            .await?
            .execute("DELETE FROM store_host_tokens WHERE host=?1", params![host])?;
        Ok(())
    }

    // ── Signed-in user session ─────────────────────────────────────────

    /// Persists the current user session, replacing any prior session.
    pub async fn save_user_session(
        &self,
        login: &str,
        avatar_url: Option<&str>,
        token: &str,
        token_id: &str,
        method: &str,
        expires_at: Option<i64>,
    ) -> Result<(), AppError> {
        self.connection().await?.execute(
            "INSERT INTO store_user_sessions(login, avatar_url, token, token_id, method, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(token_id) DO UPDATE SET
                login=excluded.login,
                avatar_url=excluded.avatar_url,
                token=excluded.token,
                method=excluded.method,
                expires_at=excluded.expires_at,
                created_at=CURRENT_TIMESTAMP",
            params![
                login,
                avatar_url,
                token,
                token_id,
                method,
                expires_at,
            ],
        )?;
        Ok(())
    }

    /// Reads the current session; keeps the token inside native storage only
    /// when the caller requests it.
    pub async fn user_session(
        &self,
        include_token: bool,
    ) -> Result<Option<(String, String, String, String, String, Option<i64>)>, AppError> {
        let conn = self.connection().await?;
        let mut stmt = conn.prepare(
            "SELECT login, COALESCE(avatar_url,''), token, token_id, method, expires_at
             FROM store_user_sessions ORDER BY id DESC LIMIT 1",
        )?;
        let mut rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<i64>>(5)?,
            ))
        })?;
        let row = match rows.next() {
            Some(Ok(row)) => row,
            Some(Err(error)) => return Err(error.into()),
            None => return Ok(None),
        };
        let (login, avatar_url, token, token_id, method, expires_at) = row;
        Ok(Some((
            login,
            avatar_url,
            if include_token {
                token.clone()
            } else {
                String::new()
            },
            token_id,
            method,
            expires_at,
        )))
    }

    pub async fn clear_user_session(&self) -> Result<(), AppError> {
        self.connection()
            .await?
            .execute("DELETE FROM store_user_sessions", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn store_tables_survive_reopening_and_upsert() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.db");
        let db = Database::open(&path).unwrap();

        let repo = StoreRepo {
            id: 0,
            owner: "komi-store".into(),
            name: "komi-store".into(),
            description: Some("App store".into()),
            language: Some("Kotlin".into()),
            stars: 24_900,
            forks: 915,
            license: Some("Apache-2.0".into()),
            tags: None,
            rating_summary: Some(r#"{"average":4.7,"count":120}"#.into()),
        };
        db.upsert_store_repo(&repo).await.unwrap();

        // Re-open and verify persistence.
        db.close().await;
        let db = Database::open(&path).unwrap();
        let loaded = db.get_store_repo("komi-store", "komi-store").await.unwrap();
        assert_eq!(loaded.as_ref().unwrap().stars, 24_900);

        // Upsert updates in place without duplicating rows.
        let mut updated = repo;
        updated.stars = 25_000;
        db.upsert_store_repo(&updated).await.unwrap();
        let repos = db.list_store_repos(10).await.unwrap();
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0].stars, 25_000);
    }

    #[tokio::test]
    async fn store_releases_and_installed_roundtrip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.db");
        let db = Database::open(&path).unwrap();

        let repo = StoreRepo {
            id: 0,
            owner: "owner".into(),
            name: "repo".into(),
            description: None,
            language: None,
            stars: 0,
            forks: 0,
            license: None,
            tags: None,
            rating_summary: None,
        };
        db.upsert_store_repo(&repo).await.unwrap();
        let repo_row = db
            .get_store_repo("owner", "repo")
            .await
            .unwrap()
            .unwrap()
            .id;

        let release = StoreRelease {
            repo_id: repo_row,
            tag: "v1.0.0".into(),
            name: Some("Release 1.0.0".into()),
            body: None,
            prerelease: false,
            published_at: Some("2026-01-01T00:00:00Z".into()),
            assets: Some(r#"[{"name":"app.deb"}]"#.into()),
        };
        db.upsert_store_release(&release).await.unwrap();
        let releases = db.list_store_releases(repo_row).await.unwrap();
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0].tag, "v1.0.0");

        let installed = StoreInstalled {
            id: 0,
            owner: "owner".into(),
            name: "repo".into(),
            release_tag: Some("v1.0.0".into()),
            asset_name: Some("app.deb".into()),
            checksum_ok: Some(true),
            acquired_at: None,
            source: Some("manual".into()),
        };
        let id = db.upsert_store_installed(&installed).await.unwrap();
        let list = db.list_store_installed().await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        db.remove_store_installed(id).await.unwrap();
        assert!(db.list_store_installed().await.unwrap().is_empty());

        // Search history roundtrip; newest first.
        db.add_store_search_history("aria2").await.unwrap();
        db.add_store_search_history("tauri").await.unwrap();
        let history = db.list_store_search_history(10).await.unwrap();
        assert_eq!(history, vec!["tauri", "aria2"]);
        db.clear_store_search_history().await.unwrap();
        assert!(db.list_store_search_history(10).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn host_tokens_and_user_session_roundtrip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.db");
        let db = Database::open(&path).unwrap();

        // Host token upsert replaces in place and survives reopening.
        db.save_host_token("codeberg.org", "ghp_secret", Some("Codeberg"))
            .await
            .unwrap();
        db.close().await;
        let db = Database::open(&path).unwrap();
        assert_eq!(
            db.host_token("codeberg.org").await.unwrap().as_deref(),
            Some("ghp_secret")
        );
        let hosts = db.list_host_tokens().await.unwrap();
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].0, "codeberg.org");
        db.remove_host_token("codeberg.org").await.unwrap();
        assert!(db.host_token("codeberg.org").await.unwrap().is_none());

        // User session persists and token is only revealed on demand.
        db.save_user_session(
            "alice",
            Some("https://example.com/a.png"),
            "gho_token",
            "tid-1",
            "pat",
            None,
        )
        .await
        .unwrap();
        let without = db.user_session(false).await.unwrap().unwrap();
        assert_eq!(without.0, "alice");
        assert_eq!(without.2, "");
        let with = db.user_session(true).await.unwrap().unwrap();
        assert_eq!(with.2, "gho_token");
        db.clear_user_session().await.unwrap();
        assert!(db.user_session(false).await.unwrap().is_none());
    }
}
