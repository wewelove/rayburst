/** @fileoverview Komi backend REST API client for the Rayburst Store feature.
 *
 * Covers KOMIAPI.md Chapter 7: Komi backend REST API (`https://api.github-store.org/v1`).
 * All endpoints are documented from the `komi-store-backend` Kotlin/Ktor source.
 *
 * Notes:
 * - The backend is optional: callers must catch `StoreBackendError` and degrade gracefully.
 * - Write/personalized endpoints require `X-GitHub-Token` (backendToken), which callers supply
 *   from the signed-in session held in native storage.
 * - Moderation endpoints accept either `X-Admin-Token` or `X-GitHub-Token` on a moderator.
 * - Endpoints are gated behind `REVIEWS_ENABLED` on the backend and return 404 when disabled.
 */

import { backendFetch, type StoreBackendError, type StoreBackendFetchOptions } from './backend'
import type {
  StoreBackendAnnouncementsResponse,
  StoreBackendExploreResponse,
  StoreBackendExternalMatchRequest,
  StoreBackendExternalMatchResponse,
  StoreBackendFeedResponse,
  StoreBackendHealthResponse,
  StoreBackendMirrorListResponse,
  StoreBackendModerationQueueResponse,
  StoreBackendMyReviewResponse,
  StoreBackendRepoResponse,
  StoreBackendReviewDto,
  StoreBackendReviewListResponse,
  StoreBackendReviewSummariesResponse,
  StoreBackendSearchResponse,
  StoreBackendSigningSeedsResponse,
} from '@shared/store/types'

/** Options shared by read calls that may forward a GitHub token. */
interface ReadOptions {
  /** GitHub token forwarded as `X-GitHub-Token` when the client holds one. */
  backendToken?: string
}

/** Komi backend client. All methods throw `StoreBackendError` on failure. */
export function createKomiBackendClient(options: { backendToken?: string } = {}) {
  const defaultBackendToken = options.backendToken

  function withToken(opts: ReadOptions): StoreBackendFetchOptions {
    return { backendToken: opts.backendToken ?? defaultBackendToken }
  }

  // ── 7.1 分类与话题浏览 ──────────────────────────────────────────

  /** 7.1.1 按分类和平台浏览仓库。category: trending/new-releases/most-popular. */
  async function categories(
    category: string,
    platform: string,
    opts: ReadOptions = {},
  ): Promise<StoreBackendRepoResponse[]> {
    return backendFetch<StoreBackendRepoResponse[]>(
      `/categories/${encodeURIComponent(category)}/${encodeURIComponent(platform)}`,
      withToken(opts),
    )
  }

  /** 7.1.2 按话题和平台浏览仓库。bucket: privacy/media/productivity/networking/dev-tools. */
  async function topics(bucket: string, platform: string, opts: ReadOptions = {}): Promise<StoreBackendRepoResponse[]> {
    return backendFetch<StoreBackendRepoResponse[]>(
      `/topics/${encodeURIComponent(bucket)}/${encodeURIComponent(platform)}`,
      withToken(opts),
    )
  }

  // ── 7.2 发现与搜索 ──────────────────────────────────────────────

  interface FeedParams {
    platform?: 'android' | 'windows' | 'macos' | 'linux'
    page?: number
    limit?: number
  }

  /** 7.2.1 动态 Feed。 */
  async function feed(params: FeedParams = {}, opts: ReadOptions = {}): Promise<StoreBackendFeedResponse> {
    const searchParams = new URLSearchParams()
    if (params.platform) searchParams.set('platform', params.platform)
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    if (params.limit !== undefined) searchParams.set('limit', String(params.limit))
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<StoreBackendFeedResponse>(`/feed${qs}`, withToken(opts))
  }

  interface SearchParams {
    q?: string
    sort?: 'relevance' | 'stars' | 'recent' | 'releases' | 'updated'
    order?: 'asc' | 'desc'
    platform?: 'android' | 'windows' | 'macos' | 'linux'
    limit?: number
    offset?: number
    source?: string
  }

  /** 7.2.2 综合搜索。sort=relevance（默认）时 q 必填。 */
  async function search(params: SearchParams = {}, opts: ReadOptions = {}): Promise<StoreBackendSearchResponse> {
    const searchParams = new URLSearchParams()
    if (params.q !== undefined) searchParams.set('q', params.q)
    if (params.sort !== undefined) searchParams.set('sort', params.sort)
    if (params.order !== undefined) searchParams.set('order', params.order)
    if (params.platform) searchParams.set('platform', params.platform)
    if (params.limit !== undefined) searchParams.set('limit', String(params.limit))
    if (params.offset !== undefined) searchParams.set('offset', String(params.offset))
    if (params.source !== undefined) searchParams.set('source', params.source)
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<StoreBackendSearchResponse>(`/search${qs}`, withToken(opts))
  }

  /** 7.2.3 探索搜索。q 必填。 */
  async function explore(
    q: string,
    params: { platform?: 'android' | 'windows' | 'macos' | 'linux'; page?: number } = {},
    opts: ReadOptions = {},
  ): Promise<StoreBackendExploreResponse> {
    const searchParams = new URLSearchParams({ q })
    if (params.platform) searchParams.set('platform', params.platform)
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    return backendFetch<StoreBackendExploreResponse>(`/search/explore?${searchParams.toString()}`, withToken(opts))
  }

  // ── 7.3 仓库与资源 ──────────────────────────────────────────────

  /** 7.3.1 获取仓库详情。host 可选，受信任 Forge 主机名。 */
  async function repo(
    owner: string,
    name: string,
    params: { host?: string } = {},
    opts: ReadOptions = {},
  ): Promise<StoreBackendRepoResponse> {
    const searchParams = new URLSearchParams()
    if (params.host) searchParams.set('host', params.host)
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<StoreBackendRepoResponse>(
      `/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}${qs}`,
      withToken(opts),
    )
  }

  /** 7.3.2 刷新仓库缓存。每 (owner,name) 30 秒冷却，全局每小时 1000 次预算。 */
  async function refreshRepo(owner: string, name: string, opts: ReadOptions = {}): Promise<StoreBackendRepoResponse> {
    return backendFetch<StoreBackendRepoResponse>(
      `/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}/refresh`,
      { ...withToken(opts), method: 'POST' },
    )
  }

  /** 7.3.3 列出发行版。page 1–50, per_page 1–100. */
  async function releases(
    owner: string,
    name: string,
    params: { page?: number; perPage?: number; host?: string } = {},
    opts: ReadOptions = {},
  ): Promise<unknown[]> {
    const searchParams = new URLSearchParams()
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    if (params.perPage !== undefined) searchParams.set('per_page', String(params.perPage))
    if (params.host) searchParams.set('host', params.host)
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<unknown[]>(
      `/releases/${encodeURIComponent(owner)}/${encodeURIComponent(name)}${qs}`,
      withToken(opts),
    )
  }

  /** 7.3.4 获取 README（Base64 content）。 */
  async function readme(owner: string, name: string, opts: ReadOptions = {}): Promise<unknown> {
    return backendFetch<unknown>(`/readme/${encodeURIComponent(owner)}/${encodeURIComponent(name)}`, withToken(opts))
  }

  /** 7.3.5 获取用户信息。 */
  async function user(username: string, opts: ReadOptions = {}): Promise<unknown> {
    return backendFetch<unknown>(`/user/${encodeURIComponent(username)}`, withToken(opts))
  }

  /** 7.3.6 获取用户仓库列表。 */
  async function userRepos(
    username: string,
    params: {
      type?: 'all' | 'owner' | 'member'
      sort?: string
      direction?: string
      page?: number
      perPage?: number
    } = {},
    opts: ReadOptions = {},
  ): Promise<unknown[]> {
    const searchParams = new URLSearchParams()
    if (params.type) searchParams.set('type', params.type)
    if (params.sort) searchParams.set('sort', params.sort)
    if (params.direction) searchParams.set('direction', params.direction)
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    if (params.perPage !== undefined) searchParams.set('per_page', String(params.perPage))
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<unknown[]>(`/users/${encodeURIComponent(username)}/repos${qs}`, withToken(opts))
  }

  /** 7.3.7 获取用户 Starred 仓库列表。 */
  async function userStarred(
    username: string,
    params: { sort?: 'created' | 'updated'; direction?: string; page?: number; perPage?: number } = {},
    opts: ReadOptions = {},
  ): Promise<unknown[]> {
    const searchParams = new URLSearchParams()
    if (params.sort) searchParams.set('sort', params.sort)
    if (params.direction) searchParams.set('direction', params.direction)
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    if (params.perPage !== undefined) searchParams.set('per_page', String(params.perPage))
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<unknown[]>(`/users/${encodeURIComponent(username)}/starred${qs}`, withToken(opts))
  }

  // ── 7.4 登录认证 ────────────────────────────────────────────────

  /** 7.4.1 Device Flow 启动。 */
  async function deviceStart(opts: StoreBackendFetchOptions = {}): Promise<unknown> {
    return backendFetch<unknown>('/auth/device/start', { ...opts, method: 'POST', body: {} })
  }

  /** 7.4.2 Device Flow 轮询。 */
  async function devicePoll(deviceCode: string, opts: StoreBackendFetchOptions = {}): Promise<unknown> {
    return backendFetch<unknown>('/auth/device/poll', {
      ...opts,
      method: 'POST',
      headers: { ...opts.headers, 'Content-Type': 'application/x-www-form-urlencoded' },
      body: `device_code=${encodeURIComponent(deviceCode)}`,
    })
  }

  // ── 7.5 签名种子、外部匹配、镜像与公告 ──────────────────────────

  interface SigningSeedsParams {
    platform?: string
    since?: number
    cursor?: string
  }

  /** 7.5.1 获取签名种子。支持 If-None-Match 条件请求。 */
  async function signingSeeds(
    params: SigningSeedsParams = {},
    opts: StoreBackendFetchOptions = {},
  ): Promise<StoreBackendSigningSeedsResponse> {
    const searchParams = new URLSearchParams()
    if (params.platform) searchParams.set('platform', params.platform)
    if (params.since !== undefined) searchParams.set('since', String(params.since))
    if (params.cursor) searchParams.set('cursor', params.cursor)
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<StoreBackendSigningSeedsResponse>(`/signing-seeds${qs}`, opts)
  }

  /** 7.5.2 外部仓库匹配。v1 仅支持 platform=android. */
  async function externalMatch(
    request: StoreBackendExternalMatchRequest,
    opts: StoreBackendFetchOptions = {},
  ): Promise<StoreBackendExternalMatchResponse> {
    return backendFetch<StoreBackendExternalMatchResponse>('/external-match', {
      ...opts,
      method: 'POST',
      body: request,
    })
  }

  /** 7.5.3 获取镜像列表。 */
  async function mirrors(opts: StoreBackendFetchOptions = {}): Promise<StoreBackendMirrorListResponse> {
    return backendFetch<StoreBackendMirrorListResponse>('/mirrors/list', opts)
  }

  /** 7.5.4 公告列表。支持 If-None-Match 条件请求。 */
  async function announcements(opts: StoreBackendFetchOptions = {}): Promise<StoreBackendAnnouncementsResponse> {
    return backendFetch<StoreBackendAnnouncementsResponse>('/announcements', opts)
  }

  // ── 7.6 评论与评分 ──────────────────────────────────────────────

  interface ReviewListParams {
    sort: string
    rating?: number
    page?: number
    limit?: number
    host?: string
  }

  /** 7.6.1 获取评论列表（公共读）。 */
  async function reviewList(
    owner: string,
    name: string,
    params: ReviewListParams,
    opts: StoreBackendFetchOptions = {},
  ): Promise<StoreBackendReviewListResponse> {
    const searchParams = new URLSearchParams({ sort: params.sort })
    if (params.rating !== undefined) searchParams.set('rating', String(params.rating))
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    if (params.limit !== undefined) searchParams.set('limit', String(params.limit))
    if (params.host) searchParams.set('host', params.host)
    return backendFetch<StoreBackendReviewListResponse>(
      `/reviews/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}?${searchParams.toString()}`,
      opts,
    )
  }

  /** 7.6.2 获取评分汇总（批量，最多 50 个 r=owner/name）。 */
  async function reviewSummaries(
    keys: string[],
    opts: StoreBackendFetchOptions = {},
  ): Promise<StoreBackendReviewSummariesResponse> {
    if (keys.length === 0) return { summaries: {} }
    if (keys.length > 50) throw new Error('reviewSummaries: at most 50 repository keys')
    const searchParams = new URLSearchParams()
    for (const key of keys) searchParams.append('r', key)
    return backendFetch<StoreBackendReviewSummariesResponse>(`/reviews/summaries?${searchParams.toString()}`, opts)
  }

  interface ReviewWriteParams {
    rating: number
    text?: string | null
    version?: string | null
    platform?: 'android' | 'windows' | 'macos' | 'linux' | null
    appLabel?: string | null
    host?: string | null
  }

  /** 7.6.4 提交/更新评论（需 X-GitHub-Token）。 */
  async function submitReview(
    owner: string,
    name: string,
    params: ReviewWriteParams,
    opts: StoreBackendFetchOptions,
  ): Promise<StoreBackendReviewDto> {
    const body: Record<string, unknown> = { rating: params.rating }
    if (params.text !== undefined) body.text = params.text
    if (params.version !== undefined) body.version = params.version
    if (params.platform !== undefined) body.platform = params.platform
    if (params.appLabel !== undefined) body.appLabel = params.appLabel
    return backendFetch<StoreBackendReviewDto>(
      `/reviews/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}`,
      { ...opts, method: 'PUT', body },
    )
  }

  /** 7.6.5 删除我的评论（需 X-GitHub-Token）。 */
  async function deleteReview(owner: string, name: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}`, {
      ...opts,
      method: 'DELETE',
    })
  }

  /** 7.6.3 获取我的评论状态（需 X-GitHub-Token）。 */
  async function myReview(
    owner: string,
    name: string,
    params: { host?: string } = {},
    opts: StoreBackendFetchOptions,
  ): Promise<StoreBackendMyReviewResponse> {
    const searchParams = new URLSearchParams()
    if (params.host) searchParams.set('host', params.host)
    const qs = searchParams.toString() ? `?${searchParams.toString()}` : ''
    return backendFetch<StoreBackendMyReviewResponse>(
      `/reviews/repo/${encodeURIComponent(owner)}/${encodeURIComponent(name)}/mine${qs}`,
      opts,
    )
  }

  interface VoteParams {
    reviewId: string
    value: 1 | -1
  }

  /** 7.6.6 投票（需 X-GitHub-Token）。 */
  async function voteReview(params: VoteParams, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/item/${encodeURIComponent(params.reviewId)}/vote`, {
      ...opts,
      method: 'PUT',
      body: { value: params.value },
    })
  }

  /** 7.6.7 取消投票（需 X-GitHub-Token）。 */
  async function unvoteReview(reviewId: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/item/${encodeURIComponent(reviewId)}/vote`, { ...opts, method: 'DELETE' })
  }

  interface ReportParams {
    reason: string
    note?: string | null
  }

  /** 7.6.8 举报评论（需 X-GitHub-Token）。 */
  async function reportReview(reviewId: string, params: ReportParams, opts: StoreBackendFetchOptions): Promise<void> {
    const body: Record<string, unknown> = { reason: params.reason }
    if (params.note !== undefined) body.note = params.note
    return backendFetch<void>(`/reviews/item/${encodeURIComponent(reviewId)}/report`, { ...opts, method: 'POST', body })
  }

  interface ReplyParams {
    text: string
  }

  /** 7.6.9 提交/更新开发者回复（需维护者权限，X-GitHub-Token）。 */
  async function replyReview(
    reviewId: string,
    params: ReplyParams,
    opts: StoreBackendFetchOptions,
  ): Promise<StoreBackendReviewDto> {
    return backendFetch<StoreBackendReviewDto>(`/reviews/item/${encodeURIComponent(reviewId)}/reply`, {
      ...opts,
      method: 'PUT',
      body: { text: params.text },
    })
  }

  /** 7.6.10 删除开发者回复（需维护者权限，X-GitHub-Token）。 */
  async function deleteReply(reviewId: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/item/${encodeURIComponent(reviewId)}/reply`, { ...opts, method: 'DELETE' })
  }

  // ── 7.7 评论审核 ────────────────────────────────────────────────

  interface ModerationQueueParams {
    status: string
    page?: number
  }

  /** 7.7.1 获取审核队列（审核员凭证：X-Admin-Token 或 X-GitHub-Token）。 */
  async function moderationQueue(
    params: ModerationQueueParams,
    opts: StoreBackendFetchOptions,
  ): Promise<StoreBackendModerationQueueResponse> {
    const searchParams = new URLSearchParams({ status: params.status })
    if (params.page !== undefined) searchParams.set('page', String(params.page))
    return backendFetch<StoreBackendModerationQueueResponse>(
      `/reviews/moderation/queue?${searchParams.toString()}`,
      opts,
    )
  }

  interface ModerationReasonParams {
    reason?: string | null
  }

  /** 7.7.2 隐藏评论（审核员凭证）。 */
  async function moderationHide(
    reviewId: string,
    params: ModerationReasonParams = {},
    opts: StoreBackendFetchOptions,
  ): Promise<void> {
    const body: Record<string, unknown> = {}
    if (params.reason !== undefined) body.reason = params.reason
    return backendFetch<void>(`/reviews/moderation/item/${encodeURIComponent(reviewId)}/hide`, {
      ...opts,
      method: 'POST',
      body,
    })
  }

  /** 7.7.3 取消隐藏评论（审核员凭证）。 */
  async function moderationUnhide(reviewId: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/moderation/item/${encodeURIComponent(reviewId)}/unhide`, {
      ...opts,
      method: 'POST',
    })
  }

  /** 7.7.4 忽略举报（审核员凭证）。 */
  async function moderationDismiss(reviewId: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/moderation/item/${encodeURIComponent(reviewId)}/dismiss`, {
      ...opts,
      method: 'POST',
    })
  }

  /** 7.7.5 审核员删除评论（审核员凭证）。 */
  async function moderationDeleteReview(reviewId: string, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/moderation/item/${encodeURIComponent(reviewId)}`, { ...opts, method: 'DELETE' })
  }

  /** 7.7.6 封禁用户（审核员凭证）。 */
  async function moderationBanUser(
    githubId: number,
    params: ModerationReasonParams = {},
    opts: StoreBackendFetchOptions,
  ): Promise<void> {
    const body: Record<string, unknown> = {}
    if (params.reason !== undefined) body.reason = params.reason
    return backendFetch<void>(`/reviews/moderation/users/${encodeURIComponent(String(githubId))}/ban`, {
      ...opts,
      method: 'POST',
      body,
    })
  }

  /** 7.7.7 解封用户（审核员凭证）。 */
  async function moderationUnbanUser(githubId: number, opts: StoreBackendFetchOptions): Promise<void> {
    return backendFetch<void>(`/reviews/moderation/users/${encodeURIComponent(String(githubId))}/ban`, {
      ...opts,
      method: 'DELETE',
    })
  }

  // ── 7.8 其他公开接口 ────────────────────────────────────────────

  /** 7.8.1 健康检查。 */
  async function health(opts: StoreBackendFetchOptions = {}): Promise<StoreBackendHealthResponse> {
    return backendFetch<StoreBackendHealthResponse>('/health', opts)
  }

  /** 7.8.2 事件上报（始终 204，不暴露处理细节）。 */
  async function reportEvent(event: Record<string, unknown>, opts: StoreBackendFetchOptions = {}): Promise<void> {
    return backendFetch<void>('/events', { ...opts, method: 'POST', body: event })
  }

  /** 7.8.4 根路由。 */
  async function root(opts: StoreBackendFetchOptions = {}): Promise<unknown> {
    return backendFetch<unknown>('/', opts)
  }

  return {
    categories,
    topics,
    feed,
    search,
    explore,
    repo,
    refreshRepo,
    releases,
    readme,
    user,
    userRepos,
    userStarred,
    deviceStart,
    devicePoll,
    signingSeeds,
    externalMatch,
    mirrors,
    announcements,
    reviewList,
    reviewSummaries,
    myReview,
    submitReview,
    deleteReview,
    voteReview,
    unvoteReview,
    reportReview,
    replyReview,
    deleteReply,
    moderationQueue,
    moderationHide,
    moderationUnhide,
    moderationDismiss,
    moderationDeleteReview,
    moderationBanUser,
    moderationUnbanUser,
    health,
    reportEvent,
    root,
    type: 'komi-backend' as const,
  }
}

export type KomiBackendClient = ReturnType<typeof createKomiBackendClient>
export { type StoreBackendError }
