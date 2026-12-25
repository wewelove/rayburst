<script setup lang="ts">
/** @fileoverview App detail view: repository info, releases, assets, install/update actions. */
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useAppHubStore } from '@/stores/apphub'
import { useAppMessage } from '@/composables/useAppMessage'
import { NCard, NTag, NButton, NSpace, NEmpty, NIcon } from 'naive-ui'
import { CloudDownloadOutline, ArrowBackOutline } from '@vicons/ionicons5'
import type { AppHubAsset } from '@shared/apphub/types'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const store = useAppHubStore()
const message = useAppMessage()

const owner = ref<string>('')
const repo = ref<string>('')

watch(
  () => route.params,
  () => {
    owner.value = String(route.params.owner ?? '')
    repo.value = String(route.params.repo ?? '')
    void load()
  },
  { immediate: true },
)

const load = async () => {
  if (!owner.value || !repo.value) return
  await store.loadAppDetail(owner.value, repo.value)
  if (store.currentApp) {
    await store.loadReleases(owner.value, repo.value)
  }
}

const openExternal = (url: string) => {
  window.open(url, '_blank')
}

const addToLibrary = async () => {
  const app = store.currentApp
  if (!app) return
  // 已在库中则不再重复添加。
  if (store.library.some((item) => item.app.github_repo_id === app.github_repo_id)) {
    message.info(t('apphub.added-to-library'))
    void router.push({ name: 'apphub-library' })
    return
  }
  try {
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
    void router.push({ name: 'apphub-library' })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    message.error(t('apphub.add-to-library-failed', { error: msg }))
  }
}

const selectAsset = (asset: AppHubAsset) => {
  void t('apphub.asset-selected')
  void store.matchReleaseAssets({
    platform: null,
    architecture: null,
    assets: [asset],
  })
}

const isInstalled = computed(() => !!store.currentApp && store.currentApp.is_favorite)
const latestRelease = computed(() => store.currentReleases[0] ?? null)
</script>

<template>
  <div class="apphub-detail">
    <div class="detail-header">
      <NButton size="small" ghost @click="router.back()">
        <template #icon>
          <NIcon :size="16"><ArrowBackOutline /></NIcon>
        </template>
        {{ t('apphub.back') }}
      </NButton>
      <div class="detail-spacer" />
    </div>

    <div class="detail-body">
      <div v-if="store.detailLoading" class="detail-empty">
        <NEmpty />
      </div>
      <div v-else-if="!store.currentApp" class="detail-empty">
        <div class="empty-icon">❓</div>
        <div>{{ t('apphub.app-not-found') }}</div>
      </div>
      <div v-else class="detail-content">
        <NCard class="detail-card" bordered>
          <div class="detail-hero">
            <div class="detail-title">{{ store.currentApp.name }}</div>
            <div class="detail-owner">{{ store.currentApp.owner }} / {{ store.currentApp.repo }}</div>
            <NSpace class="detail-meta">
              <NTag :bordered="false">{{ store.currentApp.stars }} {{ t('apphub.stars') }}</NTag>
              <NTag :bordered="false">{{ store.currentApp.forks }} {{ t('apphub.forks') }}</NTag>
              <NTag :bordered="false" size="small">{{ store.currentApp.default_branch }}</NTag>
              <NTag v-if="store.currentApp.license" :bordered="false" size="small">{{ store.currentApp.license }}</NTag>
            </NSpace>
            <div v-if="store.currentApp.description" class="detail-desc">{{ store.currentApp.description }}</div>
            <div class="detail-actions">
              <NButton type="primary" :disabled="store.detailLoading || isInstalled" @click="addToLibrary">
                <template #icon>
                  <NIcon :size="16"><CloudDownloadOutline /></NIcon>
                </template>
                {{ isInstalled ? t('apphub.added') : t('apphub.add-to-library') }}
              </NButton>
              <NButton text @click="openExternal(store.currentApp.homepage ?? '')">
                {{ t('apphub.view-on-github') }}
              </NButton>
            </div>
          </div>
        </NCard>

        <NCard class="detail-card" bordered>
          <div class="detail-section-title">{{ t('apphub.releases') }}</div>
          <div v-if="store.currentReleases.length === 0" class="detail-empty">
            <div>{{ t('apphub.no-releases') }}</div>
          </div>
          <div v-else class="release-list">
            <NCard v-for="rel in store.currentReleases" :key="rel.id" class="release-card" bordered>
              <div class="release-card-header">
                <div class="release-card-tag">{{ rel.tag_name }}</div>
                <NTag :bordered="false" :type="rel.is_prerelease ? 'warning' : 'default'" size="small">
                  {{ rel.is_prerelease ? t('apphub.pre-release') : t('apphub.stable') }}
                </NTag>
              </div>
              <div class="release-card-date">
                {{ rel.published_at || t('apphub.unknown-date') }}
              </div>
              <div class="release-card-actions">
                <NButton type="primary" size="small" @click="() => void store.loadAssets(rel.id)">
                  {{ t('apphub.select-asset') }}
                </NButton>
              </div>
            </NCard>
          </div>
        </NCard>

        <NCard class="detail-card" bordered>
          <div class="detail-section-title">
            {{ t('apphub.assets-for-release', { tag: latestRelease?.tag_name ?? '' }) }}
          </div>
          <div v-if="store.currentAssets.length === 0" class="detail-empty">
            <div>{{ t('apphub.no-assets') }}</div>
          </div>
          <div v-else class="asset-list">
            <NCard v-for="asset in store.currentAssets" :key="asset.github_asset_id" class="asset-card" bordered>
              <div class="asset-card-header">
                <div class="asset-card-name">{{ asset.name }}</div>
                <NTag :bordered="false" size="small">{{ asset.package_format || t('apphub.unknown-format') }}</NTag>
              </div>
              <div class="asset-card-size">{{ (asset.size / 1024 / 1024).toFixed(2) }} MB</div>
              <div class="asset-card-actions">
                <NButton type="primary" size="small" @click="() => void selectAsset(asset)">
                  {{ t('apphub.download') }}
                </NButton>
              </div>
            </NCard>
          </div>
        </NCard>
      </div>
    </div>
  </div>
</template>

<style scoped>
.apphub-detail {
  height: 100%;
  display: flex;
  flex-direction: column;
}
.detail-header {
  padding: 12px 16px;
  border-bottom: 1px solid var(--m3-outline-variant);
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.detail-spacer {
  flex: 1;
}
.detail-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.detail-empty {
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
.detail-content {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.detail-card {
  min-height: 0;
}
.detail-hero {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.detail-title {
  font-size: 24px;
  font-weight: 700;
}
.detail-owner {
  font-size: var(--font-size-lg);
  color: var(--m3-on-surface-variant);
}
.detail-meta {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}
.detail-desc {
  margin-top: 8px;
  font-size: var(--font-size-md);
  color: var(--m3-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
}
.detail-actions {
  margin-top: 12px;
  display: flex;
  gap: 10px;
}
.detail-section-title {
  font-weight: 600;
  font-size: var(--font-size-lg);
  margin-bottom: 8px;
}
.release-list,
.asset-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.release-card-header,
.asset-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.release-card-tag {
  font-weight: 600;
}
.release-card-date {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.release-card-actions,
.asset-card-actions {
  margin-left: auto;
}
.asset-card-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.asset-card-size {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
</style>
