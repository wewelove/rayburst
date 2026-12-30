# Rayburst iStore — 安装器系统

本文档描述 iStore 的安装/卸载器体系，覆盖 ZIP、MSI、PKG、DEB、RPM、EXE 六种包格式。

## 1. 抽象层

`Installer` trait 定义四个操作：
- `format()` — 支持的包格式
- `install(plan)` — 执行安装，返回 `InstallResult`
- `uninstall(app_id)` — 执行卸载，返回 `UninstallResult`
- `is_installed(app_id)` — 查询是否已安装

`installer_for(PackageFormat)` 按包格式返回 `InstallerKind`。由于 trait 含 `async` 方法非 `dyn`-safe，分发通过平台 `cfg`-gated 的 `dispatch_installer` 函数完成，保证 match 穷尽且不导入不可用类型。

## 2. 各平台安装器

| 包格式 | 平台 | 安装器 | 命令 | 权限需求 |
|---|---|---|---|---|
| ZIP | 通用 | `PortableZipInstaller` | 解压到 staging → 移动到安装目录 | 用户目录写权限 |
| MSI | Windows | `MsiInstaller` | `msiexec /i <pkg> /quiet /norestart` | 管理员（msiexec 策略）|
| PKG | macOS | `PkgInstaller` | `installer -pkg <pkg> -target /` | macOS 授权对话框 |
| DEB | Linux | `DebInstaller` | `dpkg -i <pkg>` | 用户写权限（无 sudo）|
| RPM | Linux | `RpmInstaller` | `rpm -i <pkg>` | 用户写权限（无 sudo）|
| EXE | Windows | `ExeInstaller` | 直接启动，无静默参数 | 用户交互完成向导 |

所有系统工具调用使用 `std::process::Command` 的固定参数数组，**不做 shell 插值**，不拼接字符串构造命令。

## 3. 安全原则

- **不自动执行不可信脚本**：EXE 安装器不使用静默参数，保持用户可见向导
- **ZIP 路径穿越防护**：拒绝绝对路径、`..` 跳转、非普通组件；校验最终路径在解压目录内；限制文件数与未压缩总量防 zip bomb
- **不删除非 iStore 管理的文件**：卸载仅删除安装目录与（可选）data_path，不扩展到其他路径
- **不提权**：dpkg/rpm 不调用 sudo；权限不足时返回错误而非静默提权
- **EXE 不静默安装**：用户需手动完成向导，安装器等待进程退出后记录结果

## 4. 安装流程

1. 前端选择资产并指定安装路径
2. 后端确定包格式（文件扩展名），分发至对应安装器
3. ZIP 先解压到 staging 目录，安全校验后原子移动到安装目录
4. 原生格式（MSI/PKG/DEB/RPM/EXE）直接调用系统工具
5. 安装完成后写入 `iStore_installed_apps` 记录与版本
6. 前端库页刷新，显示“已安装 / 可更新”状态

## 5. 卸载流程

1. 校验应用由 iStore 管理（存在 `iStore_installed_apps` 记录）
2. 记录操作 `uninstall` / `in_progress`
3. 删除安装目录；根据 `keep_data` 决定是否删除 data_path
4. 删除 `iStore_installed_apps` 记录（保留应用库条目与下载历史）
5. 记录操作 `completed` / `failed`

## 6. 平台覆盖矩阵（本机验证状态）

| 平台 | ZIP | MSI | PKG | DEB | RPM | EXE |
|---|---|---|---|---|---|---|
| Windows（本机）| ✓ 本地验证 | ✓ 代码可用 | ✗ | ✗ | ✗ | ✓ 本地验证 |
| macOS（CI） | ✓ 代码可用 | ✗ | ✓ 代码可用 | ✗ | ✗ | ✗ |
| Linux（CI） | ✓ 代码可用 | ✗ | ✗ | ✓ 代码可用 | ✓ 代码可用 | ✗ |

"代码可用" 表示已编译通过但未在本机端到端运行，端到端验证依赖 CI 矩阵。
