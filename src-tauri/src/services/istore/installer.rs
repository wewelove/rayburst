//! iStore installer domain: installer trait, plans, and results.
//!
//! The `Installer` trait abstracts platform-specific package installation
//! (extract, register, launch). Concrete installers are selected by
//! [`installer_for`] based on the matched package format and host platform.
use crate::services::istore::matcher::{Architecture, PackageFormat, Platform};
use serde::{Deserialize, Serialize};
use crate::error::AppError;

/// 可安装资产的元信息，供前端呈现并用于生成安装计划。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetInfo {
    pub github_asset_id: u64,
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub platform: Platform,
    pub architecture: Architecture,
    pub package_format: PackageFormat,
}

/// 安装计划：将被下载的资产与目标安装位置关联。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlan {
    pub app_id: i64,
    pub asset: AssetInfo,
    pub install_path: String,
    pub data_path: Option<String>,
}

/// 安装操作的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    pub app_id: i64,
    pub installed_version: String,
    pub install_path: String,
    pub data_path: Option<String>,
}

/// 已安装应用的运行时快照。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: i64,
    pub app_id: i64,
    pub installed_version: String,
    pub install_type: String,
    pub install_path: String,
    pub data_path: Option<String>,
    pub is_managed: bool,
    pub installed_at: String,
}

/// 卸载操作的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallResult {
    pub app_id: i64,
    pub removed: bool,
}

/// 平台特定安装程序的抽象。
pub trait Installer: Send + Sync {
    /// 该安装程序支持的包格式。
    fn format(&self) -> PackageFormat;

    /// 根据资产与计划执行安装，返回安装结果。
    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError>;

    /// 卸载指定应用，返回卸载结果。
    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError>;

    /// 检查应用是否已安装，若已安装返回其快照。
    fn is_installed(&self, app_id: i64) -> Option<InstalledApp>;
}

/// 当前主机平台。
pub fn current_platform() -> Platform {
    Platform::current()
}

/// 当前主机架构。
pub fn current_architecture() -> Architecture {
    Architecture::current()
}

/// 根据包格式与平台选择合适的安装程序实现。
///
/// 暂无具体安装程序实现，返回 `None` 表示需手动安装。
pub fn installer_for(_format: PackageFormat) -> Option<()> {
    None
}
