/** @fileoverview Rayburst AppHub shared TypeScript types.
 *
 * Mirrors the Rust `services/apphub/models.rs` DTOs so the frontend and
 * backend stay in sync. All timestamps are ISO-8601 strings from Rust.
 */

/** GitHub repository search result entry. */
export interface GitHubRepository {
  id: number
  owner: GitHubOwner
  name: string
  full_name: string
  description: string | null
  homepage: string | null
  license: GitHubLicense | null
  default_branch: string
  stargazers_count: number
  forks_count: number
  html_url: string
  updated_at: string | null
  has_releases: boolean | null
}

export interface GitHubOwner {
  login: string
  html_url: string
}

export interface GitHubLicense {
  key: string | null
  name: string | null
  spdx_id: string | null
}

/** GitHub Release. */
export interface GitHubRelease {
  id: number
  tag_name: string
  name: string | null
  body: string | null
  published_at: string | null
  is_prerelease: boolean
  is_draft: boolean
  html_url: string
  assets: GitHubAsset[]
  tarball_url: string | null
  zipball_url: string | null
}

/** GitHub Release asset. */
export interface GitHubAsset {
  id: number
  name: string
  browser_download_url: string
  content_type: string | null
  size: number
  download_count: number | null
  updated_at: string | null
}

// ── AppHub persistence models (mirror Rust models.rs) ─────────────────

export interface AppHubApp {
  id: number
  github_repo_id: number
  owner: string
  repo: string
  name: string
  description: string | null
  homepage: string | null
  license: string | null
  default_branch: string
  stars: number
  forks: number
  language: string | null
  is_favorite: boolean
  created_at: string | null
  updated_at: string | null
  avatar_url: string | null
}

export interface AppHubRelease {
  id: number
  app_id: number
  tag_name: string
  version: string | null
  release_name: string | null
  release_url: string | null
  published_at: string | null
  is_prerelease: boolean
  is_draft: boolean
  body: string | null
  etag: string | null
  fetched_at: string | null
}

export interface AppHubAsset {
  id: number
  release_id: number
  github_asset_id: number
  name: string
  download_url: string
  content_type: string | null
  size: number
  platform: string | null
  architecture: string | null
  package_format: string | null
  checksum_algorithm: string | null
  checksum_value: string | null
  match_confidence: string | null
  downloaded_at: string | null
}

export type DownloadStatus = 'pending' | 'downloading' | 'paused' | 'verifying' | 'completed' | 'failed' | 'cancelled'

export interface AppHubDownload {
  id: string
  app_id: number
  release_id: number | null
  asset_id: number | null
  aria2_gid: string | null
  file_path: string | null
  status: DownloadStatus
  downloaded_bytes: number
  total_bytes: number
  error_message: string | null
  created_at: string | null
  updated_at: string | null
  completed_at: string | null
}

export type InstallType = 'PortableZip' | 'PortableAppImage' | 'Dmg' | 'Msi' | 'Pkg' | 'Deb' | 'Rpm' | 'Exe' | 'Unknown'

export interface AppHubInstalledApp {
  id: number
  app_id: number
  installed_version: string | null
  install_type: InstallType
  install_path: string
  data_path: string | null
  uninstall_strategy: string | null
  source_download_id: string | null
  is_managed: boolean
  installed_at: string | null
  updated_at: string | null
}

export type OperationType = 'Add' | 'Download' | 'Verify' | 'Install' | 'Update' | 'Uninstall'

export type OperationStatus = 'Pending' | 'Running' | 'Completed' | 'Failed' | 'Cancelled' | 'RollingBack'

export interface AppHubOperation {
  id: string
  app_id: number
  operation_type: OperationType
  status: OperationStatus
  current_step: string | null
  progress: number
  error_code: string | null
  error_message: string | null
  recovery_data: string | null
  created_at: string | null
  updated_at: string | null
  completed_at: string | null
}

// ── AssetMatcher result ─────────────────────────────────────────────

export type TargetPlatform = 'Windows' | 'MacOS' | 'Linux' | 'Unknown'
export type TargetArchitecture = 'X64' | 'Arm64' | 'X86' | 'Universal' | 'Unknown'
export type PackageFormat = 'Zip' | 'AppImage' | 'Dmg' | 'Msi' | 'Pkg' | 'Deb' | 'Rpm' | 'Exe' | 'TarGz' | 'Unknown'
export type MatchConfidence = 'High' | 'Medium' | 'Low' | 'None'

export interface AssetMatchResult {
  recommended: AppHubAsset | null
  platform: TargetPlatform
  architecture: TargetArchitecture
  package_format: PackageFormat
  confidence: MatchConfidence
  reason: string
  candidates: AppHubAsset[]
  needs_manual_selection: boolean
}

// ── Library item (composite for the UI) ─────────────────────────────

export type LibraryStatus = 'not_installed' | 'installed' | 'updatable' | 'unknown_version' | 'install_failed'

export interface LibraryItem {
  app: AppHubApp
  latest_release: AppHubRelease | null
  library_status: LibraryStatus
  installed_version: string | null
}

// ── Tauri command I/O ───────────────────────────────────────────────

export interface SearchRepositoriesInput {
  query: string
  page?: number
  per_page?: number
  sort?: string
  order?: string
  license?: string
  language?: string
  etag?: string | null
}

export interface SearchRepositoriesOutput {
  items: AppHubApp[]
  total_count: number
  incomplete_results: boolean
  page: number
  per_page: number
  etag: string | null
  not_modified: boolean
}

export interface GetReleasesInput {
  owner: string
  repo: string
  etag?: string | null
}

export interface GetReleasesOutput {
  releases: AppHubRelease[]
  etag: string | null
  not_modified: boolean
}

export interface GetReleaseAssetsInput {
  release_id: number
  etag?: string | null
}

export interface GetReleaseAssetsOutput {
  assets: AppHubAsset[]
  etag: string | null
  not_modified: boolean
}

export interface AddAppInput {
  github_repo_id: number
  owner: string
  repo: string
  name: string
  description?: string | null
  homepage?: string | null
  license?: string
  default_branch?: string | null
  stars?: number | null
  forks?: number | null
}

export interface ListLibraryInput {
  filter?: 'all' | 'installed' | 'updatable' | 'favorite' | null
}

export interface ToggleFavoriteInput {
  app_id: number
  favorite: boolean
}

export interface MatchAssetsInput {
  platform?: string | null
  architecture?: string | null
  assets: AppHubAsset[]
}

export interface StartDownloadInput {
  app_id: number
  release_id: number | null
  asset_id: number | null
  url: string
  file_name: string
  save_dir?: string | null
}

export interface DownloadIdInput {
  download_id: string
}

export interface ResumeDownloadInput {
  download_id: string
  url: string
  file_name: string
  save_dir?: string | null
}

// ── Install / Uninstall ───────────────────────────────────────────────

export interface StartInstallInput {
  app_id: number
  download_id: string
  version?: string | null
}

export interface InstallResultOutput {
  install_path: string
  installed_version: string
  installed_files: string[]
  is_fresh_install: boolean
  install_type: string
}

export interface UninstallInput {
  app_id: number
}

export interface UninstallResultOutput {
  removed_files: string[]
  removed_dirs: string[]
  user_data_preserved: boolean
}

// ── Update check ───────────────────────────────────────────────

export interface CheckUpdateInput {
  app_id: number
}

export interface CheckUpdateOutput {
  has_update: boolean
  current_version: string | null
  latest_version: string | null
  latest_release: AppHubRelease | null
  update_available: boolean
}

// ── Update operation ───────────────────────────────────────────

export interface UpdateAppInput {
  app_id: number
  download_id: string
  version?: string | null
}

export interface UpdateAppOutput {
  install_path: string
  installed_version: string
  is_fresh_install: boolean
}

// ── 批量更新 ─────────────────────────────────────────────
export interface UpdateAllInput {}
export interface AppHubUpdateResult {
  app_id: number
  app_name: string
  current_version: string
  latest_version: string
  update_available: boolean
  download_started: boolean
}
export interface UpdateAllOutput {
  total_checked: number
  updates_found: number
  updates_started: number
  results: AppHubUpdateResult[]
}

// ── Verification (mirrors Rust VerificationResult) ──────────────────

export type HashVerdict = 'Matched' | 'Mismatch' | 'NotProvided' | 'CalculatedOnly'
export type SignatureVerdict = 'Verified' | 'Unsupported' | 'Invalid'

export interface VerificationResult {
  hash: HashVerdict
  signature: SignatureVerdict
  sha256: string | null
  expected_sha256: string | null
  size: number
  size_matched: boolean
}
