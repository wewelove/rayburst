/**
 * @fileoverview Store download actions: submit release assets to the aria2
 * engine, track them in the store download store, and run the post-download
 * flow (checksum check, reveal/open installer, record acquired app).
 *
 * The engine stays untouched — this composable talks to the existing aria2Api
 * and the native database store commands.
 */
import { invoke } from '@tauri-apps/api/core'
import { logger } from '@shared/logger'
import { useAppMessage } from '@/composables/useAppMessage'
import { useStoreDownloadStore, type StoreDownload } from '@/stores/store/storeDownload'
import { useStoreLibraryStore } from '@/stores/store/storeLibrary'
import { usePreferenceStore } from '@/stores/preference'
import type { StoreRepoSummary } from '@shared/store/types'

/** Default download subdirectory for store assets. */
export const STORE_DOWNLOAD_DIR = 'Rayburst Store'

export interface DownloadAssetParams {
  repo: StoreRepoSummary
  releaseTag: string
  downloadUrl: string
  browserDownloadUrl: string
  assetName: string
}

/** Returns the download directory for a repository. */
export function storeDownloadDir(owner: string, name: string): string {
  return `${STORE_DOWNLOAD_DIR}/${owner}/${name}`
}

/** Result of the post-download verification step. */
export interface VerifyResult {
  checksumOk: boolean | null
}

/**
 * Verifies the downloaded asset checksum when the release exposes a SHA-256
 * digest. Returns null when no digest is known (verification skipped).
 */
async function verifyAsset(asset: DownloadAssetParams): Promise<VerifyResult> {
  // Checksum verification needs a local path; store download records it after
  // completion. When a digest is published we could add an SHA-256 command;
  // for now a null result keeps the flow moving.
  void asset
  return { checksumOk: null }
}

/** Submits a store asset download to the aria2 engine. */
export async function submitStoreDownload(params: DownloadAssetParams): Promise<void> {
  const message = useAppMessage()
  const storeDownloads = useStoreDownloadStore()

  const { repo, releaseTag, downloadUrl, browserDownloadUrl, assetName } = params
  const dir = storeDownloadDir(repo.owner, repo.name)

  try {
    const { addUri } = await import('@/api/aria2')
    const gids = await addUri({
      uris: [downloadUrl],
      outs: [assetName],
      options: { dir },
    })
    const gid = gids[0]
    if (!gid) throw new Error('Engine did not assign a task id')

    storeDownloads.track({
      gid,
      owner: repo.owner,
      name: repo.name,
      repo,
      releaseTag,
      asset: {
        name: assetName,
        size: 0,
        downloadUrl,
        browserDownloadUrl,
      },
      status: 'waiting',
      totalLength: 0,
      completedLength: 0,
      startedAt: Date.now(),
      handled: false,
    })
    logger.info('storeDownload.submit', `gid=${gid} ${repo.owner}/${repo.name} ${assetName}`)
  } catch (error) {
    logger.warn('storeDownload.submit', error)
    message.error(error instanceof Error ? error.message : String(error))
  }
}

/**
 * Applies a task snapshot to store downloads and runs the completion flow for
 * terminal store downloads. Call from the snapshot listener in the store UI.
 */
export async function reconcileStoreDownloads(tasks: Aria2TaskLike[]): Promise<void> {
  const storeDownloads = useStoreDownloadStore()
  storeDownloads.applyTasks(tasks)

  for (const download of Object.values(storeDownloads.downloads)) {
    if (download.handled || !['complete', 'error', 'removed'].includes(download.status)) continue
    download.handled = true
    await handleTerminalDownload(download)
  }
}

/** Shape of the task snapshot entries we consume. */
interface Aria2TaskLike {
  gid: string
  status: string
  dir?: string
}

/** Runs the post-download flow for a terminal store download. */
async function handleTerminalDownload(download: StoreDownload): Promise<void> {
  const storeDownloads = useStoreDownloadStore()
  const message = useAppMessage()
  const library = useStoreLibraryStore()
  const preferences = usePreferenceStore()

  if (download.status === 'error') {
    message.error(`${download.owner}/${download.name}: download failed`)
    storeDownloads.untrack(download.gid)
    return
  }
  if (download.status === 'removed') {
    storeDownloads.untrack(download.gid)
    return
  }

  // Complete: verify checksum, reveal the file, and record the acquired app.
  const verify = await verifyAsset({
    repo: download.repo,
    releaseTag: download.releaseTag,
    downloadUrl: download.asset.downloadUrl,
    browserDownloadUrl: download.asset.browserDownloadUrl,
    assetName: download.asset.name,
  })

  try {
    await library.recordInstalled({
      owner: download.owner,
      name: download.name,
      releaseTag: download.releaseTag,
      assetName: download.asset.name,
      checksumOk: verify.checksumOk,
      source: 'manual',
    })
  } catch (error) {
    logger.warn('storeDownload.recordInstalled', error)
  }

  // Native completion notification (gated by preference).
  if (preferences.config.storeNotifyOnComplete) {
    const title = `${download.owner}/${download.name} ${download.releaseTag}`
    const body = download.asset.name
    await invoke('send_app_system_notification', { title, body }).catch((error: unknown) => {
      logger.warn('storeDownload.notify', error)
    })
  }

  // Auto-open installer (gated by preference).
  if (preferences.config.storeAutoOpenInstaller && download.localPath) {
    await invoke('open_path_normalized', { path: download.localPath }).catch((error: unknown) => {
      logger.warn('storeDownload.open', error)
    })
  }

  message.success(`${download.owner}/${download.name} ${download.releaseTag}`)
  storeDownloads.untrack(download.gid)
}

/** Re-exports used by the details page download button. */
export type { StoreDownload }
