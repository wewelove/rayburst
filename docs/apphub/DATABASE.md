# Rayburst AppHub — Database

AppHub shares the single SQLite database `history.db`, exclusively owned by `src-tauri/src/database/`. The frontend never executes SQL.

## Schema 7 → 8

`SCHEMA_VERSION` moves from 7 to 8 (`src-tauri/src/database/mod.rs`). `schema.sql` appends 6 new tables, all with `CREATE TABLE IF NOT EXISTS`. Existing tables and records are untouched; opening an old database (user_version=7) creates the new tables and sets user_version to 8. No data is deleted.

## New tables

| Table | Description |
| --- | --- |
| `apphub_apps` | Repository-level app; `github_repo_id` UNIQUE |
| `apphub_releases` | Release; foreign key `app_id` |
| `apphub_assets` | Asset; foreign key `release_id`; `github_asset_id` UNIQUE |
| `apphub_downloads` | Download record; `id` UUID, `aria2_gid` |
| `apphub_installed_apps` | Installed app; foreign key `app_id` |
| `apphub_operations` | Operation record; `id` UUID |

## Ownership

The database is owned by the Rust `Database`, initialized on startup without depending on the WebView. Initialization failure never deletes data; only an explicit reset closes and removes files.
