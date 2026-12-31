/** @fileoverview iStore API — GitHub app discovery and local library via Tauri invoke.
 *
 * All calls route to Rust commands (`commands/istore.rs`) which talk to GitHub
 * REST server-side (the WebView is CSP-blocked from api.github.com) and own the
 * iStore SQLite tables. Wire payloads are camelCase, matching the Rust DTOs'
 * `#[serde(rename_all = "camelCase")]`.
 */
import { invoke } from '@tauri-apps/api/core'
import { logger } from '@shared/logger'
import type {
  AddAppInput,
  AppDTO,
  CommandPayload,
  DownloadDTO,
  ListReleasesParams,
  ReleaseDTO,
  ReleaseListDTO,
  RepositoryDTO,
  RepositorySearchDTO,
  SearchRepositoriesParams,
  StartDownloadInput,
  StartDownloadOutput,
  VerifyDownloadParams,
  VerifyDownloadOutput,
  CheckUpdateParams,
  CheckUpdateOutput,
  UpdateAppInput,
  UpdateAppOutput,
  UninstallAppInput,
  UninstallAppOutput,
  IStoreSettings,
  MatchAssetsOutput,
  MatchAssetsParams,
  OperationDTO,
} from '@shared/types'

const TARGET = 'iStore'

/** Search GitHub repositories; `inLibrary` is populated server-side. */
export async function searchRepositories(
  params: SearchRepositoriesParams,
): Promise<CommandPayload<RepositorySearchDTO>> {
  return invoke<CommandPayload<RepositorySearchDTO>>('istore_search_repositories', {
    params: {
      q: params.q,
      page: params.page,
      perPage: params.perPage,
      etag: params.etag ?? null,
    },
  })
}

/** Get a single repository's metadata plus in-library status. */
export async function getRepository(owner: string, repo: string): Promise<CommandPayload<RepositoryDTO>> {
  return invoke<CommandPayload<RepositoryDTO>>('istore_get_repository', { owner, repo })
}

/** List a repository's GitHub releases (conditional via ETag). */
export async function listReleases(
  owner: string,
  repo: string,
  params: ListReleasesParams,
): Promise<CommandPayload<ReleaseListDTO>> {
  return invoke<CommandPayload<ReleaseListDTO>>('istore_list_releases', {
    owner,
    repo,
    params: {
      page: params.page,
      perPage: params.perPage,
      etag: params.etag ?? null,
    },
  })
}

/** Get a single release by tag, with its full asset list. */
export async function getRelease(owner: string, repo: string, tag: string): Promise<CommandPayload<ReleaseDTO>> {
  return invoke<CommandPayload<ReleaseDTO>>('istore_get_release', { owner, repo, tag })
}

/** Register (idempotent upsert) a GitHub repo in the local library. */
export async function addApp(input: AddAppInput): Promise<CommandPayload<AppDTO>> {
  return invoke<CommandPayload<AppDTO>>('istore_add_app', {
    input: {
      githubRepoId: input.githubRepoId,
      owner: input.owner,
      repo: input.repo,
      name: input.name,
      description: input.description ?? null,
      homepage: input.homepage ?? null,
      license: input.license ?? null,
      defaultBranch: input.defaultBranch ?? null,
      stars: input.stars,
      forks: input.forks,
    },
  })
}

/** Remove an app from the local library (cascades release/asset snapshots). */
export async function removeApp(id: number): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_remove_app', { id })
}

/** List the local library, favorites first. */
export async function listLibrary(): Promise<CommandPayload<AppDTO[]>> {
  return invoke<CommandPayload<AppDTO[]>>('istore_list_library')
}

/** Toggle favorite on a library app; returns the next value. */
export async function toggleFavorite(id: number): Promise<CommandPayload<boolean>> {
  return invoke<CommandPayload<boolean>>('istore_toggle_favorite', { id })
}

/** Save a GitHub access token (stored under origin https://api.github.com). */
export async function setGitHubToken(token: string): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_github_token_set', { token })
}

/** Returns '****' when a token is configured, null otherwise (never plaintext). */
export async function getGitHubToken(): Promise<CommandPayload<string | null>> {
  return invoke<CommandPayload<string | null>>('istore_github_token_get')
}

/** Abort an in-flight GitHub request by its request id. */
export async function abortRequest(requestId: number): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_abort_request', { requestId })
}

const api = {
  searchRepositories,
  getRepository,
  listReleases,
  getRelease,
  addApp,
  removeApp,
  listLibrary,
  toggleFavorite,
  setGitHubToken,
  getGitHubToken,
  abortRequest,
  startDownload,
  cancelDownload,
  pauseDownload,
  resumeDownload,
  removeDownload,
  listDownloads,
  getDownload,
  verifyDownload,
  checkUpdates,
  updateApp,
  uninstallApp,
  getSettings,
  setSettings,
  matchAssets,
  getOperationHistory,
}

export default api

/** Log an iStore API error with the target prefix for filtering. */
export function logIstoreError(operation: string, error: unknown): void {
  logger.error(TARGET, `${operation}: ${error}`)
}

/** Start an iStore download via Aria2 with explicit media: "file". */
export async function startDownload(input: StartDownloadInput): Promise<CommandPayload<StartDownloadOutput>> {
  return invoke<CommandPayload<StartDownloadOutput>>('istore_start_download', {
    input: {
      downloadUrl: input.downloadUrl,
      fileName: input.fileName,
      appId: input.appId,
      releaseId: input.releaseId,
      assetId: input.assetId,
    },
  })
}

/** Cancel an iStore download (removes the aria2 task without deleting user files). */
export async function cancelDownload(id: string): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_cancel_download', { id })
}

/** Pause an iStore download, keeping partial files. */
export async function pauseDownload(id: string): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_pause_download', { id })
}

/** Resume a paused iStore download. */
export async function resumeDownload(id: string): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_resume_download', { id })
}

/** Remove an iStore download record. */
export async function removeDownload(id: string): Promise<CommandPayload<void>> {
  return invoke<CommandPayload<void>>('istore_remove_download', { id })
}

/** List all iStore download records. */
export async function listDownloads(): Promise<CommandPayload<DownloadDTO[]>> {
  return invoke<CommandPayload<DownloadDTO[]>>('istore_list_downloads')
}

/** Get a single iStore download record. */
export async function getDownload(id: string): Promise<CommandPayload<DownloadDTO>> {
  return invoke<CommandPayload<DownloadDTO>>('istore_get_download', { id })
}

/** Verify a downloaded file SHA256 checksum. */
export async function verifyDownload(params: VerifyDownloadParams): Promise<CommandPayload<VerifyDownloadOutput>> {
  return invoke<CommandPayload<VerifyDownloadOutput>>('istore_verify_download', {
    params: {
      id: params.id,
      expectedSha256: params.expectedSha256,
    },
  })
}

/** Check whether a library app has a newer release available. */
export async function checkUpdates(params: CheckUpdateParams): Promise<CommandPayload<CheckUpdateOutput>> {
  return invoke<CommandPayload<CheckUpdateOutput>>('istore_check_updates', {
    params: { appId: params.appId },
  })
}

/** Update an installed app to the latest release. */
export async function updateApp(input: UpdateAppInput): Promise<CommandPayload<UpdateAppOutput>> {
  return invoke<CommandPayload<UpdateAppOutput>>('istore_update', {
    input: {
      appId: input.appId,
      installPath: input.installPath,
    },
  })
}

/** Uninstall an app, optionally keeping user data. */
export async function uninstallApp(input: UninstallAppInput): Promise<CommandPayload<UninstallAppOutput>> {
  return invoke<CommandPayload<UninstallAppOutput>>('istore_uninstall', {
    input: {
      appId: input.appId,
      keepData: input.keepData,
    },
  })
}

/** Read persisted iStore settings (download/install dirs and preferred format). */
export async function getSettings(): Promise<CommandPayload<IStoreSettings>> {
  return invoke<CommandPayload<IStoreSettings>>('istore_get_settings')
}

/** Persist iStore settings through the native config store. */
export async function setSettings(settings: IStoreSettings): Promise<CommandPayload<IStoreSettings>> {
  return invoke<CommandPayload<IStoreSettings>>('istore_set_settings', {
    settings,
  })
}

/** Read install/update/uninstall operation history for an app. */
export async function getOperationHistory(appId: number): Promise<CommandPayload<OperationDTO[]>> {
  return invoke<CommandPayload<OperationDTO[]>>('istore_get_operation_history', { appId })
}

/** Match release assets against the current OS and CPU architecture. */
export async function matchAssets(params: MatchAssetsParams): Promise<CommandPayload<MatchAssetsOutput>> {
  return invoke<CommandPayload<MatchAssetsOutput>>('istore_match_assets', {
    params: {
      owner: params.owner,
      repo: params.repo,
      tag: params.tag,
    },
  })
}
