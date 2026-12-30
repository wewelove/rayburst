# Rayburst iStore — Tauri 命令接口

本文档列出 iStore 的全部 Tauri 命令，统一注册于 `commands/mod.rs` 与 `lib.rs` 的 `generate_handler!`。

每个命令遵循：参数校验 → 调用服务层 → 返回结构化 DTO → 统一 `AppError` 错误类型。

## 1. GitHub 发现

### istore_search_repositories
搜索 GitHub 仓库，服务端填充 `in_library` 状态。

| 参数 | 类型 | 说明 |
|---|---|---|
| q | string | 搜索关键词（必填）|
| page | u32 | 页码，从 1 开始 |
| perPage | u32 | 每页数量，1–100 |
| etag | string? | 条件请求 ETag |

返回 `CommandPayload<RepositorySearchDTO>`，含 `request_id` 供前端中止。

### istore_get_repository
获取单个仓库元数据及入库状态。

| 参数 | 类型 | 说明 |
|---|---|---|
| owner | string | 仓库所有者 |
| repo | string | 仓库名 |

返回 `CommandPayload<RepositoryDTO>`。

### istore_list_releases
列出仓库的 Release（支持 ETag 条件请求）。

| 参数 | 类型 | 说明 |
|---|---|---|
| owner | string | 仓库所有者 |
| repo | string | 仓库名 |
| page | u32 | 页码 |
| perPage | u32 | 每页数量 |
| etag | string? | 条件请求 ETag |

返回 `CommandPayload<ReleaseListDTO>`。

### istore_get_release
按标签获取单个 Release 及其全部资产。

| 参数 | 类型 | 说明 |
|---|---|---|
| owner | string | 仓库所有者 |
| repo | string | 仓库名 |
| tag | string | Release 标签 |

返回 `CommandPayload<ReleaseDTO>`。

## 2. 应用库

### istore_add_app
将 GitHub 仓库加入本地应用库（按 github_repo_id upsert）。

### istore_remove_app
从应用库移除应用（级联关联记录）。

### istore_list_library
列出本地应用库，收藏优先。

### istore_toggle_favorite
切换应用收藏状态，返回下一个值。

### istore_get_app_detail
获取应用详情，关联已安装记录（installed_version 等）。

## 3. 资产匹配

### istore_match_assets
对指定 Release 的资产进行平台/架构/格式匹配，返回推荐资产与候选列表。

| 参数 | 类型 | 说明 |
|---|---|---|
| owner | string | 仓库所有者 |
| repo | string | 仓库名 |
| tag | string | Release 标签 |

返回 `CommandPayload<MatchAssetsOutput>`。

## 4. 下载

### istore_start_download
通过 Aria2 启动下载，选项显式 `media: "file"`，UUID 与 GID 原子关联。

### istore_cancel_download
暂停下载（保留文件）。

### istore_get_downloads
列出全部下载记录。

### istore_get_download
获取单条下载记录。

### istore_verify_download
SHA256 校验下载文件，返回实际哈希与是否匹配。

## 5. 安装与更新

### istore_install
按文件扩展名识别包格式，分发至对应安装器（ZIP/MSI/PKG/DEB/RPM/EXE）。

### istore_check_updates
比较已安装版本与最新 Release 标签（semver），返回是否有更新。

### istore_update
下载最新资产并通过对应安装器覆盖安装，记录操作历史。

## 6. 卸载

### istore_uninstall
删除安装目录，默认保留用户 data_path，标记应用为未安装，记录操作历史。

## 7. GitHub 令牌

### istore_github_token_set / istore_github_token_get
保存/查询 GitHub 访问令牌（存入 `http_auth_credentials`，origin `https://api.github.com`，查询时仅返回掩码 `****`，不返回明文）。

### istore_abort_request
按 `request_id` 中止飞行中 GitHub 请求。

## 8. 错误类型

全部命令返回 `Result<T, AppError>`，复用现有变体：`InvalidInput`、`NotFound`、`Io`、`Database`、`Aria2`、`Upstream`、`Cancelled`、`Store`、`Engine`、`Updater`、`Conflict`、`Protocol`、`Rpc`、`TorrentInspection`。不为 iStore 新增错误变体。
