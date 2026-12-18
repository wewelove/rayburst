/** @fileoverview GitHub REST API client for the Rayburst Store feature. */

import { storeFetch, type StoreFetchOptions } from './client'
import type { StoreRelease, StoreReleaseAsset, StoreRepoSummary, StoreUserProfile } from '@shared/store/types'

const GITHUB_API = 'https://api.github.com'

/** Raw GitHub search result envelope. */
interface GithubSearchResponse {
  total_count: number
  incomplete_results: boolean
  items: RawRepo[]
}

/** Raw GitHub repository payload. */
interface RawRepo {
  id: number
  full_name: string
  description: string | null
  language: string | null
  stargazers_count: number
  forks_count: number
  license: { name: string } | null
  topics?: string[]
  updated_at: string
  default_branch: string
  html_url: string
}

/** Raw GitHub release payload. */
interface RawRelease {
  tag_name: string
  name: string | null
  body: string | null
  prerelease: boolean
  draft: boolean
  published_at: string | null
  assets: RawAsset[]
}

interface RawAsset {
  name: string
  size: number
  url: string
  browser_download_url: string
  content_type: string
}

/** Raw GitHub user profile payload. */
interface RawUser {
  id: number
  login: string
  name: string | null
  avatar_url: string
  html_url: string
  bio: string | null
  company: string | null
  location: string | null
  email: string | null
  public_repos: number
  followers: number
  following: number
  created_at: string | null
  updated_at: string | null
}

/** Raw GitHub user repository item (GitHub `GET /users/{username}/repos` returns `full_name`). */
interface RawUserRepo {
  id: number
  full_name: string
  description: string | null
  language: string | null
  stargazers_count: number
  forks_count: number
  license: { name: string } | null
  topics?: string[]
  updated_at: string
  default_branch: string
  html_url: string
}

/** URL-encodes a single path segment without encoding `/`, which GitHub treats as a literal separator. */
export function encodePathSegment(value: string): string {
  return encodeURIComponent(value)
}

/** Parameters for listing a GitHub user's repositories. */
export interface GithubSearchParams {
  query: string
  page?: number
  perPage?: number
  sort?: 'stars' | 'updated' | 'best-match'
  language?: string
}

export interface GithubSearchResult {
  items: StoreRepoSummary[]
  totalCount: number
}

/** Parameters for listing a GitHub user's repositories. */
export interface GithubUserReposParams {
  username: string
  page?: number
  perPage?: number
  sort?: 'created' | 'updated' | 'pushed' | 'full_name'
  type?: 'all' | 'owner' | 'member'
}

/** Maps a raw GitHub repo to the store domain summary. */
function mapRepo(raw: RawRepo): StoreRepoSummary {
  const [owner, name] = raw.full_name.split('/')
  return {
    owner,
    name,
    description: raw.description ?? undefined,
    language: raw.language ?? undefined,
    stars: raw.stargazers_count,
    forks: raw.forks_count,
    license: raw.license?.name,
    tags: raw.topics,
    updatedAt: raw.updated_at,
  }
}

/** Maps a raw GitHub asset to the store domain asset. */
function mapAsset(raw: RawAsset): StoreReleaseAsset {
  return {
    name: raw.name,
    size: raw.size,
    downloadUrl: raw.url,
    browserDownloadUrl: raw.browser_download_url,
    contentType: raw.content_type,
  }
}

/** Maps a raw GitHub release to the store domain release. */
function mapRelease(raw: RawRelease): StoreRelease {
  return {
    tagName: raw.tag_name,
    name: raw.name ?? undefined,
    body: raw.body ?? undefined,
    prerelease: raw.prerelease,
    draft: raw.draft,
    publishedAt: raw.published_at ?? undefined,
    assets: raw.assets.map(mapAsset),
  }
}

/** Maps a raw GitHub user profile to the store domain profile. */
function mapUser(raw: RawUser): StoreUserProfile {
  return {
    id: raw.id,
    login: raw.login,
    name: raw.name ?? undefined,
    avatarUrl: raw.avatar_url,
    htmlUrl: raw.html_url,
    bio: raw.bio ?? undefined,
    company: raw.company ?? undefined,
    location: raw.location ?? undefined,
    email: raw.email ?? undefined,
    publicRepos: raw.public_repos,
    followers: raw.followers,
    following: raw.following,
    createdAt: raw.created_at ?? undefined,
    updatedAt: raw.updated_at ?? undefined,
  }
}

/** Token-carrying options for the GitHub client. */
export interface GithubClientOptions {
  /** Per-host token (github.com) used when no explicit token is given. */
  hostTokens?: Record<string, string>
  /** Explicit OAuth token that always wins over hostTokens. */
  token?: string
  /** Backend handoff token forwarded as X-GitHub-Token. */
  backendToken?: string
  /** Base URL override (used by tests). */
  baseUrl?: string
}

/** Minimal GitHub REST client for store browsing and details. */
export function createGithubClient(options: GithubClientOptions = {}) {
  function fetchOptions(extra: RequestInit = {}): StoreFetchOptions {
    return {
      ...extra,
      token: options.token,
      backendToken: options.backendToken,
      hostTokens: options.hostTokens,
      baseUrl: options.baseUrl,
    }
  }

  return {
    /** Searches repositories. */
    async searchRepos(params: GithubSearchParams): Promise<GithubSearchResult> {
      const queryParts = [params.query]
      if (params.language) queryParts.push(`language:${params.language}`)
      const searchParams = new URLSearchParams({
        q: queryParts.join(' '),
        per_page: String(params.perPage ?? 30),
      })
      if (params.page) searchParams.set('page', String(params.page))
      if (params.sort && params.sort !== 'best-match') searchParams.set('sort', params.sort)

      const data = await storeFetch<GithubSearchResponse>(
        `${GITHUB_API}/search/repositories?${searchParams.toString()}`,
        fetchOptions(),
      )
      return {
        items: data.items.map(mapRepo),
        totalCount: data.total_count,
      }
    },

    /** Fetches a single repository summary by owner and name. */
    async getRepo(owner: string, name: string): Promise<StoreRepoSummary> {
      const repo = await storeFetch<RawRepo>(
        `${GITHUB_API}/repos/${encodePathSegment(owner)}/${encodePathSegment(name)}`,
        fetchOptions(),
      )
      return mapRepo(repo)
    },

    /** Lists releases for a repository, newest first. */
    async listReleases(owner: string, name: string): Promise<StoreRelease[]> {
      const releases = await storeFetch<RawRelease[]>(
        `${GITHUB_API}/repos/${encodePathSegment(owner)}/${encodePathSegment(name)}/releases?per_page=20`,
        fetchOptions(),
      )
      return releases.map(mapRelease)
    },

    /** Fetches a single release by tag. */
    async getReleaseByTag(owner: string, name: string, tag: string): Promise<StoreRelease> {
      const release = await storeFetch<RawRelease>(
        `${GITHUB_API}/repos/${encodePathSegment(owner)}/${encodePathSegment(name)}/releases/tags/${encodePathSegment(tag)}`,
        fetchOptions(),
      )
      return mapRelease(release)
    },

    /** Lists public repositories for a GitHub user. */
    async getUserRepos(params: GithubUserReposParams): Promise<{ items: StoreRepoSummary[]; totalCount: number }> {
      const searchParams = new URLSearchParams({
        per_page: String(params.perPage ?? 30),
        sort: params.sort ?? 'updated',
        direction: 'desc',
      })
      if (params.page) searchParams.set('page', String(params.page))
      if (params.type && params.type !== 'all') searchParams.set('type', params.type)

      const data: RawUserRepo[] = await storeFetch<RawUserRepo[]>(
        `${GITHUB_API}/users/${encodePathSegment(params.username)}/repos?${searchParams.toString()}`,
        fetchOptions(),
      )
      return {
        items: data.map(mapRepo),
        totalCount: data.length,
      }
    },

    /** Fetches a GitHub user profile by username. */
    async getUser(username: string): Promise<StoreUserProfile> {
      const user = await storeFetch<RawUser>(`${GITHUB_API}/users/${encodePathSegment(username)}`, fetchOptions())
      return mapUser(user)
    },

    /** Fetches the default branch README content. GitHub returns a Base64-encoded JSON object for the default media type. */
    async getReadme(owner: string, name: string): Promise<string | null> {
      try {
        const readme = await storeFetch<{ content: string; encoding: string }>(
          `${GITHUB_API}/repos/${encodePathSegment(owner)}/${encodePathSegment(name)}/readme?ref=HEAD`,
          fetchOptions(),
        )
        if (readme.encoding === 'base64') {
          return atob(readme.content)
        }
        return readme.content ?? null
      } catch {
        return null
      }
    },
  }
}

export type GithubClient = ReturnType<typeof createGithubClient>
