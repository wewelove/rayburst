<script setup lang="ts">
/** @fileoverview Store search page: query input, platform filter chips and repository results grid. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { NButton, NInput, NIcon, NSkeleton, NTag, NText } from 'naive-ui'
import { SearchOutline, CloseOutline } from '@vicons/ionicons5'
import { useStoreBrowseStore } from '@/stores/store/storeBrowse'
import StoreRepoCard from '@/components/store/StoreRepoCard.vue'

const { t } = useI18n()
const browse = useStoreBrowseStore()
const query = ref('')
const submitted = ref(false)

const PLATFORMS = ['全部', 'Android', 'Windows', 'macOS', 'Linux', 'iOS'] as const
const selectedPlatform = ref<(typeof PLATFORMS)[number] | null>(null)

const isEmpty = computed(() => !submitted.value)
const isSearching = computed(() => browse.searchLoading && browse.searchResults.length === 0)
const hasResults = computed(() => browse.searchResults.length > 0)

function runSearch(): void {
  const trimmed = query.value.trim()
  if (!trimmed) return
  submitted.value = true
  void browse.searchRepos(trimmed)
}

function clearQuery(): void {
  query.value = ''
  submitted.value = false
  browse.clearSearch()
}

async function clearHistory(): Promise<void> {
  await browse.clearSearchHistory()
}

function togglePlatform(platform: (typeof PLATFORMS)[number]): void {
  selectedPlatform.value = selectedPlatform.value === platform ? null : platform
}

const isPlatformSelected = (platform: (typeof PLATFORMS)[number]) => selectedPlatform.value === platform

onMounted(() => {
  // Restore the last query if the user navigated back.
  if (browse.searchQuery) {
    query.value = browse.searchQuery
    submitted.value = true
  }
  void browse.loadSearchHistory()
})
</script>

<template>
  <div class="store-search">
    <section class="store-search-bar">
      <NInput
        v-model:value="query"
        round
        size="large"
        :placeholder="t('store.search-placeholder')"
        aria-label="Search"
        clearable
        @keydown.enter="runSearch"
        @update:value="submitted = false"
      >
        <template #prefix>
          <NIcon aria-hidden="true"><SearchOutline /></NIcon>
        </template>
        <template #suffix>
          <NButton
            v-if="submitted"
            quaternary
            circle
            size="small"
            :aria-label="t('store.clear-search')"
            @click="clearQuery"
          >
            <template #icon
              ><NIcon><CloseOutline /></NIcon
            ></template>
          </NButton>
        </template>
      </NInput>
      <NButton type="primary" size="large" @click="runSearch">{{ t('store.search-button') }}</NButton>
    </section>

    <section class="store-search-platforms">
      <NTag
        v-for="platform in PLATFORMS"
        :key="platform"
        size="small"
        round
        :class="{ 'store-search-platform-active': isPlatformSelected(platform) }"
        :style="{
          background: isPlatformSelected(platform) ? 'var(--m3-primary-container)' : undefined,
          color: isPlatformSelected(platform) ? 'var(--m3-on-primary-container)' : undefined,
        }"
        @click="togglePlatform(platform)"
      >
        {{ platform }}
      </NTag>
    </section>

    <div v-if="isEmpty" class="store-search-empty">
      <div v-if="browse.searchHistory.length" class="store-search-history">
        <div class="store-search-history-head">
          <NText depth="3">{{ t('store.search-history') }}</NText>
          <NButton size="small" @click="clearHistory">{{ t('store.clear-history') }}</NButton>
        </div>
        <div class="store-search-history-list">
          <NButton
            v-for="term in browse.searchHistory"
            :key="term"
            quaternary
            size="small"
            circle
            @click="
              () => {
                query = term
                runSearch()
              }
            "
          >
            {{ term }}
          </NButton>
        </div>
      </div>
      <NText v-else depth="3">{{ t('store.search-empty-hint') }}</NText>
    </div>

    <div v-else-if="isSearching" class="store-search-grid" aria-busy="true">
      <NSkeleton v-for="i in 9" :key="i" height="120px" class="store-search-skeleton" />
    </div>

    <template v-else>
      <div v-if="hasResults" class="store-search-head">
        <NText depth="3">{{ browse.searchTotal }} {{ t('store.results') }}</NText>
      </div>
      <div v-if="hasResults" class="store-search-grid">
        <StoreRepoCard v-for="repo in browse.searchResults" :key="`${repo.owner}/${repo.name}`" :repo="repo" />
      </div>
      <div v-else class="store-search-no-results">
        <NText depth="3">{{ browse.searchError?.message ?? t('store.no-results') }}</NText>
      </div>
    </template>
  </div>
</template>

<style scoped>
.store-search {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-search-bar {
  display: flex;
  gap: 10px;
  max-width: 640px;
}
.store-search-platforms {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  max-width: 640px;
}
.store-search-platform-active {
  border: 1px solid var(--m3-outline);
}
.store-search-empty {
  padding: 48px 24px;
  text-align: center;
}
.store-search-history {
  display: flex;
  flex-direction: column;
  gap: 12px;
  align-items: center;
  text-align: center;
}
.store-search-history-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  max-width: 640px;
  gap: 12px;
}
.store-search-history-list {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  justify-content: center;
  width: 100%;
  max-width: 640px;
}
.store-search-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 12px;
}
.store-search-skeleton {
  border-radius: var(--radius-lg);
}
.store-search-head {
  font-size: 13px;
}
.store-search-no-results {
  padding: 40px 24px;
  text-align: center;
}
</style>
