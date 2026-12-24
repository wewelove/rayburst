//! Windows 安装器子模块。
use crate::error::AppError;
use crate::services::apphub::installer::{
    Installer, InstallPlan, InstallResult, UninstallResult,
};
use crate::services::apphub::installer::portable::{
    app_install_root, cleanup_staging, extract_zip_to_staging, install_staging_entries,
    uninstall_install_dir, version_install_dir,
};
use crate::services::apphub::models::{
    AppHubAsset, AppHubInstalledApp, PackageFormat, TargetArchitecture, TargetPlatform,
};
use std::path::{Path, PathBuf};

pub mod msi;
pub mod exe;
pub use msi::WindowsMsiInstaller;
pub use exe::WindowsExeInstaller;

// Windows ZIP 安装器。
pub struct WindowsZipInstaller;

impl Installer for WindowsZipInstaller {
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

    fn uninstall(&self, installation: &AppHubInstalledApp) -> Result<UninstallResult, AppError> {
        uninstall_install_dir(&PathBuf::from(&installation.install_path), true)
    }

    fn supported_formats(&self) -> Vec<PackageFormat> {
        vec![PackageFormat::Zip]
    }
}
