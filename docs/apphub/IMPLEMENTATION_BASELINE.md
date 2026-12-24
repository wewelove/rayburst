# Rayburst AppHub 实施基线 (Phase 0)

本文记录 Phase 0 源码复核结论，作为后续阶段开发的参考基线。

## 基线版本

| 项 | 值 |
|---|---|
| 分支 | `store` |
| 提交 | `182f38fe release: v4.1.4` |
| package.json version | `4.1.4` |
| Cargo.toml version | `4.1.4` |
| 数据库 Schema 版本 | `7` (`src-tauri/src/database/mod.rs`) |
| 数据库文件 | `history.db` (`src-tauri/src/database/mod.rs`, `commands/database.rs`) |

## 现有架构复核

### 前端
- Vue 3 Composition API + Pinia + Vue Router + Naive UI
- 路由：`src/router/index.ts`，根布局 `src/layouts/MainLayout.vue`
- 侧边栏：`src/components/layout/AppSidebar.vue`（任务作用域 + 设置/扩展/关于）
- 设置页面：`src/components/preference/*.vue`（general/downloads/bt/ed2k/network/advanced）
- API 层：`src/api/aria2.ts`（全部经 Tauri `invoke` 转发到 Rust）
- 类型：`src/shared/types.ts`（`AppConfig` 在第 427 行）
- 常量：`src/shared/constants.ts`（`DEFAULT_APP_CONFIG`）
- 国际化：`src/shared/locales/<locale>/messages.json`，27 个语言，命名空间 `about/app/preferences/task/media/navigation/extension`，schema 为 `en-US`

### 后端 (Rust / Tauri 2)
- `src-tauri/src/lib.rs`：`tauri::generate_handler![...]` 注册全部命令，`setup_app` 初始化服务与数据库
- `src-tauri/src/commands/mod.rs`：命令模块 re-export，每个模块 `pub mod xxx; pub use xxx::*;`
- `src-tauri/src/services/mod.rs`：后端服务编排（config/pump/stat/speed/monitor/aria2_events/http_api/downloads/tasks/...）
- 数据库：`src-tauri/src/database/`（`Database` 单一拥有者，`history.db`，WAL，外键，`SCHEMA_VERSION`）
- 下载引擎：Aria2 Next sidecar，前端经 `src/api/aria2.ts` → `commands/aria2.rs` → `services/tasks/TaskService`
- 错误类型：`src-tauri/src/error.rs` `AppError`（已含 Database/InvalidInput/NotFound/Conflict/Io/Aria2 等，AppHub 可复用）
- HTTP 客户端：`reqwest`（`rustls-tls`, `json`，`default-features = false`）
- 版本比较：`semver` 1.x
- 哈希：`sha2` / `sha1` / `md-5`
- ZIP 解压：`zip` crate（已依赖，`deflate` feature）
- UUID：`uuid`（v4, serde）
- 时间：`chrono`

### 数据库迁移模式
- `Database::open` 读取 `PRAGMA user_version`，若 `version > SCHEMA_VERSION` 拒绝打开并返回 `AppError::NewerDatabase`
- 执行 `schema.sql`（全部 `CREATE TABLE IF NOT EXISTS`），再把 `user_version` 设为 `SCHEMA_VERSION`
- 因此从 Schema 7 升级到 8 只需：`SCHEMA_VERSION: 8` + 在 `schema.sql` 追加 AppHub 新表（`CREATE TABLE IF NOT EXISTS`），旧表不变，原有记录保留

### 权限与 CSP
- `tauri.conf.json` CSP `connect-src 'self' ipc: http://ipc.localhost`，前端不得直接访问 `api.github.com`，GitHub API 必须经 Rust `reqwest` + Tauri 命令
- 不得扩大文件系统或进程执行权限

## 待新增文件清单 (预估)

后端：
- `src-tauri/src/database/schema.sql` 追加 6 张 AppHub 表
- `src-tauri/src/services/apphub/mod.rs`
- `src-tauri/src/services/apphub/github.rs`（GitHub REST 客户端：超时、分页、ETag、RateLimit、代理）
- `src-tauri/src/services/apphub/models.rs`（GitHub 响应 DTO）
- `src-tauri/src/services/apphub/asset_matcher.rs`（平台/架构/包格式识别）
- `src-tauri/src/services/apphub/downloads.rs`（AppHub 下载记录与 Aria2 GID 关联）
- `src-tauri/src/services/apphub/verifier.rs`（SHA256 校验）
- `src-tauri/src/services/apphub/installer/`（便携安装器 trait + 各平台实现）
- `src-tauri/src/services/apphub/uninstaller.rs`
- `src-tauri/src/services/apphub/updater.rs`（第三方应用更新，独立于 Rayburst 自更新）
- `src-tauri/src/commands/apphub.rs`
- `src-tauri/src/services/apphub/tests/`（单元测试）

前端：
- `src/shared/apphub/types.ts`
- `src/shared/apphub/constants.ts`
- `src/api/apphub.ts`
- `src/stores/apphub.ts`
- `src/views/apphub/DiscoverView.vue`
- `src/views/apphub/AppDetailView.vue`
- `src/views/apphub/LibraryView.vue`
- `src/views/apphub/DownloadsView.vue`
- `src/components/apphub/*.vue`
- `src/router/index.ts` 新增路由
- `src/components/layout/AppSidebar.vue` 新增入口
- `src/components/preference/AppHub.vue`（设置 > 应用标签页，GitHub Token）
- 27 个 locale `messages.json` 新增 `apphub` 命名空间

## 数据库迁移方案 (Schema 7 → 8)

1. `src-tauri/src/database/mod.rs`：`SCHEMA_VERSION` 从 7 改为 8
2. `src-tauri/src/database/schema.sql`：追加
   - `apphub_apps`（`github_repo_id` UNIQUE）
   - `apphub_releases`（`app_id` FK）
   - `apphub_assets`（`release_id` FK, `github_asset_id` UNIQUE）
   - `apphub_downloads`（`id` UUID, `aria2_gid`）
   - `apphub_installed_apps`（`app_id` FK）
   - `apphub_operations`（`id` UUID）
   - 相应索引、外键、状态 CHECK 约束
3. 现有 `download_history` 等表不作修改，原有记录完整保留
4. 新程序首次打开旧 DB（user_version=7）时，`schema.sql` 创建新表，`user_version` 设为 8，完成迁移

## 新增 Tauri 命令 (预估)

`apphub_search_repositories`, `apphub_get_repository`, `apphub_get_releases`,
`apphub_get_release_assets`, `apphub_add_app`, `apphub_remove_app`,
`apphub_toggle_favorite`, `apphub_list_library`, `apphub_get_app_detail`,
`apphub_match_assets`, `apphub_start_download`, `apphub_cancel_download`,
`apphub_get_downloads`, `apphub_verify_download`, `apphub_install`,
`apphub_check_updates`, `apphub_update`, `apphub_uninstall`,
`apphub_operation_status`, `apphub_get_operation_history`

全部注册到 `src-tauri/src/commands/mod.rs` 与 `lib.rs` `generate_handler!`。

## 风险清单

| 风险 | 缓解 |
|---|---|
| GitHub API 速率限制 (无 Token 60 req/h) | ETag/304 缓存、可选 Token、错误类型区分 403/429 |
| 下载 GID 关联竞态 | Rust 原生：先写下载意图 UUID → 提交 Aria2 → 原子关联；启动 reconciliation |
| ZIP 路径穿越/压缩炸弹 | 专用 staging 目录、清理文件名、禁止 `../`/绝对路径/软链接、体积上限 |
| 安装卸载误删用户数据 | 仅删除 AppHub 托管目录，默认保留用户数据，非 AppHub 管理应用拒绝卸载 |
| 前端直接调用 GitHub | CSP 禁止，全部经 Rust `reqwest` |
| Schema 8 降级 | `user_version > SCHEMA_VERSION` 拒绝打开，保留原数据 |

## 阶段验收

- `cargo test --workspace --all-targets` 通过（含新增数据库迁移测试）
- `cargo clippy` 无新增警告
- `pnpm format:check`、`pnpm lint`、`npx vue-tsc --noEmit` 通过
- 原有下载功能无回归（既有 vitest + cargo test 均通过）
