<script setup lang="ts">
/** @fileoverview Discover view: search GitHub open-source repositories and add them to the AppHub library. */
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppHubStore } from '@/stores/apphub'
import { useRouter } from 'vue-router'
import { NButton, NCard, NTag, NEmpty, NIcon, NInput, NSelect } from 'naive-ui'
import { SearchOutline, GitBranchOutline, CodeOutline } from '@vicons/ionicons5'
import type { AppHubApp } from '@shared/apphub/types'

const { t } = useI18n()
const store = useAppHubStore()
const router = useRouter()

const query = ref('')
const searching = ref(false)

const handleSearch = async () => {
  searching.value = true
  try {
    await store.search({
      query: query.value.trim(),
      page: 1,
      per_page: store.searchPerPage,
      etag: store.searchEtag,
      license: store.searchLicense,
      language: store.searchLanguage,
      sort: store.searchSort,
    })
  } finally {
    searching.value = false
  }
}

const onSearchEnter = (e: KeyboardEvent) => {
  if (e.key === 'Enter') void handleSearch()
}

const setLicense = (val: unknown) => {
  store.searchLicense = val as string
}

const setLanguage = (val: unknown) => {
  store.searchLanguage = val as string
}

const setSort = (val: unknown) => {
  store.searchSort = val as string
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
      <div class="search-bar">
        <NInput
          v-model:value="query"
          :placeholder="t('apphub.search-placeholder')"
          allow-clear
          show-count
          :disabled="searching"
          class="search-input"
          @enter="onSearchEnter"
        />
        <NSelect
          :value="store.searchLicense"
          :placeholder="t('apphub.license-all')"
          :label="t('apphub.filter-license')"
          :disabled="searching"
          :options="[
            { label: t('apphub.license-all'), value: '' },
            { label: 'MIT', value: 'MIT' },
            { label: 'Apache-2.0', value: 'Apache-2.0' },
            { label: 'GPL-3.0', value: 'GPL-3.0' },
            { label: 'GPL-2.0', value: 'GPL-2.0' },
            { label: 'BSD-3-Clause', value: 'BSD-3-Clause' },
            { label: 'ISC', value: 'ISC' },
            { label: 'Unlicense', value: 'Unlicense' },
            { label: 'Other', value: 'other' },
          ]"
          filterable
          class="search-filter"
          @update:value="setLicense"
        />
        <NSelect
          :value="store.searchLanguage"
          :placeholder="t('apphub.language-all')"
          :label="t('apphub.filter-language')"
          :disabled="searching"
          :options="[
            { label: t('apphub.language-all'), value: '' },
            { label: 'JavaScript', value: 'JavaScript' },
            { label: 'TypeScript', value: 'TypeScript' },
            { label: 'Python', value: 'Python' },
            { label: 'Go', value: 'Go' },
            { label: 'Rust', value: 'Rust' },
            { label: 'Java', value: 'Java' },
            { label: 'C++', value: 'C++' },
            { label: 'C#', value: 'C#' },
            { label: 'PHP', value: 'PHP' },
            { label: 'Ruby', value: 'Ruby' },
            { label: 'Other', value: 'other' },
          ]"
          filterable
          class="search-filter"
          @update:value="setLanguage"
        />
        <NSelect
          :value="store.searchSort"
          :placeholder="t('apphub.sort-stars')"
          :label="t('apphub.sort-by')"
          :disabled="searching"
          :options="[
            { label: t('apphub.sort-best-match'), value: 'best-match' },
            { label: t('apphub.sort-stars'), value: 'stars' },
            { label: t('apphub.sort-forks'), value: 'forks' },
            { label: t('apphub.sort-updated'), value: 'updated' },
          ]"
          class="search-filter"
          @update:value="setSort"
        />
        <NButton type="primary" :disabled="!query.trim() || searching" @click="handleSearch">
          <template #icon>
            <NIcon :size="16"><SearchOutline /></NIcon>
          </template>
          {{ t('apphub.search') }}
        </NButton>
      </div>
      <div v-if="!query.trim() && !store.searchLoading" class="search-hint">
        {{ t('apphub.input-keyword') }}
      </div>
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
            <div class="app-card-avatar">
              <img :src="app.avatar_url || ''" :alt="app.owner" class="app-avatar" />
            </div>
            <div class="app-card-title">
              <div class="app-card-name">{{ app.name }}</div>
              <div class="app-card-owner">{{ app.owner }}</div>
            </div>
          </div>
          <div v-if="app.description" class="app-card-desc">{{ app.description }}</div>
          <div class="app-card-meta">
            <NTag v-if="app.language" :bordered="false" size="small">{{ app.language }}</NTag>
            <NTag v-if="app.license" :bordered="false" size="small">{{ app.license }}</NTag>
          </div>
          <div class="app-card-actions">
            <div class="app-card-stars">
              <NIcon :size="16"><GitBranchOutline /></NIcon>
              <span>{{ app.stars }}</span>
            </div>
            <div class="app-card-actions-group">
              <NButton type="primary" size="small" :disabled="searching" @click="() => void addApp(app)">
                <template #icon>
                  <NIcon :size="14"><CodeOutline /></NIcon>
                </template>
                {{ t('apphub.add-to-library') }}
              </NButton>
              <NButton
                text
                size="small"
                @click="() => router.push({ name: 'apphub-detail', params: { owner: app.owner, repo: app.repo } })"
              >
                <template #icon>
                  <NIcon :size="14"><SearchOutline /></NIcon>
                </template>
                {{ t('apphub.view-details') }}
              </NButton>
            </div>
          </div>
        </NCard>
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
.search-bar {
  width: 100%;
  display: flex;
  gap: 8px;
  align-items: center;
  flex-wrap: wrap;
}
.search-input {
  flex: 1;
  min-width: 0;
}
.search-filter {
  width: 150px;
  min-width: 120px;
}
.search-hint {
  padding: 0 16px;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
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
.app-card-avatar {
  width: 32px;
  height: 32px;
  flex-shrink: 0;
}
.app-avatar {
  width: 100%;
  height: 100%;
  border-radius: 50%;
  object-fit: cover;
}
.app-card-title {
  flex: 1;
  min-width: 0;
}
.app-card-name {
  font-weight: 600;
  font-size: var(--font-size-md);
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
  align-items: center;
  justify-content: space-between;
  margin-top: auto;
  padding-top: 8px;
}
.app-card-stars {
  display: flex;
  align-items: center;
  gap: 4px;
}
.app-card-stars span {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.app-card-actions-group {
  display: flex;
  gap: 8px;
}
</style>
