//! AppHub 便携安装器体系。
//!
//! 设计参考任务书 Installer trait：
//! - inspect：检查资产与已下载文件，产出安装计划（不做任何写入）
//! - install：按计划执行安装（staging → 校验 → 原子移动 → 写入清单）
//! - uninstall：按安装清单卸载，默认保留用户数据
//!
//! 第一阶段优先支持便携格式：
//! - Windows ZIP / macOS ZIP：解压 staging 后移动到安装目录
//! - Linux AppImage：复制可执行文件并设置执行权限
//!
//! 第二阶段扩展原生安装包（涉及系统级操作，需明确用户授权）：
//! - Windows MSI / 已识别策略的 EXE
//! - macOS PKG
//! - Linux DEB / RPM
//!
//! 所有写入前都经过路径安全校验（防止路径穿越、绝对路径、
//! 软链接逃逸、压缩炸弹），安装失败仅清理 staging，不删除用户数据。
//!
//! 所有写入前都经过路径安全校验（防止路径穿越、绝对路径、
//! 软链接逃逸、压缩炸弹），安装失败仅清理 staging，不删除用户数据。

use crate::error::AppError;
use crate::services::apphub::models::{AppHubAsset, AppHubInstalledApp};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 安装计划：inspect 产出，install 消费。不做任何文件写入。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallPlan {
    /// 目标安装根目录：<data>/Rayburst/AppHub/apps/<app_id>/<version>
    pub install_dir: PathBuf,
    /// 下载文件所在路径（staging 前的源文件）
    pub source_file: PathBuf,
    /// 资产元数据
    pub asset: AppHubAsset,
    /// 平台
    pub platform: crate::services::apphub::models::TargetPlatform,
    /// 架构
    pub architecture: crate::services::apphub::models::TargetArchitecture,
    /// 包格式
    pub package_format: crate::services::apphub::models::PackageFormat,
    /// 版本字符串（用于安装目录命名与已安装版本记录）
    pub version: String,
}

/// 安装结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallResult {
    /// 实际安装目录
    pub install_dir: PathBuf,
    /// 已安装版本
    pub installed_version: String,
    /// 已安装文件的相对路径清单（相对 install_dir，用于卸载）
    pub installed_files: Vec<PathBuf>,
    /// 是否为全新安装（true）还是覆盖已有版本（false）
    pub is_fresh_install: bool,
}

/// 卸载结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UninstallResult {
    /// 已删除的文件绝对路径
    pub removed_files: Vec<PathBuf>,
    /// 已删除的目录（由内向外）
    pub removed_dirs: Vec<PathBuf>,
    /// 是否保留了用户数据目录
    pub user_data_preserved: bool,
}

/// 安装器 trait。各平台/格式实现，保持前端与具体格式解耦。
pub trait Installer: Send + Sync {
    /// 检查资产与已下载文件，产出安装计划。不做任何文件写入。
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError>;

    /// 执行安装。失败后必须清理 staging，不得删除用户已有数据。
    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError>;

    /// 卸载。按安装清单删除文件，默认保留用户数据目录。
    fn uninstall(&self, installation: &AppHubInstalledApp) -> Result<UninstallResult, AppError>;

    /// 安装器支持的包格式（用于前端能力探测）。
    fn supported_formats(&self) -> Vec<crate::services::apphub::models::PackageFormat>;
}

/// 安装器分派器：按包格式选用对应实现。
pub struct InstallerRegistry {
    installers: Vec<Box<dyn Installer>>,
}

impl InstallerRegistry {
    pub fn new() -> Self {
        Self { installers: Vec::new() }
    }

    pub fn register<I: Installer + 'static>(&mut self, installer: I) {
        self.installers.push(Box::new(installer));
    }

    /// 按包格式查找安装器。
    pub fn for_format(
        &self,
        format: crate::services::apphub::models::PackageFormat,
    ) -> Option<&dyn Installer> {
        self.installers
            .iter()
            .find(|i| i.supported_formats().contains(&format))
            .map(|i| i.as_ref())
    }
}

impl Default for InstallerRegistry {
    fn default() -> Self {
        let mut registry = Self::new();
        #[cfg(target_os = "windows")]
        registry.register(crate::services::apphub::installer::windows::WindowsZipInstaller);
        #[cfg(target_os = "windows")]
        registry.register(crate::services::apphub::installer::windows::WindowsMsiInstaller);
        #[cfg(target_os = "windows")]
        registry.register(crate::services::apphub::installer::windows::WindowsExeInstaller);
        #[cfg(target_os = "macos")]
        registry.register(crate::services::apphub::installer::macos::MacOSZipInstaller);
        #[cfg(target_os = "macos")]
        registry.register(crate::services::apphub::installer::macos::MacOSPkgInstaller);
        #[cfg(target_os = "linux")]
        registry.register(crate::services::apphub::installer::linux::LinuxAppImageInstaller);
        #[cfg(target_os = "linux")]
        registry.register(crate::services::apphub::installer::linux::LinuxDebInstaller);
        #[cfg(target_os = "linux")]
        registry.register(crate::services::apphub::installer::linux::LinuxRpmInstaller);
        registry
    }
}

pub mod path_safety;
pub mod portable;

#[cfg(target_os = "windows")]
pub mod windows;
#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(target_os = "macos")]
pub mod pkg;
#[cfg(target_os = "linux")]
pub mod linux;
