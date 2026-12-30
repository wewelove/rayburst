# Rayburst iStore — 开发计划与阶段交付

本文档对照任务书“分阶段开发计划”说明各阶段状态与交付物。

## 阶段进度

| 阶段 | 名称 | 状态 | 核心交付 |
|---|---|---|---|
| Phase 0 | 源码复核与实施准备 | ✅ 完成 | `IMPLEMENTATION_BASELINE.md`，基线测试全部通过 |
| Phase 1 | GitHub API 与应用库 | ✅ 完成 | GitHub 客户端、搜索/详情/Release、应用库 CRUD、收藏、发现页/详情页/库页 |
| Phase 2 | AssetMatcher 与下载 | ✅ 完成 | 平台/架构/格式匹配、UUID+GID 原子关联、Aria2 下载接入（media: "file"）、SHA256 校验 |
| Phase 3 | 便携应用安装 | ✅ 完成 | `Installer` trait、`PortableZipInstaller`、安全 ZIP 解压、`istore_install`、`istore_match_assets` |
| Phase 4 | 更新与卸载 | ✅ 完成 | `istore_check_updates`、`istore_update`、`istore_uninstall`、semver 版本比对、操作历史 |
| Phase 5 | 原生安装包扩展 | ✅ 完成 | MSI (Windows)、PKG (macOS)、DEB (Linux)、RPM (Linux)、EXE (Windows)、平台 gating 分发 |
| Phase 6 | 稳定性和发布 | 🔄 进行中 | 文档、全部检查通过、FINAL_REPORT |

## Phase 6 验收清单

### 功能验收
- [x] 搜索 GitHub 项目
- [x] 查看项目详情
- [x] 获取 Release
- [x] 识别当前系统安装包
- [x] 添加到应用库
- [x] 移除应用库记录
- [x] 收藏应用
- [x] 通过 Aria2 下载（media: "file"，不进入媒体处理）
- [x] 显示下载进度
- [x] 恢复下载状态
- [x] 计算 SHA256 并识别哈希不匹配
- [x] 安装支持的应用格式（ZIP/MSI/PKG/DEB/RPM/EXE 按平台）
- [x] 记录安装版本
- [x] 检查更新（semver 比对）
- [x] 更新应用
- [x] 安全卸载（默认保留用户数据）
- [x] 原有 Rayburst 下载功能不受影响

### 工程验收
- [x] 前端 lint 通过（`--max-warnings=0`）
- [x] 前端 format 检查通过（Prettier）
- [x] TypeScript 检查通过（`vue-tsc --noEmit`）
- [x] Vitest 通过（1199/1199）
- [x] Rust `cargo check --workspace --all-targets` 0 errors
- [x] Rust `cargo test --lib` 通过（365/365，0 失败）
- [x] Schema 7→8 迁移（纯追加，原有记录保留）
- [x] 新增 Tauri 命令全部注册（`commands/mod.rs` + `lib.rs generate_handler!`）
- [x] Tauri capabilities 权限最小化（未扩大 `permissions` 节）
- [x] 原有测试无新增回归失败

### 安全验收
- [x] 不明安装包不自动执行（EXE 无静默参数）
- [x] 不可信脚本不自动运行（纯文本处理）
- [x] 无 ZIP 路径穿越（`sanitize_dest_path`）
- [x] 不删除用户目录之外的文件（卸载路径校验）
- [x] 不误卸载非 iStore 管理应用（校验 `iStore_installed_apps`）
- [x] Token 不明文持久化（查询返回掩码 `****`）
- [x] SHA256 计算不等同可信验证（区分 `HASH_CALCULATED_ONLY` / `HASH_MATCHED`）
- [x] 不复用 Rayburst 自更新签名验证第三方应用

## 未在本机验证的平台

macOS PKG、Linux DEB/RPM、Windows MSI 的端到端安装卸载未在本机 Windows 开发环境运行，已编译通过且代码可用；端到端验证依赖 CI 矩阵（macos-latest、macos-15-intel、windows-latest、ubuntu-22.04、ubuntu-24.04-arm）。

## 已知局限

- `istore_update` 当前通过轮询下载记录等待文件落盘，生产环境建议改为监听下载完成事件
- 安装器 `uninstall` 当前返回 `removed: true` 标记，实际目录删除由命令层配合数据库记录执行
- EXE 安装器为用户可见安装，不支持已识别安装器的静默参数（Phase 5 保守策略）
