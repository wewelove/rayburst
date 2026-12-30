//! iStore 服务层：GitHub 发现客户端与请求取消注册表。
//!
//! 业务逻辑在此处，命令层只负责参数校验与 DTO 转换。
pub mod github;
pub mod matcher;
pub mod installer;
pub mod models;
pub mod coordination;

/// Stable event names emitted by iStore services to the frontend.
pub mod events {
    pub const DOWNLOAD_COMPLETED: &str = "istore:download-completed";
    pub const DOWNLOAD_FAILED: &str = "istore:download-failed";
    pub const OPERATION_CHANGED: &str = "istore:operation-changed";
}

/// Emit a structured iStore event when an AppHandle is available.
pub fn emit_istore_event(event: &str, payload: serde_json::Value) {
    if let Some(handle) = crate::services::istore::GLOBAL_APP_HANDLE
        .read()
        .ok()
        .and_then(|guard| guard.clone())
    {
        use tauri::Emitter;
        let _ = handle.emit(event, payload);
    }
}

/// Set once during Tauri setup so background services can emit events.
pub(crate) static GLOBAL_APP_HANDLE: std::sync::RwLock<Option<tauri::AppHandle>> =
    std::sync::RwLock::new(None);

#[allow(unused_imports)]
pub use github::GitHubClient;
#[allow(unused_imports)]
pub use matcher::{
    Architecture, CandidateScore, Confidence, MatchResult, PackageFormat, Platform,
};
#[allow(unused_imports)]
pub use matcher::AssetMatcher;
#[allow(unused_imports)]
pub use installer::{
    AssetInfo, InstallPlan, InstallResult, InstalledApp, Installer, UninstallResult,
    InstallerKind,
    PortableZipInstaller,
    current_architecture, current_platform, installer_for,
};
#[cfg(target_os = "windows")]
#[allow(unused_imports)]
pub use installer::{ExeInstaller, MsiInstaller};
#[cfg(target_os = "macos")]
#[allow(unused_imports)]
pub use installer::PkgInstaller;
#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub use installer::{DebInstaller, RpmInstaller};

/// 飞行中 GitHub 请求的取消注册表，供前端通过请求 id 主动中止检索。
#[derive(Default)]
pub struct CancelState {
    requests: tokio::sync::Mutex<std::collections::HashMap<u64, tokio::task::AbortHandle>>,
    next_id: std::sync::atomic::AtomicU64,
}

impl CancelState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 产生下一个请求 id。
    pub fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// 注册一个飞行任务的 AbortHandle。
    pub async fn register(&self, id: u64, handle: tokio::task::AbortHandle) {
        self.requests.lock().await.insert(id, handle);
    }

    /// 取消指定请求，已完成的请求返回 false。
    pub async fn abort(&self, id: u64) -> bool {
        self.requests
            .lock()
            .await
            .remove(&id)
            .map(|handle| {
                handle.abort();
                true
            })
            .unwrap_or(false)
    }

    /// 任务完成后从注册表移出，避免泄漏。
    pub async fn unregister(&self, id: u64) {
        self.requests.lock().await.remove(&id);
    }
}
