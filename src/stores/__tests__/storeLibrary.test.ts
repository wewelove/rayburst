import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useStoreLibraryStore } from '@/stores/store/storeLibrary'
import type { StoreInstalledRecord } from '@shared/store/types'

const mockedInvoke = vi.fn()

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => mockedInvoke(...args),
}))

vi.mock('@shared/logger', () => ({
  logger: { info: vi.fn(), warn: vi.fn(), debug: vi.fn(), error: vi.fn() },
}))

const record: StoreInstalledRecord = {
  id: 1,
  owner: 'owner',
  name: 'repo',
  release_tag: 'v1.0.0',
  asset_name: 'app.deb',
  checksum_ok: true,
  acquired_at: '2026-01-01T00:00:00Z',
  source: 'manual',
}

describe('storeLibrary', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    mockedInvoke.mockReset()
  })

  it('loads installed records once and deduplicates concurrent loads', async () => {
    mockedInvoke.mockResolvedValue([record])
    const store = useStoreLibraryStore()
    const first = store.load()
    const second = store.load()
    await Promise.all([first, second])
    expect(mockedInvoke).toHaveBeenCalledTimes(1)
    expect(store.installed).toEqual([record])
    expect(store.loaded).toBe(true)
  })

  it('records a new install via upsert and refreshes the list', async () => {
    mockedInvoke.mockResolvedValue(2)
    const store = useStoreLibraryStore()
    // First load returns the new record after upsert.
    mockedInvoke.mockImplementation(async () => [record])
    await store.recordInstalled({
      owner: 'owner',
      name: 'repo',
      releaseTag: 'v1.0.0',
      assetName: 'app.deb',
      checksumOk: true,
    })
    expect(mockedInvoke).toHaveBeenCalledWith('store_upsert_installed', {
      installed: expect.objectContaining({ owner: 'owner', name: 'repo' }),
    })
    expect(store.installed).toEqual([record])
  })

  it('removes a record by id', async () => {
    mockedInvoke.mockResolvedValue(undefined)
    const store = useStoreLibraryStore()
    store.installed = [record]
    await store.remove(1)
    expect(mockedInvoke).toHaveBeenCalledWith('store_remove_installed', { id: 1 })
    expect(store.installed).toEqual([])
  })
})
