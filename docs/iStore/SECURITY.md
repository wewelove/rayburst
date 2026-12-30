# Rayburst iStore — 安全机制

本文档说明 iStore 的安全边界与防护措施，对照任务书“安全验收”逐项落实。

## 1. 下载链路安全

- **媒体探测隔离**：iStore 下载通过 Aria2 链路，选项显式传 `"media": "file"`，不触发媒体探测、不触发媒体格式选择、不显示媒体选择 UI。此行为由命令层强制设置并由单元测试覆盖。
- **UUID + GID 原子关联**：下载记录先写入数据库（UUID），再提交 Aria2（GID 与 UUID 相同），原子关联避免事件先于关联写入的竞态。
- **不建立第二套下载历史**：复用现有 Aria2 下载管线与 `download_history`，不新建独立数据库。

## 2. 安装包安全

- **不明安装包不自动执行**：EXE 安装器不使用静默参数，保持用户可见向导；用户自行完成安装，后端仅等待进程退出并记录结果。
- **不可信脚本不自动运行**：不解析或执行 README/Release 描述中的安装命令；所有远程文本按不可信纯文本处理，不渲染为 HTML/脚本。
- **ZIP 路径穿越防护**：`sanitize_dest_path` 拒绝绝对路径、`..` 父目录跳转、非普通路径组件；解压前 canonicalize 目标目录，校验最终路径在目录内；文件数与未压缩总量上限防 zip bomb。
- **安装目录越界防护**：卸载时 canonicalize 安装路径，仅允许在临时目录或应用数据目录内删除，拒绝越界路径。

## 3. 卸载与数据保护

- **默认保留用户数据**：`istore_uninstall` 默认 `keepData = true`，仅删除安装目录，保留 `data_path`；用户可显式选择删除配置与缓存，且删除范围在界面中明确展示。
- **不误卸载非 iStore 应用**：卸载前校验 `iStore_installed_apps` 记录存在；不存在即拒绝并说明原因。
- **不删除用户目录之外的文件**：安装与卸戴操作限制在声明的 `install_path` 与 `data_path` 范围内。

## 4. 校验与签名

- **SHA256 ≠ 可信验证**：下载完成后计算本地 SHA256，仅标记为 `HASH_CALCULATED_ONLY`；仅当 GitHub Release 或上游发布页提供可信摘要时，才与本地哈希比较并标记 `HASH_MATCHED` / `HASH_MISMATCH`。
- **不把“下载成功”等同“安全验证成功”**：下载完成与校验通过是两个独立状态，前端分别展示。
- **不复用 Rayburst 自更新签名**：iStore 更新不走 Rayburst 自更新端点或公钥，第三方软件更新有独立的 GitHub Release 检查流程。

## 5. 令牌与凭据

- **Token 不明文持久化展示**：GitHub 访问令牌存入 `http_auth_credentials` 表（origin `https://api.github.com`）；查询命令 `istore_github_token_get` 仅返回掩码 `****`，不返回明文。
- **诊断日志不输出 Token**：Token 相关错误不记录明文值。

## 6. 边界总览

| 风险点 | 防护措施 |
|---|---|
| ZIP 路径穿越 | `sanitize_dest_path` 拒绝 `..`/绝对路径，校验 canonical 路径 |
| zip bomb | 文件数 ≤ 10,000，未压缩总量 ≤ 2 GB |
| EXE 静默执行 | 不传任何静默参数，用户可见向导 |
| 卸载误删除 | 默认保留 data_path，仅删除 install_path |
| 非 iStore 应用卸载 | 校验 `iStore_installed_apps` 记录 |
| Token 泄露 | 查询返回掩码，日志不记录明文 |
| 下载竞态 | UUID + GID 原子关联，启动时 reconciliation |
| 第三方签名滥用 | 不复用 Rayburst 自更新端点/公钥 |
