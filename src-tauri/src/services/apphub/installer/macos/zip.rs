//! macOS ZIP 便携安装器。
//!
//! 流程与 Windows ZIP 一致，区别仅在于平台标识为 MacOS，架构按当前
//! 运行系统探测（x86_64 / arm64）。
use crate::error::AppError;
use crate::services::apphub::installer::portable::{
    app_install_root, cleanup_staging, extract_zip_to_staging, install_staging_entries,
    uninstall_install_dir, version_install_dir,
};
use crate::services::apphub::installer::{InstallPlan, InstallResult, Installer, UninstallResult};
use crate::services::apphub::models::{
    AppHubAsset, PackageFormat, TargetArchitecture, TargetPlatform,
};
use std::path::{Path, PathBuf};

/// macOS ZIP 安装器（单例，无状态）。
pub struct MacOSZipInstaller;

impl Installer for MacOSZipInstaller {
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format.as_deref() != Some("Zip") {
            return Err(AppError::InvalidInput(format!(
                "MacOSZipInstaller expects Zip format, got {:?}",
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
            platform: TargetPlatform::MacOS,
            architecture: detect_current_arch(),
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

    fn uninstall(
        &self,
        installation: &crate::services::apphub::models::AppHubInstalledApp,
    ) -> Result<UninstallResult, AppError> {
        uninstall_install_dir(&PathBuf::from(&installation.install_path), true)
    }

    fn supported_formats(&self) -> Vec<PackageFormat> {
        vec![PackageFormat::Zip]
    }
}

/// 探测当前 macOS 架构。
fn detect_current_arch() -> TargetArchitecture {
    match std::env::consts::ARCH {
        "aarch64" => TargetArchitecture::Arm64,
        "x86_64" => TargetArchitecture::X64,
        _ => TargetArchitecture::Unknown,
    }
}
