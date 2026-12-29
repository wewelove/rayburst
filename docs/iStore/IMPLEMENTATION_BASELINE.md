# Rayburst iStore — Phase 0 Implementation Baseline

基于 Rayburst v4.1.4 仓库的 iStore 增量开发基线复核。所有结论以实际源码为准。

## 1. 基线确认

| 项目 | 结果 |
|------|------|
| 当前分支 | `istore` |
| HEAD 提交 | `182f38fe release: v4.1.4` |
| package.json version | `4.1.4` |
| src-tauri/Cargo.toml version | `4.1.4` |
| 版本同步 | 一致（无需 bump） |
| 工作区未提交改动 | 仅 `任务书.md`（用户提供，保持 untracked） |
| 数据库 Schema 版本 | 7（`src-tauri/src/database/mod.rs`） |
| 数据库文件 | 单一 `history.db`，WAL，`rusqlite` |

## 2. 基线测试结果（全部通过）

| 检查 | 命令 | 结果 |
|------|------|------|
| 前端单元测试 | `pnpm test` | 92 文件 / 1199 测试通过 |
| Prettier 格式 | `pnpm format:check` | 全部匹配 |
| ESLint | `pnpm lint --max-warnings=0` | 通过 |
| 后端单元测试 | `cargo test --workspace --all-targets` | 337 通过（主 crate），0 失败 |
| Native Messaging 启动器 | `pnpm build:native-launcher` | 构建通过（cargo build 前置依赖） |

注意：首次 `cargo build` 会因 `generated-binaries\rayburst-browser-launcher-*.exe` 缺失而失败，需先执行 `pnpm build:native-launcher`；这是基线环境现象，与 iStore 改动无关。

## 3. 架构冲突复核（无未解决冲突）

| 检查点 | 现状 | iStore 影响 |
|--------|------|-------------|
| Tauri 命令注册 | `commands/mod.rs` + `lib.rs generate_handler!` | 新增 `commands/istore.rs`，注册即可 |
| 数据库所有权 | `database/` 单主 `history.db`，SCHEMA_VERSION 7 | iStore 表追加到 `schema.sql`，版本升至 8，`CREATE TABLE IF NOT EXISTS` 追加式迁移，原有记录保留 |
| 下载链路 | Aria2 Next via `src/api/aria2.ts` → `commands/aria2.rs` → `services/downloads/native.rs::prepare` | iStore 复用该链路，必须在选项中显式传 `media: "file"`，避免媒体探测（见 native.rs 逻辑） |
| 文件系统 | 命令层直接用 `std::fs`（无 `tauri.conf.json` `permissions` 节） | iStore 安装/解压/校验命令沿用此模式，不扩大 Tauri 权限面 |
| 代理 | `ProxyConfig` 在 `AppConfig`，前端 Pinia store 持有 | iStore GitHub 请求由 Rust reqwest 发出，代理配置从前端透传或从 config.json store 读取 |
| GitHub 连接 | CSP `connect-src 'self'`，WebView 不得直连 api.github.com | 所有 GitHub API 走 Rust 命令，前端仅调 Tauri 命令 |
| 令牌持久化 | `http_auth_credentials` 表 + `http_auth_save/find` 命令 | iStore GitHub Token 复用该表，origin 固定为 `https://api.github.com` |
| 校验命令 | `file_checksum`（SHA-256/SHA-512/SHA-1/MD5） | iStore 校验可直接复用，无需新命令 |
| 路由/侧边栏 | Vue Router + `AppSidebar` + `useTaskDestinations` | 新增 `/istore/*` 路由与侧边栏入口 |
| i18n | 27 个 `messages.json` + `catalog.json`；`I18nKey` 从 en-US 自动派生 | 新增 `istore` 命名空间，用 Python 批处理脚本同步 27 语言 |

## 4. 数据库迁移方案（Schema 7 → 8）

- 在 `src-tauri/src/database/schema.sql` 追加 `CREATE TABLE IF NOT EXISTS` 的六张 iStore 表（`iStore_apps`、`iStore_releases`、`iStore_assets`、`iStore_downloads`、`iStore_installed_apps`、`iStore_operations`），含主键、外键、唯一约束（`github_repo_id` 唯一）、索引。
- `SCHEMA_VERSION` 由 7 改为 8。
- `Database::open` 已处理升级：现有数据库执行 schema.sql 后 `user_version` 设为 8，旧表与记录不受影响；`user_version > SCHEMA_VERSION` 时返回 `AppError::NewerDatabase`，拒绝静默降级。
- 迁移纯追加，无 `DROP TABLE`，无对原有 `download_history` 字段的改动，可安全回滚代码（数据保留，旧程序打开 v8 数据库会因 `NewerDatabase` 报错并拒绝，符合“不得静默降级”）。
- 测试点：Schema 7 文件升级到 8、原有记录保留、外键有效、重复 GitHub 仓库不重复插入、损坏数据库不影响原有下载功能。

## 5. 新增 Tauri 命令（Phase 1 首批）

- `istore_search_repositories`
- `istore_get_repository`
- `istore_get_releases`
- `istore_add_app`
- `istore_remove_app`
- `istore_list_library`
- `istore_get_app_detail`
- `istore_toggle_favorite`
- `istore_github_token_set`
- `istore_github_token_get`

全部注册至 `commands/mod.rs` 与 `lib.rs` 的 `generate_handler!`，返回结构化 DTO，错误统一用 `AppError`（`InvalidInput`/`NotFound`/`Io`/`Database`/`Aria2` 等现有变体，不新增变体除非无法覆盖）。

## 6. 风险清单

1. **仅 Windows 本地可验证**：macOS DMG/PKG、Linux DEB/RPM/AppImage 安装器无法在此机器端到端验证，Phase 5 相关平台构建结果标记为“未在本机验证”，CI 矩阵负责覆盖。
2. **SCHEMA_VERSION 升级**：追加式表创建是安全的，但需在合并前验证 `Database::open` 对已有 v7 数据库的升级路径（已有单元测试框架可覆盖）。
3. **GitHub 速率限制**：无 Token 时每小时 60 次请求，需在命令层正确处理 HTTP 403/4029 并向前端返回可理解错误，不假装成功。
4. **媒体探测竞态**：iStore 下载 URI 若不显式传 `media: "file"`，会被 `native.rs::prepare` 送入媒体探测流程；命令层必须强制设置并测试。
5. **Token 隐私**：Token 存入 `http_auth_credentials` 表时不得被诊断日志明文输出。

## 7. Phase 1 文件修改清单

### 新增
- `src-tauri/src/services/istore/mod.rs`
- `src-tauri/src/services/istore/models.rs`
- `src-tauri/src/services/istore/github.rs`
- `src-tauri/src/commands/istore.rs`
- `src/api/istore.ts`
- `src/stores/istore.ts`
- `src/views/istore/DiscoverView.vue`
- `src/views/istore/AppDetailView.vue`
- `src/views/istore/LibraryView.vue`
- `src/components/istore/AppCard.vue`
- `src/components/istore/AppDetailHeader.vue`
- `src/components/istore/ReleaseList.vue`
- `src/components/istore/AssetSelector.vue`
- `src/components/istore/InstallButton.vue`
- `src/components/istore/OperationProgress.vue`
- `docs/iStore/ARCHITECTURE.md`（后续各阶段补充 `DATABASE.md`、`API.md`、`INSTALLER.md`、`SECURITY.md`、`TESTING.md`、`USER_GUIDE.md`）

### 修改
- `src-tauri/src/database/schema.sql`（追加 iStore 六张表）
- `src-tauri/src/database/mod.rs`（`SCHEMA_VERSION` 7 → 8）
- `src-tauri/src/commands/mod.rs`（追加 `istore` 模块）
- `src-tauri/src/lib.rs`（`generate_handler!` 注册 iStore 命令）
- `src/router/index.ts`（`/istore/*` 路由）
- `src/layouts/MainLayout.vue`（iStore 入口，视设计决定）
- `src/components/layout/AppSidebar.vue`（我的应用 / 搜索发现 / 下载中心）
- `src/shared/locales/en-US/messages.json`（`istore` 命名空间，schema）
- `src/shared/locales/{其余 26 语言}/messages.json`（经 Python 批处理脚本同步）
- `src-tauri/Cargo.toml`（dev-dependency：`httpmock`，仅用于单元测试 Mock GitHub 响应）

## 8. 下一步

进入【阶段 1：GitHub API 与应用库】，按上述清单实现搜索、详情、Release、应用库 CRUD、收藏，以及前端发现页/详情页/库页，完成 `docs/iStore/IMPLEMENTATION_BASELINE.md` 所述 Phase 1 交付条件。
