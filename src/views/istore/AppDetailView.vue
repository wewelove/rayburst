<script setup lang="ts">
/** @fileoverview iStore app detail page: repository metadata, releases, and assets. */
import { ref, computed, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { NCard, NSpace, NButton, NIcon, NSpin, NText } from 'naive-ui'
import { LinkOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import AssetSelector from '@/components/istore/AssetSelector.vue'
import type { ReleaseDTO, RepositoryDTO, AppDTO } from '@shared/types'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const store = useIStoreStore()

const owner = ref(String(route.params.owner))
const repo = ref(String(route.params.repo))

const repository = ref<RepositoryDTO | null>(null)
const selectedRelease = ref<ReleaseDTO | null>(null)
const library = ref<AppDTO[]>([])
const appId = ref<number | null>(null)

const selectedRepoName = computed(() => repository.value?.name ?? '')

async function loadRepository() {
  repository.value = await store.getRepository(owner.value, repo.value)
  await resolveAppId()
}

async function loadReleases(page = 1) {
  await store.listReleases(owner.value, repo.value, { page, perPage: 20 })
}

async function resolveAppId() {
  if (!repository.value) return
  await store.listLibrary()
  const found = library.value.find((a) => a.githubRepoId === repository.value!.githubRepoId)
  appId.value = found ? found.id : null
}

function handleSelectRelease(release: ReleaseDTO) {
  selectedRelease.value = release
}

function handleBack() {
  void router.back()
}

watch(
  [owner, repo],
  () => {
    repository.value = null
    selectedRelease.value = null
    appId.value = null
    void loadRepository()
    void loadReleases(1)
  },
  { immediate: true },
)
</script>

<template>
  <div class="app-detail-view">
    <NSpace :size="12" class="app-detail-view__toolbar" style="margin-bottom: 16px">
      <NButton type="primary" size="small" icon="arrow-back" @click="handleBack">
        {{ t('istore.discover') }}
      </NButton>
    </NSpace>

    <NSpin v-if="!!store.releasesLoading" class="app-detail-view__spin">
      <NCard v-if="repository" :bordered="false" class="app-detail-view__card">
        <div class="app-detail-view__header">
          <div class="app-detail-view__identity">
            <NIcon size="32" color="var(--m3-primary)"><LinkOutline /></NIcon>
            <div>
              <NText strong size="large">{{ selectedRepoName }}</NText>
              <NText type="secondary" size="small">{{ owner }} / {{ repo }}</NText>
            </div>
          </div>
        </div>
      </NCard>
    </NSpin>

    <div class="app-detail-view__body">
      <div class="app-detail-view__releases">
        <NText strong size="medium">{{ t('istore.releases') }}</NText>
        <div v-if="store.releases?.items.length === 0" class="app-detail-view__empty">
          {{ t('istore.no-results') }}
        </div>
        <div v-else class="app-detail-view__release-list">
          <div
            v-for="release of store.releases?.items ?? []"
            :key="release.githubReleaseId"
            class="app-detail-view__release-item"
            :class="{ active: selectedRelease?.githubReleaseId === release.githubReleaseId }"
            @click="handleSelectRelease(release)"
          >
            <div class="app-detail-view__release-tag">{{ release.tagName }}</div>
            <div class="app-detail-view__release-date">{{ release.publishedAt ?? '' }}</div>
          </div>
        </div>
      </div>

      <div class="app-detail-view__assets">
        <AssetSelector :release="selectedRelease" :app-id="appId" :owner="owner" :repo="repo" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.app-detail-view {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 8px var(--content-gutter) 0;
}
.app-detail-view__toolbar {
  width: 100%;
}
.app-detail-view__spin {
  width: 100%;
  min-height: 0;
}
.app-detail-view__card {
  width: 100%;
}
.app-detail-view__header {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px;
}
.app-detail-view__identity {
  display: flex;
  align-items: center;
  gap: 12px;
  flex: 1;
  min-width: 0;
}
.app-detail-view__body {
  display: flex;
  flex: 1;
  min-height: 0;
  gap: 16px;
  padding: 0 16px 16px;
}
.app-detail-view__releases {
  flex: 0 0 240px;
  min-width: 200px;
  border-right: 1px solid var(--panel-border);
  padding-right: 16px;
  display: flex;
  flex-direction: column;
}
.app-detail-view__release-list {
  flex: 1;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-top: 8px;
}
.app-detail-view__release-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: var(--radius-md);
  cursor: pointer;
  transition: background-color 180ms ease;
}
.app-detail-view__release-item:hover {
  background: var(--m3-surface-container-hover);
}
.app-detail-view__release-item.active {
  background: var(--m3-primary-container);
}
.app-detail-view__release-tag {
  font-size: var(--font-size-sm);
  font-weight: 600;
}
.app-detail-view__release-date {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.app-detail-view__assets {
  flex: 1;
  min-height: 0;
}
.app-detail-view__empty {
  padding: 16px;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-sm);
}
</style>
