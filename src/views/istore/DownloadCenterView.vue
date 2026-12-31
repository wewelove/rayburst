<script setup lang="ts">
/** @fileoverview iStore download center: records, live Aria2 speed/ETA, progress and controls. */
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NEmpty, NSpin, NText, NTag, NProgress, NAlert, NPagination, useMessage } from 'naive-ui'
import { useIStoreStore } from '@/stores/istore'
import { bytesToSize } from '@shared/utils/format'
import { getErrorMessage } from '@shared/utils/errorMessage'
import type { DownloadDTO } from '@shared/types'

const { t } = useI18n()
const router = useRouter()
const store = useIStoreStore()
const message = useMessage()

const PAGE_SIZE = 20
const page = ref(1)
const errorMessage = ref<string | null>(null)
let timer: ReturnType<typeof setInterval> | null = null

const pageCount = computed(() => Math.max(1, Math.ceil(store.downloads.length / PAGE_SIZE)))
const currentPage = computed(() => Math.min(page.value, pageCount.value))
const visibleDownloads = computed(() => {
  const start = (currentPage.value - 1) * PAGE_SIZE
  return store.downloads.slice(start, start + PAGE_SIZE)
})

async function loadDownloads(): Promise<void> {
  try {
    await store.listDownloads()
    errorMessage.value = null
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
}

function runAction(action: () => Promise<void>): void {
  void action().catch((error: unknown) => message.error(getErrorMessage(error)))
}

function fileName(download: DownloadDTO): string {
  return download.filePath?.split(/[\\/]/).pop() ?? download.id
}

function progressOf(item: DownloadDTO): number {
  return item.totalBytes > 0 ? Math.min(100, Math.round((item.downloadedBytes / item.totalBytes) * 100)) : 0
}

function formatSpeed(bytesPerSecond: number): string {
  if (bytesPerSecond <= 0) return '0 B/s'
  return `${bytesToSize(bytesPerSecond)}/s`
}

function formatEta(seconds?: number): string {
  if (seconds === undefined || seconds <= 0) return t('istore.eta-unknown')
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  const secs = seconds % 60
  if (hours > 0) return `${hours}:${String(minutes).padStart(2, '0')}:${String(secs).padStart(2, '0')}`
  return `${minutes}:${String(secs).padStart(2, '0')}`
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

function openDetail(appId?: number): void {
  const app = store.library.find((item) => item.id === appId)
  if (app) {
    void router.push({ name: 'istore-app-detail', params: { owner: app.owner, repo: app.repo || app.name } })
  }
}

async function verifyDownload(item: DownloadDTO): Promise<void> {
  const ok = await store.verifyDownload({ id: item.id, expectedSha256: undefined })
  if (ok) {
    message.success(t('istore.verified-ok'))
  } else {
    message.error(t('istore.verified-failed'))
  }
}

onMounted(() => {
  void loadDownloads()
  timer = setInterval(() => void loadDownloads(), 2000)
})

onUnmounted(() => {
  if (timer !== null) clearInterval(timer)
})
</script>

<template>
  <div class="download-center-view">
    <div class="download-center-view__toolbar">
      <NButton type="primary" size="small" :loading="store.downloadsLoading" @click="loadDownloads">
        {{ t('istore.refresh') }}
      </NButton>
    </div>

    <NSpin :show="store.downloadsLoading" class="download-center-view__spin">
      <NAlert v-if="errorMessage" type="error" class="download-center-view__error">{{ errorMessage }}</NAlert>

      <div v-else-if="visibleDownloads.length === 0 && !store.downloadsLoading" class="download-center-view__empty">
        <NEmpty :show-image="false">{{ t('istore.no-downloads') }}</NEmpty>
      </div>

      <div v-else class="download-center-view__list">
        <article v-for="download in visibleDownloads" :key="download.id" class="download-center-view__item">
          <div class="download-center-view__main">
            <div class="download-center-view__title-row">
              <NText strong size="medium">{{ fileName(download) }}</NText>
              <NTag size="small" :type="statusTagColor(download.status)" :bordered="false">
                {{ statusLabel(download.status) }}
              </NTag>
              <NText v-if="download.errorMessage" type="error" size="small">{{ download.errorMessage }}</NText>
            </div>
            <div class="download-center-view__details">
              <span v-if="download.appName">
                {{ t('istore.application') }}:
                <button type="button" class="download-center-view__link" @click="openDetail(download.appId)">
                  {{ download.appName }}
                </button>
              </span>
              <span v-if="download.releaseTag">{{ t('istore.release') }}: {{ download.releaseTag }}</span>
              <span>{{ t('istore.file-size') }}: {{ bytesToSize(download.totalBytes) }}</span>
              <span>{{ t('istore.speed') }}: {{ formatSpeed(download.downloadSpeed) }}</span>
              <span v-if="download.status === 'downloading'">
                {{ t('istore.remaining-time') }}: {{ formatEta(download.remainingTime) }}
              </span>
            </div>
          </div>
          <div class="download-center-view__progress">
            <NProgress type="line" :percentage="progressOf(download)" :show-indicator="false" />
            <span class="download-center-view__progress-text">{{ progressOf(download) }}%</span>
          </div>
          <div class="download-center-view__actions">
            <NButton
              v-if="download.status === 'downloading'"
              size="small"
              type="warning"
              ghost
              @click="runAction(() => store.pauseDownload(download.id))"
            >
              {{ t('istore.pause') }}
            </NButton>
            <NButton
              v-else-if="download.status === 'paused'"
              size="small"
              type="primary"
              ghost
              @click="runAction(() => store.resumeDownload(download.id))"
            >
              {{ t('istore.resume') }}
            </NButton>
            <NButton
              v-if="download.status === 'downloading' || download.status === 'paused'"
              size="small"
              type="error"
              ghost
              @click="runAction(() => store.cancelDownload(download.id))"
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
            <NButton size="small" type="error" ghost @click="runAction(() => store.removeDownload(download.id))">
              {{ t('istore.remove') }}
            </NButton>
          </div>
        </article>
      </div>
    </NSpin>

    <div v-if="pageCount > 1" class="download-center-view__pagination">
      <NPagination
        :page="currentPage"
        :page-size="PAGE_SIZE"
        :page-count="pageCount"
        size="small"
        @update:page="page = $event"
      />
    </div>
  </div>
</template>

<style scoped>
.download-center-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: 8px var(--content-gutter) 0;
}
.download-center-view__toolbar {
  flex-shrink: 0;
  margin-bottom: 12px;
}
.download-center-view__spin {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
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
  gap: 16px;
  padding: 12px 16px;
  border: 1px solid var(--panel-border);
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container-lowest);
}
.download-center-view__main {
  flex: 1;
  min-width: 0;
}
.download-center-view__title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.download-center-view__details {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 4px;
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
.download-center-view__link {
  border: 0;
  padding: 0;
  background: none;
  cursor: pointer;
  color: var(--m3-primary);
  font-size: inherit;
}
.download-center-view__progress {
  flex-shrink: 0;
  width: 200px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.download-center-view__progress-text {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
  text-align: right;
}
.download-center-view__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
  max-width: 300px;
  justify-content: flex-end;
}
.download-center-view__empty,
.download-center-view__error {
  padding: 16px 0;
}
.download-center-view__pagination {
  flex-shrink: 0;
  display: flex;
  justify-content: center;
  padding-top: 12px;
}
@media (max-width: 760px) {
  .download-center-view__item {
    flex-wrap: wrap;
  }
  .download-center-view__progress,
  .download-center-view__actions {
    width: 100%;
    max-width: none;
    justify-content: flex-start;
  }
}
</style>
