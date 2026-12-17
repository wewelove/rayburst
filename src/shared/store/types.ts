/** @fileoverview Store domain types for the Rayburst Store feature. */

/** Repository metadata summary. */
export interface StoreRepoSummary {
  owner: string
  name: string
  description?: string
  language?: string
  stars: number
  forks: number
  license?: string
  tags?: string[]
  ratingSummary?: StoreRatingSummary
  updatedAt?: string
  /** Platforms the release supports (e.g. Windows, macOS, Linux, Android, iOS). */
  platforms?: string[]
  /** Whether the latest release is newly published. */
  isNew?: boolean
}

/** Persisted repository cache row (matches Rust `store_repos`). */
export interface StoreRepoRecord {
  id: number
  owner: string
  name: string
  description?: string | null
  language?: string | null
  stars: number
  forks: number
  license?: string | null
  tags?: string | null
  rating_summary?: string | null
}

/** A single release of a repository. */
export interface StoreRelease {
  tagName: string
  name?: string
  body?: string
  prerelease: boolean
  draft: boolean
  publishedAt?: string
  assets: StoreReleaseAsset[]
}

/** Persisted release cache row (matches Rust `store_releases`). */
export interface StoreReleaseRecord {
  repo_id: number
  tag: string
  name?: string | null
  body?: string | null
  prerelease: boolean
  published_at?: string | null
  assets?: string | null
}

/** A downloadable asset within a release. */
export interface StoreReleaseAsset {
  name: string
  size: number
  downloadUrl: string
  browserDownloadUrl: string
  contentType?: string
  sha256?: string
}

/** Acquired application record (desktop "install" equivalent). */
export interface StoreInstalledRecord {
  id: number
  owner: string
  name: string
  release_tag?: string | null
  asset_name?: string | null
  checksum_ok?: boolean | null
  acquired_at?: string | null
  source?: string | null
  /** Platforms the acquired app supports (e.g. Windows, macOS, Linux, Android, iOS). */
  platforms?: string[]
}

/** Rating summary aggregated across users. */
export interface StoreRatingSummary {
  average: number
  count: number
  distribution?: Record<number, number>
}

/** Signed-in user session (token itself stays in native storage). */
export interface StoreUserSession {
  login: string
  avatarUrl?: string
  tokenId: string
  expiresAt?: number
  signInMethod: 'oauth' | 'pat' | 'device'
}

/** Per-forge access token descriptor. */
export interface StoreHostToken {
  host: string
  displayName?: string
  createdAtEpochMillis?: number
}

/** Download mirror source descriptor. */
export interface StoreMirrorInfo {
  name: string
  baseUrl: string
  enabled: boolean
  testMs?: number
}

/** API error categories surfaced to the store UI. */
export type StoreApiErrorKind = 'rate-limit' | 'auth-invalid' | 'unreachable' | 'repo-not-found' | 'unknown'

/** Structured error thrown by store API clients. */
export interface StoreApiError extends Error {
  kind: StoreApiErrorKind
  status?: number
  retryable: boolean
}
