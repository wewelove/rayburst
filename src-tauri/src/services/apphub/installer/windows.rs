//! Windows ZIP 便携安装器。
//!
//! 流程：inspect 产出安装计划；install 将 ZIP 经 portable::extract_zip_to_staging
//! 解压到 staging（路径安全、压缩炸弹预算全部校验），再经
//! portable::install_staging_entries 移动到安装目录并写入清单；失败仅
//! 清理 staging。
use crate::error::AppError;
use crate::services::apphub::installer::{
    Installer, InstallPlan, InstallResult, UninstallResult,
};
use crate::services::apphub::installer::portable::{
    app_install_root, cleanup_staging, extract_zip_to_staging, install_staging_entries,
    uninstall_install_dir, version_install_dir,
};
use crate::services::apphub::models::{AppHubAsset, PackageFormat, TargetArchitecture, TargetPlatform};
use std::path::{Path, PathBuf};

/// Windows ZIP 安装器（单例，无状态）。
pub struct WindowsZipInstaller;

impl Installer for WindowsZipInstaller {
    /// 检查资产与已下载 ZIP 文件，产出 Windows 安装计划。
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format.as_deref() != Some("Zip") {
            return Err(AppError::InvalidInput(format!(
                "WindowsZipInstaller expects Zip format, got {:?}",
                asset.package_format
            )));
        }
        if version.is_empty() {
            return Err(AppError::InvalidInput("version is required".to_string()));
        }
        if !source_file.exists() {
            return Err(AppError::NotFound(format!(
                "source file not found: {}",
                source_file.display()
            )));
        }

        let install_dir = version_install_dir(app_install_root, asset.id, version);
        Ok(InstallPlan {
            install_dir,
            source_file: source_file.to_path_buf(),
            asset: asset.clone(),
            platform: TargetPlatform::Windows,
            architecture: TargetArchitecture::X64,
            package_format: PackageFormat::Zip,
            version: version.to_string(),
        })
    }

    /// 将 ZIP 解压到 staging 并移动到安装目录；失败仅清理 staging。
    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError> {
        let staging_dir = std::env::temp_dir().join(format!(
            "apphub_install_staging_{}",
            plan.asset.github_asset_id
        ));
        let _ = cleanup_staging(&staging_dir);

        let entries = extract_zip_to_staging(&plan.source_file, &staging_dir)?;
        let result = install_staging_entries(&staging_dir, &plan, entries);
        let _ = cleanup_staging(&staging_dir);
        result
    }

    /// 按安装清单卸载，保留 user_data。
    fn uninstall(&self, installation: &crate::services::apphub::models::AppHubInstalledApp) -> Result<UninstallResult, AppError> {
        uninstall_install_dir(&PathBuf::from(&installation.install_path), true)
    }

    /// 支持的包格式：ZIP。
    fn supported_formats(&self) -> Vec<PackageFormat> {
        vec![PackageFormat::Zip]
    }
}
