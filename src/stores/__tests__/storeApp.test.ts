import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useStoreAppStore } from '@/stores/store/storeApp'
import { backendFetch } from '@/api/store/backend'

vi.mock('@/api/store/backend', () => ({
  backendFetch: vi.fn(),
}))

describe('storeApp', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.resetAllMocks()
  })

  it('starts with the backend considered available and unprobed', () => {
    const store = useStoreAppStore()
    expect(store.backendAvailable).toBe(true)
    expect(store.backendProbedAt).toBe(0)
    expect(store.isOffline).toBe(false)
  })

  it('marks the backend unavailable and flips the offline computed', () => {
    const store = useStoreAppStore()
    store.markBackendUnavailable()
    expect(store.backendAvailable).toBe(false)
    expect(store.isOffline).toBe(true)
    expect(store.backendProbedAt).toBeGreaterThan(0)
  })

  it('recovers to available after a successful probe', () => {
    const store = useStoreAppStore()
    store.markBackendUnavailable()
    store.markBackendAvailable()
    expect(store.backendAvailable).toBe(true)
    expect(store.isOffline).toBe(false)
  })

  it('probeBackend marks available on healthy status', async () => {
    vi.mocked(backendFetch).mockResolvedValueOnce({ status: 'healthy' })
    const store = useStoreAppStore()
    const ok = await store.probeBackend()
    expect(ok).toBe(true)
    expect(store.backendAvailable).toBe(true)
    expect(store.backendProbedAt).toBeGreaterThan(0)
    expect(vi.mocked(backendFetch).mock.calls[0][0]).toBe('/health')
  })

  it('probeBackend marks available on ok status', async () => {
    vi.mocked(backendFetch).mockResolvedValueOnce({ status: 'ok' })
    const store = useStoreAppStore()
    const ok = await store.probeBackend()
    expect(ok).toBe(true)
    expect(store.backendAvailable).toBe(true)
  })

  it('probeBackend marks unavailable on non-ok status', async () => {
    vi.mocked(backendFetch).mockResolvedValueOnce({ status: 'degraded' })
    const store = useStoreAppStore()
    const ok = await store.probeBackend()
    expect(ok).toBe(false)
    expect(store.backendAvailable).toBe(false)
  })

  it('probeBackend marks unavailable when backendFetch throws', async () => {
    vi.mocked(backendFetch).mockRejectedValueOnce(new Error('network down'))
    const store = useStoreAppStore()
    const ok = await store.probeBackend()
    expect(ok).toBe(false)
    expect(store.backendAvailable).toBe(false)
  })
})
