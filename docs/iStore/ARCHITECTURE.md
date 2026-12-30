# Rayburst iStore — 架构文档

本文档描述 Rayburst iStore 模块在 Rayburst v4.1.4 基线上的增量架构设计。

## 1. 逻辑架构

```text
                    Rayburst iStore
                           |
              +------------+------------+
              |                         |
          Vue 3 UI                  Rust Backend
              |                         |
        Pinia Stores              iStore Services
              |                         |
        Tauri Commands             +-----+------+    +----------------+
              |                     |     |      |    | Existing Download |
              |                  GitHub Asset Installer  Pipeline
              |                    API Matcher Service      Aria2 Next
              |                     |     |      |           |
              |                     +-----+------+           |
              |                           |                  |
              |                     SQLite Database         |
              |                           |                  |
              +---------------------------+                  |
                                          |                  |
                                    Download Events          |
                                          |                  |
                                    iStore State ------------+
```

## 2. 分层职责

| 层 | 技术 | 职责 |
|---|---|---|
| 前端 UI | Vue 3 + Naive UI | Discover / AppDetail / Library / DownloadCenter 页面 |
| 状态管理 | Pinia (`useIStoreStore`) | 搜索、发布、库、下载、令牌、更新状态 |
| API 封装 | `src/api/istore.ts` | Tauri invoke 调用，camelCase 与 Rust DTO 对齐 |
| 路由 | Vue Router | `/istore`、`/istore/app/:owner/:repo`、`/istore/library`、`/istore/downloads` |
| Tauri 命令 | `commands/istore.rs` | 参数校验、委托服务层、返回结构化 DTO |
| 服务层 | `services/istore/` | GitHub 客户端、AssetMatcher、安装器、取消注册表 |
| 数据库 | SQLite (`history.db`, SCHEMA 8) | iStore_apps / releases / assets / downloads / installed_apps / operations |
| 下载链路 | Aria2 Next | 复用现有下载管线，选项显式 `media: "file"`，UUID+GID 原子关联 |

## 3. 核心模块

### 3.1 GitHub 发现客户端 (`services/istore/github.rs`)
- 基于 `reqwest` 的服务端 REST 客户端；WebView 因 CSP `connect-src 'self'` 不得直联 api.github.com
- 支持 ETag / If-None-Match 条件请求、304 处理、速率限制 Header 解析、可选认证 Token、代理复用
- 所有请求携带 `request_id`，前端可通过 `istore_abort_request` 中止

### 3.2 AssetMatcher (`services/istore/matcher.rs`)
- 根据当前平台 / 架构 / 资产文件名打分，选出可运行安装包
- 保守策略：多个同优先级候选时不自动选择，要求用户手动确认
- 支持平台别名（darwin=macOS、win32=Windows）和架构别名（amd64=x86_64、aarch64=arm64）

### 3.3 安装器系统 (`services/istore/installer.rs`)
- `Installer` trait 抽象：format / install / uninstall / is_installed
- `InstallerKind` 枚举：PortableZip / Msi / Pkg / Deb / Rpm / Exe
- `installer_for(PackageFormat)` 按包格式分发；平台 gating 确保仅在对应平台可用
- 安全 ZIP 解压：拒绝路径穿越、绝对路径、父目录跳转、非普通组件、zip bomb（文件数 / 未压缩总量上限）
- EXE 安装器不使用静默参数，保持用户可见安装

### 3.4 数据库 (`database/istore.rs`, SCHEMA 8)
- 六张表：iStore_apps、iStore_releases、iStore_assets、iStore_downloads、iStore_installed_apps、iStore_operations
- 纯追加迁移，`CREATE TABLE IF NOT EXISTS`，不修改原有表，`SCHEMA_VERSION` 7 → 8
- 下载记录 UUID 与 Aria2 GID 原子关联，避免竞态

## 4. 边界与权限

- 不扩大 Tauri `permissions` 节；命令层直接使用 `std::fs`，权限面不变
- GitHub Token 存入 `http_auth_credentials` 表（origin `https://api.github.com`），不在日志中明文输出
- 安装/卸载不删除用户 data_path；默认保留用户数据
- 不复用 Rayburst 自更新端点或公钥处理第三方软件更新
- 不自动执行不可信脚本或未知二进制

## 5. 跨平台说明

| 平台 | ZIP | MSI | PKG | DEB | RPM | EXE |
|---|---|---|---|---|---|---|
| Windows | ✓ | ✓ | ✗ | ✗ | ✗ | ✓ |
| macOS | ✓ | ✗ | ✓ | ✗ | ✗ | ✗ |
| Linux | ✓ | ✗ | ✗ | ✓ | ✓ | ✗ |

macOS PKG、Linux DEB/RPM、Windows MSI/EXE 的端到端验证依赖 CI 矩阵平台；本机开发环境为 Windows 时仅可本地验证 ZIP 与 EXE 路径。
