/** @fileoverview Shared HTTP transport for store API clients. */

import { logger } from '@shared/logger'
import type { StoreApiErrorKind } from '@shared/store/types'

export interface StoreFetchOptions extends RequestInit {
  /** OAuth-style token injected as an Authorization header. */
  token?: string
  /** Backend handoff token sent as X-GitHub-Token when provided. */
  backendToken?: string
  /** Per-host token map for forge clients (host key matched against URL). */
  hostTokens?: Record<string, string>
  /** Base URL override (used by tests). */
  baseUrl?: string
}

export interface StoreApiError extends Error {
  kind: StoreApiErrorKind
  status?: number
  retryable: boolean
  body?: string
}

/** Creates a structured store API error with a stable category. */
export function createStoreError(
  kind: StoreApiErrorKind,
  message: string,
  details: { status?: number; retryable?: boolean; body?: string } = {},
): StoreApiError {
  const error = new Error(message) as StoreApiError
  error.name = 'StoreApiError'
  error.kind = kind
  error.status = details.status
  error.retryable = (details.retryable ?? kind === 'rate-limit') || kind === 'unreachable'
  error.body = details.body
  return error
}

/** Classifies a fetch Response into a structured store error. */
export function classifyResponse(response: Response, fallback: string): StoreApiError {
  switch (response.status) {
    case 403:
      return createStoreError('rate-limit', `Rate limited by ${fallback}`, {
        status: 403,
        retryable: true,
      })
    case 401:
      return createStoreError('auth-invalid', `Authentication rejected by ${fallback}`, {
        status: 401,
        retryable: false,
      })
    case 404:
      return createStoreError('repo-not-found', `Not found at ${fallback}`, {
        status: 404,
        retryable: false,
      })
    default:
      if (response.status >= 500) {
        return createStoreError('unreachable', `${fallback} error ${response.status}`, {
          status: response.status,
          retryable: true,
        })
      }
      return createStoreError('unknown', `${fallback} error ${response.status}`, {
        status: response.status,
        retryable: false,
      })
  }
}

/** Normalizes an arbitrary fetch failure into an unreachable store error. */
export function normalizeFetchError(cause: unknown, source: string): StoreApiError {
  if (cause instanceof Error && cause.name === 'StoreApiError') return cause as StoreApiError
  const message = cause instanceof Error ? cause.message : String(cause)
  return createStoreError('unreachable', `${source} unreachable: ${message}`, { retryable: true })
}

const DEFAULT_HEADERS: Record<string, string> = {
  Accept: 'application/vnd.github+json',
  'X-GitHub-Api-Version': '2022-11-28',
}

/** Resolves the token for a request URL from hostTokens, if any. */
function tokenForUrl(url: string, hostTokens?: Record<string, string>): string | undefined {
  if (!hostTokens) return undefined
  try {
    const host = new URL(url).hostname.toLowerCase()
    return hostTokens[host] ?? hostTokens[new URL(url).host.toLowerCase()]
  } catch {
    return undefined
  }
}

/**
 * Sends a store API request and returns a typed JSON payload.
 * Applies token injection, error classification and retry-once backoff for
 * rate limits (respecting the Retry-After header when present).
 */
export async function storeFetch<T>(url: string, options: StoreFetchOptions = {}): Promise<T> {
  const { token, backendToken, hostTokens, baseUrl, headers, ...rest } = options
  const resolvedUrl = baseUrl ? url.replace(/^https:\/\/[^/]+/u, baseUrl) : url

  const resolvedHeaders: Record<string, string> = { ...DEFAULT_HEADERS }
  for (const [key, value] of Object.entries(headers ?? {})) {
    if (value !== undefined) resolvedHeaders[key] = String(value)
  }
  const hostToken = tokenForUrl(resolvedUrl, hostTokens)
  const effectiveToken = token ?? hostToken
  if (effectiveToken) resolvedHeaders.Authorization = `token ${effectiveToken}`
  if (backendToken) resolvedHeaders['X-GitHub-Token'] = backendToken

  async function attempt(): Promise<Response> {
    return fetch(resolvedUrl, { ...rest, headers: resolvedHeaders })
  }

  let response: Response
  try {
    response = await attempt()
  } catch (error) {
    throw normalizeFetchError(error, resolvedUrl)
  }

  if (response.ok) {
    if (response.status === 204) return undefined as T
    return (await response.json()) as T
  }

  // Retry once on rate limit when a retry hint is present.
  if (response.status === 403 || response.status === 429) {
    const retryAfter = response.headers.get('retry-after')
    const delayMs = retryAfter ? Number(retryAfter) * 1000 : 1_000
    if (Number.isFinite(delayMs) && delayMs > 0 && delayMs <= 10_000) {
      logger.debug('storeFetch.retry', { url: resolvedUrl, delayMs })
      await new Promise((resolve) => setTimeout(resolve, delayMs))
      try {
        response = await attempt()
        if (response.ok) return (await response.json()) as T
      } catch (error) {
        throw normalizeFetchError(error, resolvedUrl)
      }
    }
  }

  throw classifyResponse(response, new URL(resolvedUrl).hostname)
}
