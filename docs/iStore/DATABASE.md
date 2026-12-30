# Rayburst iStore — 数据库设计

iStore 使用 Rayburst 现有的单一 SQLite 数据库 `history.db`，由 `src-tauri/src/database/` 统一拥有。前端不直接操作 SQLite，所有数据访问经 Rust `Database` 模块完成。

## 1. Schema 版本

| 字段 | 值 |
|---|---|
| 当前版本 | `SCHEMA_VERSION = 8` |
| 前一版本 | 7 |
| 迁移方式 | 纯追加，`CREATE TABLE IF NOT EXISTS` |
| 外键 | 启用 (`PRAGMA foreign_keys=ON`) |
| 事务 | 多语句形成一次原子操作 |

`Database::open` 先执行 `schema.sql`（含新增 iStore 表），再将 `user_version` 设为 8。若现有数据库版本大于 8，返回 `AppError::NewerDatabase` 并拒绝打开，不做静默降级。

## 2. 表定义

### iStore_apps
应用库记录，对应一个 GitHub 仓库，以 `github_repo_id` 唯一标识。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT | 稳定应用 ID |
| github_repo_id | INTEGER | NOT NULL UNIQUE | GitHub 仓库 ID |
| owner | TEXT | NOT NULL | 仓库所有者 |
| repo | TEXT | NOT NULL | 仓库名 |
| name | TEXT | NOT NULL | 应用显示名 |
| description | TEXT | | 描述 |
| homepage | TEXT | | 主页 |
| license | TEXT | | 许可证 |
| default_branch | TEXT | | 默认分支 |
| stars | INTEGER | DEFAULT 0 | Star 数 |
| forks | INTEGER | DEFAULT 0 | Fork 数 |
| is_favorite | INTEGER | DEFAULT 0 CHECK(0,1) | 收藏状态 |
| created_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 创建时间 |
| updated_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 更新时间 |

索引：`idx_istore_apps_github_repo_id`、`idx_istore_apps_favorite`。

### iStore_releases
GitHub Release 记录，关联 iStore_apps。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT |  |
| app_id | INTEGER | NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE | 应用 ID |
| github_release_id | INTEGER | NOT NULL | GitHub Release ID |
| tag_name | TEXT | NOT NULL | 标签名 |
| version | TEXT | NOT NULL | 版本字符串 |
| release_name | TEXT | | 发布标题 |
| release_url | TEXT | | 发布页 URL |
| published_at | DATETIME | | 发布时间 |
| is_prerelease | INTEGER | DEFAULT 0 CHECK(0,1) | 预发布 |
| is_draft | INTEGER | DEFAULT 0 CHECK(0,1) | 草稿 |
| body | TEXT | | 发布说明 |
| etag | TEXT | | 条件请求 ETag |
| fetched_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 抓取时间 |

约束：`UNIQUE(app_id, github_release_id)`。索引：`idx_istore_releases_app`。

### iStore_assets
Release 资产记录。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT |  |
| release_id | INTEGER | NOT NULL REFERENCES iStore_releases(id) ON DELETE CASCADE | 发布 ID |
| github_asset_id | INTEGER | NOT NULL UNIQUE | GitHub 资产 ID |
| name | TEXT | NOT NULL | 文件名 |
| download_url | TEXT | NOT NULL | 下载 URL |
| browser_download_url | TEXT | | 浏览器下载 URL |
| content_type | TEXT | | MIME 类型 |
| size | INTEGER | DEFAULT 0 | 文件大小 |
| platform | TEXT | | 匹配平台 |
| architecture | TEXT | | 匹配架构 |
| package_format | TEXT | | 包格式 |
| match_confidence | REAL | | 匹配置信度 |

约束：`UNIQUE(release_id, github_asset_id)`。索引：`idx_istore_assets_release`。

### iStore_downloads
下载记录，UUID 与 Aria2 GID 原子关联。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | TEXT | PRIMARY KEY | 下载 UUID（与 GID 相同）|
| app_id | INTEGER | REFERENCES iStore_apps(id) ON DELETE SET NULL | 应用 ID |
| release_id | INTEGER | REFERENCES iStore_releases(id) ON DELETE SET NULL | 发布 ID |
| asset_id | INTEGER | REFERENCES iStore_assets(id) ON DELETE SET NULL | 资产 ID |
| aria2_gid | TEXT | UNIQUE | Aria2 GID |
| file_path | TEXT | | 下载完成后文件路径 |
| status | TEXT | NOT NULL | 下载状态 |
| downloaded_bytes | INTEGER | DEFAULT 0 | 已下载字节 |
| total_bytes | INTEGER | DEFAULT 0 | 总字节 |
| error_message | TEXT | | 错误信息 |
| created_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 创建时间 |
| updated_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 更新时间 |
| completed_at | DATETIME | | 完成时间 |

索引：`idx_istore_downloads_aria2_gid`、`idx_istore_downloads_status`、`idx_istore_downloads_app`。

### iStore_installed_apps
已安装应用快照，每个 app 最多一条（UNIQUE app_id）。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | INTEGER | PRIMARY KEY AUTOINCREMENT |  |
| app_id | INTEGER | NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE | 应用 ID |
| installed_version | TEXT | NOT NULL | 已安装版本 |
| install_type | TEXT | NOT NULL | 安装类型（ZIP/MSI/...）|
| install_path | TEXT | NOT NULL | 安装路径 |
| data_path | TEXT | | 用户数据路径 |
| uninstall_strategy | TEXT | | 卸载策略 |
| source_download_id | TEXT | REFERENCES iStore_downloads(id) | 来源下载记录 |
| is_managed | INTEGER | DEFAULT 1 CHECK(0,1) | 是否受管理 |
| installed_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 安装时间 |
| updated_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 更新时间 |

索引：`idx_istore_installed_apps_app`。

### iStore_operations
操作记录（install / update / uninstall），用于进度跟踪与故障恢复。

| 字段 | 类型 | 约束 | 说明 |
|---|---|---|---|
| id | TEXT | PRIMARY KEY | 操作 UUID |
| app_id | INTEGER | NOT NULL REFERENCES iStore_apps(id) ON DELETE CASCADE | 应用 ID |
| operation_type | TEXT | NOT NULL | 操作类型 |
| status | TEXT | NOT NULL | 操作状态 |
| current_step | TEXT | | 当前步骤 |
| progress | INTEGER | DEFAULT 0 CHECK(0..100) | 进度百分比 |
| error_code | TEXT | | 错误码 |
| error_message | TEXT | | 错误信息 |
| recovery_data | TEXT | | 恢复数据 |
| created_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 创建时间 |
| updated_at | DATETIME | NOT NULL DEFAULT CURRENT_TIMESTAMP | 更新时间 |
| completed_at | DATETIME | | 完成时间 |

索引：`idx_istore_operations_app`、`idx_istore_operations_status`。

## 3. 迁移与安全

- 无 `DROP TABLE`，无对原有 `download_history` 等表的改动
- 原有记录在升级后保留；重复 GitHub 仓库不会重复插入（`github_repo_id` 唯一 + upsert）
- 损坏数据库不影响原有下载功能；版本大于 8 时拒绝打开
- 测试点：Schema 7→8 升级、外键有效、重复仓库去重、损坏库不影响原有功能
