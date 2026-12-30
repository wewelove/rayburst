# Rayburst iStore — UI 设计

iStore 遵循 Rayburst 现有设计系统：Naive UI、浅色/深色主题、CSS 变量设计 token、无 utility framework、组件作用域样式。侧边栏、路由、主题与原有组件完全复用，不新增 UI 框架。

## 1. 导航结构

侧边新增三个入口，与原有下载任务、设置并列：

| 入口 | 路由 | 页面 |
|---|---|---|
| 搜索发现 | `/istore` | `DiscoverView` |
| 应用详情 | `/istore/app/:owner/:repo` | `AppDetailView` |
| 我的应用 | `/istore/library` | `LibraryView` |
| 下载中心 | `/istore/downloads` | `DownloadCenterView` |

`AppSidebar` 新增 Discover 与 Library 条目；`MainLayout` 保持不变。

## 2. 页面设计

### 2.1 搜索发现页 (`DiscoverView`)
- 搜索框（GitHub 仓库名/关键词/owner/repo）
- 搜索结果卡片网格（AppCard）：名称、简介、Star 数、最新版本、“添加到应用库”按钮
- 分页与加载状态；无数据时显示空态
- 不伪造热门榜单，所有数据来自 GitHub API

### 2.2 应用详情页 (`AppDetailView`)
- 应用图标（所有者头像）、名称、项目地址、描述、README（纯文本、不执行）
- License、Stars、Forks、Watchers、默认分支、最后更新时间
- Release 历史列表（左侧，标签 + 发布日期）；点击切换右侧资产
- 资产选择器（AssetSelector）：文件名、大小、平台/架构匹配结果、置信度、下载按钮
- 详情页设置返回上页悬浮按钮

### 2.3 我的应用页 (`LibraryView`)
- 应用卡片：名称、图标、当前版本、最新版本、安装状态、更新状态
- 状态机：`NOT_INSTALLED` / `INSTALLED` / `UPDATABLE` / `UNKNOWN_VERSION` / `INSTALL_FAILED`
- 按钮按状态变化：未安装→“检查更新/安装”；已安装无更新→“打开/检查更新”；有更新→“更新”；操作中→进度与取消
- 操作：添加、移除、收藏/取消收藏、检查更新、更新、卸载
- 筛选：全部 / 已安装 / 未安装 / 可更新 / 收藏 / 安装失败
- 排序：名称 / 更新时间 / 添加时间 / 安装时间
- 页脚分页，无“设置速度限制”功能（区别于下载任务页）

### 2.4 下载中心 (`DownloadCenterView`)
- 文件名、应用名、Release 版本、下载进度、速度、剩余时间、文件大小、状态
- 操作：暂停、恢复、取消
- 与原有下载任务保持清晰关系，不混淆两套下载历史
- 页脚分页，无“设置速度限制”功能

## 3. 设置（应用标签页）

在“设置”新增“应用”标签页，与通用/下载/BitTorrent/ED2K/网络/高级并列：

| 项目 | 说明 |
|---|---|
| 令牌 | 添加 GitHub 访问令牌（存入凭据表，界面仅显示掩码）|
| 下载 | 默认下载目录（iStore 专用）|
| 安装 | 默认安装目录、默认安装包类型|

与其他设置页保持一致的分隔符 + 设置项目布局。

## 4. 状态与反馈

- 加载态：NSpin 覆盖列表/卡片
- 空态：NEmpty 显示“暂无数据”
- 错误态：通过 store `error` 字段展示，不吞异常
- 操作反馏：按钮在执行期间显示 `:loading` 与 `:disabled`，防止重复提交
- 危险操作（卸载/删除）：明确确认提示，展示删除范围

## 5. 国际化

全部 UI 文案经 i18n 系统，不在模板中硬编码中英文。新增 `istore` 命名空间，覆盖导航、搜索、详情、库、下载状态、安装状态、更新状态、卸载确认、错误提示、安全警告、校验状态。27 种语言经 Python 批处理脚本同步，英文为 schema 与 fallback。

## 6. 响应式与无障碍

- 支持窄窗口布局；窗口缩放友好
- 所有交互元素均有对应 Naive UI 组件与键盘可达性
- 图标使用项目已有图标库（@vicons/ionicons5），无手绘 SVG
