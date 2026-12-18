/** @fileoverview Komi backend REST API transport for the Rayburst Store feature.
 *
 * Base: https://api.github-store.org/v1
 *
 * Notes:
 * - The Komi backend authenticates write/personalized endpoints via `X-GitHub-Token`,
 *   NOT the GitHub-style `Authorization` header used by `storeFetch`. This transport
 *   therefore never injects `Authorization` and instead forwards `backendToken` as
 *   `X-GitHub-Token`.
 * - Error responses have the shape `{"error": "<code>", "message": "<optional>"}` and
 *   are surfaced as `StoreBackendError` with a stable `code` and `retryable` flag.
 * - 204/202 responses carry no JSON body; conditionally-requested endpoints may return 304.
 * - The badge endpoint returns `image/svg+xml` and is intentionally not handled here.
 */

import { logger } from '@shared/logger'
import type { StoreApiErrorKind } from '@shared/store/types'

/** Error surfaced by the Komi backend transport. */
export interface StoreBackendError extends Error {
  name: 'StoreBackendError'
  /** Backend error code, e.g. `invalid_owner`, `rate_limited`, `auth_required`. */
  code: string
  /** Human-readable message from the backend (defaults to empty). */
  message: string
  kind: StoreApiErrorKind
  status?: number
  retryable: boolean
  /** Seconds until the client may retry, when the backend advertised a limit. */
  retryAfter?: number
}

/** Options for a Komi backend request. */
export interface StoreBackendFetchOptions {
  /** GitHub OAuth/PAT token forwarded as `X-GitHub-Token` for write/personalized endpoints. */
  backendToken?: string
  /** Extra headers, e.g. `If-None-Match` for conditional requests. */
  headers?: Record<string, string>
  /** Whether the response is expected to be non-JSV (e.g. SVG). Defaults to JSON. */
  raw?: boolean
  /** HTTP method. Defaults to `GET`. */
  method?: string
  /** JSON request body (serialized as `application/json`). */
  body?: unknown
}

const BACKEND_ORIGIN = 'https://api.github-store.org'

/** Creates a structured backend error from a non-ok response. */
function createBackendError(
  code: string,
  message: string | undefined,
  status: number,
  retryable: boolean,
  details: { retryAfter?: number } = {},
): StoreBackendError {
  const error = new Error(`${code}: ${message ?? ''}`) as StoreBackendError
  error.name = 'StoreBackendError'
  error.code = code
  error.message = message ?? ''
  error.kind = status === 401 ? 'auth-invalid' : status >= 500 ? 'unreachable' : 'unknown'
  error.status = status
  error.retryable = retryable
  error.retryAfter = details.retryAfter
  return error
}

/** Classifies a Komi backend error response body into a StoreBackendError. */
function classifyBackendError(body: { error?: string; message?: string }, status: number): StoreBackendError {
  const code = body.error ?? 'backend_error'
  const message = body.message
  let retryable = false
  if (status === 429) retryable = true
  if (status === 403 && (code === 'cooldown' || code === 'budget_exhausted' || code === 'rate_limited'))
    retryable = true
  if (status === 401 && (code === 'auth_required' || code === 'auth_invalid')) retryable = false
  return createBackendError(code, message, status, retryable, status === 429 ? { retryAfter: undefined } : {})
}

/** Parses the JSON body of a response, returning null when the body is empty. */
async function readJsonBody(response: Response): Promise<unknown> {
  const text = await response.text()
  if (!text) return null
  try {
    return JSON.parse(text)
  } catch {
    return { _raw: text }
  }
}

/**
 * Sends a Komi backend request and returns a typed JSON payload.
 * Throws `StoreBackendError` on non-ok responses, with retry-once backoff for
 * rate limits (respecting the `Retry-After` header when present).
 */
export async function backendFetch<T>(path: string, options: StoreBackendFetchOptions = {}): Promise<T> {
  const { backendToken, headers, raw, method = 'GET', body } = options
  const url = `${BACKEND_ORIGIN}/v1${path.startsWith('/') ? path : '/' + path}`

  const resolvedHeaders: Record<string, string> = {
    Accept: 'application/json',
  }
  if (backendToken) resolvedHeaders['X-GitHub-Token'] = backendToken
  if (method !== 'GET' && method !== 'HEAD') resolvedHeaders['Content-Type'] = 'application/json'
  for (const [key, value] of Object.entries(headers ?? {})) {
    if (value !== undefined) resolvedHeaders[key] = String(value)
  }

  const init: RequestInit = { method, headers: resolvedHeaders }
  if (method !== 'GET' && method !== 'HEAD' && body !== undefined) {
    // Preserve a caller-supplied Content-Type (e.g. form-urlencoded) and send
    // string bodies as-is; otherwise serialize JSON.
    const isJson = resolvedHeaders['Content-Type'] === 'application/json'
    init.body = typeof body === 'string' && !isJson ? body : JSON.stringify(body)
  }

  async function attempt(): Promise<Response> {
    return fetch(url, init)
  }

  let response: Response
  try {
    response = await attempt()
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    throw createBackendError('backend_unreachable', message, 0, true)
  }

  if (response.ok) {
    if (response.status === 204) return undefined as T
    if (raw) return (await response.text()) as unknown as T
    return (await readJsonBody(response)) as T
  }

  // Retry once on rate limit when a retry hint is present.
  if (response.status === 429 || response.status === 403) {
    const retryAfter = response.headers.get('retry-after')
    const delayMs = retryAfter ? Number(retryAfter) * 1000 : 1_000
    if (Number.isFinite(delayMs) && delayMs > 0 && delayMs <= 10_000) {
      logger.debug('backendFetch.retry', { url, delayMs })
      await new Promise((resolve) => setTimeout(resolve, delayMs))
      try {
        response = await attempt()
        if (response.ok) {
          if (response.status === 204) return undefined as T
          if (raw) return (await response.text()) as unknown as T
          return (await readJsonBody(response)) as T
        }
      } catch (error) {
        throw createBackendError('backend_unreachable', String(error), 0, true)
      }
    }
  }

  const responseBody = await readJsonBody(response)
  throw classifyBackendError(responseBody as { error?: string; message?: string }, response.status)
}

/** Determines whether an error is a backend error surfaced by this transport. */
export function isStoreBackendError(error: unknown): error is StoreBackendError {
  return error instanceof Error && (error as StoreBackendError).name === 'StoreBackendError'
}

export type { BACKEND_ORIGIN }
