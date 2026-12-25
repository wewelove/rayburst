//! Linux 安装器子模块。
//
//! 对齐 windows/mod.rs 的组织方式：mod.rs 作为模块入口，通过 pub use
//! 向外重导出各安装器类型。
pub mod appimage;
pub mod deb;
pub mod rpm;

pub use appimage::LinuxAppImageInstaller;
pub use deb::LinuxDebInstaller;
pub use rpm::LinuxRpmInstaller;
