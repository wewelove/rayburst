//! Linux AppImage 便携安装器。
//!
//! AppImage 是单个可执行文件，无需解压。安装流程：将 AppImage 复制到
//! 安装目录，设置执行权限，写入安装清单。卸载按清单删除，保留 user_data。
use crate::error::AppError;
use crate::services::apphub::installer::portable::{
    app_install_root, cleanup_staging, install_staging_entries, uninstall_install_dir,
    version_install_dir,
};
use crate::services::apphub::installer::{InstallPlan, InstallResult, Installer, UninstallResult};
use crate::services::apphub::models::{
    AppHubAsset, PackageFormat, TargetArchitecture, TargetPlatform,
};
use std::fs;
use std::path::{Path, PathBuf};

/// Linux AppImage 安装器（单例，无状态）。
pub struct LinuxAppImageInstaller;

impl Installer for LinuxAppImageInstaller {
    fn inspect(
        &self,
        asset: &AppHubAsset,
        source_file: &Path,
        version: &str,
        app_install_root: &Path,
    ) -> Result<InstallPlan, AppError> {
        if asset.package_format != Some(PackageFormat::AppImage) {
            return Err(AppError::InvalidInput(format!(
                "LinuxAppImageInstaller expects AppImage format, got {:?}",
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
            platform: TargetPlatform::Linux,
            architecture: detect_current_arch(),
            package_format: PackageFormat::AppImage,
            version: version.to_string(),
        })
    }

    fn install(&self, plan: InstallPlan) -> Result<InstallResult, AppError> {
        let install_dir = &plan.install_dir;
        let is_fresh_install = !install_dir.exists();

        if is_fresh_install {
            fs::create_dir_all(install_dir).map_err(|e| AppError::Io(e.to_string()))?;
        } else {
            if let Ok(manifest) =
                crate::services::apphub::installer::portable::read_manifest(install_dir)
            {
                for rel in &manifest.installed_files {
                    let target = install_dir.join(rel);
                    if target.is_dir() {
                        let _ = fs::remove_dir_all(&target);
                    } else {
                        let _ = fs::remove_file(&target);
                    }
                }
            }
        }

        // AppImage 为单文件：复制到安装目录并设置执行权限。
        let file_name = plan
            .source_file
            .file_name()
            .ok_or_else(|| AppError::InvalidInput("source file has no name".to_string()))?;
        let dst = install_dir.join(file_name);
        fs::copy(&plan.source_file, &dst)
            .map_err(|e| AppError::Io(format!("copy appimage: {e}")))?;
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&dst)
                .map_err(|e| AppError::Io(e.to_string()))?
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&dst, perms).map_err(|e| AppError::Io(e.to_string()))?;
        }

        let rel = PathBuf::from(file_name.to_string_lossy().to_string());
        let manifest = crate::services::apphub::installer::portable::InstallManifest {
            version: plan.version.clone(),
            installed_files: vec![rel.to_string_lossy().to_string()],
            installed_at: chrono::Utc::now().to_rfc3339(),
        };
        crate::services::apphub::installer::portable::write_manifest(install_dir, &manifest)?;

        let result = InstallResult {
            install_dir: install_dir.clone(),
            installed_version: plan.version.clone(),
            installed_files: vec![rel],
            is_fresh_install,
        };

        // 不需要 staging，无需 cleanup_staging
        Ok(result)
    }

    fn uninstall(
        &self,
        installation: &crate::services::apphub::models::AppHubInstalledApp,
    ) -> Result<UninstallResult, AppError> {
        uninstall_install_dir(&PathBuf::from(&installation.install_path), true)
    }

    fn supported_formats(&self) -> Vec<PackageFormat> {
        vec![PackageFormat::AppImage]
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
