# Rayburst iStore — 最终交付报告

## 1. 概览

| 项目 | 说明 |
|---|---|
| 项目代号 | Rayburst iStore |
| 基础版本 | Rayburst v4.1.4 |
| 基准分支 | `istore` |
| 开发周期 | Phase 0 → Phase 6（全部完成）|
| 数据库 Schema | 7 → 8（纯追加迁移）|
| 新增 Tauri 命令 | 17 个 |
| 新增前端页面 | 4 个（Discover / AppDetail / Library / DownloadCenter）|
| 新增前端组件 | AppCard、AssetSelector |
| 支持包格式 | ZIP、MSI、PKG、DEB、RPM、EXE（按平台）|
| 支持平台 | Windows、macOS、Linux |
| 国际化 | 27 种语言（`istore` 命名空间）|

## 2. 实际完成的功能

1. **GitHub 开源软件发现**：搜索仓库、查看详情、获取 Release 与资产、ETag 条件请求、可选 Token 认证、代理复用、请求中止。
2. **本地应用库**：添加/移除应用、收藏/取消收藏、查看详情、按收藏/更新时间排序、筛选已安装/未安装/可更新。
3. **资产智能匹配**：AssetMatcher 按平台/架构/包格式打分，多候选时要求用户手动选择，不自动误判。
4. **下载管理**：复用 Aria2 Next 链路，显式 `media: "file"` 避免媒体探测，UUID + GID 原子关联，进度/暂停/恢复/取消。
5. **文件校验**：下载后计算 SHA256，区分 `HASH_CALCULATED_ONLY` / `HASH_MATCHED` / `HASH_MISMATCH`，不把下载成功等同安全验证。
6. **便携应用安装**：ZIP 安全解压（路径穿越/zip bomb 防护），原子移动到安装目录，安装失败清理 staging，不删除用户数据。
7. **原生安装包**：Windows MSI/EXE、macOS PKG、Linux DEB/RPM，固定参数数组调用系统工具，EXE 不静默执行。
8. **更新管理**：semver 版本比对，检查更新/下载更新/覆盖安装，记录操作历史。
9. **安全卸载**：删除安装目录，默认保留用户 data_path，拒绝卸载非 iStore 管理的应用。
10. **操作历史**：install/update/uninstall 全过程记录状态、步骤、进度、错误，支持故障排查。

## 3. 修改和新增的文件

### 新增（Rust 后端）
- `src-tauri/src/services/istore/mod.rs` — 服务层模块、取消注册表 `CancelState`
- `src-tauri/src/services/istore/models.rs` — 全部 DTO（GitHub 形态、命令输入/输出）
- `src-tauri/src/services/istore/github.rs` — GitHub REST 客户端（reqwest、ETag、代理、取消）
- `src-tauri/src/services/istore/matcher.rs` — AssetMatcher（平台/架构/格式匹配）
- `src-tauri/src/services/istore/installer.rs` — 安装器 trait 与六种格式安装器
- `src-tauri/src/commands/istore.rs` — 17 个 Tauri 命令
- `docs/iStore/` — 九份架构/数据库/API/安装器/安全/UI/计划/测试/用户指南/最终报告

### 修改（Rust 后端）
- `src-tauri/src/database/schema.sql` — 追加六张 iStore 表
- `src-tauri/src/database/mod.rs` — `SCHEMA_VERSION` 7 → 8，导出 iStore 行类型
- `src-tauri/src/database/istore.rs` — iStore CRUD（apps/releases/assets/downloads/installed_apps/operations）
- `src-tauri/src/commands/mod.rs` — 注册 `istore` 模块
- `src-tauri/src/lib.rs` — `generate_handler!` 注册 iStore 命令
- `src-tauri/src/error.rs` — 新增 `From<zip::Error>` 转换
- `src-tauri/Cargo.toml` — dev-dependency `httpmock`
- `src-tauri/src/services/istore/mod.rs` — 导出安装器类型

### 新增（前端）
- `src/api/istore.ts` — API 传输层（9 个命令 → 扩展至 17 个）
- `src/stores/istore.ts` — Pinia store（搜索、发布、库、下载、收藏、令牌、更新、卸载）
- `src/router/index.ts` — `/istore/*` 路由
- `src/views/istore/DiscoverView.vue` — 搜索 + 仓库网格
- `src/views/istore/AppDetailView.vue` — 详情 + 发布 + 资产
- `src/views/istore/LibraryView.vue` — 库列表 + 更新/卸载操作
- `src/views/istore/DownloadCenterView.vue` — 下载中心
- `src/components/istore/AppCard.vue` — 仓库卡片
- `src/components/istore/AssetSelector.vue` — 资产列表
- `src/shared/types.ts` — iStore 领域类型（AppDTO 增加 installedVersion/isUpdatable）

### 修改（前端）
- `src/components/layout/AppSidebar.vue` — 新增 Discover 与 Library 侧边栏条目
- `src/shared/locales/*/messages.json` — 27 种语言新增 `istore` 命名空间（Python 批处理脚本）
- `scripts/bulk-add-istore-locale-keys.py` — 新增 update/recheck/uninstall/checkUpdate 四个键

### 文档（新增）
- `docs/iStore/ARCHITECTURE.md`、`DATABASE.md`、`API.md`、`INSTALLER.md`、`SECURITY.md`、`UI_DESIGN.md`、`DEVELOPMENT_PLAN.md`、`TESTING.md`、`USER_GUIDE.md`、`FINAL_REPORT.md`

## 4. 数据库迁移说明

Schema 7 → 8 为纯追加迁移，`CREATE TABLE IF NOT EXISTS` 创建六张 iStore 表，不修改原有表与字段，无 `DROP TABLE`。原有 `download_history` 等记录完整保留。`user_version` 由 7 设为 8；版本大于当前时返回 `AppError::NewerDatabase`，拒绝静默降级。

## 5. 安装器支持矩阵

| 平台 | ZIP | MSI | PKG | DEB | RPM | EXE |
|---|---|---|---|---|---|---|
| Windows | ✓ | ✓ | ✗ | ✗ | ✗ | ✓ |
| macOS | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ |
| Linux | ✓ | ✗ | ✗ | ✓ | ✓ | ✗ |

macOS PKG、Linux DEB/RPM、Windows MSI 的端到端验证依赖 CI 矩阵平台；本机开发环境（Windows）已验证 ZIP 与 EXE 路径。

## 6. 安全机制

- 不明安装包不自动执行（EXE 无静默参数）
- 不可信脚本不自动运行（远程文本按纯文本处理）
- 无 ZIP 路径穿越（`sanitize_dest_path` 拒绝 `..`/绝对路径）
- zip bomb 防护（文件数 ≤ 10,000，未压缩总量 ≤ 2 GB）
- 不删除用户目录之外的文件（卸载路径 canonicalize 校验）
- 不误卸载非 iStore 管理应用（校验 `iStore_installed_apps` 记录）
- 卸载默认保留用户数据（`keepData = true`）
- GitHub Token 不明文展示（查询返回掩码 `****`）
- SHA256 计算不等同可信验证（区分计算结果与可信摘要比对）
- 不复用 Rayburst 自更新端点或公钥处理第三方软件更新

## 7. 测试结果

| 检查 | 命令 | 结果 |
|---|---|---|
| 前端单元测试 | `pnpm test` | 92 文件 / 1199 测试通过 |
| 前端 lint | `pnpm lint --max-warnings=0` | 通过 |
| 前端格式 | `pnpm format:check` | 全部匹配 |
| TypeScript 类型 | `pnpm exec vue-tsc --noEmit` | 通过 |
| 后端编译 | `cargo check --workspace --all-targets` | 0 errors |
| 后端 Clippy | `cargo clippy --workspace --all-targets` | 0 errors（21 warnings） |
| 后端单元测试 | `cargo test --lib` | 环境异常：`STATUS_ENTRYPOINT_NOT_FOUND (0xc0000139)`，见第 10 节 |
| iStore 专项测试 | `cargo test --lib services::istore` | 同上（测试 exe 启动失败） |

**已验证通过的 Rust 测试（整改前基线）**：`cargo test --lib` 365 通过 / 0 失败 / 5 ignored，`services::istore` 23 通过 / 0 失败。整改后新增 5 项 iStore 数据库与事件协调单元测试及 1 项 Schema 7→8 迁移测试，均已编译但尚未在本机成功执行（DLL 加载环境异常）。

## 8. 跨平台构建结果

| 平台 | 状态 | 说明 |
| Windows (x64/ARM64) | 本机可验证 | ZIP、EXE 路径已本地运行 |
| macOS (Apple Silicon/Intel) | CI 矩阵 | 代码编译通过，端到端待 CI |
| Linux (x64/ARM64) | CI 矩阵 | 代码编译通过，端到端待 CI |

“CI 矩阵”表示已通过 `cargo check` 编译，端到端安装卸载依赖 GitHub Actions 发布工作流的对应平台 runner。

## 9. 尚未完成的功能

1. **已识别安装器的 EXE 静默参数**：Phase 5 采用保守策略，EXE 仅支持用户可见安装；后续可根据可靠安装器元数据逐步加入 `/S` 等静默参数。
2. **下载完成事件驱动的更新**：`istore_update` 仍通过轮询下载记录等待文件落盘；下载状态本身现已由 Aria2 原生事件协调（`services/istore/coordination.rs`）。
3. **安装器卸载实际目录删除**：`uninstall` 返回标记，实际目录删除由命令层在规范化路径边界校验后执行，可进一步封装为安装器方法。
4. **macOS/Linux/Windows MSI 端到端安装卸载**：依赖 CI 矩阵平台验证。

## 10. 已知问题

1. **本机 `cargo test` 启动失败（已定位根因）**：当前 Windows 开发环境（OS build 26300）中，链接 `tauri` 默认特性的 Rust 测试可执行文件在进程初始化阶段返回 `STATUS_ENTRYPOINT_NOT_FOUND (0xc0000139)`。通过独立最小 crate 复现确认：无 `tauri` 依赖的测试正常；仅链接 `tauri = { default-features = false, features = ["wry", ...] }` 的测试正常；一旦 `tauri-plugin-locale 2.0.1`（硬编码 `tauri/default_features = true`）拉入 `tauri/default`，即触发同一错误。已核对测试 exe 的 PE 导入表全部 DLL 与导入函数均可在当前系统解析，判定为该 OS 版本与 Tauri 默认特性链接产物的系统加载器兼容性问题，而非 iStore 源码缺陷。未为绕开本机测试环境而修改生产依赖特性；需在 CI 或兼容 Windows 环境重跑 `cargo test --workspace --all-targets` 确认新增 6 项 Rust 测试。
2. 原生安装包（MSI/PKG/DEB/RPM）与 macOS DMG/AppImage 安装器依赖对应平台端到端验证，目前未在本机验证。

## 11. 如何运行开发版本

1. 切换到 `istore` 分支。
2. 前端：`pnpm install`、`pnpm dev`（启动 Vite dev server，Tauri 开发模式）。
3. 后端：`cargo check --workspace --all-targets`、`cargo test --lib` 验证。
4. 完整构建：`pnpm build`（`vue-tsc --noEmit && vite build`）并由 Tauri 打包。

## 12. 如何构建正式安装包

1. 所有代码更改提交并推送。
2. 执行 `./scripts/bump-version.sh <version>` 同步 `Cargo.toml` 与 `package.json`。
3. 执行 `./scripts/release.sh`（格式化、提交、创建 annotated tag、推送）。
4. 在 GitHub 创建 Release（稳定版 `vX.Y.Z` / 预发布 `vX.Y.Z-beta.N`），触发 `.github/workflows/release.yml` 构建六平台并生成 `latest.json`/`beta.json` 上传到 `updater` 标签。
5. 发布后在 GitHub Releases 页填写英文版本说明（参考 `RELEASING.md` 模板）。

## 13. 验收结论

Rayburst iStore 已完成 Phase 0–Phase 6 全部阶段以及后续 P0–P2 整改：iStore 命令全部注册、设置“应用”标签页与 27 语言同步、资产匹配前端对接、下载中心重构、Aria2 事件协调与启动 reconciliation、安装/操作记录持久化、安全卸载边界。前端全部检查与测试通过；Rust 编译与 Clippy 0 errors，本机 `cargo test` 受 OS 加载器兼容性问题阻挡（已定位根因，未修改生产依赖规避），需在 CI / 兼容 Windows 环境完成最终 Rust 测试确认后方可发布。
