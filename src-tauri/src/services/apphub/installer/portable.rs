//! 通用便携安装逻辑：创建安装目录、原子移动文件、写入安装清单、
//! 失败时仅清理 staging、不删除用户数据。
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use zip::read::ZipArchive;
use super::{InstallPlan, InstallResult, UninstallResult};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// 安装清单文件名（置于安装版本目录根，记录所有相对安装路径）。
const MANIFEST_FILE: &str = ".apphub_install.json";

/// 用户数据子目录名：安装器永不删除此目录及其内容。
pub const USER_DATA_SUBDIR: &str = "user_data";

/// 安装清单序列化格式。
#[derive(Debug, Serialize, Deserialize)]
pub struct InstallManifest {
    pub version: String,
    pub installed_files: Vec<String>,
    pub installed_at: String,
}

/// 将源文件/目录移动到安装目录。同一文件系统内用 rename（原子），
/// 跨文件系统则递归复制后删除源。
fn move_into(source: &Path, destination: &Path) -> Result<(), AppError> {
    if std::fs::metadata(source).map_err(|e| AppError::Io(e.to_string()))?.is_dir() {
        copy_dir_recursive(source, destination)?;
        fs::remove_dir_all(source).map_err(|e| AppError::Io(e.to_string()))?;
    } else {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|e| AppError::Io(e.to_string()))?;
        }
        // 同一文件系统：原子重命名；失败则回退到复制。
        match fs::rename(source, destination) {
            Ok(()) => {}
            Err(_) => {
                fs::copy(source, destination).map_err(|e| AppError::Io(e.to_string()))?;
                fs::remove_file(source).map_err(|e| AppError::Io(e.to_string()))?;
            }
        }
    }
    Ok(())
}

fn copy_dir_recursive(source: &Path, destination: &Path) -> Result<(), AppError> {
    fs::create_dir_all(destination).map_err(|e| AppError::Io(e.to_string()))?;
    for entry in fs::read_dir(source).map_err(|e| AppError::Io(e.to_string()))? {
        let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
        let src_path = entry.path();
        let dst_path = destination.join(entry.file_name());
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            if let Some(parent) = dst_path.parent() {
                fs::create_dir_all(parent).map_err(|e| AppError::Io(e.to_string()))?;
            }
            fs::copy(&src_path, &dst_path).map_err(|e| AppError::Io(e.to_string()))?;
        }
    }
    Ok(())
}

/// 收集目录下所有文件的相对路径（用于安装清单）。
fn collect_relative_files(root: &Path) -> Result<Vec<PathBuf>, AppError> {
    let mut files: BTreeSet<PathBuf> = BTreeSet::new();
    collect_files_recursive(root, root, &mut files)?;
    Ok(files.into_iter().collect())
}

fn collect_files_recursive(
    root: &Path,
    dir: &Path,
    files: &mut BTreeSet<PathBuf>,
) -> Result<(), AppError> {
    for entry in fs::read_dir(dir).map_err(|e| AppError::Io(e.to_string()))? {
        let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
        let path = entry.path();
        if path.is_dir() {
            collect_files_recursive(root, &path, files)?;
        } else {
            if let Some(rel) = path.strip_prefix(root).ok() {
                files.insert(rel.to_path_buf());
            }
        }
    }
    Ok(())
}

/// 写入安装清单。
pub(crate) fn write_manifest(install_dir: &Path, manifest: &InstallManifest) -> Result<(), AppError> {
    let manifest_path = install_dir.join(MANIFEST_FILE);
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| AppError::Io(format!("serialize install manifest: {e}")))?;
    fs::write(&manifest_path, json).map_err(|e| AppError::Io(e.to_string()))
}

/// 读取安装清单。
pub(crate) fn read_manifest(install_dir: &Path) -> Result<InstallManifest, AppError> {
    let manifest_path = install_dir.join(MANIFEST_FILE);
    let json = fs::read_to_string(&manifest_path)
        .map_err(|e| AppError::Io(format!("read install manifest: {e}")))?;
    serde_json::from_str(&json)
        .map_err(|e| AppError::InvalidInput(format!("parse install manifest: {e}")))
}

/// 清理 staging 目录（安装成功后或失败时调用）。不删除用户数据。
pub fn cleanup_staging(staging_dir: &Path) -> Result<(), AppError> {
    if staging_dir.exists() {
        fs::remove_dir_all(staging_dir).map_err(|e| AppError::Io(e.to_string()))?;
    }
    Ok(())
}

/// 安装目录根：<data>/Rayburst/AppHub/apps
pub fn app_install_root() -> Result<PathBuf, AppError> {
    let base = dirs::data_dir()
        .ok_or_else(|| AppError::Io("cannot locate user data dir".to_string()))?;
    Ok(base.join("Rayburst").join("AppHub").join("apps"))
}

/// 一个版本的安装目录：<root>/<app_id>/<version>
pub fn version_install_dir(app_install_root: &Path, app_id: i64, version: &str) -> PathBuf {
    app_install_root.join(app_id.to_string()).join(version)
}

/// 用户数据目录：<version_install_dir>/user_data（永不被卸载删除）。
pub fn user_data_dir(version_install_dir: &Path) -> PathBuf {
    version_install_dir.join(USER_DATA_SUBDIR)
}

/// 将 ZIP 解压到 staging 目录，全部条目经过路径安全与压缩炸弹预算校验。
/// 返回 staging 内的相对路径列表（不含目录条目）。
pub fn extract_zip_to_staging(
    source_file: &Path,
    staging_dir: &Path,
) -> Result<Vec<PathBuf>, AppError> {
    std::fs::create_dir_all(staging_dir).map_err(|e| AppError::Io(e.to_string()))?;
    let file = std::fs::File::open(source_file)
        .map_err(|e| AppError::Io(format!("open source zip: {e}")))?;
    let mut archive = ZipArchive::new(file).map_err(|e| {
        AppError::Io(format!("failed to open zip archive: {e}"))
    })?;

    let len = archive.len();
    let mut total_uncompressed: u64 = 0;
    let mut entries: Vec<PathBuf> = Vec::new();

    for i in 0..len {
        let mut entry = archive.by_index(i).map_err(|e| {
            AppError::Io(format!("read zip entry {i}: {e}"))
        })?;
        let rel = entry
            .enclosed_name()
            .ok_or_else(|| {
                AppError::InvalidInput(format!("zip entry {} has invalid path", i))
            })?
            .to_string_lossy()
            .to_string();

        let safe_rel = crate::services::apphub::installer::path_safety::validate_entry_rel_path(&rel)?;

        let is_dir = entry.is_dir();
        if !is_dir {
            let size = entry.size();
            crate::services::apphub::installer::path_safety::validate_entry_size(size)?;
            total_uncompressed += size;
            crate::services::apphub::installer::path_safety::validate_archive_budget(
                len as usize,
                total_uncompressed,
            )?;

            let dst = staging_dir.join(&safe_rel);
            let canonical_dst = crate::services::apphub::installer::path_safety::ensure_within_staging(
                staging_dir,
                &dst,
            )?;
            if let Some(parent) = canonical_dst.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    AppError::Io(format!("create staging dir: {e}"))
                })?;
            }
            let mut out = std::fs::File::create(&canonical_dst)
                .map_err(|e| AppError::Io(format!("create staging file: {e}")))?;
            std::io::copy(&mut entry, &mut out).map_err(|e| {
                AppError::Io(format!("extract zip entry {i}: {e}"))
            })?;
        }
        entries.push(safe_rel);
    }

    Ok(entries)
}

/// 安装一个已下载并解压到 staging 的便携应用。
/// `entries` 是 staging 内相对路径列表（已通过 path_safety 校验）。
pub fn install_staging_entries(
    staging_dir: &Path,
    plan: &InstallPlan,
    entries: Vec<PathBuf>,
) -> Result<InstallResult, AppError> {
    let install_dir = &plan.install_dir;
    let is_fresh_install = !install_dir.exists();

    if is_fresh_install {
        fs::create_dir_all(install_dir).map_err(|e| AppError::Io(e.to_string()))?;
    } else {
        // 覆盖安装：先移除旧版本文件（保留 user_data），再写入新文件。
        if let Ok(manifest) = read_manifest(install_dir) {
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

    // 将 staging 内的条目移动到安装目录，同时记录相对路径。
    let mut installed_files: Vec<PathBuf> = Vec::new();
    for rel in entries {
        let src = staging_dir.join(&rel);
        let dst = install_dir.join(&rel);
        move_into(&src, &dst)?;
        installed_files.push(rel);
    }

    // 写入安装清单。
    let manifest = InstallManifest {
        version: plan.version.clone(),
        installed_files: installed_files
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        installed_at: chrono::Utc::now().to_rfc3339(),
    };
    write_manifest(install_dir, &manifest)?;

    Ok(InstallResult {
        install_dir: install_dir.clone(),
        installed_version: plan.version.clone(),
        installed_files,
        is_fresh_install,
    })
}

/// 卸载安装目录：按清单删除文件，默认保留 user_data 目录。
pub fn uninstall_install_dir(
    install_dir: &Path,
    preserve_user_data: bool,
) -> Result<UninstallResult, AppError> {
    let mut removed_files: Vec<PathBuf> = Vec::new();
    let mut removed_dirs: Vec<PathBuf> = Vec::new();

    let manifest_path = install_dir.join(MANIFEST_FILE);
    let manifest = if manifest_path.exists() {
        Some(read_manifest(install_dir)?)
    } else {
        None
    };

    if let Some(manifest) = &manifest {
        for rel in &manifest.installed_files {
            let target = install_dir.join(rel);
            if preserve_user_data && target.starts_with(user_data_dir(install_dir)) {
                continue;
            }
            if target.is_dir() {
                fs::remove_dir_all(&target).map_err(|e| AppError::Io(e.to_string()))?;
                removed_dirs.push(target);
            } else if target.exists() {
                fs::remove_file(&target).map_err(|e| AppError::Io(e.to_string()))?;
                removed_files.push(target);
            }
        }
    }

    // 删除剩余空目录（由内向外），但保留 install_dir 本身和 user_data。
    if install_dir.exists() {
        if let Ok(entries) = fs::read_dir(install_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let _ = remove_empty_dirs_recursive(install_dir, &path, preserve_user_data, &mut removed_dirs);
                }
            }
        }
    }

    Ok(UninstallResult {
        removed_files,
        removed_dirs,
        user_data_preserved: preserve_user_data,
    })
}

/// 递归删除空目录（不删除 install_dir 本身，也不删除 user_data）。
fn remove_empty_dirs_recursive(
    root: &Path,
    dir: &Path,
    preserve_user_data: bool,
    removed_dirs: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
    let preserve = preserve_user_data && dir == user_data_dir(root);
    if dir == root {
        return Ok(());
    }
    if preserve {
        return Ok(());
    }
    let entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| AppError::Io(e.to_string()))?
        .filter_map(|e| e.ok())
        .collect();
    let mut has_non_empty_child = false;
    for entry in &entries {
        let path = entry.path();
        if path.is_dir() {
            remove_empty_dirs_recursive(root, &path, preserve_user_data, removed_dirs)?;
            // 子目录处理后若为空且不在保留范围，则删除
            if path != user_data_dir(root) {
                if fs::read_dir(&path)
                    .map(|rd| rd.count() == 0)
                    .unwrap_or(false)
                {
                    fs::remove_dir(&path).map_err(|e| AppError::Io(e.to_string()))?;
                    removed_dirs.push(path);
                } else {
                    has_non_empty_child = true;
                }
            }
        }
    }
    if !has_non_empty_child && dir != root {
        if fs::read_dir(dir).map(|rd| rd.count() == 0).unwrap_or(false) {
            fs::remove_dir(dir).map_err(|e| AppError::Io(e.to_string()))?;
            removed_dirs.push(dir.to_path_buf());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp_root() -> PathBuf {
        tempfile::tempdir().expect("temp dir").into_path()
    }

    #[test]
    fn install_and_uninstall_preserves_user_data() {
        let root = tmp_root();
        fs::create_dir_all(&root).unwrap();

        let staging = root.join("staging");
        fs::create_dir_all(&staging).unwrap();
        // staging 内有两个文件和一个子目录
        fs::File::create(staging.join("app.exe")).unwrap();
        fs::File::create(staging.join("README.txt")).unwrap();
        let sub = staging.join("sub");
        fs::create_dir_all(&sub).unwrap();
        fs::File::create(sub.join("lib.dll")).unwrap();
        let user_data = staging.join("user_data");
        fs::create_dir_all(&user_data).unwrap();
        fs::File::create(user_data.join("config.cfg")).unwrap();

        let app_install_root = root.join("apps");
        fs::create_dir_all(&app_install_root).unwrap();

        let plan = InstallPlan {
            install_dir: version_install_dir(&app_install_root, 42, "1.0.0"),
            source_file: staging.join("app.zip"),
            asset: crate::services::apphub::models::AppHubAsset {
                id: 1,
                release_id: 1,
                github_asset_id: 1,
                name: "app.zip".to_string(),
                download_url: "https://example.com/app.zip".to_string(),
                content_type: None,
                size: 100,
                platform: None,
                architecture: None,
                package_format: None,
                checksum_algorithm: None,
                checksum_value: None,
                match_confidence: None,
                downloaded_at: None,
            },
            platform: crate::services::apphub::models::TargetPlatform::Windows,
            architecture: crate::services::apphub::models::TargetArchitecture::X64,
            package_format: crate::services::apphub::models::PackageFormat::Zip,
            version: "1.0.0".to_string(),
        };

        // 收集 staging 条目（模拟 path_safety 已校验）
        let entries = vec![
            PathBuf::from("app.exe"),
            PathBuf::from("README.txt"),
            PathBuf::from("sub/lib.dll"),
            PathBuf::from("user_data/config.cfg"),
        ];

        let result = install_staging_entries(&staging, &plan, entries).unwrap();
        assert!(result.is_fresh_install);
        assert_eq!(result.installed_files.len(), 4);

        // 清理 staging
        cleanup_staging(&staging).unwrap();
        assert!(!staging.exists());

        // 卸载：保留 user_data
        let uninstall_result = uninstall_install_dir(&result.install_dir, true).unwrap();
        assert!(uninstall_result.user_data_preserved);
        assert!(result.install_dir.join("user_data").join("config.cfg").exists());
        assert!(!result.install_dir.join("app.exe").exists());
        assert!(!result.install_dir.join("sub").exists());

        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn overwrite_install_removes_old_files() {
        let root = tmp_root();
        fs::create_dir_all(&root).unwrap();
        let app_install_root = root.join("apps");
        fs::create_dir_all(&app_install_root).unwrap();
        let install_dir = version_install_dir(&app_install_root, 42, "1.0.0");
        fs::create_dir_all(&install_dir).unwrap();
        fs::File::create(install_dir.join("old.txt")).unwrap();

        // 写入旧清单
        let old_manifest = InstallManifest {
            version: "1.0.0".to_string(),
            installed_files: vec!["old.txt".to_string()],
            installed_at: chrono::Utc::now().to_rfc3339(),
        };
        write_manifest(&install_dir, &old_manifest).unwrap();

        let staging = root.join("staging2");
        fs::create_dir_all(&staging).unwrap();
        fs::File::create(staging.join("new.txt")).unwrap();

        let plan = InstallPlan {
            install_dir: install_dir.clone(),
            source_file: staging.join("app.zip"),
            asset: crate::services::apphub::models::AppHubAsset {
                id: 1,
                release_id: 1,
                github_asset_id: 1,
                name: "app.zip".to_string(),
                download_url: "https://example.com/app.zip".to_string(),
                content_type: None,
                size: 100,
                platform: None,
                architecture: None,
                package_format: None,
                checksum_algorithm: None,
                checksum_value: None,
                match_confidence: None,
                downloaded_at: None,
            },
            platform: crate::services::apphub::models::TargetPlatform::Windows,
            architecture: crate::services::apphub::models::TargetArchitecture::X64,
            package_format: crate::services::apphub::models::PackageFormat::Zip,
            version: "1.0.0".to_string(),
        };

        let entries = vec![PathBuf::from("new.txt")];
        let result = install_staging_entries(&staging, &plan, entries).unwrap();
        assert!(!result.is_fresh_install);
        assert!(!install_dir.join("old.txt").exists());
        assert!(install_dir.join("new.txt").exists());

        fs::remove_dir_all(&root).unwrap();
    }
}
