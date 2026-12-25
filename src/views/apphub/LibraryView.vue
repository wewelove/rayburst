<script setup lang="ts">
/** @fileoverview Library view: the user's AppHub app library with install/update/uninstall actions. */
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useAppHubStore } from '@/stores/apphub'
import { useRouter } from 'vue-router'
import { NButton, NSelect, NCard, NTag, NEmpty, NIcon } from 'naive-ui'
import { CloudDownloadOutline, TrashOutline } from '@vicons/ionicons5'
import { useAppMessage } from '@/composables/useAppMessage'
import type { LibraryItem } from '@shared/apphub/types'

const { t } = useI18n()
const store = useAppHubStore()
const router = useRouter()
const message = useAppMessage()

const libraryFilter = ref<'all' | 'installed' | 'updatable' | 'favorite'>('all')

const statusLabel = (status: string) => {
  const map: Record<string, string> = {
    not_installed: t('apphub.status-not_installed'),
    installed: t('apphub.status-installed'),
    updatable: t('apphub.status-updatable'),
    unknown_version: t('apphub.status-unknown_version'),
    install_failed: t('apphub.status-install_failed'),
  }
  return map[status] || status
}

const openDetail = (item: LibraryItem) => {
  void router.push({
    name: 'apphub-detail',
    params: { owner: item.app.owner, repo: item.app.repo },
  })
}

const setFilter = (val: string) => {
  libraryFilter.value = val as 'all' | 'installed' | 'updatable' | 'favorite'
  void store.loadLibrary({ filter: libraryFilter.value })
}

watch(
  () => libraryFilter.value,
  () => {
    void store.loadLibrary({ filter: libraryFilter.value })
  },
)

const handleRemove = async (item: LibraryItem) => {
  if (!window.confirm(t('apphub.remove-confirm', { name: item.app.name }))) return
  if (!item.app.id) {
    message.error(t('apphub.remove-failed', { error: 'invalid app id' }))
    return
  }
  try {
    await store.removeFromLibrary(item.app.id)
    message.success(t('apphub.remove'))
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    message.error(t('apphub.remove-failed', { error: msg }))
  }
}
</script>

<template>
  <div class="apphub-library">
    <div class="library-header">
      <h1>{{ t('apphub.my-apps') }}</h1>
      <NSelect
        v-model="libraryFilter"
        :options="[
          { label: t('apphub.filter-all'), value: 'all' },
          { label: t('apphub.filter-installed'), value: 'installed' },
          { label: t('apphub.filter-updatable'), value: 'updatable' },
          { label: t('apphub.filter-favorite'), value: 'favorite' },
        ]"
        size="small"
        @update:value="setFilter"
      />
    </div>

    <div class="library-body">
      <div v-if="store.libraryLoading" class="library-empty">
        <NEmpty />
      </div>
      <div v-else-if="store.filteredLibrary.length === 0" class="library-empty">
        <div class="empty-icon">📦</div>
        <div>{{ t('apphub.no-apps') }}</div>
      </div>
      <div v-else class="library-grid">
        <NCard v-for="item in store.filteredLibrary" :key="item.app.id" class="library-card" bordered>
          <div class="library-card-header">
            <div class="library-card-identity">
              <div class="library-card-name">{{ item.app.name }}</div>
              <div class="library-card-owner">{{ item.app.owner }}</div>
            </div>
            <NTag :bordered="false">
              {{ item.installed_version || t('apphub.not-installed') }}
            </NTag>
          </div>
          <div class="library-card-status">
            <span class="status-label">{{ t('apphub.status') }}:</span>
            <NTag :bordered="false" :class="`status-${item.library_status}`">
              {{ statusLabel(item.library_status) }}
            </NTag>
          </div>
          <div class="library-card-actions">
            <NButton
              type="primary"
              size="small"
              :disabled="item.library_status === 'install_failed'"
              @click="() => void openDetail(item)"
            >
              <template #icon>
                <NIcon :size="14"><CloudDownloadOutline /></NIcon>
              </template>
              {{ item.library_status === 'installed' ? t('apphub.open') : t('apphub.install') }}
            </NButton>
            <NButton size="small" ghost @click="() => void handleRemove(item)">
              <template #icon>
                <NIcon :size="14"><TrashOutline /></NIcon>
              </template>
            </NButton>
          </div>
        </NCard>
      </div>
    </div>
  </div>
</template>

<style scoped>
.apphub-library {
  height: 100%;
  display: flex;
  flex-direction: column;
}
.library-header {
  padding: 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid var(--m3-outline-variant);
}
.library-header h1 {
  margin: 0;
  font-size: var(--font-size-lg);
  font-weight: 600;
}
.library-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.library-empty {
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
.library-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  gap: 12px;
  width: 100%;
}
.library-card {
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.library-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 6px;
}
.library-card-identity {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.library-card-name {
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.library-card-owner {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.library-card-status {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}
.status-label {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.library-card-actions {
  display: flex;
  gap: 8px;
  margin-top: auto;
}
</style>
