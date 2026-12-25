use crate::services::apphub::models::{
    AppHubAsset, AssetMatchResult, MatchConfidence, PackageFormat, TargetArchitecture,
    TargetPlatform,
};

/// AssetMatcher：根据当前系统、架构、文件名与扩展名，从 Release 资产中
/// 识别适合本设备的安装包。
///
/// 不做仅凭后缀的猜测：文件名必须同时命中平台、架构、包格式三维度。
/// 多个同优先级候选时，不擅自选择，标记需人工确认。
pub struct AssetMatcher {
    platform: TargetPlatform,
    architecture: TargetArchitecture,
}

impl AssetMatcher {
    /// 基于当前编译目标构造匹配器（用于运行期）。
    pub fn current() -> Self {
        Self {
            platform: detect_platform(),
            architecture: detect_architecture(),
        }
    }

    /// 用于测试与明确指定目标平台的构造。
    pub fn for_target(platform: TargetPlatform, architecture: TargetArchitecture) -> Self {
        Self {
            platform,
            architecture,
        }
    }

    pub fn platform(&self) -> TargetPlatform {
        self.platform.clone()
    }

    pub fn architecture(&self) -> TargetArchitecture {
        self.architecture.clone()
    }

    /// 在给定资产列表中匹配最合适的安装包。
    pub fn match_assets(&self, assets: &[AppHubAsset]) -> AssetMatchResult {
        let mut scored: Vec<(AppHubAsset, u32, String)> = Vec::new();

        for asset in assets {
            if let Some((score, reason)) = self.score_asset(asset) {
                scored.push((asset.clone(), score, reason));
            }
        }

        // 按得分降序排序；得分相同保持原始顺序（稳定排序）。
        scored.sort_by_key(|a| std::cmp::Reverse(a.1));

        let recommended = scored.first().cloned();
        // 无匹配资产，或最高分为 0（不匹配），或最高分有并列，均需用户手动选择。
        let recommended_score = recommended
            .as_ref()
            .map(|(_, score, _)| *score)
            .unwrap_or(0);
        let has_tie = scored.len() > 1
            && scored
                .get(1)
                .is_some_and(|second| second.1 == scored[0].1 && scored[0].1 > 0);
        let needs_manual_selection = recommended_score == 0 || has_tie;
        let recommended_asset = recommended.as_ref().map(|(asset, _, _)| asset.clone());

        let (platform, architecture, package_format, confidence, reason) = match &recommended {
            Some((asset, score, reason)) => {
                let confidence = if *score >= 80 {
                    MatchConfidence::High
                } else if *score >= 50 {
                    MatchConfidence::Medium
                } else if *score > 0 {
                    MatchConfidence::Low
                } else {
                    MatchConfidence::None
                };
                (
                    self.platform.clone(),
                    self.architecture.clone(),
                    infer_package_format(asset),
                    confidence,
                    reason.clone(),
                )
            }
            None => (
                self.platform.clone(),
                self.architecture.clone(),
                PackageFormat::Unknown,
                MatchConfidence::None,
                "no installable asset found for this platform".to_string(),
            ),
        };

        let candidates: Vec<AppHubAsset> = scored.into_iter().map(|(a, _, _)| a).collect();

        AssetMatchResult {
            recommended: recommended_asset,
            platform,
            architecture,
            package_format,
            confidence,
            reason,
            candidates,
            needs_manual_selection,
        }
    }

    /// 为单个资产打分。返回 (得分, 原因)；得分为 0 表示不匹配。
    fn score_asset(&self, asset: &AppHubAsset) -> Option<(u32, String)> {
        let name_lower = asset.name.to_lowercase();

        let platform_score = self.platform_score(&name_lower);
        if platform_score == 0 {
            return None;
        }

        let arch_score = self.architecture_score(&name_lower);
        if arch_score == 0 {
            return None;
        }

        let format_score = self.format_score(&name_lower);
        if format_score == 0 {
            return None;
        }

        let total = platform_score + arch_score + format_score;
        let reason = format!(
            "platform={:?} arch={:?} format={:?}",
            self.platform,
            self.architecture,
            infer_package_format(asset)
        );
        Some((total, reason))
    }

    /// 平台维度得分：文件名中必须出现当前平台的别名。
    fn platform_score(&self, name: &str) -> u32 {
        let aliases = platform_aliases(&self.platform);
        let matched = aliases.iter().any(|alias| name.contains(alias));
        if matched {
            40
        } else {
            // 无平台标记的通用包（如 universal zip）给予基础分，由架构/格式进一步判定。
            if name.contains("universal") || name.contains("any") {
                15
            } else {
                0
            }
        }
    }

    /// 架构维度得分。
    fn architecture_score(&self, name: &str) -> u32 {
        let aliases = architecture_aliases(&self.architecture);
        let matched = aliases.iter().any(|alias| name.contains(alias));
        if matched {
            30
        } else if self.architecture == TargetArchitecture::Universal || name.contains("universal") {
            25
        } else {
            0
        }
    }

    /// 包格式维度得分：仅命中当前平台支持的格式才得分。
    fn format_score(&self, name: &str) -> u32 {
        let fmt = infer_package_format_name(name);
        if !self.platform_supports_format(&fmt) {
            return 0;
        }
        match &fmt {
            PackageFormat::Dmg | PackageFormat::Msi | PackageFormat::Deb | PackageFormat::Rpm => 40,
            PackageFormat::AppImage | PackageFormat::Exe => 35,
            PackageFormat::Zip | PackageFormat::TarGz => 30,
            _ => 0,
        }
    }

    /// 当前平台是否支持该包格式。
    fn platform_supports_format(&self, fmt: &PackageFormat) -> bool {
        matches!(
            (&self.platform, fmt),
            (TargetPlatform::Windows, PackageFormat::Exe)
                | (TargetPlatform::Windows, PackageFormat::Msi)
                | (TargetPlatform::Windows, PackageFormat::Zip)
                | (TargetPlatform::MacOS, PackageFormat::Dmg)
                | (TargetPlatform::MacOS, PackageFormat::Pkg)
                | (TargetPlatform::MacOS, PackageFormat::Zip)
                | (TargetPlatform::Linux, PackageFormat::AppImage)
                | (TargetPlatform::Linux, PackageFormat::Deb)
                | (TargetPlatform::Linux, PackageFormat::Rpm)
                | (TargetPlatform::Linux, PackageFormat::TarGz)
                | (TargetPlatform::Linux, PackageFormat::Zip)
        )
    }
}

/// 从文件名推断包格式（仅依据扩展名与已知模式，不信任 content-type）。
pub fn infer_package_format(asset: &AppHubAsset) -> PackageFormat {
    infer_package_format_name(&asset.name)
}

pub fn infer_package_format_name(name: &str) -> PackageFormat {
    let lower = name.to_lowercase();
    if lower.ends_with(".dmg") {
        PackageFormat::Dmg
    } else if lower.ends_with(".pkg") {
        PackageFormat::Pkg
    } else if lower.ends_with(".msi") {
        PackageFormat::Msi
    } else if lower.ends_with(".exe") {
        PackageFormat::Exe
    } else if lower.ends_with(".appimage") {
        PackageFormat::AppImage
    } else if lower.ends_with(".deb") {
        PackageFormat::Deb
    } else if lower.ends_with(".rpm") {
        PackageFormat::Rpm
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        PackageFormat::TarGz
    } else if lower.ends_with(".zip") {
        PackageFormat::Zip
    } else {
        PackageFormat::Unknown
    }
}

/// 平台别名表（小写，用于子串匹配）。
fn platform_aliases(platform: &TargetPlatform) -> Vec<&'static str> {
    match platform {
        TargetPlatform::Windows => vec!["win", "windows", "win32", "win64"],
        TargetPlatform::MacOS => vec!["mac", "macos", "osx", "darwin", "apple"],
        TargetPlatform::Linux => vec!["linux"],
        TargetPlatform::Unknown => vec![],
    }
}

/// 架构别名表（小写，用于子串匹配）。
fn architecture_aliases(arch: &TargetArchitecture) -> Vec<&'static str> {
    match arch {
        TargetArchitecture::X64 => vec!["x64", "x86_64", "amd64"],
        TargetArchitecture::Arm64 => vec!["arm64", "aarch64"],
        TargetArchitecture::X86 => vec!["x86", "i686", "i386"],
        TargetArchitecture::Universal => vec!["universal"],
        TargetArchitecture::Unknown => vec![],
    }
}

/// 从 Rust 编译目标常量探测当前平台。
fn detect_platform() -> TargetPlatform {
    match std::env::consts::OS {
        "windows" => TargetPlatform::Windows,
        "macos" => TargetPlatform::MacOS,
        "linux" => TargetPlatform::Linux,
        _ => TargetPlatform::Unknown,
    }
}

/// 从 Rust 编译目标常量探测当前架构。
fn detect_architecture() -> TargetArchitecture {
    match std::env::consts::ARCH {
        "x86_64" => TargetArchitecture::X64,
        "aarch64" => TargetArchitecture::Arm64,
        "x86" | "i686" | "i386" => TargetArchitecture::X86,
        _ => TargetArchitecture::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::apphub::models::AppHubAsset;

    fn asset(name: &str) -> AppHubAsset {
        AppHubAsset {
            id: 1,
            release_id: 1,
            github_asset_id: 1,
            name: name.to_string(),
            download_url: "https://github.com/owner/repo/releases/download/v1.0.0/file".to_string(),
            content_type: None,
            size: 1024,
            platform: None,
            architecture: None,
            package_format: None,
            checksum_algorithm: None,
            checksum_value: None,
            match_confidence: None,
            downloaded_at: None,
        }
    }

    #[test]
    fn windows_x64_matches_exe() {
        let m = AssetMatcher::for_target(TargetPlatform::Windows, TargetArchitecture::X64);
        let r = m.match_assets(&[
            asset("app-1.0.0-win-x64.exe"),
            asset("app-1.0.0-linux-x64.tar.gz"),
        ]);
        assert_eq!(
            r.recommended.map(|a| a.name),
            Some("app-1.0.0-win-x64.exe".to_string())
        );
        assert_eq!(r.confidence, MatchConfidence::High);
        assert!(!r.needs_manual_selection);
    }

    #[test]
    fn linux_arm64_matches_appimage() {
        let m = AssetMatcher::for_target(TargetPlatform::Linux, TargetArchitecture::Arm64);
        let r = m.match_assets(&[asset("app-1.0.0-linux-arm64.AppImage")]);
        assert_eq!(
            r.recommended.map(|a| a.name),
            Some("app-1.0.0-linux-arm64.AppImage".to_string())
        );
        assert_eq!(r.package_format, PackageFormat::AppImage);
    }

    #[test]
    fn macos_arm64_matches_dmg() {
        let m = AssetMatcher::for_target(TargetPlatform::MacOS, TargetArchitecture::Arm64);
        let r = m.match_assets(&[asset("app-1.0.0-mac-arm64.dmg")]);
        assert_eq!(
            r.recommended.map(|a| a.name),
            Some("app-1.0.0-mac-arm64.dmg".to_string())
        );
        assert_eq!(r.platform, TargetPlatform::MacOS);
    }

    #[test]
    fn architecture_alias_aarch64_matches_arm64() {
        let m = AssetMatcher::for_target(TargetPlatform::Linux, TargetArchitecture::Arm64);
        let r = m.match_assets(&[asset("app-linux-aarch64.tar.gz")]);
        assert!(r.recommended.is_some());
        assert_eq!(r.recommended.unwrap().name, "app-linux-aarch64.tar.gz");
    }

    #[test]
    fn platform_alias_amd64_matches_x64() {
        let m = AssetMatcher::for_target(TargetPlatform::Windows, TargetArchitecture::X64);
        let r = m.match_assets(&[asset("app-windows-amd64.zip")]);
        assert!(r.recommended.is_some());
        assert_eq!(r.package_format, PackageFormat::Zip);
    }

    #[test]
    fn wrong_platform_is_rejected() {
        // linux 资产绝不能被识别为 windows 安装包。
        let m = AssetMatcher::for_target(TargetPlatform::Windows, TargetArchitecture::X64);
        let r = m.match_assets(&[asset("app-linux-arm64.tar.gz")]);
        assert_eq!(r.confidence, MatchConfidence::None);
        assert!(r.recommended.is_none());
    }

    #[test]
    fn multiple_equal_candidates_require_manual_selection() {
        let m = AssetMatcher::for_target(TargetPlatform::Linux, TargetArchitecture::X64);
        let r = m.match_assets(&[
            asset("app-1.0.0-linux-x64-a.zip"),
            asset("app-1.0.0-linux-x64-b.zip"),
        ]);
        assert!(r.needs_manual_selection);
        assert_eq!(r.candidates.len(), 2);
    }

    #[test]
    fn no_asset_returns_none() {
        let m = AssetMatcher::for_target(TargetPlatform::Windows, TargetArchitecture::X64);
        let r = m.match_assets(&[]);
        assert_eq!(r.confidence, MatchConfidence::None);
        assert!(r.recommended.is_none());
        assert!(r.needs_manual_selection);
    }

    #[test]
    fn darwin_alias_matches_macos() {
        let m = AssetMatcher::for_target(TargetPlatform::MacOS, TargetArchitecture::X64);
        let r = m.match_assets(&[asset("app-1.0.0-darwin-x86_64.dmg")]);
        assert!(r.recommended.is_some());
        assert_eq!(r.platform, TargetPlatform::MacOS);
    }

    #[test]
    fn universal_asset_matches_any_arch() {
        let m = AssetMatcher::for_target(TargetPlatform::MacOS, TargetArchitecture::Arm64);
        let r = m.match_assets(&[asset("app-1.0.0-universal.dmg")]);
        assert!(r.recommended.is_some());
    }

    #[test]
    fn format_inference() {
        assert_eq!(infer_package_format_name("foo.dmg"), PackageFormat::Dmg);
        assert_eq!(infer_package_format_name("foo.pkg"), PackageFormat::Pkg);
        assert_eq!(infer_package_format_name("foo.msi"), PackageFormat::Msi);
        assert_eq!(infer_package_format_name("foo.exe"), PackageFormat::Exe);
        assert_eq!(
            infer_package_format_name("foo.AppImage"),
            PackageFormat::AppImage
        );
        assert_eq!(infer_package_format_name("foo.deb"), PackageFormat::Deb);
        assert_eq!(infer_package_format_name("foo.rpm"), PackageFormat::Rpm);
        assert_eq!(
            infer_package_format_name("foo.tar.gz"),
            PackageFormat::TarGz
        );
        assert_eq!(infer_package_format_name("foo.tgz"), PackageFormat::TarGz);
        assert_eq!(infer_package_format_name("foo.zip"), PackageFormat::Zip);
        assert_eq!(
            infer_package_format_name("foo.unknown"),
            PackageFormat::Unknown
        );
    }
}
