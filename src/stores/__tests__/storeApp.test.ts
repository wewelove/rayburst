import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useStoreAppStore } from '@/stores/store/storeApp'

describe('storeApp', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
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
})
