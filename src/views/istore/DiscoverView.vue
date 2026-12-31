<script setup lang="ts">
/** @fileoverview iStore discovery: real GitHub search, trending, recent updates and language categories. */
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NInputGroup, NInput, NSpace, NButton, NEmpty, NSpin, NPagination, NIcon, NTag, NAlert } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import { getErrorMessage } from '@shared/utils/errorMessage'
import AppCard from '@/components/istore/AppCard.vue'
import type { RepositoryDTO } from '@shared/types'

const { t } = useI18n()
const router = useRouter()
const store = useIStoreStore()

const PAGE_SIZE = 20
const LANGUAGES = ['JavaScript', 'TypeScript', 'Python', 'Rust', 'Go', 'C++', 'Java', 'Vue', 'Shell'] as const

type Section = 'search' | 'trending' | 'recent' | 'category'

const query = ref('')
const section = ref<Section>('trending')
const category = ref<string>('')
const page = ref(1)
const errorMessage = ref<string | null>(null)
let debounceTimer: ReturnType<typeof setTimeout> | null = null

const results = computed(() => store.search?.items ?? [])
const totalCount = computed(() => store.search?.totalCount ?? 0)
const pageCount = computed(() => Math.max(1, Math.ceil(totalCount.value / PAGE_SIZE)))
const cachedVersions = computed(() => {
  const map = new Map<number, string>()
  for (const app of store.library) {
    if (app.latestVersion) map.set(app.githubRepoId, app.latestVersion)
  }
  return map
})

function clearDebounce(): void {
  if (debounceTimer !== null) {
    clearTimeout(debounceTimer)
    debounceTimer = null
  }
}

/** Build a real GitHub search expression for the selected section. */
function buildQuery(): string {
  if (section.value === 'trending') return 'stars:>100'
  if (section.value === 'recent') return 'archived:false'
  if (section.value === 'category') {
    return category.value ? `language:${category.value} stars:>10` : 'stars:>10'
  }
  return query.value.trim()
}

function sortForSection(): string {
  if (section.value === 'trending') return 'stars'
  if (section.value === 'recent') return 'updated'
  return ''
}

async function load(nextSection: Section, nextPage = 1, nextCategory = ''): Promise<void> {
  clearDebounce()
  section.value = nextSection
  category.value = nextCategory
  page.value = nextPage
  errorMessage.value = null

  const q = buildQuery()
  if (!q) {
    store.search = null
    return
  }
  const sort = sortForSection()
  try {
    await store.searchRepositories({
      q: sort ? `${q} sort:${sort}` : q,
      page: nextPage,
      perPage: PAGE_SIZE,
    })
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
}

function handleSearchInput(): void {
  clearDebounce()
  if (!query.value.trim()) {
    store.search = null
    errorMessage.value = null
    return
  }
  debounceTimer = setTimeout(() => {
    void load('search', 1)
  }, 350)
}

function handleSearchSubmit(): void {
  void load('search', 1)
}

function selectTrending(): void {
  void load('trending', 1)
}

function selectRecent(): void {
  void load('recent', 1)
}

function selectCategory(language: string): void {
  void load('category', 1, language)
}

function handlePageChange(nextPage: number): void {
  void load(section.value, nextPage)
}

function handleOpenApp(repository: RepositoryDTO): void {
  void router.push({ name: 'istore-app-detail', params: { owner: repository.owner, repo: repository.name } })
}

onMounted(() => {
  void store.listLibrary().catch(() => undefined)
  void load('trending', 1)
})

onBeforeUnmount(clearDebounce)
</script>

<template>
  <div class="discover-view">
    <NSpace :size="12" class="discover-view__toolbar" vertical>
      <div class="discover-view__entries">
        <NInputGroup>
          <NButton size="small" :type="section === 'trending' ? 'primary' : 'default'" @click="selectTrending">
            {{ t('istore.trending') }}
          </NButton>
          <NButton size="small" :type="section === 'recent' ? 'primary' : 'default'" @click="selectRecent">
            {{ t('istore.recently-updated') }}
          </NButton>
          <NInput
            v-model:value="query"
            :placeholder="t('istore.search-placeholder')"
            size="small"
            allow-clear
            @update:value="handleSearchInput"
            @keyup.enter="handleSearchSubmit"
          >
            <template #prefix>
              <NIcon size="18"><SearchOutline /></NIcon>
            </template>
          </NInput>
        </NInputGroup>
      </div>

      <div class="discover-view__categories">
        <NTag
          v-for="language in ['', ...LANGUAGES]"
          :key="language || 'all'"
          size="small"
          :bordered="false"
          :type="section === 'category' && category === language ? 'primary' : 'default'"
          class="discover-view__category-tag"
          checkable
          :checked="section === 'category' && category === language"
          @click="selectCategory(language)"
        >
          {{ language || t('istore.language-all') }}
        </NTag>
      </div>
    </NSpace>

    <NSpin :show="store.searchLoading" class="discover-view__spin">
      <NAlert v-if="errorMessage" type="error" class="discover-view__error">{{ errorMessage }}</NAlert>

      <div v-else-if="results.length === 0 && !store.searchLoading" class="discover-view__empty">
        <NEmpty :show-image="false">{{ t('istore.no-results') }}</NEmpty>
      </div>

      <div v-else class="discover-view__list">
        <AppCard
          v-for="repo in results"
          :key="repo.githubRepoId"
          :repository="repo"
          :latest-version="cachedVersions.get(repo.githubRepoId)"
          @open="handleOpenApp"
        />
      </div>
    </NSpin>

    <div v-if="pageCount > 1" class="discover-view__pagination">
      <NPagination
        :page="page"
        :page-size="PAGE_SIZE"
        :page-count="pageCount"
        size="small"
        @update:page="handlePageChange"
      />
    </div>
  </div>
</template>

<style scoped>
.discover-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: 8px var(--content-gutter) 0;
}
.discover-view__toolbar {
  width: 100%;
  flex-shrink: 0;
  padding-bottom: 8px;
}
.discover-view__entries {
  display: flex;
  flex-direction: row;
  flex-wrap: wrap;
  gap: 8px;
}
.discover-view__categories {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}
.discover-view__categories-label {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
  margin-right: 4px;
}
.discover-view__category-tag {
  cursor: pointer;
}
.discover-view__spin {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 12px 2px;
}
.discover-view__list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 16px;
  width: 100%;
}
.discover-view__empty,
.discover-view__error {
  padding: 16px 0;
}
.discover-view__pagination {
  flex-shrink: 0;
  display: flex;
  justify-content: center;
  padding: 12px 0;
}
</style>
