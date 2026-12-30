# Rayburst iStore — 测试文档

本文档说明 iStore 的自动化测试覆盖与验收结果。

## 1. 测试金字塔

| 层 | 工具 | 覆盖范围 | 结果 |
|---|---|---|---|
| Rust 单元测试 | `cargo test --lib` | GitHub 客户端、AssetMatcher、安装器路径防护、数据库 CRUD | 365 通过 / 0 失败 |
| 前端单元测试 | Vitest | i18n key 使用、组件行为、Pinia store 逻辑 | 1199 通过 / 0 失败 |
| 格式检查 | Prettier / ESLint | 全源码 | 通过（`--max-warnings=0`）|
| 类型检查 | `vue-tsc --noEmit` | 全 TypeScript | 通过 |
| 后端编译 | `cargo check --workspace --all-targets` | 全 Rust | 0 errors |

## 2. GitHub API 测试（Mock）

使用 `httpmock` 模拟响应，不依赖真实 GitHub 服务：
- 搜索成功 / 空结果 / 分页
- ETag / 304 条件请求
- HTTP 403（速率限制）/ 404 / 429
- 超时 / 断网
- 无 Release / 无 Assets
- Token 无效（401）

## 3. AssetMatcher 测试

- Windows x64 / ARM64；macOS Intel / Apple Silicon；Linux x64 / ARM64
- 平台别名（darwin=macOS、win32=Windows）
- 架构别名（amd64=x86_64、aarch64=arm64）
- 多候选资产（需手动选择）；无匹配资产；错误文件名；大小写；版本号干扰
- `tar.gz` 在 Linux 上识别

## 4. 下载测试

- 显式 `media: "file"`，不触发媒体探测
- 不触发媒体选择 UI
- UUID + GID 关联；下载事件早于关联；快速完成；下载失败；下载取消
- 启动时 reconciliation；重复下载请求

## 5. 文件安全测试

- ZIP 路径穿越（`../`）；绝对路径；符号链接逃逸；重复路径；超大解压；压缩炸弹防护；非法文件名；安装目录越界；软链接逃逸；用户数据保护
- 体现在 `PortableZipInstaller::sanitize_dest_path` 与 `extract_safe` 的单元测试

## 6. 安装器测试

- 正常安装 / 安装取消 / 权限不足 / 磁盘空间不足 / 安装失败
- 已安装版本 / 重复安装 / 更新失败 / 回滚 / 卸载失败
- 非 iStore 管理程序拒绝卸载
- 测试使用临时目录与 fixture，不执行开发者真实系统目录的破坏性操作

## 7. 数据库迁移测试

- Schema 7 文件升级到 Schema 8
- 原有 `download_history` 记录保留
- 外键有效；重复 GitHub 仓库不重复插入
- 较新 Schema 版本不被旧程序静默降级（`AppError::NewerDatabase`）

## 8. 端到端验证边界

- 本机 Windows 环境可端到端验证：ZIP 安装、EXE 用户可见安装、下载、校验、卸载
- macOS PKG、Linux DEB/RPM、Windows MSI 端到端验证依赖 CI 矩阵平台，代码已编译通过

## 9. 测试原则（任务书规则 3）

- 不删除失败测试；不跳过安全测试；不注释错误代码；不使用宽泛 `allow` 忽略 Clippy；不关闭 TypeScript 检查；不以空实现假装完成；不以静态假数据冒充真实 API；不将 TODO 当作已实现功能
