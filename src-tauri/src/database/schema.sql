-- Download history persistence: stores completed/errored task records
-- independently from the aria2 session file (which only keeps active tasks).
CREATE TABLE IF NOT EXISTS download_history (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  gid           TEXT    NOT NULL UNIQUE,
  name          TEXT    NOT NULL,
  uri           TEXT,
  dir           TEXT,
  total_length  INTEGER DEFAULT 0,
  status        TEXT    NOT NULL,
  task_type     TEXT    DEFAULT 'uri',
  added_at      DATETIME,
  created_at    DATETIME DEFAULT CURRENT_TIMESTAMP,
  completed_at  DATETIME,
  meta          TEXT
);

CREATE INDEX IF NOT EXISTS idx_dh_status    ON download_history(status);
CREATE INDEX IF NOT EXISTS idx_dh_completed ON download_history(completed_at);

-- Default database browsing reads in index order without a temporary sort.
CREATE INDEX IF NOT EXISTS idx_dh_order
  ON download_history(COALESCE(added_at, completed_at) DESC, id DESC);
CREATE TABLE IF NOT EXISTS task_birth (gid TEXT PRIMARY KEY, added_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE IF NOT EXISTS bt_selection (
    gid TEXT PRIMARY KEY,
    policy TEXT NOT NULL,
    deferred INTEGER NOT NULL DEFAULT 0 CHECK(deferred IN (0, 1))
);
-- HTTP Basic Auth credentials scoped by normalized URL origin.
CREATE TABLE IF NOT EXISTS http_auth_credentials (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  origin        TEXT     NOT NULL,
  username      TEXT     NOT NULL,
  password      TEXT     NOT NULL,
  created_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  last_used_at  DATETIME,
  UNIQUE(origin, username)
);

CREATE INDEX IF NOT EXISTS idx_http_auth_credentials_origin
  ON http_auth_credentials(origin);

-- Version 6 kept browser handoff receipts; handoffs no longer persist.
DROP TABLE IF EXISTS download_submissions;

CREATE TABLE IF NOT EXISTS file_renames (
    gid TEXT PRIMARY KEY REFERENCES download_history(gid) ON DELETE CASCADE,
    old_path TEXT NOT NULL,
    new_path TEXT NOT NULL,
    name TEXT NOT NULL
);

-- iStore: GitHub-sourced application catalog (Rayburst iStore, schema 8).
-- Purely additive; existing tables and records are untouched.
CREATE TABLE IF NOT EXISTS iStore_apps (
  id             INTEGER PRIMARY KEY AUTOINCREMENT,
  github_repo_id INTEGER NOT NULL UNIQUE,
  owner          TEXT    NOT NULL,
  repo           TEXT    NOT NULL,
  name           TEXT    NOT NULL,
  description    TEXT,
  homepage       TEXT,
  license        TEXT,
  default_branch TEXT,
  stars          INTEGER DEFAULT 0,
  forks          INTEGER DEFAULT 0,
  is_favorite    INTEGER NOT NULL DEFAULT 0 CHECK(is_favorite IN (0, 1)),
  created_at     DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at     DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_istore_apps_github_repo_id ON iStore_apps(github_repo_id);
CREATE INDEX IF NOT EXISTS idx_istore_apps_favorite ON iStore_apps(is_favorite);

CREATE TABLE IF NOT EXISTS iStore_releases (
  id              INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id          INTEGER NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE,
  github_release_id INTEGER NOT NULL,
  tag_name        TEXT    NOT NULL,
  version         TEXT    NOT NULL,
  release_name    TEXT,
  release_url     TEXT,
  published_at    DATETIME,
  is_prerelease   INTEGER NOT NULL DEFAULT 0 CHECK(is_prerelease IN (0, 1)),
  is_draft        INTEGER NOT NULL DEFAULT 0 CHECK(is_draft IN (0, 1)),
  body            TEXT,
  etag            TEXT,
  fetched_at      DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(app_id, github_release_id)
);

CREATE INDEX IF NOT EXISTS idx_istore_releases_app ON iStore_releases(app_id);

CREATE TABLE IF NOT EXISTS iStore_assets (
  id               INTEGER PRIMARY KEY AUTOINCREMENT,
  release_id       INTEGER NOT NULL REFERENCES iStore_releases(id) ON DELETE CASCADE,
  github_asset_id  INTEGER NOT NULL UNIQUE,
  name             TEXT    NOT NULL,
  download_url     TEXT    NOT NULL,
  browser_download_url TEXT,
  content_type     TEXT,
  size             INTEGER DEFAULT 0,
  platform         TEXT,
  architecture     TEXT,
  package_format   TEXT,
  match_confidence REAL,
  UNIQUE(release_id, github_asset_id)
);

CREATE INDEX IF NOT EXISTS idx_istore_assets_release ON iStore_assets(release_id);

CREATE TABLE IF NOT EXISTS iStore_downloads (
  id             TEXT PRIMARY KEY,
  app_id         INTEGER REFERENCES iStore_apps(id) ON DELETE SET NULL,
  release_id     INTEGER REFERENCES iStore_releases(id) ON DELETE SET NULL,
  asset_id       INTEGER REFERENCES iStore_assets(id) ON DELETE SET NULL,
  aria2_gid      TEXT UNIQUE,
  file_path      TEXT,
  status         TEXT    NOT NULL,
  downloaded_bytes INTEGER DEFAULT 0,
  total_bytes    INTEGER DEFAULT 0,
  error_message  TEXT,
  created_at     DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at     DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  completed_at   DATETIME
);

CREATE INDEX IF NOT EXISTS idx_istore_downloads_aria2_gid ON iStore_downloads(aria2_gid);
CREATE INDEX IF NOT EXISTS idx_istore_downloads_status ON iStore_downloads(status);
CREATE INDEX IF NOT EXISTS idx_istore_downloads_app ON iStore_downloads(app_id);

CREATE TABLE IF NOT EXISTS iStore_installed_apps (
  id               INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id           INTEGER NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE,
  installed_version TEXT    NOT NULL,
  install_type     TEXT    NOT NULL,
  install_path     TEXT    NOT NULL,
  data_path        TEXT,
  uninstall_strategy TEXT,
  source_download_id TEXT REFERENCES iStore_downloads(id),
  is_managed       INTEGER NOT NULL DEFAULT 1 CHECK(is_managed IN (0, 1)),
  installed_at     DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at       DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(app_id)
);

CREATE INDEX IF NOT EXISTS idx_istore_installed_apps_app ON iStore_installed_apps(app_id);

CREATE TABLE IF NOT EXISTS iStore_operations (
  id            TEXT PRIMARY KEY,
  app_id        INTEGER NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE,
  operation_type TEXT   NOT NULL,
  status        TEXT    NOT NULL,
  current_step  TEXT,
  progress      INTEGER DEFAULT 0 CHECK(progress BETWEEN 0 AND 100),
  error_code    TEXT,
  error_message TEXT,
  recovery_data TEXT,
  created_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  updated_at    DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  completed_at  DATETIME
);

CREATE INDEX IF NOT EXISTS idx_istore_operations_app ON iStore_operations(app_id);
CREATE INDEX IF NOT EXISTS idx_istore_operations_status ON iStore_operations(status);
