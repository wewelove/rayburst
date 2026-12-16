import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useStoreDownloadStore, type StoreDownload } from '@/stores/store/storeDownload'

const baseDownload = (overrides: Partial<StoreDownload> = {}): StoreDownload => ({
  gid: 'g1',
  owner: 'komi-store',
  name: 'komi-store',
  repo: {
    owner: 'komi-store',
    name: 'komi-store',
    stars: 24_900,
    forks: 915,
  },
  releaseTag: 'v1.0.0',
  asset: {
    name: 'app.deb',
    size: 1024,
    downloadUrl: 'https://api.github.com/…',
    browserDownloadUrl: 'https://github.com/…',
  },
  status: 'waiting',
  totalLength: 0,
  completedLength: 0,
  startedAt: 1_000,
  handled: false,
  ...overrides,
})

describe('storeDownload', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('tracks and untracks downloads by gid', () => {
    const store = useStoreDownloadStore()
    store.track(baseDownload())
    expect(store.activeCount).toBe(1)
    expect(store.forRepo('komi-store', 'komi-store')).toHaveLength(1)
    store.untrack('g1')
    expect(store.activeCount).toBe(0)
  })

  it('applies snapshot status transitions and terminal cleanup', () => {
    const store = useStoreDownloadStore()
    store.track(baseDownload())
    store.applyTasks([{ gid: 'g1', status: 'active', dir: '/tmp' }])
    expect(store.downloads.g1.status).toBe('active')
    expect(store.downloads.g1.localPath).toBe('/tmp')

    store.applyTasks([{ gid: 'g1', status: 'complete' }])
    expect(store.downloads.g1.status).toBe('complete')
    expect(store.activeCount).toBe(0) // terminal status no longer counts as active
  })

  it('lists downloads for a repo newest first', () => {
    const store = useStoreDownloadStore()
    store.track(baseDownload({ gid: 'old', startedAt: 100 }))
    store.track(baseDownload({ gid: 'new', startedAt: 200 }))
    const list = store.forRepo('komi-store', 'komi-store')
    expect(list.map((d) => d.gid)).toEqual(['new', 'old'])
  })
})
