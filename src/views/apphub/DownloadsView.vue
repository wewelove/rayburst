<script setup lang="ts">
/** @fileoverview Downloads view: AppHub downloads managed through the Aria2 engine. */
import { useI18n } from 'vue-i18n'
import { useAppHubStore } from '@/stores/apphub'
import { NButton, NCard, NEmpty, NTag, NIcon } from 'naive-ui'
import { PauseOutline, PlayOutline, CloseCircleOutline } from '@vicons/ionicons5'

const { t } = useI18n()
const store = useAppHubStore()

const statusLabel = (status: string) => {
  const map: Record<string, string> = {
    pending: t('apphub.download-status-pending'),
    downloading: t('apphub.download-status-downloading'),
    paused: t('apphub.download-status-paused'),
    verifying: t('apphub.download-status-verifying'),
    completed: t('apphub.download-status-completed'),
    failed: t('apphub.download-status-failed'),
    cancelled: t('apphub.download-status-cancelled'),
  }
  return map[status] || status
}
</script>

<template>
  <div class="apphub-downloads">
    <div class="downloads-header">
      <h1>{{ t('apphub.download-center') }}</h1>
    </div>

    <div class="downloads-body">
      <div v-if="store.downloadsLoading" class="downloads-empty">
        <NEmpty />
      </div>
      <div v-else-if="store.downloads.length === 0" class="downloads-empty">
        <div class="empty-icon">⬇️</div>
        <div>{{ t('apphub.no-downloads') }}</div>
      </div>
      <div v-else class="downloads-list">
        <NCard v-for="dl in store.downloads" :key="dl.id" class="download-card" bordered>
          <div class="download-card-header">
            <div class="download-card-name">{{ dl.file_path || t('apphub.unknown-file') }}</div>
            <NTag :bordered="false" :class="`dl-status-${dl.status}`">
              {{ statusLabel(dl.status) }}
            </NTag>
          </div>
          <div class="download-card-progress">
            <div class="download-progress-text">
              {{ dl.total_bytes > 0 ? Math.round((dl.downloaded_bytes / dl.total_bytes) * 100) : 0 }}%
            </div>
            <div class="download-card-meta">
              <span>{{ dl.downloaded_bytes }} / {{ dl.total_bytes }} B</span>
              <span v-if="dl.error_message">{{ dl.error_message }}</span>
            </div>
          </div>
          <div class="download-card-actions">
            <NButton
              v-if="dl.status === 'downloading'"
              size="small"
              type="primary"
              @click="() => void store.stopDownload({ download_id: dl.id })"
            >
              <template #icon>
                <NIcon :size="14"><PauseOutline /></NIcon>
              </template>
              {{ t('apphub.cancel') }}
            </NButton>
            <NButton
              v-else-if="dl.status === 'paused'"
              size="small"
              type="primary"
              @click="
                () =>
                  void store.resumeDl({
                    download_id: dl.id,
                    save_dir: undefined,
                  } as import('@shared/apphub/types').ResumeDownloadInput)
              "
            >
              <template #icon>
                <NIcon :size="14"><PlayOutline /></NIcon>
              </template>
              {{ t('apphub.resume') }}
            </NButton>
            <NButton
              v-else-if="dl.status === 'failed'"
              size="small"
              type="primary"
              @click="() => void store.stopDownload({ download_id: dl.id })"
            >
              <template #icon>
                <NIcon :size="14"><CloseCircleOutline /></NIcon>
              </template>
              {{ t('apphub.cancel') }}
            </NButton>
          </div>
        </NCard>
      </div>
    </div>
  </div>
</template>

<style scoped>
.apphub-downloads {
  height: 100%;
  display: flex;
  flex-direction: column;
}
.downloads-header {
  padding: 16px;
  border-bottom: 1px solid var(--m3-outline-variant);
}
.downloads-header h1 {
  margin: 0;
  font-size: var(--font-size-lg);
  font-weight: 600;
}
.downloads-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.downloads-empty {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  color: var(--m3-on-surface-variant);
}
.empty-icon {
  font-size: 48px;
  margin-bottom: 8px;
}
.downloads-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
}
.download-card {
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.download-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 8px;
}
.download-card-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.download-card-progress {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
  flex: 1;
  min-width: 0;
}
.download-card-progress :deep(.n-progress) {
  flex: 1;
  min-width: 0;
}
.download-card-meta {
  display: flex;
  gap: 12px;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.download-card-actions {
  display: flex;
  gap: 8px;
  margin-top: auto;
}
.dl-status-downloading {
  color: var(--m3-primary-color, #6200ee);
}
.dl-status-paused {
  color: var(--m3-on-surface-variant);
}
.dl-status-completed {
  color: var(--m3-success-color, #4caf50);
}
.dl-status-failed {
  color: var(--m3-error-color, #f44336);
}
.dl-status-cancelled {
  color: var(--m3-on-surface-variant);
}
</style>
