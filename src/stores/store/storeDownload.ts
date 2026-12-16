/**
 * @fileoverview Pinia store for store downloads: tracks aria2 tasks initiated
 * from the store so completion handling can record acquired apps and open
 * installers. The mapping lives here (not in aria2 meta) to keep the engine
 * untouched and the store concern isolated.
 */
import { defineStore } from 'pinia'
import { computed, reactive } from 'vue'
import { logger } from '@shared/logger'
import type { StoreReleaseAsset, StoreRepoSummary } from '@shared/store/types'

/** A download initiated from the store, keyed by aria2 GID. */
export interface StoreDownload {
  gid: string
  owner: string
  name: string
  repo: StoreRepoSummary
  releaseTag: string
  asset: StoreReleaseAsset
  /** Terminal state observed from the task snapshot. */
  status: 'active' | 'waiting' | 'paused' | 'error' | 'complete' | 'removed'
  /** Local path aria2 is writing to, when known. */
  localPath?: string
  /** Total bytes (numeric, parsed from aria2 strings). */
  totalLength: number
  /** Bytes downloaded so far. */
  completedLength: number
  /** Epoch ms when the download was submitted. */
  startedAt: number
  /** True once the post-download flow (record/open) has been handled. */
  handled: boolean
}

export const useStoreDownloadStore = defineStore('storeDownload', () => {
  /** Downloads by gid; live entries are removed on terminal handling. */
  const downloads = reactive<Record<string, StoreDownload>>({})

  const activeCount = computed(
    () => Object.values(downloads).filter((d) => ['active', 'waiting', 'paused'].includes(d.status)).length,
  )

  function track(download: StoreDownload): void {
    downloads[download.gid] = download
    logger.debug('storeDownload.track', `gid=${download.gid} ${download.owner}/${download.name}`)
  }

  /** Applies an aria2 task snapshot to store-tracked downloads. */
  function applyTasks(tasks: { gid: string; status: string; dir?: string }[]): void {
    for (const task of tasks) {
      const tracked = downloads[task.gid]
      if (!tracked) continue
      tracked.status = task.status as StoreDownload['status']
      if (task.dir) tracked.localPath = task.dir
    }
  }

  /** Marks a download as fully handled and stops tracking it. */
  function untrack(gid: string): void {
    delete downloads[gid]
  }

  /** Lists downloads for a repository, newest first. */
  function forRepo(owner: string, name: string): StoreDownload[] {
    return Object.values(downloads)
      .filter((d) => d.owner === owner && d.name === name)
      .sort((a, b) => b.startedAt - a.startedAt)
  }

  return { downloads, activeCount, track, applyTasks, untrack, forRepo }
})
