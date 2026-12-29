<script setup lang="ts">
/** @fileoverview iStore discovery page: search GitHub repositories and add them to the library. */
import { ref, computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NInput, NSpace, NButton, NCard, NEmpty, NSpin, NPagination, NIcon } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import AppCard from '@/components/istore/AppCard.vue'
import type { RepositoryDTO } from '@shared/types'

const { t } = useI18n()
const router = useRouter()
const store = useIStoreStore()

const query = ref('')
const page = ref(1)
const perPage = ref(20)

const results = computed(() => store.search?.items ?? [])
const totalCount = computed(() => store.search?.totalCount ?? 0)

async function doSearch(nextQuery: string, nextPage = 1) {
  query.value = nextQuery
  page.value = nextPage
  await store.searchRepositories({ q: nextQuery, page: nextPage, perPage: perPage.value })
}

function handleSearch() {
  void doSearch(query.value, 1)
}

async function handlePageChange(nextPage: number) {
  await doSearch(query.value, nextPage)
}

function handleOpenApp(repository: RepositoryDTO) {
  void router.push({ name: 'istore-app-detail', params: { owner: repository.owner, repo: repository.name } })
}

function handleOpenLibrary() {
  void router.push({ name: 'istore-library' })
}

watch(query, () => {
  void doSearch(query.value, 1)
})
</script>

<template>
  <div class="discover-view">
    <NSpace :size="12" class="discover-view__toolbar" style="margin-bottom: 16px">
      <NInput
        v-model="query"
        :placeholder="t('istore.search-placeholder')"
        size="large"
        allow-clear
        show-count
        @update:value="handleSearch"
      >
        <template #prefix>
          <NIcon size="18"><SearchOutline /></NIcon>
        </template>
      </NInput>
      <NButton type="primary" size="small" icon="add" @click="handleOpenLibrary">
        {{ t('istore.add-to-library') }}
      </NButton>
    </NSpace>

    <NSpin v-if="!!store.searchLoading" class="discover-view__spin">
      <NCard v-if="results.length === 0 && !store.searchLoading && query.trim()" :bordered="false">
        <NEmpty :show-image="false">
          <template #default>{{ t('istore.no-results') }}</template>
        </NEmpty>
      </NCard>

      <div v-else class="discover-view__list">
        <AppCard
          v-for="repo in results"
          :key="repo.githubRepoId"
          :repository="repo"
          class="discover-view__card"
          @click="handleOpenApp(repo)"
        />
      </div>

      <NPagination
        v-if="totalCount > 0"
        :page="page"
        :page-size="perPage"
        :page-count="Math.ceil(totalCount / perPage)"
        :page-sizes="[10, 20, 50]"
        size="small"
        :show-size-picker="false"
        style="margin-top: 16px; display: flex; justify-content: center"
        @update:page="handlePageChange"
      />
    </NSpin>
  </div>
</template>

<style scoped>
.discover-view {
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.discover-view__toolbar {
  width: 100%;
}
.discover-view__spin {
  width: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.discover-view__list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 16px;
  width: 100%;
}
.discover-view__card {
  width: 100%;
}
</style>
