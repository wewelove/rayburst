/** @fileoverview storeReviews tests (backendFetch mocked). */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useStoreReviewsStore } from '@/stores/store/storeReviews'
import { backendFetch } from '@/api/store/backend'

vi.mock('@/api/store/backend', () => ({
  backendFetch: vi.fn(),
}))

describe('storeReviews', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.resetAllMocks()
  })

  it('fetchSummaries caches ratings keyed by owner/name', async () => {
    vi.mocked(backendFetch).mockResolvedValueOnce({
      summaries: {
        'komi-store/komi-store': { average: 4.5, count: 100 },
        'user/rayburst': { average: 4.2, count: 50 },
      },
    })
    const store = useStoreReviewsStore()
    await store.fetchSummaries(['komi-store/komi-store', 'user/rayburst'])
    expect(store.summaryFor('komi-store/komi-store')).toEqual({ average: 4.5, count: 100, distribution: undefined })
    expect(store.summaryFor('user/rayburst')).toEqual({ average: 4.2, count: 50, distribution: undefined })
    expect(store.summaryFor('unknown/repo')).toBeNull()
    expect(vi.mocked(backendFetch)).toHaveBeenCalledTimes(1)
    const [path] = vi.mocked(backendFetch).mock.calls[0] as [string]
    expect(path).toBe('/reviews/summaries?r=komi-store%2Fkomi-store&r=user%2Frayburst')
  })

  it('fetchSummaries degrades gracefully on backend failure', async () => {
    vi.mocked(backendFetch).mockRejectedValueOnce(new Error('backend down'))
    const store = useStoreReviewsStore()
    await expect(store.fetchSummaries(['komi-store/komi-store'])).resolves.toBeUndefined()
    expect(store.summaryFor('komi-store/komi-store')).toBeNull()
  })

  it('fetchSummaries with empty keys does not call backend', async () => {
    const store = useStoreReviewsStore()
    await store.fetchSummaries([])
    expect(vi.mocked(backendFetch)).not.toHaveBeenCalled()
    expect(store.byRepo.size).toBe(0)
  })

  it('draft lifecycle: start, update, cancel', () => {
    const store = useStoreReviewsStore()
    store.startDraft('o/x', { average: 3, count: 5 })
    expect(store.pending).toEqual({ rating: 3, text: null })
    store.updateDraft({ rating: 5, text: 'great' })
    expect(store.pending).toEqual({ rating: 5, text: 'great' })
    store.cancelDraft()
    expect(store.pending).toBeNull()
    expect(store.error).toBeNull()
  })

  it('submitDraft defers with a backend error', async () => {
    const store = useStoreReviewsStore()
    store.startDraft('o/x', { average: 0, count: 0 })
    store.updateDraft({ rating: 5 })
    await expect(store.submitDraft('o/x')).rejects.toThrow('deferred to M3.3')
    expect(store.submitting).toBe(false)
    expect(store.pending).toBeNull()
    expect(store.error).toContain('deferred to M3.3')
  })
})
