<script setup lang="ts">
/** @fileoverview Store ranking page: ranked repositories with platform filter chips. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NInput, NIcon, NSkeleton, NTag, NText } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { useStoreBrowseStore } from '@/stores/store/storeBrowse'
import { useStoreAppStore } from '@/stores/store/storeApp'
import StoreRepoCard from '@/components/store/StoreRepoCard.vue'
import StoreAnnouncement from '@/components/store/StoreAnnouncement.vue'

const { t } = useI18n()
const browse = useStoreBrowseStore()
const storeApp = useStoreAppStore()
const router = useRouter()

const PLATFORMS = ['全部', 'Android', 'Windows', 'macOS', 'Linux', 'iOS'] as const
const selectedPlatform = ref<(typeof PLATFORMS)[number] | null>(null)

const rankingLoading = computed(() => browse.searchLoading && browse.recentRepos.length === 0)
const hasRecent = computed(() => browse.recentRepos.length > 0)

function togglePlatform(platform: (typeof PLATFORMS)[number]): void {
  selectedPlatform.value = selectedPlatform.value === platform ? null : platform
}

const isPlatformSelected = (platform: (typeof PLATFORMS)[number]) => selectedPlatform.value === platform

onMounted(() => {
  void browse.loadHome()
})
</script>

<template>
  <div class="store-ranking">
    <section class="store-ranking-bar">
      <NInput
        round
        size="large"
        :placeholder="t('store.search-placeholder')"
        aria-label="Search"
        @focus="void router.push({ name: 'store-search' })"
        @keydown.enter="void router.push({ name: 'store-search' })"
      >
        <template #prefix>
          <NIcon aria-hidden="true"><SearchOutline /></NIcon>
        </template>
      </NInput>
    </section>

    <section class="store-ranking-platforms">
      <NTag
        v-for="platform in PLATFORMS"
        :key="platform"
        size="small"
        round
        :class="{ 'store-ranking-platform-active': isPlatformSelected(platform) }"
        :style="{
          background: isPlatformSelected(platform) ? 'var(--m3-primary-container)' : undefined,
          color: isPlatformSelected(platform) ? 'var(--m3-on-primary-container)' : undefined,
        }"
        @click="togglePlatform(platform)"
      >
        {{ platform }}
      </NTag>
    </section>

    <StoreAnnouncement />

    <div v-if="storeApp.isOffline" class="store-offline" role="status">
      {{ t('store.backend-unavailable') }}
    </div>

    <section class="store-ranking-section">
      <h2 class="store-ranking-section-title">{{ t('store.recently-updated') }}</h2>

      <div v-if="rankingLoading" class="store-ranking-grid" aria-busy="true">
        <NSkeleton v-for="i in 6" :key="i" height="120px" class="store-ranking-skeleton" />
      </div>

      <div v-else-if="hasRecent" class="store-ranking-grid">
        <StoreRepoCard v-for="repo in browse.recentRepos" :key="`${repo.owner}/${repo.name}`" :repo="repo" />
      </div>

      <div v-else class="store-ranking-empty">
        <NText depth="3">
          {{ browse.searchError ? browse.searchError.message : t('store.home-empty-hint') }}
        </NText>
        <NButton size="small" @click="browse.loadHome()">
          {{ t('app.retry') }}
        </NButton>
      </div>
    </section>
  </div>
</template>

<style scoped>
.store-ranking {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-ranking-bar {
  max-width: 560px;
}
.store-ranking-platforms {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  max-width: 560px;
}
.store-ranking-platform-active {
  border: 1px solid var(--m3-outline);
}
.store-offline {
  padding: 8px 12px;
  border-radius: var(--radius-md);
  font-size: 13px;
  color: var(--m3-error);
  background: var(--m3-error-container);
}
.store-ranking-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.store-ranking-section-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-ranking-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 12px;
}
.store-ranking-skeleton {
  border-radius: var(--radius-lg);
}
.store-ranking-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 32px;
}
</style>
