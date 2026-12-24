//! Windows EXE 便携安装器。
//!
//! 不能假设所有 EXE 都支持 /S、/silent、/quiet、/verysilent。
//! 不同安装器的静默参数可能完全不同。
//! 第一版：
//! - 默认采用用户可见安装流程（不静默，由用户自行完成安装向导）。
//! - 只有有可靠安装器元数据时才支持对应静默参数。
//! - 必须向用户展示安装行为，不允许静默执行未知参数。
use crate::error::AppError;
use crate::services::apphub::installer::{
    Installer, InstallPlan, InstallResult, UninstallResult,
};
use crate::services::apphub::models::{
    AppHubAsset, AppHubInstalledApp, PackageFormat, TargetArchitecture, TargetPlatform,
};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Windows EXE 安装器（单例，无状态）。
pub struct WindowsExeInstaller;

impl Installer for WindowsExeInstaller {
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format.as_deref() != Some("Exe") {
            return Err(AppError::InvalidInput(format!(
                "WindowsExeInstaller expects Exe format, got {:?}",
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
            platform: TargetPlatform::Windows,
            architecture: TargetArchitecture::X64,
            package_format: PackageFormat::Exe,
            version: version.to_string(),
        })
    }

    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError> {
        // EXE 默认采用用户可见安装流程：直接启动可执行文件，不带任何静默参数。
        // 由用户在安装向导中自行完成安装。
        // 注意：EXE 安装的文件位置由安装器自行决定，无法预先知道。
        // 这里仅启动安装程序，安装完成后用户需手动确认。
        let mut cmd = Command::new(&plan.source_file);
        let status = cmd.status().map_err(|e| {
            AppError::Io(format!("failed to execute installer: {e}"))
        })?;

        if !status.success() {
            return Err(AppError::Io(format!(
                "installer exited with code {:?}",
                status.code()
            )));
        }

        // EXE 安装的文件位置未知，记录安装目录作为占位。
        let installed_files = vec![PathBuf::from(".")];

        Ok(InstallResult {
            installed_version: plan.version.clone(),
            installed_files,
            is_fresh_install: !plan.install_dir.exists(),
            install_dir: plan.install_dir,
        })
    }

    fn uninstall(&self, installation: &AppHubInstalledApp) -> Result<UninstallResult, AppError> {
        // EXE 卸载需要查找卸载程序，这里简化为删除安装目录。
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
        vec![PackageFormat::Exe]
    }
}
