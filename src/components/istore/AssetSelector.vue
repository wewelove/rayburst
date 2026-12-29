<script setup lang="ts">
/** @fileoverview Release asset list with per-asset browser download links. */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { NButton, NIcon, NEmpty, NText, NTag } from 'naive-ui'
import { DownloadOutline, CubeOutline } from '@vicons/ionicons5'
import type { ReleaseDTO } from '@shared/types'

const props = defineProps<{ release: ReleaseDTO | null }>()
const { t } = useI18n()

const assets = computed(() => props.release?.assets ?? [])

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  const units = ['KB', 'MB', 'GB', 'TB']
  let size = bytes / 1024
  let unitIndex = 0
  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024
    unitIndex++
  }
  return `${size.toFixed(1)} ${units[unitIndex]}`
}
</script>

<template>
  <div class="asset-selector">
    <div class="asset-selector__header">
      <NIcon size="18" color="var(--m3-primary)"><CubeOutline /></NIcon>
      <NText strong size="medium">{{ t('istore.assets') }}</NText>
    </div>
    <div v-if="assets.length" class="asset-list">
      <div v-for="asset in assets" :key="asset.githubAssetId" class="asset-list__item">
        <div class="asset-list__info">
          <NText size="small">{{ asset.name }}</NText>
          <div class="asset-list__meta">
            <NTag size="small" :bordered="false" type="info">{{ formatSize(asset.size) }}</NTag>
            <span v-if="asset.contentType" class="asset-list__content-type">{{ asset.contentType }}</span>
          </div>
        </div>
        <a
          v-if="asset.browserDownloadUrl"
          :href="asset.browserDownloadUrl"
          target="_blank"
          rel="noopener noreferrer"
          class="asset-list__link"
        >
          <NButton type="primary" size="small" ghost>
            <NIcon size="14"><DownloadOutline /></NIcon>
            {{ t('istore.download') }}
          </NButton>
        </a>
      </div>
    </div>
    <NEmpty v-else :show-image="false">
      <template #default>{{ t('istore.no-assets') }}</template>
    </NEmpty>
  </div>
</template>

<style scoped>
.asset-selector {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.asset-selector__header {
  display: flex;
  align-items: center;
  gap: 8px;
}
.asset-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.asset-list__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 14px;
  border: 1px solid var(--panel-border);
  border-radius: var(--radius-md);
  background: var(--m3-surface-container-lowest);
}
.asset-list__info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.asset-list__meta {
  display: flex;
  align-items: center;
  gap: 10px;
}
.asset-list__content-type {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.asset-list__link {
  flex-shrink: 0;
  text-decoration: none;
}
</style>
