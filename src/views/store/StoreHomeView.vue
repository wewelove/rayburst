<script setup lang="ts">
/** @fileoverview Store home page: recently updated repositories discovery grid. */
import { computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NInput, NIcon, NSkeleton, NText } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { useStoreBrowseStore } from '@/stores/store/storeBrowse'
import { useStoreAppStore } from '@/stores/store/storeApp'
import StoreRepoCard from '@/components/store/StoreRepoCard.vue'
import StoreAnnouncement from '@/components/store/StoreAnnouncement.vue'

const { t } = useI18n()
const router = useRouter()
const browse = useStoreBrowseStore()
const storeApp = useStoreAppStore()

const homeLoading = computed(() => browse.searchLoading && browse.recentRepos.length === 0)
const hasRecent = computed(() => browse.recentRepos.length > 0)

function submitSearch(): void {
  void router.push({ name: 'store-search' })
}

onMounted(() => {
  void browse.loadHome()
})
</script>

<template>
  <div class="store-home">
    <section class="store-home-search">
      <NInput
        round
        size="large"
        :placeholder="t('store.search-placeholder')"
        aria-label="Search"
        @focus="submitSearch"
        @keydown.enter="submitSearch"
      >
        <template #prefix>
          <NIcon aria-hidden="true"><SearchOutline /></NIcon>
        </template>
      </NInput>
    </section>

    <StoreAnnouncement />

    <div v-if="storeApp.isOffline" class="store-offline" role="status">
      {{ t('store.backend-unavailable') }}
    </div>

    <section class="store-home-section">
      <h2 class="store-home-section-title">{{ t('store.recently-updated') }}</h2>

      <div v-if="homeLoading" class="store-home-grid" aria-busy="true">
        <NSkeleton v-for="i in 6" :key="i" height="120px" class="store-home-skeleton" />
      </div>

      <div v-else-if="hasRecent" class="store-home-grid">
        <StoreRepoCard v-for="repo in browse.recentRepos" :key="`${repo.owner}/${repo.name}`" :repo="repo" />
      </div>

      <div v-else class="store-home-empty">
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
.store-home {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-home-search {
  max-width: 560px;
}
.store-offline {
  padding: 8px 12px;
  border-radius: var(--radius-md);
  font-size: 13px;
  color: var(--m3-error);
  background: var(--m3-error-container);
}
.store-home-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.store-home-section-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-home-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 12px;
}
.store-home-skeleton {
  border-radius: var(--radius-lg);
}
.store-home-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 32px;
}
</style>
