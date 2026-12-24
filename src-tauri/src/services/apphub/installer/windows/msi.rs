//! Windows MSI 便携安装器。
//!
//! 使用 msiexec.exe 静默安装 MSI 包。此操作涉及系统级更改，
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

/// Windows MSI 安装器（单例，无状态）。
pub struct WindowsMsiInstaller;

impl Installer for WindowsMsiInstaller {
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format.as_deref() != Some("Msi") {
            return Err(AppError::InvalidInput(format!(
                "WindowsMsiInstaller expects Msi format, got {:?}",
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
            package_format: PackageFormat::Msi,
            version: version.to_string(),
        })
    }

    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError> {
        // MSI 使用 msiexec 静默安装，/qn 表示无界面，/norestart 表示不自动重启。
        // 安装目录通过 INSTALLDIR 属性指定（需 MSI 支持）。
        let mut cmd = Command::new("msiexec.exe");
        cmd.arg("/i")
            .arg(&plan.source_file)
            .arg("/qn")
            .arg("/norestart")
            .arg(format!("INSTALLDIR=\"{}\"", plan.install_dir.display()));

        let status = cmd.status().map_err(|e| {
            AppError::Io(format!("failed to execute msiexec: {e}"))
        })?;

        if !status.success() {
            return Err(AppError::Io(format!(
                "msiexec failed with exit code {:?}",
                status.code()
            )));
        }

        // MSI 安装后文件列表无法直接获取，记录安装目录本身。
        let installed_files = vec![PathBuf::from(".")];

        Ok(InstallResult {
            installed_version: plan.version.clone(),
            installed_files,
            is_fresh_install: !plan.install_dir.exists(),
            install_dir: plan.install_dir,
        })
    }

    fn uninstall(&self, installation: &AppHubInstalledApp) -> Result<UninstallResult, AppError> {
        // MSI 卸载需要产品代码，这里简化为删除安装目录。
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
            // 删除空子目录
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
        vec![PackageFormat::Msi]
    }
}
