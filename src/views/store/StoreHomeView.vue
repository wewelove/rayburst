<script setup lang="ts">
/** @fileoverview Store home page: recently updated repositories discovery grid with pagination. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NInput, NIcon, NSkeleton, NTag } from 'naive-ui'
import { SearchOutline } from '@vicons/ionicons5'
import { useStoreBrowseStore } from '@/stores/store/storeBrowse'
import { useStoreAppStore } from '@/stores/store/storeApp'
import StoreRepoCard from '@/components/store/StoreRepoCard.vue'
import StoreAnnouncement from '@/components/store/StoreAnnouncement.vue'

const { t } = useI18n()
const router = useRouter()
const browse = useStoreBrowseStore()
const storeApp = useStoreAppStore()

const PLATFORMS = ['全部', 'Android', 'Windows', 'macOS', 'Linux', 'iOS'] as const
const selectedPlatform = ref<(typeof PLATFORMS)[number] | null>(null)

const homeLoading = computed(() => browse.searchLoading)
const hasRecent = computed(() => browse.recentRepos.length > 0)

function submitSearch(): void {
  void router.push({ name: 'store-search' })
}

function togglePlatform(platform: (typeof PLATFORMS)[number]): void {
  selectedPlatform.value = selectedPlatform.value === platform ? null : platform
}

const isPlatformSelected = (platform: (typeof PLATFORMS)[number]) => selectedPlatform.value === platform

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

    <section class="store-home-platforms">
      <NTag
        v-for="platform in PLATFORMS"
        :key="platform"
        size="small"
        round
        :class="{ 'store-home-platform-active': isPlatformSelected(platform) }"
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

    <!-- Scrollable content -->
    <div class="store-home-content">
      <section class="store-home-section">
        <h2 class="store-home-section-title">{{ t('store.recently-updated') }}</h2>

        <div v-if="homeLoading" class="store-home-grid" aria-busy="true">
          <NSkeleton v-for="i in 6" :key="i" height="120px" class="store-home-skeleton" />
        </div>

        <div v-else-if="hasRecent" class="store-home-grid">
          <StoreRepoCard v-for="repo in browse.recentRepos" :key="`${repo.owner}/${repo.name}`" :repo="repo" />
        </div>

        <div v-else class="store-home-empty">
          <NButton size="small" @click="browse.loadHome()">
            {{ t('app.retry') }}
          </NButton>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.store-home {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  padding: 20px 24px;
}
.store-home-search {
  max-width: 560px;
  flex-shrink: 0;
}
.store-home-platforms {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  max-width: 560px;
  flex-shrink: 0;
}
.store-home-platform-active {
  border: 1px solid var(--m3-outline);
}
.store-offline {
  padding: 8px 12px;
  border-radius: var(--radius-md);
  font-size: 13px;
  color: var(--m3-error);
  background: var(--m3-error-container);
  flex-shrink: 0;
}
.store-home-content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
.store-home-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
  flex-shrink: 0;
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
