//! 路径安全校验：防止 ZIP/TAR 路径穿越、绝对路径、软链接逃逸、
//! 压缩炸弹。所有在 staging 目录写入前必须通过本模块检查。
use crate::error::AppError;
use std::path::{Path, PathBuf};

/// 单个解压条目的未压缩大小上限（256 MiB），防止单个压缩炸弹。
pub const MAX_ENTRY_UNCOMPRESSED_SIZE: u64 = 256 * 1024 * 1024;
/// 所有条目未压缩大小总和上限（2 GiB），防止整体压缩炸弹。
pub const MAX_TOTAL_UNCOMPRESSED_SIZE: u64 = 2 * 1024 * 1024 * 1024;
/// 条目数量上限。
pub const MAX_ENTRY_COUNT: usize = 10_000;

/// 校验一个归档条目的相对路径是否安全：
/// - 不得为空
/// - 不得是绝对路径
/// - 不得包含 `..` 路径穿越
/// - 不得以 `/` 或 `\` 开头
/// - 规范化后必须位于 staging 根目录内
pub fn validate_entry_rel_path(rel: &str) -> Result<PathBuf, AppError> {
    if rel.is_empty() {
        return Err(AppError::InvalidInput(
            "archive entry path is empty".to_string(),
        ));
    }

    // 规范化：统一分隔符，去除前导 ./ 和尾部 /
    let normalized = rel.replace('\\', "/");
    let trimmed = normalized.trim_start_matches("./");

    if trimmed.is_empty() {
        return Err(AppError::InvalidInput(format!(
            "invalid archive entry path: {rel}"
        )));
    }

    // 绝对路径：以 / 或 \ 开头（Windows 盘符 c:\ 也被拒绝）
    if trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || (trimmed.len() >= 2 && trimmed.as_bytes()[1] == b':')
    {
        return Err(AppError::InvalidInput(format!(
            "archive entry path must be relative: {rel}"
        )));
    }

    // 分段检查：不得出现 ".."
    for segment in trimmed.split('/') {
        match segment {
            "" | "." => continue,
            ".." => {
                return Err(AppError::InvalidInput(format!(
                    "archive entry path must not contain parent traversal: {rel}"
                )))
            }
            _ => {}
        }
    }

    Ok(PathBuf::from(trimmed))
}

/// 校验 staging 内的目标路径是否在 staging 根目录之内（防止软链接逃逸）。
/// `staging_root` 必须是已规范化的绝对路径；`candidate` 是 staging 内的候选路径。
pub fn ensure_within_staging(staging_root: &Path, candidate: &Path) -> Result<PathBuf, AppError> {
    let canonical_root = staging_root
        .canonicalize()
        .map_err(|e| AppError::Io(format!("cannot canonicalize staging root: {e}")))?;
    let canonical_candidate = candidate
        .canonicalize()
        .map_err(|e| AppError::Io(format!("cannot canonicalize candidate path: {e}")))?;

    if !canonical_candidate.starts_with(&canonical_root) {
        return Err(AppError::InvalidInput(format!(
            "path escapes staging directory: {}",
            candidate.display()
        )));
    }

    Ok(canonical_candidate)
}

/// 校验压缩包的整体体积：条目数量与未压缩总大小上限。
pub fn validate_archive_budget(
    entry_count: usize,
    total_uncompressed: u64,
) -> Result<(), AppError> {
    if entry_count > MAX_ENTRY_COUNT {
        return Err(AppError::InvalidInput(format!(
            "archive entry count {entry_count} exceeds limit {MAX_ENTRY_COUNT}"
        )));
    }
    if total_uncompressed > MAX_TOTAL_UNCOMPRESSED_SIZE {
        return Err(AppError::InvalidInput(format!(
            "archive total uncompressed size {total_uncompressed} exceeds limit {MAX_TOTAL_UNCOMPRESSED_SIZE}"
        )));
    }
    Ok(())
}

/// 校验单个条目的未压缩大小。
pub fn validate_entry_size(uncompressed_size: u64) -> Result<(), AppError> {
    if uncompressed_size > MAX_ENTRY_UNCOMPRESSED_SIZE {
        return Err(AppError::InvalidInput(format!(
            "archive entry uncompressed size {uncompressed_size} exceeds limit {MAX_ENTRY_UNCOMPRESSED_SIZE}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_path_is_safe() {
        let p = validate_entry_rel_path("dir/sub/file.txt").unwrap();
        assert_eq!(p, PathBuf::from("dir/sub/file.txt"));
    }

    #[test]
    fn leading_dot_slash_is_stripped() {
        let p = validate_entry_rel_path("./dir/file.txt").unwrap();
        assert_eq!(p, PathBuf::from("dir/file.txt"));
    }

    #[test]
    fn absolute_path_rejected() {
        assert!(validate_entry_rel_path("/etc/passwd").is_err());
        assert!(validate_entry_rel_path("\\Windows\\System32").is_err());
        assert!(validate_entry_rel_path("C:/Windows/System32").is_err());
    }

    #[test]
    fn parent_traversal_rejected() {
        assert!(validate_entry_rel_path("dir/../../etc/passwd").is_err());
        assert!(validate_entry_rel_path("..").is_err());
        assert!(validate_entry_rel_path("../..").is_err());
    }

    #[test]
    fn empty_path_rejected() {
        assert!(validate_entry_rel_path("").is_err());
        assert!(validate_entry_rel_path("./").is_err());
    }

    #[test]
    fn entry_size_and_budget_ok() {
        validate_entry_size(100).unwrap();
        validate_archive_budget(5, 1024).unwrap();
    }

    #[test]
    fn entry_size_exceeds_limit() {
        assert!(validate_entry_size(MAX_ENTRY_UNCOMPRESSED_SIZE + 1).is_err());
    }

    #[test]
    fn budget_exceeds_limit() {
        assert!(validate_archive_budget(MAX_ENTRY_COUNT + 1, 0).is_err());
        assert!(validate_archive_budget(0, MAX_TOTAL_UNCOMPRESSED_SIZE + 1).is_err());
    }

    #[test]
    fn ensure_within_staging_rejects_escape() {
        let root = std::env::temp_dir().join("apphub_safety_test_root");
        std::fs::create_dir_all(&root).unwrap();
        let outside = root.join("..").join("escape.txt");
        assert!(ensure_within_staging(&root, &outside).is_err());
        std::fs::remove_dir_all(&root).ok();
    }
}
