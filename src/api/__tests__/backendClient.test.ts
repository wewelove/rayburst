/** @fileoverview Komi backend REST API client tests (backendFetch mocked). */
import { describe, it, expect, vi, beforeEach } from 'vitest'

const mockBackendFetch = vi.fn()

vi.mock('../store/backend', () => ({
  backendFetch: (...args: unknown[]) => mockBackendFetch(...args),
}))

import { createKomiBackendClient, type KomiBackendClient } from '../store/backendClient'

function client(backendToken?: string): KomiBackendClient {
  return createKomiBackendClient({ backendToken })
}

beforeEach(() => {
  vi.resetAllMocks()
})

describe('Komi backend client', () => {
  describe('categories', () => {
    it('fetches trending repos for windows with token', async () => {
      mockBackendFetch.mockResolvedValueOnce([])
      await client('ghp_token').categories('trending', 'windows')
      expect(mockBackendFetch).toHaveBeenCalledWith('/categories/trending/windows', { backendToken: 'ghp_token' })
    })

    it('omits token when none provided', async () => {
      mockBackendFetch.mockResolvedValueOnce([])
      await client().categories('new-releases', 'linux')
      expect(mockBackendFetch).toHaveBeenCalledWith('/categories/new-releases/linux', { backendToken: undefined })
    })
  })

  describe('topics', () => {
    it('fetches dev-tools buckets for macos', async () => {
      mockBackendFetch.mockResolvedValueOnce([])
      await client().topics('dev-tools', 'macos')
      expect(mockBackendFetch).toHaveBeenCalledWith('/topics/dev-tools/macos', { backendToken: undefined })
    })
  })

  describe('feed', () => {
    it('builds query params', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        items: [],
        page: 1,
        hasMore: false,
        generatedAt: '2026-12-18',
        rotation: '2026-12-18',
      })
      await client().feed({ platform: 'windows', page: 2, limit: 12 })
      expect(mockBackendFetch).toHaveBeenCalledWith('/feed?platform=windows&page=2&limit=12', {
        backendToken: undefined,
      })
    })
  })

  describe('search', () => {
    it('builds search params', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        items: [],
        totalHits: 0,
        processingTimeMs: 1,
        source: 'postgres',
        passthroughAttempted: false,
      })
      await client().search({
        q: 'rayburst',
        sort: 'stars',
        order: 'desc',
        platform: 'linux',
        limit: 20,
        offset: 0,
        source: 'github',
      })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/search?q=rayburst&sort=stars&order=desc&platform=linux&limit=20&offset=0&source=github')
      expect(opts).toEqual({ backendToken: undefined })
    })

    it('omits empty params', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        items: [],
        totalHits: 0,
        processingTimeMs: 1,
        source: 'postgres',
        passthroughAttempted: false,
      })
      await client().search({ q: 'vue' })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/search?q=vue')
    })
  })

  describe('explore', () => {
    it('requires q', async () => {
      mockBackendFetch.mockResolvedValueOnce({ items: [], page: 1, hasMore: false })
      await client().explore('tauri', { platform: 'linux', page: 1 })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/search/explore?q=tauri&platform=linux&page=1')
    })
  })

  describe('repo', () => {
    it('fetches repo with optional host', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        id: 1,
        name: 'komi-store',
        fullName: 'komi-store/komi-store',
        owner: { login: 'komi-store' },
        htmlUrl: 'https://github.com/komi-store',
        stargazersCount: 0,
        forksCount: 0,
        topics: [],
        topicCodes: [],
        availableOn: [],
      })
      await client().repo('komi-store', 'komi-store', { host: 'codeberg.org' })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/repo/komi-store/komi-store?host=codeberg.org')
    })

    it('encodes owner and name', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        id: 1,
        name: 'x',
        fullName: 'o/x',
        owner: { login: 'o' },
        htmlUrl: 'https://github.com/o/x',
        stargazersCount: 0,
        forksCount: 0,
        topics: [],
        topicCodes: [],
        availableOn: [],
      })
      await client().repo('o/w', 'r#e')
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/repo/o%2Fw/r%23e')
    })
  })

  describe('refreshRepo', () => {
    it('issues POST', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        id: 1,
        name: 'x',
        fullName: 'o/x',
        owner: { login: 'o' },
        htmlUrl: 'https://github.com/o/x',
        stargazersCount: 0,
        forksCount: 0,
        topics: [],
        topicCodes: [],
        availableOn: [],
      })
      await client().refreshRepo('o', 'x')
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/repo/o/x/refresh')
      expect(opts).toMatchObject({ method: 'POST', backendToken: undefined })
    })
  })

  describe('releases', () => {
    it('builds query params', async () => {
      mockBackendFetch.mockResolvedValueOnce([])
      await client().releases('o', 'x', { page: 2, perPage: 50, host: 'forge.example' })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/releases/o/x?page=2&per_page=50&host=forge.example')
    })
  })

  describe('readme / user / userRepos / userStarred', () => {
    it('encodes path segments', async () => {
      mockBackendFetch.mockResolvedValueOnce(null)
      await client().readme('o/w', 'r#e')
      expect(mockBackendFetch.mock.calls[0][0]).toBe('/readme/o%2Fw/r%23e')

      mockBackendFetch.mockResolvedValueOnce(null)
      await client().user('u/name')
      expect(mockBackendFetch.mock.calls[1][0]).toBe('/user/u%2Fname')

      mockBackendFetch.mockResolvedValueOnce([])
      await client().userRepos('u/name', { type: 'owner', perPage: 10 })
      expect(mockBackendFetch.mock.calls[2][0]).toBe('/users/u%2Fname/repos?type=owner&per_page=10')

      mockBackendFetch.mockResolvedValueOnce([])
      await client().userStarred('u/name', { sort: 'updated', page: 3 })
      expect(mockBackendFetch.mock.calls[3][0]).toBe('/users/u%2Fname/starred?sort=updated&page=3')
    })
  })

  describe('deviceStart / devicePoll', () => {
    it('deviceStart posts empty JSON', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        device_code: 'dc',
        user_code: 'UC-AB-CD',
        verification_uri: 'https://github.com/login/device',
        expires_in: 900,
        interval: 5,
      })
      await client().deviceStart()
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/auth/device/start')
      expect(opts).toMatchObject({ method: 'POST', body: {} })
    })

    it('devicePoll posts form body', async () => {
      mockBackendFetch.mockResolvedValueOnce({ error: 'authorization_pending' })
      await client().devicePoll('dc_123')
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/auth/device/poll')
      expect(opts).toMatchObject({
        method: 'POST',
        headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
        body: 'device_code=dc_123',
      })
    })
  })

  describe('signingSeeds / mirrors / announcements', () => {
    it('signingSeeds builds params', async () => {
      mockBackendFetch.mockResolvedValueOnce({ rows: [], nextCursor: null })
      await client().signingSeeds({ platform: 'android', since: 1700000000000, cursor: 'abc' })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/signing-seeds?platform=android&since=1700000000000&cursor=abc')
    })

    it('mirrors and announcements', async () => {
      mockBackendFetch.mockResolvedValueOnce({ mirrors: [], generatedAt: '2026-12-18T00:00:00Z' })
      await client().mirrors()
      expect(mockBackendFetch.mock.calls[0][0]).toBe('/mirrors/list')

      mockBackendFetch.mockResolvedValueOnce({ version: 1, items: [] })
      await client().announcements()
      expect(mockBackendFetch.mock.calls[1][0]).toBe('/announcements')
    })
  })

  describe('externalMatch', () => {
    it('posts candidates', async () => {
      mockBackendFetch.mockResolvedValueOnce({ matches: [] })
      await client().externalMatch({
        platform: 'android',
        candidates: [{ packageName: 'com.example', appLabel: 'Example' }],
      })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/external-match')
      expect(opts).toMatchObject({
        method: 'POST',
        body: { platform: 'android', candidates: [{ packageName: 'com.example', appLabel: 'Example' }] },
      })
    })
  })

  describe('reviews', () => {
    it('reviewList builds params', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        summary: { average: 4.5, count: 2, histogram: {} },
        reviews: [],
        page: 1,
        hasMore: false,
      })
      await client().reviewList('o', 'x', { sort: 'newest', rating: 5, page: 2, limit: 10, host: 'github.com' })
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/repo/o/x?sort=newest&rating=5&page=2&limit=10&host=github.com')
    })

    it('reviewSummaries rejects over 50 keys', async () => {
      await expect(client().reviewSummaries(Array(51).fill('o/x'))).rejects.toThrow('at most 50 repository keys')
      expect(mockBackendFetch).not.toHaveBeenCalled()
    })

    it('reviewSummaries builds repeated r params', async () => {
      mockBackendFetch.mockResolvedValueOnce({ summaries: { 'o/x': { average: 4.5, count: 2 } } })
      await client().reviewSummaries(['o/x', 'y/z'])
      const [path] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/summaries?r=o%2Fx&r=y%2Fz')
    })

    it('submitReview puts body', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        id: 'rv_1',
        rating: 5,
        text: 'good',
        author: { id: 1, login: 'u' },
        edited: false,
        score: 0,
        hidden: false,
      })
      await client().submitReview('o', 'x', { rating: 5, text: 'good', platform: 'windows' }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/repo/o/x')
      expect(opts).toMatchObject({
        method: 'PUT',
        backendToken: 'tok',
        body: { rating: 5, text: 'good', platform: 'windows' },
      })
    })

    it('deleteReview deletes', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().deleteReview('o', 'x', { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/repo/o/x')
      expect(opts).toMatchObject({ method: 'DELETE', backendToken: 'tok' })
    })

    it('myReview fetches', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        review: null,
        votes: {},
        canReview: true,
        cannotReviewReason: null,
        canReply: false,
        isModerator: false,
      })
      await client().myReview('o', 'x', {}, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/repo/o/x/mine')
      expect(opts).toMatchObject({ backendToken: 'tok' })
    })

    it('voteReview puts value', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().voteReview({ reviewId: 'rv_0123456789abcdefABCDEF', value: 1 }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/item/rv_0123456789abcdefABCDEF/vote')
      expect(opts).toMatchObject({ method: 'PUT', body: { value: 1 } })
    })

    it('unvoteReview deletes', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().unvoteReview('rv_0123456789abcdefABCDEF', { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/item/rv_0123456789abcdefABCDEF/vote')
      expect(opts).toMatchObject({ method: 'DELETE' })
    })

    it('reportReview posts reason', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().reportReview('rv_0123456789abcdefABCDEF', { reason: 'spam', note: 'ads' }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/item/rv_0123456789abcdefABCDEF/report')
      expect(opts).toMatchObject({ method: 'POST', body: { reason: 'spam', note: 'ads' } })
    })

    it('replyReview puts text', async () => {
      mockBackendFetch.mockResolvedValueOnce({
        author: { id: 1, login: 'u' },
        text: 'ty',
        createdAt: '2026-12-02T00:00:00Z',
        updatedAt: '2026-12-02T00:00:00Z',
      })
      await client().replyReview('rv_0123456789abcdefABCDEF', { text: 'ty' }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/item/rv_0123456789abcdefABCDEF/reply')
      expect(opts).toMatchObject({ method: 'PUT', body: { text: 'ty' } })
    })

    it('deleteReply deletes', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().deleteReply('rv_0123456789abcdefABCDEF', { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/item/rv_0123456789abcdefABCDEF/reply')
      expect(opts).toMatchObject({ method: 'DELETE' })
    })
  })

  describe('moderation', () => {
    it('moderationQueue requires status', async () => {
      mockBackendFetch.mockResolvedValueOnce({ items: [], page: 1, hasMore: false })
      await client().moderationQueue({ status: 'open', page: 1 }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/moderation/queue?status=open&page=1')
      expect(opts).toMatchObject({ backendToken: 'tok' })
    })

    it('moderationHide posts reason', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationHide('rv_0123456789abcdefABCDEF', { reason: 'spam' }, { backendToken: 'tok' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/reviews/moderation/item/rv_0123456789abcdefABCDEF/hide')
      expect(opts).toMatchObject({ method: 'POST', body: { reason: 'spam' } })
    })

    it('moderationUnhide/Dismiss/Ban/Unban', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationUnhide('rv_1', { backendToken: 'tok' })
      expect(mockBackendFetch.mock.calls[0][1]).toMatchObject({ method: 'POST' })

      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationDismiss('rv_1', { backendToken: 'tok' })
      expect(mockBackendFetch.mock.calls[1][1]).toMatchObject({ method: 'POST' })

      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationDeleteReview('rv_1', { backendToken: 'tok' })
      expect(mockBackendFetch.mock.calls[2][1]).toMatchObject({ method: 'DELETE' })

      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationBanUser(12345, { reason: 'abuse' }, { backendToken: 'tok' })
      const [banPath, banOpts] = mockBackendFetch.mock.calls[3] as [string, unknown]
      expect(banPath).toBe('/reviews/moderation/users/12345/ban')
      expect(banOpts).toMatchObject({ method: 'POST', body: { reason: 'abuse' } })

      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().moderationUnbanUser(12345, { backendToken: 'tok' })
      const [unbanPath, unbanOpts] = mockBackendFetch.mock.calls[4] as [string, unknown]
      expect(unbanPath).toBe('/reviews/moderation/users/12345/ban')
      expect(unbanOpts).toMatchObject({ method: 'DELETE' })
    })
  })

  describe('health / reportEvent / root', () => {
    it('health', async () => {
      mockBackendFetch.mockResolvedValueOnce({ status: 'healthy', version: '0.1.0', checks: { postgres: 'ok' } })
      await client().health()
      expect(mockBackendFetch.mock.calls[0][0]).toBe('/health')
    })

    it('reportEvent posts body', async () => {
      mockBackendFetch.mockResolvedValueOnce(undefined)
      await client().reportEvent({ type: 'app_open', platform: 'windows' })
      const [path, opts] = mockBackendFetch.mock.calls[0] as [string, unknown]
      expect(path).toBe('/events')
      expect(opts).toMatchObject({ method: 'POST', body: { type: 'app_open', platform: 'windows' } })
    })

    it('root', async () => {
      mockBackendFetch.mockResolvedValueOnce({ service: 'komi-store-backend' })
      await client().root()
      expect(mockBackendFetch.mock.calls[0][0]).toBe('/')
    })
  })
})
