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

-- Store repository metadata cache.
CREATE TABLE IF NOT EXISTS store_repos (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    owner          TEXT    NOT NULL,
    name           TEXT    NOT NULL,
    description    TEXT,
    language       TEXT,
    stars          INTEGER DEFAULT 0,
    forks          INTEGER DEFAULT 0,
    license        TEXT,
    tags           TEXT,
    rating_summary TEXT,
    fetched_at     DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(owner, name)
);

CREATE INDEX IF NOT EXISTS idx_store_repos_owner_name ON store_repos(owner, name);
CREATE INDEX IF NOT EXISTS idx_store_repos_fetched   ON store_repos(fetched_at);

-- Store release cache.
CREATE TABLE IF NOT EXISTS store_releases (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    repo_id      INTEGER NOT NULL REFERENCES store_repos(id) ON DELETE CASCADE,
    tag          TEXT    NOT NULL,
    name         TEXT,
    body         TEXT,
    prerelease   INTEGER DEFAULT 0,
    published_at DATETIME,
    assets       TEXT,
    fetched_at   DATETIME DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(repo_id, tag)
);

CREATE INDEX IF NOT EXISTS idx_store_releases_repo_tag ON store_releases(repo_id, tag);

-- Acquired application records (desktop "install" equivalent).
CREATE TABLE IF NOT EXISTS store_installed (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    owner        TEXT    NOT NULL,
    name         TEXT    NOT NULL,
    release_tag  TEXT,
    asset_name   TEXT,
    checksum_ok  INTEGER,
    acquired_at  DATETIME DEFAULT CURRENT_TIMESTAMP,
    source       TEXT    DEFAULT 'manual',
    UNIQUE(owner, name)
);

CREATE INDEX IF NOT EXISTS idx_store_installed_owner_name ON store_installed(owner, name);

-- Store search history.
CREATE TABLE IF NOT EXISTS store_search_history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    query       TEXT    NOT NULL,
    searched_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_store_search_history_searched ON store_search_history(searched_at);

-- Per-forge access tokens.
CREATE TABLE IF NOT EXISTS store_host_tokens (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    host         TEXT    NOT NULL,
    token        TEXT    NOT NULL,
    display_name TEXT,
    created_at   DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(host)
);

-- Signed-in user session (token stored like host tokens for now; may move to
-- platform keychain later).
CREATE TABLE IF NOT EXISTS store_user_sessions (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    login       TEXT    NOT NULL,
    avatar_url  TEXT,
    token       TEXT    NOT NULL,
    token_id    TEXT    NOT NULL UNIQUE,
    method      TEXT    DEFAULT 'pat',
    expires_at  DATETIME,
    created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Download mirror configuration.
CREATE TABLE IF NOT EXISTS store_mirrors (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    name       TEXT    NOT NULL,
    base_url   TEXT    NOT NULL,
    enabled    INTEGER DEFAULT 1,
    test_ms    INTEGER,
    updated_at DATETIME
);
