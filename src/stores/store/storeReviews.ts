/**
 * @fileoverview Pinia store for store reviews/ratings. Reading ratings uses the
 * Komi backend `/v1/reviews/summaries` endpoint (public read, no token required)
 * and degrades gracefully when the backend is unavailable. Writing requires a
 * signed-in session and is deferred until the backend write path is wired in;
 * writes degrade gracefully until then.
 */
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { createKomiBackendClient } from '@/api/store/backendClient'
import { logger } from '@shared/logger'
import type { StoreRatingSummary } from '@shared/store/types'

/** Key used to index ratings by repository: `owner/name`. */
type RepoKey = string

/** Pending rating the user is composing for a repository. */
interface PendingRating {
  rating: number
  text: string | null
}

export const useStoreReviewsStore = defineStore('storeReviews', () => {
  /** Cached rating summaries keyed by `owner/name`. */
  const byRepo = ref<Map<RepoKey, StoreRatingSummary>>(new Map())
  /** Rating the current user is composing (not yet submitted). */
  const pending = ref<PendingRating | null>(null)
  /** True while a submit is in flight. */
  const submitting = ref(false)
  /** Last submit error, if any. */
  const error = ref<string | null>(null)

  const backend = createKomiBackendClient()

  /** Returns the cached rating summary for a repository, if any. */
  function summaryFor(key: RepoKey): StoreRatingSummary | null {
    return byRepo.value.get(key) ?? null
  }

  /** Caches a rating summary returned by the backend/API. */
  function setSummary(key: RepoKey, summary: StoreRatingSummary): void {
    byRepo.value.set(key, summary)
  }

  /**
   * Fetches rating summaries for the given repository keys from the Komi backend
   * (`GET /v1/reviews/summaries`). Degrades gracefully: on failure the caller
   * sees no rating for those repositories.
   */
  async function fetchSummaries(keys: string[]): Promise<void> {
    if (keys.length === 0) return
    try {
      const response = await backend.reviewSummaries(keys)
      for (const [key, summary] of Object.entries(response.summaries)) {
        setSummary(key, {
          average: summary.average ?? 0,
          count: summary.count,
          distribution: undefined,
        })
      }
    } catch (err) {
      logger.warn('storeReviews.fetchSummaries', err)
    }
  }

  /** Begins composing a rating for a repository. */
  function startDraft(_key: RepoKey, initial: StoreRatingSummary | null): void {
    pending.value = {
      rating: initial?.average ?? 0,
      text: null,
    }
    error.value = null
  }

  /** Updates the draft rating/text. */
  function updateDraft(params: { rating?: number; text?: string | null }): void {
    if (!pending.value) return
    if (params.rating !== undefined) pending.value.rating = params.rating
    if (params.text !== undefined) pending.value.text = params.text
  }

  /** Clears the draft without submitting. */
  function cancelDraft(): void {
    pending.value = null
    error.value = null
  }

  /** Submits the draft rating to the backend. Degrades gracefully offline. */
  async function submitDraft(_key: RepoKey): Promise<void> {
    if (!pending.value) return
    submitting.value = true
    error.value = null
    try {
      // Backend-mediated write: the Komi /v1/reviews endpoint resolves the
      // session token and persists the rating. Deferred until M3.3.
      throw new Error('Review submission requires a backend (deferred to M3.3)')
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
      logger.warn('storeReviews.submitDraft', err)
      throw err
    } finally {
      submitting.value = false
      pending.value = null
    }
  }

  /** Clears all cached summaries (e.g. on logout). */
  function clear(): void {
    byRepo.value.clear()
    pending.value = null
    error.value = null
  }

  return {
    byRepo,
    summaryFor,
    pending,
    submitting,
    error,
    setSummary,
    fetchSummaries,
    startDraft,
    updateDraft,
    cancelDraft,
    submitDraft,
    clear,
  }
})
