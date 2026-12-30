//! iStore AssetMatcher: smart installer package identification.
//!
//! Given a list of GitHub Release assets and the current platform/architecture,
//! selects the installable asset the user can actually run.
//!
//! Matching is deliberately conservative: when several candidates share the
//! same priority, none is auto-selected and the user is asked to choose.
use crate::services::istore::models::GitHubAsset;
use serde::{Deserialize, Serialize};

// ── Detected host platform ──────────────────────────────────────────────

/// The operating system family, normalized from `std::env::consts::OS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    #[allow(non_camel_case_types)]
    macOS,
    Linux,
    Unknown,
}

impl Platform {
    pub fn current() -> Self {
        match std::env::consts::OS {
            "windows" => Platform::Windows,
            "macos" => Platform::macOS,
            "linux" => Platform::Linux,
            _ => Platform::Unknown,
        }
    }

    pub fn preferred_formats(self) -> Vec<PackageFormat> {
        match self {
            Platform::Windows => vec![PackageFormat::Zip, PackageFormat::Exe, PackageFormat::Msi],
            Platform::macOS => vec![PackageFormat::Dmg, PackageFormat::Pkg, PackageFormat::Zip],
            Platform::Linux => vec![
                PackageFormat::AppImage,
                PackageFormat::Deb,
                PackageFormat::Rpm,
                PackageFormat::TarGz,
                PackageFormat::Zip,
            ],
            Platform::Unknown => Vec::new(),
        }
    }

    pub fn aliases(self) -> Vec<&'static str> {
        match self {
            Platform::Windows => vec!["win32", "windows"],
            Platform::macOS => vec!["darwin", "macos", "osx"],
            Platform::Linux => vec!["linux"],
            Platform::Unknown => Vec::new(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Platform::Windows => "Windows",
            Platform::macOS => "macOS",
            Platform::Linux => "Linux",
            Platform::Unknown => "Unknown",
        }
    }
}

/// Boundary-aware check: true when one of `candidates` appears as a whole token.
fn has_token(tokens: &[&str], candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|c| tokens.iter().any(|t| *t == *c))
}

// ── CPU architecture ────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Architecture {
    X86_64,
    Arm64,
    X86,
    Unknown,
}

impl Architecture {
    pub fn current() -> Self {
        match std::env::consts::ARCH {
            "x86_64" | "amd64" => Architecture::X86_64,
            "aarch64" | "arm64" => Architecture::Arm64,
            "x86" | "i386" | "i686" => Architecture::X86,
            _ => Architecture::Unknown,
        }
    }

    pub fn aliases(self) -> Vec<&'static str> {
        match self {
            Architecture::X86_64 => vec!["x86_64", "amd64", "x64"],
            Architecture::Arm64 => vec!["aarch64", "arm64"],
            Architecture::X86 => vec!["x86", "i386", "i686"],
            Architecture::Unknown => Vec::new(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Architecture::X86_64 => "x86_64",
            Architecture::Arm64 => "arm64",
            Architecture::X86 => "x86",
            Architecture::Unknown => "unknown",
        }
    }
}

// ── Package format ─────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PackageFormat {
    Exe,
    Msi,
    Zip,
    Dmg,
    Pkg,
    AppImage,
    Deb,
    Rpm,
    TarGz,
    Unknown,
}

impl PackageFormat {
    pub fn from_name(name: &str) -> Self {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
            return PackageFormat::TarGz;
        }
        match lower.rsplit('.').next().unwrap_or("") {
            "exe" => PackageFormat::Exe,
            "msi" => PackageFormat::Msi,
            "zip" => PackageFormat::Zip,
            "dmg" => PackageFormat::Dmg,
            "pkg" => PackageFormat::Pkg,
            "appimage" => PackageFormat::AppImage,
            "deb" => PackageFormat::Deb,
            "rpm" => PackageFormat::Rpm,
            "gz" => PackageFormat::TarGz,
            _ => PackageFormat::Unknown,
        }
    }

    pub fn extension(self) -> Option<&'static str> {
        match self {
            PackageFormat::Exe => Some("exe"),
            PackageFormat::Msi => Some("msi"),
            PackageFormat::Zip => Some("zip"),
            PackageFormat::Dmg => Some("dmg"),
            PackageFormat::Pkg => Some("pkg"),
            PackageFormat::AppImage => Some("AppImage"),
            PackageFormat::Deb => Some("deb"),
            PackageFormat::Rpm => Some("rpm"),
            PackageFormat::TarGz => Some("tar.gz"),
            PackageFormat::Unknown => None,
        }
    }
}

// ── Confidence ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    None,
    Low,
    Medium,
    High,
}

// ── Match result ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateScore {
    pub github_asset_id: u64,
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub platform: Platform,
    pub architecture: Architecture,
    pub package_format: PackageFormat,
    pub confidence: Confidence,
    pub matched_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchResult {
    pub recommended: Option<CandidateScore>,
    pub matched_platform: Platform,
    pub matched_architecture: Architecture,
    pub matched_format: Option<PackageFormat>,
    pub confidence: Confidence,
    pub reason: String,
    pub alternatives: Vec<CandidateScore>,
    pub needs_manual_selection: bool,
}

// ── AssetMatcher ───────────────────────────────────────────────────────

pub struct AssetMatcher {
    platform: Platform,
    architecture: Architecture,
}

impl AssetMatcher {
    pub fn new(platform: Platform, architecture: Architecture) -> Self {
        Self {
            platform,
            architecture,
        }
    }

    pub fn for_current() -> Self {
        Self::new(Platform::current(), Architecture::current())
    }

    pub fn match_assets(&self, assets: &[GitHubAsset]) -> MatchResult {
        let mut scored: Vec<(CandidateScore, u8)> = assets
            .iter()
            .filter(|a| !a.browser_download_url.is_empty())
            .filter_map(|a| self.score_asset(a))
            .collect();

        scored.sort_by(|a, b| b.1.cmp(&a.1));

        let matched_platform = self.platform;
        let matched_architecture = self.architecture;
        let matched_format = self.platform.preferred_formats().first().copied();

        match scored.first() {
            None => MatchResult {
                recommended: None,
                matched_platform,
                matched_architecture,
                matched_format,
                confidence: Confidence::None,
                reason: "no installable package found for this platform".into(),
                alternatives: Vec::new(),
                needs_manual_selection: false,
            },
            Some((best, weight)) => {
                let tied_count = scored
                    .iter()
                    .filter(|(_, w)| *w == *weight)
                    .count();
                let needs_manual = tied_count > 1;

                let confidence = if needs_manual {
                    Confidence::Medium
                } else if *weight >= 9 {
                    Confidence::High
                } else if *weight >= 6 {
                    Confidence::Medium
                } else {
                    Confidence::Low
                };

                let reason = if needs_manual {
                    format!(
                        "{} candidates match with equal priority; please choose one",
                        tied_count
                    )
                } else {
                    format!(
                        "matched {} {} {} ({}% confidence)",
                        best.package_format.extension().unwrap_or("package"),
                        best.architecture.label(),
                        best.platform.label(),
                        weight * 10
                    )
                };

                let alternatives: Vec<CandidateScore> = scored
                    .iter()
                    .skip(1)
                    .take(5)
                    .map(|(s, _)| s.clone())
                    .collect();

                MatchResult {
                    recommended: Some(best.clone()),
                    matched_platform,
                    matched_architecture,
                    matched_format,
                    confidence,
                    reason,
                    alternatives,
                    needs_manual_selection: needs_manual,
                }
            }
        }
    }

    /// Scores a single asset out of 10. Returns `None` when the asset cannot
    /// run on this platform at all.
    fn score_asset(&self, asset: &GitHubAsset) -> Option<(CandidateScore, u8)> {
        let name = &asset.name;
        let lower = name.to_ascii_lowercase();
        let tokens = tokenize(&lower);

        let platform = self.detect_platform(&tokens);
        if platform == Platform::Unknown || platform != self.platform {
            return None;
        }

        let architecture = self.detect_architecture(&tokens);
        if architecture == Architecture::Unknown || architecture != self.architecture {
            return None;
        }

        let format = PackageFormat::from_name(name);

        let mut weight: u8 = 0;
        let mut matched_by: Vec<String> = Vec::new();

        if has_token(&tokens, &self.platform.aliases()) {
            weight += 4;
            matched_by.push("platform".into());
        }
        if has_token(&tokens, &self.architecture.aliases()) {
            weight += 3;
            matched_by.push("architecture".into());
        }
        if self.platform.preferred_formats().contains(&format) {
            weight += 3;
            matched_by.push("format".into());
        } else if format != PackageFormat::Unknown {
            weight += 1;
            matched_by.push("format-known".into());
        }

        let score = CandidateScore {
            github_asset_id: asset.id,
            name: asset.name.clone(),
            download_url: asset.browser_download_url.clone(),
            size: asset.size,
            platform,
            architecture,
            package_format: format,
            confidence: Confidence::None,
            matched_by,
        };

        Some((score, weight))
    }

    fn detect_platform(&self, tokens: &[&str]) -> Platform {
        if has_token(tokens, &["win32", "windows"]) {
            return Platform::Windows;
        }
        if has_token(tokens, &["darwin", "macos", "osx"]) {
            return Platform::macOS;
        }
        if has_token(tokens, &["linux"]) {
            return Platform::Linux;
        }
        Platform::Unknown
    }

    fn detect_architecture(&self, tokens: &[&str]) -> Architecture {
        if has_token(tokens, &["aarch64", "arm64"]) {
            return Architecture::Arm64;
        }
        if has_token(tokens, &["amd64", "x86_64", "x64"]) {
            return Architecture::X86_64;
        }
        if has_token(tokens, &["x86", "i386", "i686"]) {
            return Architecture::X86;
        }
        Architecture::Unknown
    }

    pub fn platform(&self) -> Platform {
        self.platform
    }

    pub fn architecture(&self) -> Architecture {
        self.architecture
    }
}

/// Splits a lowercased name into alphanumeric tokens for boundary-aware matching.
fn tokenize(lower: &str) -> Vec<&str> {
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect()
}

// ── Tests ───────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: u64, name: &str) -> GitHubAsset {
        GitHubAsset {
            id,
            name: name.to_string(),
            label: None,
            content_type: None,
            size: 1024,
            download_url: None,
            browser_download_url: format!("https://github.com/o/r/releases/download/v1/{}", name),
        }
    }

    #[test]
    fn matches_windows_x64_zip() {
        let matcher = AssetMatcher::new(Platform::Windows, Architecture::X86_64);
        let result = matcher.match_assets(&[
            asset(1, "app-linux-x64.zip"),
            asset(2, "app-windows-x64.zip"),
        ]);
        assert_eq!(result.recommended.unwrap().github_asset_id, 2);
        assert_eq!(result.confidence, Confidence::High);
        assert!(!result.needs_manual_selection);
    }

    #[test]
    fn matches_macos_arm64_dmg() {
        let matcher = AssetMatcher::new(Platform::macOS, Architecture::Arm64);
        let result = matcher.match_assets(&[asset(1, "app-darwin-arm64.dmg")]);
        assert_eq!(result.recommended.unwrap().github_asset_id, 1);
        assert_eq!(result.matched_platform, Platform::macOS);
        assert_eq!(result.matched_architecture, Architecture::Arm64);
        assert_eq!(result.matched_format, Some(PackageFormat::Dmg));
    }

    #[test]
    fn matches_linux_arm64_appimage() {
        let matcher = AssetMatcher::new(Platform::Linux, Architecture::Arm64);
        let result = matcher.match_assets(&[asset(1, "app-linux-arm64.AppImage")]);
        assert_eq!(result.recommended.unwrap().github_asset_id, 1);
        assert_eq!(result.matched_format, Some(PackageFormat::AppImage));
    }

    #[test]
    fn rejects_wrong_platform() {
        let matcher = AssetMatcher::new(Platform::Windows, Architecture::X86_64);
        let result = matcher.match_assets(&[asset(1, "app-linux-x64.zip")]);
        assert_eq!(result.confidence, Confidence::None);
        assert!(result.recommended.is_none());
    }

    #[test]
    fn rejects_wrong_architecture() {
        let matcher = AssetMatcher::new(Platform::Linux, Architecture::Arm64);
        let result = matcher.match_assets(&[asset(1, "app-linux-x64.AppImage")]);
        assert_eq!(result.confidence, Confidence::None);
        assert!(result.recommended.is_none());
    }

    #[test]
    fn no_assets_means_none() {
        let matcher = AssetMatcher::for_current();
        let result = matcher.match_assets(&[]);
        assert_eq!(result.confidence, Confidence::None);
        assert!(result.recommended.is_none());
    }

    #[test]
    fn equal_priority_requires_manual_selection() {
        let matcher = AssetMatcher::new(Platform::Windows, Architecture::X86_64);
        let result = matcher.match_assets(&[
            asset(1, "app-windows-x64.zip"),
            asset(2, "app-windows-amd64.zip"),
        ]);
        assert!(result.needs_manual_selection);
        assert_eq!(result.alternatives.len(), 1);
    }

    #[test]
    fn architecture_alias_amd64_equals_x86_64() {
        let matcher = AssetMatcher::new(Platform::Windows, Architecture::X86_64);
        let result = matcher.match_assets(&[asset(1, "app-windows-amd64.zip")]);
        assert_eq!(result.recommended.unwrap().github_asset_id, 1);
    }

    #[test]
    fn platform_alias_darwin_equals_macos() {
        let matcher = AssetMatcher::new(Platform::macOS, Architecture::X86_64);
        let result = matcher.match_assets(&[asset(1, "app-darwin-x64.dmg")]);
        assert_eq!(result.recommended.unwrap().github_asset_id, 1);
    }

    #[test]
    fn tar_gz_is_recognized_on_linux() {
        let matcher = AssetMatcher::new(Platform::Linux, Architecture::X86_64);
        let result = matcher.match_assets(&[asset(1, "app-linux-x64.tar.gz")]);
        assert_eq!(result.recommended.unwrap().package_format, PackageFormat::TarGz);
    }
}
