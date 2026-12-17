<script setup lang="ts">
/** @fileoverview Store library page: acquired apps with download progress and records. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { NButton, NEmpty, NIcon, NSelect, NSkeleton, NTag, NText, useDialog } from 'naive-ui'
import { ChevronBackOutline, ChevronForwardOutline, TrashOutline } from '@vicons/ionicons5'
import { useStoreLibraryStore } from '@/stores/store/storeLibrary'
import { useStoreDownloadStore } from '@/stores/store/storeDownload'
import LinearProgress from '@/components/common/LinearProgress.vue'
import { localeDateTimeFormat } from '@shared/utils/format'

const { t } = useI18n()
const library = useStoreLibraryStore()
const storeDownloads = useStoreDownloadStore()
const dialog = useDialog()

const page = ref(1)
const pageSize = ref('10')

const pageSizeOptions: { label: string; value: string }[] = [
  { label: '10', value: '10' },
  { label: '20', value: '20' },
  { label: '50', value: '50' },
]

const PLATFORMS = ['全部', 'Android', 'Windows', 'macOS', 'Linux', 'iOS'] as const
const selectedPlatform = ref<(typeof PLATFORMS)[number] | null>(null)

const isLoading = computed(() => library.loading && !library.loaded)
const filteredInstalled = computed(() => {
  const platform = selectedPlatform.value
  if (!platform || platform === '全部') return library.installed
  return library.installed.filter((item) => item.platforms?.includes(platform))
})
const installedPage = computed(() =>
  filteredInstalled.value.slice((page.value - 1) * Number(pageSize.value), page.value * Number(pageSize.value)),
)
const pageCount = computed(() => Math.ceil(filteredInstalled.value.length / Number(pageSize.value)) || 1)
const isEmpty = computed(
  () => library.loaded && filteredInstalled.value.length === 0 && storeDownloads.activeCount === 0,
)

function togglePlatform(platform: (typeof PLATFORMS)[number]): void {
  selectedPlatform.value = selectedPlatform.value === platform ? null : platform
  page.value = 1
}

const isPlatformSelected = (platform: (typeof PLATFORMS)[number]) => selectedPlatform.value === platform

function confirmRemove(id: number, label: string): void {
  dialog.warning({
    title: t('store.remove-app-title'),
    content: t('store.remove-app-message', { app: label }),
    positiveText: t('app.confirm'),
    negativeText: t('app.cancel'),
    onPositiveClick: () => void library.remove(id),
  })
}

function prevPage(): void {
  if (page.value > 1) page.value--
}

function nextPage(): void {
  if (page.value < pageCount.value) page.value++
}

onMounted(() => {
  void library.load()
})
</script>

<template>
  <div class="store-library">
    <header v-if="!isEmpty" class="store-library-head">
      <NText depth="3"> {{ library.installedCount }} {{ t('store.acquired') }} </NText>
    </header>

    <section class="store-library-platforms">
      <NTag
        v-for="platform in PLATFORMS"
        :key="platform"
        size="small"
        round
        :class="{ 'store-library-platform-active': isPlatformSelected(platform) }"
        :style="{
          background: isPlatformSelected(platform) ? 'var(--m3-primary-container)' : undefined,
          color: isPlatformSelected(platform) ? 'var(--m3-on-primary-container)' : undefined,
        }"
        @click="togglePlatform(platform)"
      >
        {{ platform }}
      </NTag>
    </section>

    <div v-if="isLoading" class="store-library-loading" aria-busy="true">
      <NSkeleton v-for="i in 4" :key="i" height="56px" class="store-library-skeleton" />
    </div>

    <div v-else-if="isEmpty" class="store-library-empty">
      <NEmpty :description="t('store.library-empty-hint')" />
    </div>

    <div v-else class="store-library-list">
      <!-- Active downloads -->
      <div
        v-for="download in Object.values(storeDownloads.downloads).sort((a, b) => b.startedAt - a.startedAt)"
        :key="download.gid"
        class="store-library-row"
      >
        <div class="store-library-row-main">
          <div class="store-library-row-title">
            <RouterLink :to="{ name: 'store-repo', params: { owner: download.owner, name: download.name } }">
              {{ download.owner }}/{{ download.name }}
            </RouterLink>
          </div>
          <div class="store-library-row-sub">
            <NTag size="tiny" round>{{ download.releaseTag }}</NTag>
            <span>{{ download.asset.name }}</span>
          </div>
        </div>
        <div class="store-library-row-side">
          <div class="store-library-progress">
            <LinearProgress :percentage="0" />
          </div>
          <NText depth="3" class="store-library-status">{{ download.status }}</NText>
        </div>
      </div>

      <!-- Acquired records (paginated) -->
      <div v-for="item in installedPage" :key="item.id" class="store-library-row">
        <div class="store-library-row-main">
          <div class="store-library-row-title">
            <RouterLink :to="{ name: 'store-repo', params: { owner: item.owner, name: item.name } }">
              {{ item.owner }}/{{ item.name }}
            </RouterLink>
          </div>
          <div class="store-library-row-sub">
            <NTag v-if="item.release_tag" size="tiny" round>{{ item.release_tag }}</NTag>
            <span v-if="item.asset_name" class="store-library-asset">{{ item.asset_name }}</span>
            <span v-if="item.acquired_at" class="store-library-date">
              {{ localeDateTimeFormat(item.acquired_at, 'en-US') }}
            </span>
          </div>
        </div>
        <div class="store-library-row-side">
          <NButton
            quaternary
            circle
            size="small"
            :aria-label="t('store.remove-app')"
            @click="confirmRemove(item.id, `${item.owner}/${item.name}`)"
          >
            <template #icon><TrashOutline /></template>
          </NButton>
        </div>
      </div>

      <!-- Pagination -->
      <div v-if="filteredInstalled.length > Number(pageSize)" class="store-library-pagination">
        <NButton quaternary size="small" :disabled="page === 1" @click="prevPage">
          <template #icon
            ><NIcon><ChevronBackOutline /></NIcon
          ></template>
        </NButton>
        <span class="store-library-pagination-label">{{ page }} / {{ pageCount }}</span>
        <NButton quaternary size="small" :disabled="page >= pageCount" @click="nextPage">
          <template #icon
            ><NIcon><ChevronForwardOutline /></NIcon
          ></template>
        </NButton>
        <NSelect
          v-model:value="pageSize"
          :options="pageSizeOptions"
          size="small"
          :show-label="false"
          style="width: 70px"
        />
        <span class="store-library-pagination-unit">{{ t('store.library-per-page') }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.store-library {
  display: flex;
  flex-direction: column;
  gap: 12px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-library-head {
  font-size: 13px;
}
.store-library-platforms {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  margin-bottom: 12px;
}
.store-library-platform-active {
  border: 1px solid var(--m3-outline);
}
.store-library-loading {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.store-library-skeleton {
  border-radius: var(--radius-md);
}
.store-library-empty {
  padding: 48px 24px;
}
.store-library-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.store-library-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  border-radius: var(--radius-md);
  background: var(--m3-surface-container);
}
.store-library-row-main {
  flex: 1;
  min-width: 0;
}
.store-library-row-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-library-row-title a {
  color: inherit;
  text-decoration: none;
}
.store-library-row-title a:hover {
  text-decoration: underline;
}
.store-library-row-sub {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 4px;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-library-asset {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 260px;
}
.store-library-date {
  white-space: nowrap;
}
.store-library-row-side {
  display: flex;
  align-items: center;
  gap: 10px;
}
.store-library-progress {
  width: 120px;
}
.store-library-status {
  font-size: 12px;
  text-transform: capitalize;
}
.store-library-pagination {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 16px;
  padding-top: 12px;
  border-top: 1px solid var(--m3-outline-variant);
}
.store-library-pagination-label {
  font-size: 12px;
  color: var(--m3-on-surface-variant);
  min-width: 44px;
  text-align: center;
}
.store-library-pagination-unit {
  font-size: 12px;
  color: var(--m3-on-surface-variant);
  margin-left: 6px;
}
</style>
