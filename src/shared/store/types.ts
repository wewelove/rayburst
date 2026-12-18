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

/** GitHub user profile (from /users/{username} or /user). */
export interface StoreUserProfile {
  id: number
  login: string
  name?: string | null
  avatarUrl: string
  htmlUrl: string
  bio?: string | null
  company?: string | null
  location?: string | null
  email?: string | null
  publicRepos?: number
  followers?: number
  following?: number
  createdAt?: string | null
  updatedAt?: string | null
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

/** Komi backend repository response (camelCase, Kotlinx Serialization). */
export interface StoreBackendRepoOwner {
  login: string
  avatarUrl?: string | null
}

/** Komi backend license descriptor. */
export interface StoreBackendRepoLicense {
  spdxId?: string | null
  name?: string | null
}

/** Komi backend platform release. */
export interface StoreBackendPlatformRelease {
  tag: string
  publishedAt?: string | null
}

/** Komi backend rating summary. */
export interface StoreBackendRepoRating {
  average?: number | null
  count: number
}

/** Komi backend repository response. */
export interface StoreBackendRepoResponse {
  id: number
  name: string
  fullName: string
  owner: StoreBackendRepoOwner
  description?: string | null
  defaultBranch?: string | null
  htmlUrl: string
  stargazersCount: number
  forksCount: number
  openIssuesCount?: number
  licenseSpdxId?: string | null
  licenseName?: string | null
  license?: StoreBackendRepoLicense | null
  language?: string | null
  topics: string[]
  topicCodes: string[]
  releasesUrl?: string | null
  updatedAt?: string | null
  createdAt?: string | null
  pushedAt?: string | null
  latestReleaseDate?: string | null
  latestReleaseTag?: string | null
  releaseRecency?: number | null
  releaseRecencyText?: string | null
  downloadCount?: number
  dailyStars?: number | null
  trendingScore?: number | null
  popularityScore?: number | null
  hasInstallersAndroid?: boolean
  hasInstallersWindows?: boolean
  hasInstallersMacos?: boolean
  hasInstallersLinux?: boolean
  platformReleases?: Record<string, StoreBackendPlatformRelease> | null
  sourceHost?: string | null
  availableOn: string[]
  rating?: StoreBackendRepoRating | null
}

/** Komi backend search response. */
export interface StoreBackendSearchResponse {
  items: StoreBackendRepoResponse[]
  totalHits: number
  processingTimeMs: number
  source: string
  passthroughAttempted: boolean
}

/** Komi backend feed response. */
export interface StoreBackendFeedResponse {
  items: StoreBackendRepoResponse[]
  page: number
  hasMore: boolean
  generatedAt: string
  rotation: string
}

/** Komi backend explore response. */
export interface StoreBackendExploreResponse {
  items: StoreBackendRepoResponse[]
  page: number
  hasMore: boolean
}

/** Komi backend review author. */
export interface StoreBackendReviewAuthor {
  id: number
  login: string
  avatarUrl?: string | null
}

/** Komi backend review reply. */
export interface StoreBackendReviewReply {
  author: StoreBackendReviewAuthor
  text: string
  createdAt?: string | null
  updatedAt?: string | null
}

/** Komi backend review DTO. */
export interface StoreBackendReviewDto {
  id: string
  rating: number
  text?: string | null
  version?: string | null
  platform?: string | null
  appLabel?: string | null
  author: StoreBackendReviewAuthor
  createdAt?: string | null
  updatedAt?: string | null
  edited: boolean
  score: number
  hidden: boolean
  reply?: StoreBackendReviewReply | null
}

/** Komi backend rating summary (reviews list). */
export interface StoreBackendRatingSummary {
  average?: number | null
  count: number
  histogram: Record<string, number>
}

/** Komi backend review list response. */
export interface StoreBackendReviewListResponse {
  summary: StoreBackendRatingSummary
  reviews: StoreBackendReviewDto[]
  page: number
  hasMore: boolean
}

/** Komi backend my-review response. */
export interface StoreBackendMyReviewResponse {
  review?: StoreBackendReviewDto | null
  votes: Record<string, number>
  canReview: boolean
  cannotReviewReason?: string | null
  canReply: boolean
  isModerator: boolean
}

/** Komi backend review summaries response (batch). */
export interface StoreBackendReviewSummariesResponse {
  summaries: Record<string, { average?: number | null; count: number }>
}

/** Komi backend moderation queue item. */
export interface StoreBackendModerationRepoDto {
  host?: string | null
  owner: string
  name: string
}

/** Komi backend moderation report detail. */
export interface StoreBackendModerationReportDto {
  reason?: string | null
  note?: string | null
  createdAt?: string | null
}

/** Komi backend moderation queue item. */
export interface StoreBackendModerationQueueItem {
  review: StoreBackendReviewDto
  repo: StoreBackendModerationRepoDto
  reportCount: number
  reports: StoreBackendModerationReportDto[]
  lastReportedAt?: string | null
  hidden: boolean
  hiddenReason?: string | null
}

/** Komi backend moderation queue response. */
export interface StoreBackendModerationQueueResponse {
  items: StoreBackendModerationQueueItem[]
  page: number
  hasMore: boolean
}

/** Komi backend external match candidate. */
export interface StoreBackendMatchCandidate {
  owner: string
  repo: string
  confidence: number
  source: string
  stars?: number | null
  description?: string | null
}

/** Komi backend external match entry. */
export interface StoreBackendMatchEntry {
  packageName: string
  candidates: StoreBackendMatchCandidate[]
}

/** Komi backend external match request item. */
export interface StoreBackendExternalMatchRequestItem {
  packageName: string
  appLabel: string
  signingFingerprint?: string | null
  installerKind?: string | null
  manifestHint?: { owner: string; repo: string } | null
}

/** Komi backend external match request. */
export interface StoreBackendExternalMatchRequest {
  platform: string
  candidates: StoreBackendExternalMatchRequestItem[]
}

/** Komi backend external match response. */
export interface StoreBackendExternalMatchResponse {
  matches: StoreBackendMatchEntry[]
}

/** Komi backend signing seed row. */
export interface StoreBackendSigningSeedRow {
  fingerprint: string
  owner: string
  repo: string
  observedAt: number
}

/** Komi backend signing seeds response. */
export interface StoreBackendSigningSeedsResponse {
  rows: StoreBackendSigningSeedRow[]
  nextCursor?: string | null
}

/** Komi backend mirror entry. */
export interface StoreBackendMirrorEntry {
  id: string
  name: string
  urlTemplate?: string | null
  type: string
  status: string
  latencyMs?: number | null
  lastCheckedAt?: string | null
  trafficKinds?: string[] | null
}

/** Komi backend mirrors list response. */
export interface StoreBackendMirrorListResponse {
  mirrors: StoreBackendMirrorEntry[]
  generatedAt: string
}

/** Komi backend announcement locale content. */
export interface StoreBackendAnnouncementLocale {
  [key: string]: unknown
}

/** Komi backend announcement DTO. */
export interface StoreBackendAnnouncementDto {
  id: string
  publishedAt: string
  expiresAt?: string | null
  severity: string
  category: string
  title: string
  body: string
  ctaUrl?: string | null
  ctaLabel?: string | null
  dismissable: boolean
  requiresAcknowledgment: boolean
  minVersionCode?: number | null
  maxVersionCode?: number | null
  platforms?: string[] | null
  installerTypes?: string[] | null
  iconHint?: string | null
  i18n: Record<string, StoreBackendAnnouncementLocale>
}

/** Komi backend announcements response. */
export interface StoreBackendAnnouncementsResponse {
  version: number
  fetchedAt?: string | null
  items: StoreBackendAnnouncementDto[]
}

/** Komi backend OAuth state request. */
export interface StoreBackendOAuthStateRequest {
  state: string
  codeChallenge: string
}

/** Komi backend OAuth exchange request. */
export interface StoreBackendOAuthExchangeRequest {
  code: string
  state: string
  codeVerifier: string
}

/** Komi backend OAuth exchange response. */
export interface StoreBackendOAuthExchangeResponse {
  handoffId: string
}

/** Komi backend OAuth handoff response. */
export interface StoreBackendOAuthHandoffResponse {
  accessToken: string
}

/** Komi backend health response. */
export interface StoreBackendHealthResponse {
  status: string
  version?: string | null
  checks?: Record<string, string> | null
}

/** Komi backend error body. */
export interface StoreBackendErrorBody {
  error: string
  message?: string | null
}
