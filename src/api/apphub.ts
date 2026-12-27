/** @fileoverview AppHub API — invoke() transport layer.
 *
 * All AppHub calls go through Tauri invoke() to the Rust backend. The
 * backend owns GitHub API access (reqwest), the SQLite AppHub tables, and
 * the Aria2 download correlation for AppHub assets.
 */
import { invoke } from '@tauri-apps/api/core'
import type {
  SearchRepositoriesInput,
  SearchRepositoriesOutput,
  GetReleasesInput,
  GetReleasesOutput,
  GetReleaseAssetsInput,
  GetReleaseAssetsOutput,
  AddAppInput,
  ListLibraryInput,
  LibraryItem,
  ToggleFavoriteInput,
  MatchAssetsInput,
  StartDownloadInput,
  DownloadIdInput,
  ResumeDownloadInput,
  AppHubApp,
  StartInstallInput,
  InstallResultOutput,
  UninstallInput,
  UninstallResultOutput,
  AppHubDownload,
  AssetMatchResult,
  VerificationResult,
  CheckUpdateInput,
  CheckUpdateOutput,
  UpdateAppInput,
  UpdateAppOutput,
  UpdateAllInput,
  UpdateAllOutput,
} from '@shared/apphub/types'

/** Search GitHub open-source repositories (ETag-cached, paginated). */
export async function searchRepositories(input: SearchRepositoriesInput): Promise<SearchRepositoriesOutput> {
  return invoke<SearchRepositoriesOutput>('apphub_search_repositories', { input })
}

/** Get a GitHub repository's details. */
export async function getRepository(owner: string, repo: string): Promise<AppHubApp> {
  return invoke<AppHubApp>('apphub_get_repository', { owner, repo })
}

/** List a GitHub repository's releases (ETag-cached). */
export async function getReleases(input: GetReleasesInput): Promise<GetReleasesOutput> {
  return invoke<GetReleasesOutput>('apphub_get_releases', { input })
}

/** Get the assets of a GitHub release. */
export async function getReleaseAssets(input: GetReleaseAssetsInput): Promise<GetReleaseAssetsOutput> {
  return invoke<GetReleaseAssetsOutput>('apphub_get_release_assets', { input })
}

/** Add a GitHub repository to the local AppHub library (idempotent). */
export async function addApp(input: AddAppInput): Promise<AppHubApp> {
  return invoke<AppHubApp>('apphub_add_app', { input })
}

/** Remove an app from the local AppHub library. */
export async function removeApp(appId: number): Promise<void> {
  return invoke<void>('apphub_remove_app', { app_id: appId })
}

/** Toggle favorite state of a library app. */
export async function toggleFavorite(input: ToggleFavoriteInput): Promise<void> {
  return invoke<void>('apphub_toggle_favorite', { input })
}

/** List the local AppHub library. */
export async function listLibrary(input?: ListLibraryInput): Promise<LibraryItem[]> {
  return invoke<LibraryItem[]>('apphub_list_library', { input: input ?? {} })
}

/** Match release assets to the current platform/architecture. */
export async function matchAssets(input: MatchAssetsInput): Promise<AssetMatchResult> {
  return invoke<AssetMatchResult>('apphub_match_assets', { input })
}

/** Start an AppHub download (intent → Aria2 → GID correlation). */
export async function startDownload(input: StartDownloadInput): Promise<AppHubDownload> {
  return invoke<AppHubDownload>('apphub_start_download', { input })
}

/** Cancel an AppHub download. */
export async function cancelDownload(input: DownloadIdInput): Promise<void> {
  return invoke<void>('apphub_cancel_download', { input })
}

/** Pause an AppHub download. */
export async function pauseDownload(input: DownloadIdInput): Promise<void> {
  return invoke<void>('apphub_pause_download', { input })
}

/** Resume an AppHub download. */
export async function resumeDownload(input: ResumeDownloadInput): Promise<AppHubDownload> {
  return invoke<AppHubDownload>('apphub_resume_download', { input })
}

/** List downloads for an app. */
export async function getDownloads(appId: number): Promise<AppHubDownload[]> {
  return invoke<AppHubDownload[]>('apphub_get_downloads', { app_id: appId })
}

/** Install a downloaded app. */
export async function installApp(input: StartInstallInput): Promise<InstallResultOutput> {
  return invoke<InstallResultOutput>('apphub_install', { input })
}

/** Uninstall an installed app. */
export async function uninstallApp(input: UninstallInput): Promise<UninstallResultOutput> {
  return invoke<UninstallResultOutput>('apphub_uninstall', { input })
}

/** Check if an update is available for an app. */
export async function checkUpdates(input: CheckUpdateInput): Promise<CheckUpdateOutput> {
  return invoke<CheckUpdateOutput>('apphub_check_updates', { input })
}

/** Update an app to a new version. */
export async function updateApp(input: UpdateAppInput): Promise<UpdateAppOutput> {
  return invoke<UpdateAppOutput>('apphub_update', { input })
}

/** 批量更新所有可更新的应用。 */
export async function updateAllApps(input: UpdateAllInput): Promise<UpdateAllOutput> {
  return invoke<UpdateAllOutput>('apphub_update_all', { input })
}

const api = {
  searchRepositories,
  getRepository,
  getReleases,
  getReleaseAssets,
  addApp,
  removeApp,
  toggleFavorite,
  listLibrary,
  matchAssets,
  startDownload,
  cancelDownload,
  pauseDownload,
  resumeDownload,
  getDownloads,
  installApp,
  uninstallApp,
}

export default api

export type { VerificationResult }
