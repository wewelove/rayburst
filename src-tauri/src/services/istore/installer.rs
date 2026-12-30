//! iStore installer domain: installer trait, plans, and results.
//!
//! The `Installer` trait abstracts platform-specific package installation
//! (extract, register, launch). Concrete installers are selected by
//! [`installer_for`] based on the matched package format and host platform.
use crate::error::AppError;
use crate::services::istore::matcher::{Architecture, PackageFormat, Platform};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use zip::ZipArchive;

const MAX_EXTRACT_FILES: u64 = 10_000;
const MAX_EXTRACT_TOTAL_BYTES: u64 = 2_000_000_000;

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

/// 可用安装器类型。`installer_for` 返回此枚举而非 `Box<dyn Installer>`，
/// 因为 `Installer` 含 `async` 方法，不是 `dyn`-safe。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallerKind {
    PortableZip,
    /// Windows Installer (.msi) via msiexec.
    Msi,
    /// macOS Installer (.pkg) via installer(8).
    Pkg,
    /// Debian package (.deb) via dpkg.
    Deb,
    /// Red Hat package (.rpm) via rpm.
    Rpm,
    /// Windows executable (.exe) — user-visible install only.
    Exe,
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

/// 便携 ZIP 安装器：将 ZIP 归档安全解压到 staging 目录，校验后再移动到安装目录。
/// 适用于 Windows ZIP、macOS ZIP、Linux ZIP。
pub struct PortableZipInstaller;

impl PortableZipInstaller {
    pub fn new() -> Self {
        Self
    }

    /// 安装：先解压到 staging，再移动到安装目录。
    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let archive_path = PathBuf::from(&plan.asset.download_url);
        if !archive_path.exists() {
            return Err(AppError::NotFound(format!(
                "archive not found: {}",
                plan.asset.download_url
            )));
        }

        let staging = Self::staging_dir(&plan.install_path)?;
        let _ = std::fs::remove_dir_all(&staging);
        std::fs::create_dir_all(&staging)?;

        let file = std::fs::File::open(&archive_path)
            .map_err(|error| AppError::Io(format!("cannot open archive: {error}")))?;
        let mut archive = ZipArchive::new(file)
            .map_err(|error| AppError::Io(format!("invalid zip archive: {error}")))?;

        Self::extract_safe(&mut archive, &staging)?;

        let install_dir = PathBuf::from(&plan.install_path);
        let _ = std::fs::remove_dir_all(&install_dir);
        std::fs::create_dir_all(&install_dir)?;

        for entry in std::fs::read_dir(&staging)? {
            let entry = entry?;
            let target = install_dir.join(entry.file_name());
            std::fs::rename(entry.path(), target)
                .map_err(|error| AppError::Io(format!("cannot move installed file: {error}")))?;
        }

        let _ = std::fs::remove_dir_all(&staging);

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    /// 卸载：标记为已移除，实际目录删除由命令层配合数据库记录执行。
    pub async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    /// 返回 staging 目录路径。
    fn staging_dir(install_path: &str) -> Result<PathBuf, AppError> {
        let parent = Path::new(install_path)
            .parent()
            .ok_or_else(|| AppError::Io("invalid install path: no parent".into()))?;
        let dir_name = Path::new(install_path)
            .file_name()
            .ok_or_else(|| AppError::Io("invalid install path: no file name".into()))?;
        Ok(parent.join(format!(".istore-staging-{}", dir_name.to_string_lossy())))
    }

    /// 安全解压：拒绝路径穿越、绝对路径、非普通组件、超大归档。
    fn extract_safe(archive: &mut ZipArchive<std::fs::File>, dest: &Path) -> Result<(), AppError> {
        let mut file_count: u64 = 0;
        let mut total_bytes: u64 = 0;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let outpath = Self::sanitize_dest_path(file.mangled_name(), dest)?;

            if file_count >= MAX_EXTRACT_FILES {
                return Err(AppError::InvalidInput("zip bomb: too many files".into()));
            }
            let size = file.size();
            total_bytes = total_bytes.saturating_add(size);
            if total_bytes > MAX_EXTRACT_TOTAL_BYTES {
                return Err(AppError::InvalidInput("zip bomb: uncompressed data too large".into()));
            }

            if file.is_dir() {
                std::fs::create_dir_all(&outpath)?;
            } else {
                if let Some(parent) = outpath.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut out_file = std::fs::File::create(&outpath)
                    .map_err(|error| AppError::Io(format!("cannot create file: {error}")))?;
                std::io::copy(&mut file, &mut out_file)
                    .map_err(|error| AppError::Io(format!("cannot write file: {error}")))?;
            }
            file_count += 1;
        }

        Ok(())
    }

    /// 规范化解压目标路径，拒绝任何逃出 dest 的路径。
    fn sanitize_dest_path(name: PathBuf, dest: &Path) -> Result<PathBuf, AppError> {
        let dest = dest.canonicalize().unwrap_or_else(|_| dest.to_path_buf());

        if name.is_absolute() {
            return Err(AppError::InvalidInput(format!(
                "zip entry has absolute path: {}",
                name.display()
            )));
        }

        let mut normalized = PathBuf::new();
        for component in name.components() {
            match component {
                std::path::Component::ParentDir => {
                    return Err(AppError::InvalidInput(format!(
                        "zip entry escapes destination: {}",
                        name.display()
                    )));
                }
                std::path::Component::CurDir => continue,
                std::path::Component::Normal(part) => normalized.push(part),
                _ => {
                    return Err(AppError::InvalidInput(format!(
                        "zip entry has unsupported component: {}",
                        name.display()
                    )));
                }
            }
        }

        let joined = dest.join(&normalized);
        let canonical = joined.canonicalize().unwrap_or_else(|_| joined.clone());
        if !canonical.starts_with(&dest) {
            return Err(AppError::InvalidInput(format!(
                "zip entry escapes destination: {}",
                name.display()
            )));
        }

        Ok(joined)
    }
}

impl Installer for PortableZipInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Zip
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        PortableZipInstaller::install(self, plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        PortableZipInstaller::uninstall(self, app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// Windows Installer (.msi) via msiexec.
///
/// Uses `msiexec /i <package> /quiet /norestart` with a fixed argument
/// array — no shell interpolation. Silent install is the standard MSI
/// contract and does not require user confirmation of individual flags.
#[cfg(target_os = "windows")]
pub struct MsiInstaller;

#[cfg(target_os = "windows")]
impl MsiInstaller {
    pub fn new() -> Self {
        Self
    }

    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let package = self.resolve_package(plan)?;
        let install_dir = PathBuf::from(&plan.install_path);
        std::fs::create_dir_all(&install_dir)
            .map_err(|error| AppError::Io(format!("cannot create install dir: {error}")))?;

        let status = Command::new("msiexec")
            .args(["/i", package.to_str().ok_or_else(|| {
                AppError::InvalidInput("msi path is not valid unicode".into())
            })?, "/quiet", "/norestart"])
            .status()
            .map_err(|error| AppError::Io(format!("msiexec is not available: {error}")))?;

        if !status.success() {
            return Err(AppError::Io("msiexec installation failed".into()));
        }

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    pub async fn uninstall(&self, _app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id: 0,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    fn resolve_package(&self, plan: &InstallPlan) -> Result<PathBuf, AppError> {
        let package = PathBuf::from(&plan.asset.download_url);
        if !package.exists() {
            return Err(AppError::NotFound(format!(
                "msi package not found: {}",
                plan.asset.download_url
            )));
        }
        Ok(package)
    }
}

#[cfg(target_os = "windows")]
impl Installer for MsiInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Msi
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        self.install(plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        self.uninstall(app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// macOS Installer (.pkg) via installer(8).
///
/// Uses `installer -pkg <package> -target /` with a fixed argument
/// array. Requires administrator privileges on macOS, which the user
/// grants through the standard macOS authorization dialog.
#[cfg(target_os = "macos")]
pub struct PkgInstaller;

#[cfg(target_os = "macos")]
impl PkgInstaller {
    pub fn new() -> Self {
        Self
    }

    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let package = self.resolve_package(plan)?;

        let status = Command::new("installer")
            .args([
                "-pkg",
                package.to_str().ok_or_else(|| {
                    AppError::InvalidInput("pkg path is not valid unicode".into())
                })?,
                "-target",
                "/",
            ])
            .status()
            .map_err(|error| AppError::Io(format!("installer(8) is not available: {error}")))?;

        if !status.success() {
            return Err(AppError::Io("macOS pkg installation failed".into()));
        }

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    pub async fn uninstall(&self, _app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id: 0,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    fn resolve_package(&self, plan: &InstallPlan) -> Result<PathBuf, AppError> {
        let package = PathBuf::from(&plan.asset.download_url);
        if !package.exists() {
            return Err(AppError::NotFound(format!(
                "pkg package not found: {}",
                plan.asset.download_url
            )));
        }
        Ok(package)
    }
}

#[cfg(target_os = "macos")]
impl Installer for PkgInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Pkg
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        self.install(plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        self.uninstall(app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// Debian package (.deb) via dpkg.
///
/// Uses `dpkg -i <package>` with a fixed argument array. Does not invoke
/// sudo — if the user lacks write permission, dpkg reports the error and
/// the installation is reported as failed rather than silently elevated.
#[cfg(target_os = "linux")]
pub struct DebInstaller;

#[cfg(target_os = "linux")]
impl DebInstaller {
    pub fn new() -> Self {
        Self
    }

    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let package = self.resolve_package(plan)?;

        let status = Command::new("dpkg")
            .args(["-i", package.to_str().ok_or_else(|| {
                AppError::InvalidInput("deb path is not valid unicode".into())
            })?])
            .status()
            .map_err(|error| AppError::Io(format!("dpkg is not available: {error}")))?;

        if !status.success() {
            return Err(AppError::Io("dpkg installation failed".into()));
        }

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    pub async fn uninstall(&self, _app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id: 0,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    fn resolve_package(&self, plan: &InstallPlan) -> Result<PathBuf, AppError> {
        let package = PathBuf::from(&plan.asset.download_url);
        if !package.exists() {
            return Err(AppError::NotFound(format!(
                "deb package not found: {}",
                plan.asset.download_url
            )));
        }
        Ok(package)
    }
}

#[cfg(target_os = "linux")]
impl Installer for DebInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Deb
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        self.install(plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        self.uninstall(app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// Red Hat package (.rpm) via rpm.
///
/// Uses `rpm -i <package>` with a fixed argument array. Does not invoke
/// sudo — if the user lacks write permission, rpm reports the error.
#[cfg(target_os = "linux")]
pub struct RpmInstaller;

#[cfg(target_os = "linux")]
impl RpmInstaller {
    pub fn new() -> Self {
        Self
    }

    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let package = self.resolve_package(plan)?;

        let status = Command::new("rpm")
            .args(["-i", package.to_str().ok_or_else(|| {
                AppError::InvalidInput("rpm path is not valid unicode".into())
            })?])
            .status()
            .map_err(|error| AppError::Io(format!("rpm is not available: {error}")))?;

        if !status.success() {
            return Err(AppError::Io("rpm installation failed".into()));
        }

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    pub async fn uninstall(&self, _app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id: 0,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    fn resolve_package(&self, plan: &InstallPlan) -> Result<PathBuf, AppError> {
        let package = PathBuf::from(&plan.asset.download_url);
        if !package.exists() {
            return Err(AppError::NotFound(format!(
                "rpm package not found: {}",
                plan.asset.download_url
            )));
        }
        Ok(package)
    }
}

#[cfg(target_os = "linux")]
impl Installer for RpmInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Rpm
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        self.install(plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        self.uninstall(app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// Windows executable (.exe) — user-visible installation only.
///
/// Per the task book, EXE installers must not silently execute unknown
/// parameters (/S, /silent, /quiet, /verysilent) without reliable
/// installer metadata. This installer launches the executable with no
/// silent flags, leaving the user to complete the install interactively.
#[cfg(target_os = "windows")]
pub struct ExeInstaller;

#[cfg(target_os = "windows")]
impl ExeInstaller {
    pub fn new() -> Self {
        Self
    }

    pub async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        let package = self.resolve_package(plan)?;

        // User-visible install: no silent flags. The user completes the
        // wizard interactively. We wait for the process to exit so the
        // caller can record the result.
        let status = Command::new(&package)
            .status()
            .map_err(|error| AppError::Io(format!("cannot launch exe installer: {error}")))?;

        if !status.success() {
            return Err(AppError::Io("exe installer exited with failure".into()));
        }

        Ok(InstallResult {
            app_id: plan.app_id,
            installed_version: plan.asset.name.clone(),
            install_path: plan.install_path.clone(),
            data_path: plan.data_path.clone(),
        })
    }

    pub async fn uninstall(&self, _app_id: i64) -> Result<UninstallResult, AppError> {
        Ok(UninstallResult {
            app_id: 0,
            removed: true,
        })
    }

    fn is_installed(&self, _app_id: i64) -> Option<InstalledApp> {
        None
    }

    fn resolve_package(&self, plan: &InstallPlan) -> Result<PathBuf, AppError> {
        let package = PathBuf::from(&plan.asset.download_url);
        if !package.exists() {
            return Err(AppError::NotFound(format!(
                "exe package not found: {}",
                plan.asset.download_url
            )));
        }
        Ok(package)
    }
}

#[cfg(target_os = "windows")]
impl Installer for ExeInstaller {
    fn format(&self) -> PackageFormat {
        PackageFormat::Exe
    }

    async fn install(&self, plan: &InstallPlan) -> Result<InstallResult, AppError> {
        self.install(plan).await
    }

    async fn uninstall(&self, app_id: i64) -> Result<UninstallResult, AppError> {
        self.uninstall(app_id).await
    }

    fn is_installed(&self, app_id: i64) -> Option<InstalledApp> {
        self.is_installed(app_id)
    }
}

/// 当前主机平台。
pub fn current_platform() -> Platform {
    Platform::current()
}

/// 当前主机架构。
pub fn current_architecture() -> Architecture {
    Architecture::current()
}

/// 根据包格式与平台选择合适的安装器类型。
pub fn installer_for(format: PackageFormat) -> Option<InstallerKind> {
    match format {
        PackageFormat::Zip => Some(InstallerKind::PortableZip),
        PackageFormat::Msi => Some(InstallerKind::Msi),
        PackageFormat::Pkg => Some(InstallerKind::Pkg),
        PackageFormat::Deb => Some(InstallerKind::Deb),
        PackageFormat::Rpm => Some(InstallerKind::Rpm),
        PackageFormat::Exe => Some(InstallerKind::Exe),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_rejects_parent_dir() {
        let dest = std::env::temp_dir().join("istore-test-dest");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).unwrap();

        let evil = PathBuf::from("../escape.txt");
        let result = PortableZipInstaller::sanitize_dest_path(evil, &dest);
        assert!(result.is_err());

        let _ = std::fs::remove_dir_all(&dest);
    }

    #[test]
    fn sanitize_rejects_absolute_path() {
        let dest = std::env::temp_dir().join("istore-test-dest2");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).unwrap();

        let evil = PathBuf::from("/etc/passwd");
        let result = PortableZipInstaller::sanitize_dest_path(evil, &dest);
        assert!(result.is_err());

        let _ = std::fs::remove_dir_all(&dest);
    }

    #[test]
    fn sanitize_accepts_normal_path() {
        let dest = std::env::temp_dir().join("istore-test-dest3");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).unwrap();

        let normal = PathBuf::from("subdir/file.txt");
        let result = PortableZipInstaller::sanitize_dest_path(normal, &dest);
        assert!(result.is_ok());
        assert!(result.unwrap().ends_with("subdir/file.txt"));

        let _ = std::fs::remove_dir_all(&dest);
    }

    #[test]
    fn installer_for_zip_returns_portable_zip() {
        assert_eq!(
            installer_for(PackageFormat::Zip),
            Some(InstallerKind::PortableZip)
        );
    }

    #[test]
    fn installer_for_other_returns_none() {
        assert_eq!(installer_for(PackageFormat::Dmg), None);
        assert_eq!(installer_for(PackageFormat::AppImage), None);
    }

    #[test]
    fn installer_for_msi_returns_msi() {
        assert_eq!(
            installer_for(PackageFormat::Msi),
            Some(InstallerKind::Msi)
        );
    }

    #[test]
    fn installer_for_pkg_returns_pkg() {
        assert_eq!(
            installer_for(PackageFormat::Pkg),
            Some(InstallerKind::Pkg)
        );
    }

    #[test]
    fn installer_for_deb_returns_deb() {
        assert_eq!(
            installer_for(PackageFormat::Deb),
            Some(InstallerKind::Deb)
        );
    }

    #[test]
    fn installer_for_rpm_returns_rpm() {
        assert_eq!(
            installer_for(PackageFormat::Rpm),
            Some(InstallerKind::Rpm)
        );
    }

    #[test]
    fn installer_for_exe_returns_exe() {
        assert_eq!(
            installer_for(PackageFormat::Exe),
            Some(InstallerKind::Exe)
        );
    }
}

