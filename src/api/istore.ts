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
  ListReleasesParams,
  ReleaseDTO,
  ReleaseListDTO,
  RepositoryDTO,
  RepositorySearchDTO,
  SearchRepositoriesParams,
} from '@shared/types'

const TARGET = 'iStore'

/** Search GitHub repositories; `inLibrary` is populated server-side. */
export async function searchRepositories(
  params: SearchRepositoriesParams,
): Promise<CommandPayload<RepositorySearchDTO>> {
  return invoke<CommandPayload<RepositorySearchDTO>>('istore_search_repositories', {
    q: params.q,
    page: params.page,
    perPage: params.perPage,
    etag: params.etag ?? null,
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
    page: params.page,
    perPage: params.perPage,
    etag: params.etag ?? null,
  })
}

/** Get a single release by tag, with its full asset list. */
export async function getRelease(owner: string, repo: string, tag: string): Promise<CommandPayload<ReleaseDTO>> {
  return invoke<CommandPayload<ReleaseDTO>>('istore_get_release', { owner, repo, tag })
}

/** Register (idempotent upsert) a GitHub repo in the local library. */
export async function addApp(input: AddAppInput): Promise<CommandPayload<AppDTO>> {
  return invoke<CommandPayload<AppDTO>>('istore_add_app', {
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
}

export default api

/** Log an iStore API error with the target prefix for filtering. */
export function logIstoreError(operation: string, error: unknown): void {
  logger.error(TARGET, `${operation}: ${error}`)
}
