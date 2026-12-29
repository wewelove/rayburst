<script setup lang="ts">
/** @fileoverview iStore download center: list, progress, and control of downloads. */
import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { NSpace, NButton, NEmpty, NSpin, NText, NTag, NProgress } from 'naive-ui'
import { useMessage } from 'naive-ui'
import { useIStoreStore } from '@/stores/istore'
import type { DownloadDTO } from '@shared/types'

const { t } = useI18n()
const store = useIStoreStore()
const message = useMessage()

const downloads = store.downloads
const downloadsLoading = store.downloadsLoading

async function loadDownloads() {
  await store.listDownloads()
}

async function cancelDownload(download: DownloadDTO) {
  if (download.aria2Gid) {
    await store.cancelDownload(download.aria2Gid)
    await store.listDownloads()
  }
}

async function verifyDownload(download: DownloadDTO) {
  if (!download.filePath) {
    message.warning(t('istore.no-file-path'))
    return
  }
  const ok = await store.verifyDownload({ id: download.id, expectedSha256: undefined })
  if (ok) {
    message.success(t('istore.verified-ok'))
  } else {
    message.error(t('istore.verified-failed'))
  }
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
    case 'cancelled':
      return 'warning'
    default:
      return 'default'
  }
}

watch(
  () => store.downloadsLoading,
  (loading) => {
    if (!loading) loadDownloads()
  },
  { immediate: true },
)
</script>

<template>
  <div class="download-center-view">
    <NSpace :size="12" class="download-center-view__toolbar" style="margin-bottom: 16px">
      <NButton type="primary" size="small" icon="download" @click="loadDownloads">
        {{ t('istore.refresh') }}
      </NButton>
    </NSpace>

    <NSpin v-if="downloadsLoading" class="download-center-view__spin">
      <div v-if="downloads.length === 0 && !downloadsLoading" class="download-center-view__empty">
        <NEmpty :show-image="false">
          <template #default>{{ t('istore.no-downloads') }}</template>
        </NEmpty>
      </div>

      <div v-else class="download-center-view__list">
        <div v-for="download of downloads" :key="download.id" class="download-center-view__item">
          <div class="download-center-view__info">
            <NText strong size="medium">{{ download.filePath?.split('/').pop() ?? download.id }}</NText>
            <NText type="secondary" size="small">{{ download.aria2Gid ?? '-' }}</NText>
          </div>
          <div class="download-center-view__meta">
            <NTag size="small" :type="statusTagColor(download.status)">
              {{ statusLabel(download.status) }}
            </NTag>
            <span class="download-center-view__progress-text">
              {{ download.totalBytes > 0 ? Math.round((download.downloadedBytes / download.totalBytes) * 100) : 0 }}%
            </span>
          </div>
          <div class="download-center-view__progress">
            <NProgress
              type="line"
              :percentage="
                download.totalBytes > 0 ? Math.round((download.downloadedBytes / download.totalBytes) * 100) : 0
              "
              :show-indicator="false"
            />
          </div>
          <div class="download-center-view__actions">
            <NButton
              v-if="download.status === 'downloading'"
              size="small"
              type="warning"
              ghost
              icon="pause"
              @click="cancelDownload(download)"
            >
              {{ t('istore.cancel') }}
            </NButton>
            <NButton
              v-else-if="download.status === 'complete'"
              size="small"
              type="success"
              icon="checkmark-circle"
              @click="verifyDownload(download)"
            >
              {{ t('istore.verify') }}
            </NButton>
            <NButton
              v-if="download.status === 'error' || download.status === 'cancelled'"
              size="small"
              type="error"
              ghost
              icon="close-circle"
              @click="cancelDownload(download)"
            >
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
