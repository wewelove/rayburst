//! Linux DEB 便携安装器。
//!
//! 使用 dpkg 命令静默安装 DEB 包。此操作涉及系统级更改，
//! 必须在用户明确授权后执行（前端已有确认对话框）。
use crate::error::AppError;
use crate::services::apphub::installer::{
    Installer, InstallPlan, InstallResult, UninstallResult,
};
use crate::services::apphub::models::{
    AppHubAsset, AppHubInstalledApp, PackageFormat, TargetArchitecture, TargetPlatform,
};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Linux DEB 安装器（单例，无状态）。
pub struct LinuxDebInstaller;

impl Installer for LinuxDebInstaller {
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format.as_deref() != Some("Deb") {
            return Err(AppError::InvalidInput(format!(
                "LinuxDebInstaller expects Deb format, got {:?}",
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

        let install_dir = app_install_root.join(asset.id.to_string()).join(version);
        Ok(InstallPlan {
            install_dir,
            source_file: source_file.to_path_buf(),
            asset: asset.clone(),
            platform: TargetPlatform::Linux,
            architecture: detect_current_arch(),
            package_format: PackageFormat::Deb,
            version: version.to_string(),
        })
    }

    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError> {
        // DEB 使用 dpkg -i 安装，需要管理员权限。
        let status = Command::new("dpkg")
            .arg("-i")
            .arg(&plan.source_file)
            .status()
            .map_err(|e| AppError::Io(format!("failed to execute dpkg: {e}")))?;

        if !status.success() {
            return Err(AppError::Io(format!(
                "dpkg failed with exit code {:?}",
                status.code()
            )));
        }

        let installed_files = vec![PathBuf::from(".")];

        Ok(InstallResult {
            installed_version: plan.version.clone(),
            installed_files,
            is_fresh_install: !plan.install_dir.exists(),
            install_dir: plan.install_dir,
        })
    }

    fn uninstall(&self, installation: &AppHubInstalledApp) -> Result<UninstallResult, AppError> {
        let install_dir = PathBuf::from(&installation.install_path);
        let mut removed_files: Vec<PathBuf> = Vec::new();
        let mut removed_dirs: Vec<PathBuf> = Vec::new();

        if install_dir.exists() {
            for entry in std::fs::read_dir(&install_dir).map_err(|e| AppError::Io(e.to_string()))? {
                let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
                let path = entry.path();
                if path.is_file() {
                    std::fs::remove_file(&path).map_err(|e| AppError::Io(e.to_string()))?;
                    removed_files.push(path.to_path_buf());
                }
            }
            for entry in std::fs::read_dir(&install_dir).map_err(|e| AppError::Io(e.to_string()))? {
                let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
                let path = entry.path();
                if path.is_dir() {
                    if std::fs::remove_dir(&path).is_ok() {
                        removed_dirs.push(path.to_path_buf());
                    }
                }
            }
            std::fs::remove_dir(&install_dir).map_err(|e| AppError::Io(e.to_string()))?;
            removed_dirs.push(install_dir);
        }

        Ok(UninstallResult {
            removed_files,
            removed_dirs,
            user_data_preserved: true,
        })
    }

    fn supported_formats(&self) -> Vec<PackageFormat> {
        vec![PackageFormat::Deb]
    }
}

/// 探测当前 Linux 架构。
fn detect_current_arch() -> TargetArchitecture {
    match std::env::consts::ARCH {
        "aarch64" => TargetArchitecture::Arm64,
        "x86_64" => TargetArchitecture::X64,
        _ => TargetArchitecture::Unknown,
    }
}
