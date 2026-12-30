<script setup lang="ts">
/** @fileoverview Release asset list with per-asset Rayburst download action. */
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { NButton, NIcon, NEmpty, NText, NTag, NProgress } from 'naive-ui'
import { useMessage } from 'naive-ui'
import { DownloadOutline, CubeOutline, CloudDownloadOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import type { ReleaseDTO, AssetDTO } from '@shared/types'

const props = defineProps<{
  release: ReleaseDTO | null
  appId: number | null
  owner?: string
  repo?: string
}>()
const { t } = useI18n()
const store = useIStoreStore()
const message = useMessage()

const assets = computed(() => props.release?.assets ?? [])
const recommendation = computed(() => store.matchResult?.recommended ?? null)
const needsManualSelection = computed(() => store.matchResult?.needsManualSelection ?? false)

watch(
  () => [props.owner, props.repo, props.release?.tagName],
  ([owner, repo, tag]) => {
    store.matchResult = null
    if (owner && repo && tag) {
      void store.matchAssets({ owner: String(owner), repo: String(repo), tag: String(tag) })
    }
  },
  { immediate: true },
)

function assetRecommended(id: number): boolean {
  return recommendation.value?.githubAssetId === id
}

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

const downloadState = ref<Record<number, { status: string; progress: number }>>({})

function assetState(asset: AssetDTO) {
  return downloadState.value[asset.githubAssetId] ?? { status: 'idle', progress: 0 }
}

async function handleDownload(asset: AssetDTO) {
  if (!props.appId) {
    message.warning(t('istore.add-to-library-first'))
    return
  }
  const existing = assetState(asset)
  if (existing.status === 'downloading' || existing.status === 'complete') return

  downloadState.value = { ...downloadState.value, [asset.githubAssetId]: { status: 'downloading', progress: 0 } }

  try {
    await store.startDownload({
      downloadUrl: asset.browserDownloadUrl,
      fileName: asset.name,
      appId: props.appId,
      releaseId: props.release?.githubReleaseId,
      assetId: asset.githubAssetId,
    })
    downloadState.value = {
      ...downloadState.value,
      [asset.githubAssetId]: { status: 'downloading', progress: 0 },
    }
    await store.listDownloads()
    downloadState.value = {
      ...downloadState.value,
      [asset.githubAssetId]: { status: 'complete', progress: 100 },
    }
    message.success(t('istore.download-started'))
  } catch {
    downloadState.value = {
      ...downloadState.value,
      [asset.githubAssetId]: { status: 'error', progress: 0 },
    }
    message.error(t('istore.download-failed'))
  }
}
</script>

<template>
  <div class="asset-selector">
    <div class="asset-selector__header">
      <NIcon size="18" color="var(--m3-primary)"><CubeOutline /></NIcon>
      <NText strong size="medium">{{ t('istore.assets') }}</NText>
    </div>
    <div v-if="store.matchResult" class="asset-selector__match">
      <NText size="small" :depth="needsManualSelection ? 2 : 1">
        {{ store.matchResult.reason }}
      </NText>
    </div>
    <div v-if="assets.length" class="asset-list">
      <div
        v-for="asset in assets"
        :key="asset.githubAssetId"
        class="asset-list__item"
        :class="{ 'asset-list__item--recommended': assetRecommended(asset.githubAssetId) }"
      >
        <div class="asset-list__info">
          <NText size="small"
            >{{ asset.name }}
            <NTag v-if="assetRecommended(asset.githubAssetId)" size="tiny" type="success">{{
              t('istore.recommended')
            }}</NTag></NText
          >
          <div class="asset-list__meta">
            <NTag size="small" :bordered="false" type="info">{{ formatSize(asset.size) }}</NTag>
            <span v-if="asset.contentType" class="asset-list__content-type">{{ asset.contentType }}</span>
          </div>
        </div>
        <div class="asset-list__actions">
          <NButton
            v-if="props.appId"
            type="primary"
            size="small"
            :disabled="assetState(asset).status !== 'idle'"
            :loading="assetState(asset).status === 'downloading'"
            @click="() => handleDownload(asset)"
          >
            <NIcon size="14"><CloudDownloadOutline /></NIcon>
            {{ assetState(asset).status === 'downloading' ? t('istore.downloading') : t('istore.download') }}
          </NButton>
          <NProgress
            v-else-if="assetState(asset).status === 'downloading'"
            type="line"
            :percentage="assetState(asset).progress"
            :show-indicator="false"
            class="asset-list__progress"
          />
          <NButton v-else type="primary" size="small" disabled>
            <NIcon size="14"><DownloadOutline /></NIcon>
            {{ t('istore.add-to-library-first') }}
          </NButton>
          <a
            v-if="!props.appId && asset.browserDownloadUrl"
            :href="asset.browserDownloadUrl"
            target="_blank"
            rel="noopener noreferrer"
            class="asset-list__browser-link"
          >
            <NButton type="default" size="small" ghost>
              <NIcon size="14"><DownloadOutline /></NIcon>
              {{ t('istore.open-browser') }}
            </NButton>
          </a>
        </div>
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
.asset-selector__match {
  padding: 6px 10px;
  border-radius: var(--radius-sm);
  background: var(--m3-surface-container-low);
}
.asset-list__item--recommended {
  border-color: var(--m3-primary);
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
.asset-list__actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}
.asset-list__progress {
  width: 120px;
}
.asset-list__browser-link {
  flex-shrink: 0;
  text-decoration: none;
}
</style>
