<script setup lang="ts">
/** @fileoverview Discover view: search GitHub open-source repositories and add them to the AppHub library. */
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppHubStore } from '@/stores/apphub'
import { useRouter } from 'vue-router'
import { NInput, NButton, NSpace, NCard, NTag, NPagination, NEmpty, NIcon } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import type { AppHubApp } from '@shared/apphub/types'

const { t } = useI18n()
const store = useAppHubStore()
const router = useRouter()

const query = ref('')
const searching = ref(false)

const handleSearch = async () => {
  if (!query.value.trim()) return
  searching.value = true
  try {
    await store.search({
      query: query.value.trim(),
      page: store.searchPage,
      per_page: store.searchPerPage,
      etag: store.searchEtag,
    })
  } finally {
    searching.value = false
  }
}

const onSearchEnter = (e: KeyboardEvent) => {
  if (e.key === 'Enter') void handleSearch()
}

const onPageChange = (page: number) => {
  store.setSearchPage(page)
  void handleSearch()
}

const onPageSizeChange = (size: number) => {
  store.searchPerPage = size
  void handleSearch()
}

const addApp = async (app: AppHubApp) => {
  await store.addToLibrary({
    githubRepoId: app.github_repo_id,
    owner: app.owner,
    repo: app.repo,
    name: app.name,
    description: app.description,
    homepage: app.homepage,
    license: app.license,
    defaultBranch: app.default_branch,
    stars: app.stars,
    forks: app.forks,
  })
}

watch(
  () => query.value,
  () => {
    store.setSearchPage(1)
  },
)
</script>

<template>
  <div class="apphub-discover">
    <div class="discover-header">
      <NSpace class="search-row">
        <NInput
          v-model:value="query"
          :placeholder="t('apphub.search-placeholder')"
          allow-clear
          show-count
          :disabled="searching"
          class="search-input"
          @enter="onSearchEnter"
        />
        <NButton type="primary" :disabled="!query.trim() || searching" @click="handleSearch">
          <template #icon>
            <NIcon :size="16"><SearchOutline /></NIcon>
          </template>
          {{ t('apphub.search') }}
        </NButton>
      </NSpace>
    </div>

    <div class="discover-body">
      <div v-if="store.searchLoading" class="discover-empty">
        <NEmpty />
      </div>
      <div v-else-if="store.searchError" class="discover-error">
        {{ store.searchError }}
      </div>
      <div v-else-if="store.searchResults.length === 0" class="discover-empty">
        <div class="empty-icon">🔍</div>
        <div>{{ t('apphub.search-no-results') }}</div>
      </div>
      <div v-else class="discover-results">
        <NCard v-for="app in store.searchResults" :key="app.github_repo_id" class="app-card" bordered>
          <div class="app-card-header">
            <div class="app-card-identity">
              <div class="app-card-name">{{ app.name }}</div>
              <div class="app-card-owner">{{ app.owner }}</div>
            </div>
            <NTag :bordered="false"> {{ app.stars }} {{ t('apphub.stars') }} </NTag>
          </div>
          <div v-if="app.description" class="app-card-desc">{{ app.description }}</div>
          <div class="app-card-meta">
            <NTag :bordered="false" size="small">{{ app.default_branch }}</NTag>
            <NTag v-if="app.license" :bordered="false" size="small">{{ app.license }}</NTag>
            <NTag :bordered="false" size="small">{{ t('apphub.github-source') }}</NTag>
          </div>
          <div class="app-card-actions">
            <NButton type="primary" :disabled="searching" @click="() => void addApp(app)">
              {{ t('apphub.add-to-library') }}
            </NButton>
            <NButton
              text
              @click="() => router.push({ name: 'apphub-detail', params: { owner: app.owner, repo: app.repo } })"
            >
              {{ t('apphub.view-details') }}
            </NButton>
          </div>
        </NCard>
      </div>

      <div v-if="store.searchResults.length > 0" class="discover-pagination">
        <NPagination
          :page="store.searchPage"
          :page-size="store.searchPerPage"
          :page-count="store.searchPageCount"
          :show-size-picker="true"
          :page-sizes="[10, 20, 50]"
          @update:page="onPageChange"
          @update:page-size="onPageSizeChange"
        />
        <div class="pagination-info">
          {{ t('apphub.total-results', { count: store.searchTotal }) }}
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.apphub-discover {
  height: 100%;
  display: flex;
  flex-direction: column;
}
.discover-header {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  border-bottom: 1px solid var(--m3-outline-variant);
}
.search-row {
  width: 100%;
  align-items: center;
}
.search-input {
  flex: 1;
  min-width: 0;
}
.discover-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.discover-empty,
.discover-error {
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
.discover-results {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
  gap: 12px;
  width: 100%;
}
.app-card {
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.app-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 6px;
}
.app-card-identity {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.app-card-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.app-card-owner {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.app-card-desc {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  margin-bottom: 8px;
  min-height: 0;
}
.app-card-meta {
  display: flex;
  gap: 8px;
  margin-bottom: 10px;
}
.app-card-actions {
  display: flex;
  gap: 8px;
  margin-top: auto;
}
.discover-pagination {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0 16px 16px;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.pagination-info {
  white-space: nowrap;
}
</style>
