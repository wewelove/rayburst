/** @fileoverview GitHub REST API client tests (storeFetch mocked). */
import { describe, it, expect, vi, beforeEach } from 'vitest'

function base64(text: string): string {
  return btoa(text)
}

// ── Hoisted mocks ───────────────────────────────────────────────────
const mockStoreFetch = vi.fn()

vi.mock('../store/client', () => ({
  storeFetch: (...args: unknown[]) => mockStoreFetch(...args),
}))

import { createGithubClient, type GithubClient } from '../store/github'

function client(baseUrl?: string): GithubClient {
  return createGithubClient({ baseUrl })
}

beforeEach(() => {
  vi.resetAllMocks()
})

describe('GitHub client', () => {
  describe('searchRepos', () => {
    it('searches repositories with default params', async () => {
      mockStoreFetch.mockResolvedValueOnce({
        total_count: 42,
        incomplete_results: false,
        items: [
          {
            id: 1,
            full_name: 'owner/repo',
            description: 'A repo',
            language: 'TypeScript',
            stargazers_count: 100,
            forks_count: 10,
            license: { name: 'MIT' },
            topics: ['cli', 'store'],
            updated_at: '2026-01-01T00:00:00Z',
            default_branch: 'main',
            html_url: 'https://github.com/owner/repo',
          },
        ],
      })

      const result = await client().searchRepos({ query: 'rayburst' })

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/search/repositories?q=rayburst&per_page=30',
        expect.anything(),
      )
      expect(result.totalCount).toBe(42)
      expect(result.items).toHaveLength(1)
      expect(result.items[0]).toEqual({
        owner: 'owner',
        name: 'repo',
        description: 'A repo',
        language: 'TypeScript',
        stars: 100,
        forks: 10,
        license: 'MIT',
        tags: ['cli', 'store'],
        updatedAt: '2026-01-01T00:00:00Z',
      })
    })

    it('includes language, page, sort and perPage when provided', async () => {
      mockStoreFetch.mockResolvedValueOnce({ total_count: 0, incomplete_results: false, items: [] })

      await client().searchRepos({
        query: 'vue',
        language: 'TypeScript',
        page: 2,
        perPage: 12,
        sort: 'stars',
      })

      const url = mockStoreFetch.mock.calls[0][0] as string
      expect(url).toContain('q=vue+language%3ATypeScript')
      expect(url).toContain('per_page=12')
      expect(url).toContain('page=2')
      expect(url).toContain('sort=stars')
    })

    it('omits sort when best-match', async () => {
      mockStoreFetch.mockResolvedValueOnce({ total_count: 0, incomplete_results: false, items: [] })

      await client().searchRepos({ query: 'vue', sort: 'best-match' })

      const url = mockStoreFetch.mock.calls[0][0] as string
      expect(url).not.toContain('sort=')
    })

    it('uses baseUrl override', async () => {
      mockStoreFetch.mockResolvedValueOnce({ total_count: 0, incomplete_results: false, items: [] })

      await client('https://example.com').searchRepos({ query: 'vue' })

      const [url, options] = mockStoreFetch.mock.calls[0] as [string, Record<string, unknown>]
      expect(url).toBe('https://api.github.com/search/repositories?q=vue&per_page=30')
      expect(options.baseUrl).toBe('https://example.com')
    })
  })

  describe('getRepo', () => {
    it('fetches a single repository summary', async () => {
      mockStoreFetch.mockResolvedValueOnce({
        id: 1,
        full_name: 'komi-store/komi-store',
        description: 'App store',
        language: 'Kotlin',
        stargazers_count: 500,
        forks_count: 50,
        license: { name: 'Apache-2.0' },
        topics: ['store', 'github'],
        updated_at: '2026-12-01T00:00:00Z',
        default_branch: 'main',
        html_url: 'https://github.com/komi-store/komi-store',
      })

      const result = await client().getRepo('komi-store', 'komi-store')

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/repos/komi-store/komi-store',
        expect.anything(),
      )
      expect(result).toEqual({
        owner: 'komi-store',
        name: 'komi-store',
        description: 'App store',
        language: 'Kotlin',
        stars: 500,
        forks: 50,
        license: 'Apache-2.0',
        tags: ['store', 'github'],
        updatedAt: '2026-12-01T00:00:00Z',
      })
    })
  })

  describe('listReleases', () => {
    it('lists releases for a repository', async () => {
      mockStoreFetch.mockResolvedValueOnce([
        {
          tag_name: 'v1.0.0',
          name: 'Version 1.0.0',
          body: 'First release',
          prerelease: false,
          draft: false,
          published_at: '2026-11-01T00:00:00Z',
          assets: [
            {
              name: 'rayburst-1.0.0.dmg',
              size: 123456,
              url: 'https://api.github.com/repos/o/r/releases/assets/1',
              browser_download_url: 'https://github.com/o/r/releases/download/v1.0.0/rayburst-1.0.0.dmg',
              content_type: 'application/x-apple-diskimage',
            },
          ],
        },
      ])

      const result = await client().listReleases('owner', 'repo')

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/repos/owner/repo/releases?per_page=20',
        expect.anything(),
      )
      expect(result).toHaveLength(1)
      expect(result[0]).toEqual({
        tagName: 'v1.0.0',
        name: 'Version 1.0.0',
        body: 'First release',
        prerelease: false,
        draft: false,
        publishedAt: '2026-11-01T00:00:00Z',
        assets: [
          {
            name: 'rayburst-1.0.0.dmg',
            size: 123456,
            downloadUrl: 'https://api.github.com/repos/o/r/releases/assets/1',
            browserDownloadUrl: 'https://github.com/o/r/releases/download/v1.0.0/rayburst-1.0.0.dmg',
            contentType: 'application/x-apple-diskimage',
          },
        ],
      })
    })
  })

  describe('getReleaseByTag', () => {
    it('fetches a single release by tag', async () => {
      mockStoreFetch.mockResolvedValueOnce({
        tag_name: 'v2.0.0',
        name: null,
        body: null,
        prerelease: true,
        draft: false,
        published_at: '2026-12-01T00:00:00Z',
        assets: [],
      })

      const result = await client().getReleaseByTag('owner', 'repo', 'v2.0.0')

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/repos/owner/repo/releases/tags/v2.0.0',
        expect.anything(),
      )
      expect(result.tagName).toBe('v2.0.0')
      expect(result.prerelease).toBe(true)
      expect(result.draft).toBe(false)
      expect(result.assets).toEqual([])
    })
  })

  describe('getUserRepos', () => {
    it('lists public repositories for a user', async () => {
      mockStoreFetch.mockResolvedValueOnce([
        {
          id: 1,
          full_name: 'user/repo-a',
          description: 'Repo A',
          language: 'Rust',
          stargazers_count: 10,
          forks_count: 2,
          license: { name: 'MIT' },
          topics: ['cli'],
          updated_at: '2026-12-01T00:00:00Z',
          default_branch: 'main',
          html_url: 'https://github.com/user/repo-a',
        },
        {
          id: 2,
          full_name: 'user/repo-b',
          description: null,
          language: null,
          stargazers_count: 0,
          forks_count: 0,
          license: null,
          topics: [],
          updated_at: '2026-11-01T00:00:00Z',
          default_branch: 'main',
          html_url: 'https://github.com/user/repo-b',
        },
      ])

      const result = await client().getUserRepos({ username: 'komi-store' })

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/users/komi-store/repos?per_page=30&sort=updated&direction=desc',
        expect.anything(),
      )
      expect(result.totalCount).toBe(2)
      expect(result.items).toHaveLength(2)
      expect(result.items[0]).toEqual({
        owner: 'user',
        name: 'repo-a',
        description: 'Repo A',
        language: 'Rust',
        stars: 10,
        forks: 2,
        license: 'MIT',
        tags: ['cli'],
        updatedAt: '2026-12-01T00:00:00Z',
      })
      expect(result.items[1].description).toBeUndefined()
      expect(result.items[1].language).toBeUndefined()
      expect(result.items[1].license).toBeUndefined()
      expect(result.items[1].tags).toEqual([])
    })

    it('applies page, perPage, sort and type overrides', async () => {
      mockStoreFetch.mockResolvedValueOnce([])

      await client().getUserRepos({
        username: 'octocat',
        page: 2,
        perPage: 10,
        sort: 'created',
        type: 'owner',
      })

      const url = mockStoreFetch.mock.calls[0][0] as string
      expect(url).toContain('users/octocat/repos')
      expect(url).toContain('per_page=10')
      expect(url).toContain('page=2')
      expect(url).toContain('sort=created')
      expect(url).toContain('direction=desc')
      expect(url).toContain('type=owner')
    })

    it('encodes username path segment', async () => {
      mockStoreFetch.mockResolvedValueOnce([])

      await client().getUserRepos({ username: 'user/with-dots.example' })

      const url = mockStoreFetch.mock.calls[0][0] as string
      expect(url).toContain('users/user%2Fwith-dots.example/repos')
    })
  })

  describe('getUser', () => {
    it('encodes username path segment', async () => {
      mockStoreFetch.mockResolvedValueOnce({ id: 1, login: 'octocat' })

      await client().getUser('user/name')

      expect(mockStoreFetch).toHaveBeenCalledWith('https://api.github.com/users/user%2Fname', expect.anything())
    })

    it('fetches a user profile', async () => {
      mockStoreFetch.mockResolvedValueOnce({
        id: 12345,
        login: 'komi-store',
        name: 'Komi Store',
        avatar_url: 'https://avatars.githubusercontent.com/u/12345?v=4',
        html_url: 'https://github.com/komi-store',
        bio: 'App store for developers',
        company: null,
        location: null,
        email: null,
        public_repos: 10,
        followers: 100,
        following: 5,
        created_at: '2024-01-01T00:00:00Z',
        updated_at: '2026-12-01T00:00:00Z',
      })

      const result = await client().getUser('komi-store')

      expect(mockStoreFetch).toHaveBeenCalledWith('https://api.github.com/users/komi-store', expect.anything())
      expect(result).toEqual({
        id: 12345,
        login: 'komi-store',
        name: 'Komi Store',
        avatarUrl: 'https://avatars.githubusercontent.com/u/12345?v=4',
        htmlUrl: 'https://github.com/komi-store',
        bio: 'App store for developers',
        company: undefined,
        location: undefined,
        email: undefined,
        publicRepos: 10,
        followers: 100,
        following: 5,
        createdAt: '2024-01-01T00:00:00Z',
        updatedAt: '2026-12-01T00:00:00Z',
      })
    })

    it('omits optional fields when null', async () => {
      mockStoreFetch.mockResolvedValueOnce({
        id: 1,
        login: 'octocat',
        name: null,
        avatar_url: 'https://avatars.githubusercontent.com/u/1?v=4',
        html_url: 'https://github.com/octocat',
        bio: null,
        company: null,
        location: null,
        email: null,
        public_repos: 8,
        followers: 1000,
        following: 9,
        created_at: '2024-01-01T00:00:00Z',
        updated_at: '2026-12-01T00:00:00Z',
      })

      const result = await client().getUser('octocat')

      expect(result.name).toBeUndefined()
      expect(result.bio).toBeUndefined()
      expect(result.company).toBeUndefined()
      expect(result.location).toBeUndefined()
      expect(result.email).toBeUndefined()
      expect(result.createdAt).toBe('2024-01-01T00:00:00Z')
      expect(result.updatedAt).toBe('2026-12-01T00:00:00Z')
    })
  })

  describe('getReadme', () => {
    it('decodes base64 README content', async () => {
      mockStoreFetch.mockResolvedValueOnce({ content: base64('# README'), encoding: 'base64' })

      const result = await client().getReadme('owner', 'repo')

      expect(mockStoreFetch).toHaveBeenCalledWith(
        'https://api.github.com/repos/owner/repo/readme?ref=HEAD',
        expect.anything(),
      )
      expect(result).toBe('# README')
    })

    it('returns plain content when not base64', async () => {
      mockStoreFetch.mockResolvedValueOnce({ content: '# README', encoding: null })

      const result = await client().getReadme('owner', 'repo')

      expect(result).toBe('# README')
    })

    it('returns null on failure', async () => {
      mockStoreFetch.mockRejectedValueOnce(new Error('not found'))

      const result = await client().getReadme('owner', 'repo')

      expect(result).toBeNull()
    })

    it('encodes owner and name path segments', async () => {
      mockStoreFetch.mockResolvedValueOnce({ content: '', encoding: 'base64' })

      await client().getReadme('o/w', 'r#e')

      const url = mockStoreFetch.mock.calls[0][0] as string
      expect(url).toContain('repos/o%2Fw/r%23e/readme')
    })
  })
})
