<script setup lang="ts">
/** @fileoverview iStore download center: download records, progress, pause/resume/cancel and SHA256 check. */
import { onMounted, onUnmounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { NSpace, NButton, NEmpty, NSpin, NText, NTag, NProgress, useMessage } from 'naive-ui'
import { useIStoreStore } from '@/stores/istore'
import { bytesToSize } from '@shared/utils/format'
import type { DownloadDTO } from '@shared/types'

const { t } = useI18n()
const store = useIStoreStore()
const message = useMessage()

let timer: ReturnType<typeof setInterval> | null = null

function loadDownloads(): void {
  void store.listDownloads()
}

async function runAction(action: () => Promise<void>): Promise<void> {
  try {
    await action()
  } catch (error) {
    message.error(String(error))
  }
}

function pauseDownload(item: DownloadDTO): void {
  void runAction(() => store.pauseDownload(item.id))
}

function resumeDownload(item: DownloadDTO): void {
  void runAction(() => store.resumeDownload(item.id))
}

function cancelDownload(item: DownloadDTO): void {
  void runAction(() => store.cancelDownload(item.id))
}

function removeDownload(item: DownloadDTO): void {
  void runAction(() => store.removeDownload(item.id))
}

async function verifyDownload(item: DownloadDTO): Promise<void> {
  const ok = await store.verifyDownload({ id: item.id, expectedSha256: undefined })
  if (ok) {
    message.success(t('istore.verified-ok'))
  } else {
    message.error(t('istore.verified-failed'))
  }
}

function progressOf(item: DownloadDTO): number {
  return item.totalBytes > 0 ? Math.min(100, Math.round((item.downloadedBytes / item.totalBytes) * 100)) : 0
}

function statusLabel(status: string): string {
  const map: Record<string, string> = {
    downloading: t('istore.downloading'),
    complete: t('istore.complete'),
    error: t('istore.error'),
    cancelled: t('istore.cancelled'),
    paused: t('istore.paused'),
  }
  return map[status] ?? status
}

function statusTagColor(status: string): 'info' | 'success' | 'error' | 'warning' | 'default' {
  switch (status) {
    case 'downloading':
      return 'info'
    case 'complete':
      return 'success'
    case 'error':
      return 'error'
    case 'paused':
    case 'cancelled':
      return 'warning'
    default:
      return 'default'
  }
}

onMounted(() => {
  loadDownloads()
  timer = setInterval(loadDownloads, 2000)
})

onUnmounted(() => {
  if (timer !== null) clearInterval(timer)
})
</script>

<template>
  <div class="download-center-view">
    <NSpace :size="12" class="download-center-view__toolbar" style="margin-bottom: 16px">
      <NButton type="primary" size="small" icon="refresh" @click="loadDownloads">
        {{ t('istore.refresh') }}
      </NButton>
    </NSpace>

    <NSpin :show="store.downloadsLoading" class="download-center-view__spin">
      <div v-if="store.downloads.length === 0 && !store.downloadsLoading" class="download-center-view__empty">
        <NEmpty :show-image="false">
          <template #default>{{ t('istore.no-downloads') }}</template>
        </NEmpty>
      </div>

      <div v-else class="download-center-view__list">
        <div v-for="download of store.downloads" :key="download.id" class="download-center-view__item">
          <div class="download-center-view__info">
            <NText strong size="medium">
              {{ download.filePath?.split(/[\\/]/).pop() ?? download.id }}
            </NText>
            <NText type="secondary" size="small">
              {{ bytesToSize(download.totalBytes) }} · {{ download.errorMessage ?? '' }}
            </NText>
          </div>
          <div class="download-center-view__meta">
            <NTag size="small" :type="statusTagColor(download.status)">
              {{ statusLabel(download.status) }}
            </NTag>
            <span class="download-center-view__progress-text">{{ progressOf(download) }}%</span>
          </div>
          <div class="download-center-view__progress">
            <NProgress type="line" :percentage="progressOf(download)" :show-indicator="false" />
          </div>
          <div class="download-center-view__actions">
            <NButton
              v-if="download.status === 'downloading'"
              size="small"
              type="warning"
              ghost
              @click="pauseDownload(download)"
            >
              {{ t('istore.pause') }}
            </NButton>
            <NButton
              v-else-if="download.status === 'paused'"
              size="small"
              type="primary"
              ghost
              @click="resumeDownload(download)"
            >
              {{ t('istore.resume') }}
            </NButton>
            <NButton
              v-if="download.status === 'downloading' || download.status === 'paused'"
              size="small"
              type="error"
              ghost
              @click="cancelDownload(download)"
            >
              {{ t('istore.cancel') }}
            </NButton>
            <NButton
              v-if="download.status === 'complete'"
              size="small"
              type="success"
              ghost
              @click="verifyDownload(download)"
            >
              {{ t('istore.verify') }}
            </NButton>
            <NButton size="small" type="error" ghost @click="removeDownload(download)">
              {{ t('istore.remove') }}
            </NButton>
          </div>
        </div>
      </div>
    </NSpin>
  </div>
</template>

<style scoped>
.download-center-view {
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.download-center-view__toolbar {
  width: 100%;
}
.download-center-view__spin {
  width: 100%;
  min-height: 0;
}
.download-center-view__list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 100%;
}
.download-center-view__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  border: 1px solid var(--panel-border);
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container-lowest);
}
.download-center-view__info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.download-center-view__meta {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
}
.download-center-view__progress-text {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  white-space: nowrap;
  min-width: 32px;
  text-align: right;
}
.download-center-view__progress {
  flex-shrink: 0;
  width: 200px;
}
.download-center-view__actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.download-center-view__empty {
  padding: 16px;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-sm);
}
</style>
