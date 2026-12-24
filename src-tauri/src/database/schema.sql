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

-- AppHub: opened-source app lifecycle management (Schema 8).
-- A GitHub repository maps to one stable AppHub app record, identified by
-- github_repo_id (not owner/repo string).
CREATE TABLE IF NOT EXISTS apphub_apps (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    github_repo_id INTEGER NOT NULL UNIQUE,
    owner          TEXT    NOT NULL,
    repo           TEXT    NOT NULL,
    name           TEXT    NOT NULL,
    description    TEXT,
    homepage       TEXT,
    license        TEXT,
    default_branch TEXT    NOT NULL DEFAULT 'main',
    stars          INTEGER DEFAULT 0,
    forks          INTEGER DEFAULT 0,
    is_favorite    INTEGER NOT NULL DEFAULT 0 CHECK(is_favorite IN (0, 1)),
    created_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at     DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_apphub_apps_github_repo_id ON apphub_apps(github_repo_id);
CREATE INDEX IF NOT EXISTS idx_apphub_apps_updated_at ON apphub_apps(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_apphub_apps_is_favorite ON apphub_apps(is_favorite);

CREATE TABLE IF NOT EXISTS apphub_releases (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    app_id        INTEGER NOT NULL REFERENCES apphub_apps(id) ON DELETE CASCADE,
    tag_name      TEXT    NOT NULL,
    version       TEXT,
    release_name  TEXT,
    release_url   TEXT,
    published_at  DATETIME,
    is_prerelease INTEGER NOT NULL DEFAULT 0 CHECK(is_prerelease IN (0, 1)),
    is_draft      INTEGER NOT NULL DEFAULT 0 CHECK(is_draft IN (0, 1)),
    body          TEXT,
    etag          TEXT,
    fetched_at    DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_apphub_releases_app_id ON apphub_releases(app_id);
CREATE INDEX IF NOT EXISTS idx_apphub_releases_published_at ON apphub_releases(published_at DESC);
CREATE INDEX IF NOT EXISTS idx_apphub_releases_tag ON apphub_releases(tag_name);

CREATE TABLE IF NOT EXISTS apphub_assets (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    release_id        INTEGER NOT NULL REFERENCES apphub_releases(id) ON DELETE CASCADE,
    github_asset_id   INTEGER NOT NULL UNIQUE,
    name              TEXT    NOT NULL,
    download_url      TEXT    NOT NULL,
    content_type      TEXT,
    size              INTEGER DEFAULT 0,
    platform          TEXT,
    architecture      TEXT,
    package_format    TEXT,
    checksum_algorithm TEXT,
    checksum_value    TEXT,
    match_confidence  TEXT,
    downloaded_at     DATETIME
);

CREATE INDEX IF NOT EXISTS idx_apphub_assets_release_id ON apphub_assets(release_id);
CREATE INDEX IF NOT EXISTS idx_apphub_assets_github_asset_id ON apphub_assets(github_asset_id);
CREATE INDEX IF NOT EXISTS idx_apphub_assets_platform_arch ON apphub_assets(platform, architecture);

CREATE TABLE IF NOT EXISTS apphub_downloads (
    id             TEXT PRIMARY KEY,            -- UUID, independent of Aria2 GID
    app_id         INTEGER NOT NULL REFERENCES apphub_apps(id) ON DELETE CASCADE,
    release_id     INTEGER REFERENCES apphub_releases(id) ON DELETE SET NULL,
    asset_id       INTEGER REFERENCES apphub_assets(id) ON DELETE SET NULL,
    aria2_gid      TEXT UNIQUE,                  -- Aria2 GID, correlation only
    file_path      TEXT,
    url            TEXT    NOT NULL DEFAULT '',   -- source URL, needed to resume
    status         TEXT    NOT NULL DEFAULT 'pending',
    downloaded_bytes INTEGER DEFAULT 0,
    total_bytes    INTEGER DEFAULT 0,
    error_message  TEXT,
    created_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    completed_at   DATETIME
);

CREATE INDEX IF NOT EXISTS idx_apphub_downloads_app_id ON apphub_downloads(app_id);
CREATE INDEX IF NOT EXISTS idx_apphub_downloads_status ON apphub_downloads(status);
CREATE INDEX IF NOT EXISTS idx_apphub_downloads_aria2_gid ON apphub_downloads(aria2_gid);
CREATE INDEX IF NOT EXISTS idx_apphub_downloads_created_at ON apphub_downloads(created_at DESC);

CREATE TABLE IF NOT EXISTS apphub_installed_apps (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    app_id           INTEGER NOT NULL REFERENCES apphub_apps(id) ON DELETE CASCADE,
    installed_version TEXT,
    install_type     TEXT    NOT NULL,
    install_path     TEXT    NOT NULL,
    data_path        TEXT,
    uninstall_strategy TEXT,
    source_download_id TEXT REFERENCES apphub_downloads(id) ON DELETE SET NULL,
    is_managed       INTEGER NOT NULL DEFAULT 1 CHECK(is_managed IN (0, 1)),
    installed_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at       DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_apphub_installed_apps_app_id ON apphub_installed_apps(app_id);
CREATE INDEX IF NOT EXISTS idx_apphub_installed_apps_installed_version ON apphub_installed_apps(installed_version);

CREATE TABLE IF NOT EXISTS apphub_operations (
    id             TEXT PRIMARY KEY,            -- UUID
    app_id         INTEGER NOT NULL REFERENCES apphub_apps(id) ON DELETE CASCADE,
    operation_type TEXT    NOT NULL,
    status         TEXT    NOT NULL DEFAULT 'pending',
    current_step   TEXT,
    progress       INTEGER DEFAULT 0 CHECK(progress >= 0 AND progress <= 100),
    error_code     TEXT,
    error_message  TEXT,
    recovery_data  TEXT,
    created_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    completed_at   DATETIME
);

CREATE INDEX IF NOT EXISTS idx_apphub_operations_app_id ON apphub_operations(app_id);
CREATE INDEX IF NOT EXISTS idx_apphub_operations_status ON apphub_operations(status);
CREATE INDEX IF NOT EXISTS idx_apphub_operations_created_at ON apphub_operations(created_at DESC);
