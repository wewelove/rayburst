/**
 * @fileoverview Pinia store for the store library: acquired application records
 * and update checks. Reads/writes go through native SQLite store commands.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { logger } from '@shared/logger'
import type { StoreInstalledRecord } from '@shared/store/types'

export interface RecordInstalledParams {
  owner: string
  name: string
  releaseTag?: string
  assetName?: string
  checksumOk?: boolean | null
  source?: string
}

export const useStoreLibraryStore = defineStore('storeLibrary', () => {
  const installed = ref<StoreInstalledRecord[]>([])
  const loaded = ref(false)
  const loading = ref(false)
  const error = ref<string | null>(null)

  const installedCount = computed(() => installed.value.length)

  /** Loads all acquired application records from native storage. */
  async function load(): Promise<void> {
    if (loaded.value || loading.value) return
    loading.value = true
    error.value = null
    try {
      installed.value = await invoke<StoreInstalledRecord[]>('store_list_installed')
      loaded.value = true
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
      logger.warn('storeLibrary.load', e)
    } finally {
      loading.value = false
    }
  }

  /** Adds or updates an acquired application record. */
  async function recordInstalled(params: RecordInstalledParams): Promise<void> {
    const record: StoreInstalledRecord = {
      id: 0,
      owner: params.owner,
      name: params.name,
      release_tag: params.releaseTag ?? null,
      asset_name: params.assetName ?? null,
      checksum_ok: params.checksumOk ?? null,
      acquired_at: null,
      source: params.source ?? 'manual',
    }
    await invoke<number>('store_upsert_installed', { installed: record })
    // Refresh the local list so the library reflects the change immediately.
    await load()
  }

  /** Removes an acquired application record. */
  async function remove(id: number): Promise<void> {
    await invoke('store_remove_installed', { id })
    installed.value = installed.value.filter((item) => item.id !== id)
  }

  /** Refreshes from native storage, marking loading/error state. */
  async function refresh(): Promise<void> {
    loading.value = true
    error.value = null
    try {
      installed.value = await invoke<StoreInstalledRecord[]>('store_list_installed')
      loaded.value = true
    } catch (e) {
      error.value = e instanceof Error ? e.message : String(e)
      logger.warn('storeLibrary.refresh', e)
    } finally {
      loading.value = false
    }
  }

  return { installed, loaded, loading, error, installedCount, load, recordInstalled, remove, refresh }
})
