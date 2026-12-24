//! AppHub 业务服务层：GitHub 发现、AssetMatcher、下载协调、文件校验、
//! 安装/更新/卸载。全部通过 Tauri 命令调用，不直接由前端持有。
//!
//! 设计原则：
//! - 下载复用现有 Aria2 Next 链路，不新建下载引擎。
//! - 下载意图 UUID 先写库，再提交 Aria2，原子关联 GID，避免竞态。
//! - 安装器按平台与格式分派，首版优先便携格式（ZIP/AppImage/DMG）。
pub mod asset_matcher;
pub mod downloads;
pub mod github;
pub mod models;
pub mod installer;

pub use asset_matcher::{AssetMatcher, infer_package_format};
pub use downloads::AppHubDownloadService;
pub use downloads::{download_gid, mark_status};
pub use installer::{InstallPlan, InstallResult, Installer, InstallerRegistry, UninstallResult};
pub use github::GitHubClient;
pub use models::*;
