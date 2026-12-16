/** @fileoverview Forgejo/Codeberg/Gitea API client for the Rayburst Store feature. */

import { storeFetch } from './client'
import type { StoreRelease, StoreReleaseAsset, StoreRepoSummary } from '@shared/store/types'

/** Raw Forgejo repository payload (GitHub-shaped). */
interface ForgejoRepo {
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

interface ForgejoRelease {
  tag_name: string
  name: string | null
  body: string | null
  prerelease: boolean
  draft: boolean
  published_at: string | null
  assets: ForgejoAsset[]
}

interface ForgejoAsset {
  name: string
  size: number
  url: string
  browser_download_url: string
  content_type: string
}

export interface ForgejoSearchParams {
  query: string
  host: string
  page?: number
  perPage?: number
}

export interface ForgejoSearchResult {
  items: StoreRepoSummary[]
  totalCount: number
}

/** Token-carrying options for the Forgejo client. */
export interface ForgejoClientOptions {
  host: string
  /** Forgejo PAT (host-matched token can also be injected via client.token). */
  token?: string
  /** Base URL override (used by tests). */
  baseUrl?: string
}

/** Minimal Forgejo API client mirroring the GitHub client surface. */
export function createForgejoClient(options: ForgejoClientOptions) {
  const origin = options.baseUrl || `https://${options.host}`
  function apiPath(path: string): string {
    return `${origin}/api/v1${path}`
  }
  function fetchOptions(extra: RequestInit = {}): Parameters<typeof storeFetch>[1] {
    return { ...extra, token: options.token, baseUrl: origin }
  }

  return {
    host: options.host,

    /** Searches repositories on this forge. */
    async searchRepos(params: ForgejoSearchParams): Promise<ForgejoSearchResult> {
      const searchParams = new URLSearchParams({
        q: params.query,
        limit: String(params.perPage ?? 30),
        page: String(params.page ?? 1),
      })
      const data = await storeFetch<{ total: number; data: ForgejoRepo[] }>(
        apiPath(`/repos/search?${searchParams.toString()}`),
        fetchOptions(),
      )
      return {
        items: data.data.map(mapRepo),
        totalCount: data.total,
      }
    },

    /** Fetches a single repository summary by owner and name. */
    async getRepo(owner: string, name: string): Promise<StoreRepoSummary> {
      const repo = await storeFetch<ForgejoRepo>(apiPath(`/repos/${owner}/${name}`), fetchOptions())
      return mapRepo(repo)
    },

    /** Lists releases for a repository, newest first. */
    async listReleases(owner: string, name: string): Promise<StoreRelease[]> {
      const releases = await storeFetch<ForgejoRelease[]>(
        apiPath(`/repos/${owner}/${name}/releases?limit=20`),
        fetchOptions(),
      )
      return releases.map(mapRelease)
    },
  }
}

function mapRepo(raw: ForgejoRepo): StoreRepoSummary {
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

function mapRelease(raw: ForgejoRelease): StoreRelease {
  return {
    tagName: raw.tag_name,
    name: raw.name ?? undefined,
    body: raw.body ?? undefined,
    prerelease: raw.prerelease,
    draft: raw.draft,
    publishedAt: raw.published_at ?? undefined,
    assets: raw.assets.map(mapForgejoAsset),
  }
}

function mapForgejoAsset(raw: ForgejoAsset): StoreReleaseAsset {
  return {
    name: raw.name,
    size: raw.size,
    downloadUrl: raw.url,
    browserDownloadUrl: raw.browser_download_url,
    contentType: raw.content_type,
  }
}

export type ForgejoClient = ReturnType<typeof createForgejoClient>
