<script setup lang="ts">
/** @fileoverview iStore library: filterable, sortable app catalog with lifecycle actions. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NEmpty, NSpin, NText, NTag, NSelect, NIcon, NAvatar, NAlert, NPagination, useDialog } from 'naive-ui'
import { HeartOutline, OpenOutline, RefreshOutline, TrashOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import { getErrorMessage } from '@shared/utils/errorMessage'
import type { AppDTO } from '@shared/types'

const { t } = useI18n()
const router = useRouter()
const dialog = useDialog()
const store = useIStoreStore()

const PAGE_SIZE = 20
type Filter = 'all' | 'installed' | 'not-installed' | 'updatable' | 'favorite' | 'failed'
type SortKey = 'name' | 'updated' | 'added' | 'installed'

const filter = ref<Filter>('all')
const sortBy = ref<SortKey>('updated')
const page = ref(1)
const errorMessage = ref<string | null>(null)
const busy = ref<Set<number>>(new Set())

const filterOptions = computed(() => [
  { label: t('istore.filter-all'), value: 'all' },
  { label: t('istore.filter-installed'), value: 'installed' },
  { label: t('istore.filter-not-installed'), value: 'not-installed' },
  { label: t('istore.filter-updatable'), value: 'updatable' },
  { label: t('istore.filter-favorite'), value: 'favorite' },
  { label: t('istore.filter-failed'), value: 'failed' },
])

const sortOptions = computed(() => [
  { label: t('istore.sort-name'), value: 'name' },
  { label: t('istore.sort-updated'), value: 'updated' },
  { label: t('istore.sort-added'), value: 'added' },
  { label: t('istore.sort-installed'), value: 'installed' },
])

const filtered = computed(() => {
  const list = store.library.filter((app) => {
    switch (filter.value) {
      case 'installed':
        return !!app.installedVersion
      case 'not-installed':
        return !app.installedVersion
      case 'updatable':
        return app.isUpdatable || app.appStatus === 'UPDATABLE'
      case 'favorite':
        return app.isFavorite
      case 'failed':
        return app.appStatus === 'INSTALL_FAILED'
      default:
        return true
    }
  })
  const sorted = [...list]
  sorted.sort((a, b) => {
    switch (sortBy.value) {
      case 'name':
        return a.name.localeCompare(b.name)
      case 'added':
        return b.createdAt.localeCompare(a.createdAt)
      case 'installed':
        return (b.installedAt ?? '').localeCompare(a.installedAt ?? '')
      default:
        return b.updatedAt.localeCompare(a.updatedAt)
    }
  })
  return sorted
})

const pageCount = computed(() => Math.max(1, Math.ceil(filtered.value.length / PAGE_SIZE)))
const currentPage = computed(() => Math.min(page.value, pageCount.value))
const visibleApps = computed(() => {
  const start = (currentPage.value - 1) * PAGE_SIZE
  return filtered.value.slice(start, start + PAGE_SIZE)
})

function statusKey(app: AppDTO): string {
  if (app.appStatus === 'UPDATABLE' || app.isUpdatable) return 'status-updatable'
  if (app.appStatus === 'INSTALL_FAILED') return 'status-install-failed'
  if (app.appStatus === 'UNKNOWN_VERSION') return 'status-unknown-version'
  if (app.installedVersion) return 'status-installed'
  return 'status-not-installed'
}

function statusType(app: AppDTO): 'success' | 'info' | 'warning' | 'error' | 'default' {
  const key = statusKey(app)
  if (key === 'status-updatable') return 'warning'
  if (key === 'status-installed') return 'success'
  if (key === 'status-install-failed') return 'error'
  if (key === 'status-unknown-version') return 'info'
  return 'default'
}

function withBusy(app: AppDTO, action: () => Promise<void>): void {
  busy.value.add(app.id)
  void action()
    .catch((error: unknown) => {
      errorMessage.value = getErrorMessage(error)
    })
    .finally(() => busy.value.delete(app.id))
}

async function loadLibrary(): Promise<void> {
  errorMessage.value = null
  try {
    await store.listLibrary()
    // Check updates only for installed apps; the previous implementation called
    // checkUpdates for every app on every load, exhausting the GitHub rate limit.
    for (const app of store.library) {
      if (app.installedVersion) {
        const result = await store.checkUpdates(app.id)
        if (result) {
          app.isUpdatable = result.hasUpdate
          if (result.latestVersion) app.latestVersion = result.latestVersion
        }
      }
    }
  } catch (error) {
    errorMessage.value = getErrorMessage(error)
  }
}

function handleCheckUpdates(app: AppDTO): void {
  withBusy(app, async () => {
    const result = await store.checkUpdates(app.id)
    if (result) app.isUpdatable = result.hasUpdate
  })
}

function handleInstall(app: AppDTO): void {
  void router.push({ name: 'istore-app-detail', params: { owner: app.owner, repo: app.repo || app.name } })
}

function handleUpdate(app: AppDTO): void {
  if (!app.installPath) {
    errorMessage.value = t('istore.install-path-missing')
    return
  }
  withBusy(app, async () => {
    const result = await store.updateApp({ appId: app.id, installPath: app.installPath! })
    if (result) {
      app.installedVersion = result.installedVersion
      app.isUpdatable = false
    }
  })
}

function handleUninstall(app: AppDTO): void {
  dialog.warning({
    title: t('istore.confirm-uninstall-title'),
    content: t('istore.confirm-uninstall-body', { name: app.name }),
    positiveText: t('istore.uninstall'),
    negativeText: t('app.cancel'),
    onPositiveClick: () => {
      withBusy(app, async () => {
        const result = await store.uninstallApp({ appId: app.id, keepData: true })
        if (result?.removed) {
          app.installedVersion = undefined
          app.installPath = undefined
          app.installedAt = undefined
          app.isUpdatable = false
          app.appStatus = 'NOT_INSTALLED'
        }
      })
    },
  })
}

function handleRemove(app: AppDTO): void {
  dialog.warning({
    title: t('istore.confirm-remove-title'),
    content: t('istore.confirm-remove-body', { name: app.name }),
    positiveText: t('istore.remove'),
    negativeText: t('app.cancel'),
    onPositiveClick: () => {
      withBusy(app, async () => {
        await store.removeApp(app.id)
      })
    },
  })
}

function handleToggleFavorite(app: AppDTO): void {
  withBusy(app, async () => {
    await store.toggleFavorite(app.id)
  })
}

function handleOpenApp(app: AppDTO): void {
  void router.push({ name: 'istore-app-detail', params: { owner: app.owner, repo: app.repo || app.name } })
}

onMounted(() => {
  void loadLibrary()
})
</script>

<template>
  <div class="library-view">
    <div class="library-view__toolbar">
      <NSelect v-model:value="filter" :options="filterOptions" size="small" class="library-view__select" />
      <NSelect v-model:value="sortBy" :options="sortOptions" size="small" class="library-view__select" />
      <NButton size="small" :loading="store.libraryLoading" @click="loadLibrary">
        {{ t('istore.refresh') }}
      </NButton>
    </div>

    <NSpin :show="store.libraryLoading" class="library-view__spin">
      <NAlert v-if="errorMessage" type="error" class="library-view__error">{{ errorMessage }}</NAlert>

      <div v-else-if="visibleApps.length === 0 && !store.libraryLoading" class="library-view__empty">
        <NEmpty :show-image="false">
          {{ filter === 'all' ? t('istore.no-results') : t('istore.no-filter-results') }}
        </NEmpty>
      </div>

      <div v-else class="library-view__list">
        <article v-for="app in visibleApps" :key="app.id" class="library-view__item">
          <NAvatar :size="40" round class="library-view__avatar">{{ app.owner.slice(0, 1).toUpperCase() }}</NAvatar>
          <div class="library-view__main">
            <div class="library-view__title-row">
              <button type="button" class="library-view__title" @click="handleOpenApp(app)">{{ app.name }}</button>
              <NText depth="3" size="small">{{ app.owner }}/{{ app.repo || app.name }}</NText>
              <NTag size="tiny" :type="statusType(app)" :bordered="false">{{ t(statusKey(app)) }}</NTag>
            </div>
            <p v-if="app.description" class="library-view__description">{{ app.description }}</p>
            <div class="library-view__details">
              <span v-if="app.installedVersion">{{ t('istore.current-version') }}: {{ app.installedVersion }}</span>
              <span v-if="app.latestVersion">{{ t('istore.latest-version') }}: {{ app.latestVersion }}</span>
              <span v-if="app.installedAt">{{ t('istore.installed-at') }}: {{ app.installedAt }}</span>
              <span v-if="app.installPath" :title="app.installPath"
                >{{ t('istore.install-path') }}: {{ app.installPath }}</span
              >
            </div>
          </div>
          <div class="library-view__actions">
            <NButton
              v-if="app.installedVersion && !app.isUpdatable"
              size="small"
              type="primary"
              ghost
              :disabled="busy.has(app.id)"
              @click="handleOpenApp(app)"
            >
              <template #icon
                ><NIcon><OpenOutline /></NIcon
              ></template>
              {{ t('istore.open-app') }}
            </NButton>
            <NButton
              v-if="app.isUpdatable"
              size="small"
              type="warning"
              ghost
              :loading="busy.has(app.id)"
              @click="handleUpdate(app)"
            >
              <template #icon
                ><NIcon><RefreshOutline /></NIcon
              ></template>
              {{ t('istore.update') }}
            </NButton>
            <NButton
              v-else-if="!app.installedVersion"
              size="small"
              type="primary"
              ghost
              :loading="busy.has(app.id)"
              @click="handleInstall(app)"
            >
              {{ t('istore.install') }}
            </NButton>
            <NButton
              v-if="app.installedVersion"
              size="small"
              ghost
              :loading="busy.has(app.id)"
              @click="handleCheckUpdates(app)"
            >
              {{ t('istore.checkUpdate') }}
            </NButton>
            <NButton
              v-if="app.installedVersion && app.installPath"
              size="small"
              type="error"
              ghost
              :disabled="busy.has(app.id)"
              @click="handleUninstall(app)"
            >
              {{ t('istore.uninstall') }}
            </NButton>
            <NButton size="small" ghost :title="t('istore.filter-favorite')" @click="handleToggleFavorite(app)">
              <template #icon>
                <NIcon :color="app.isFavorite ? 'var(--m3-primary)' : undefined">
                  <HeartOutline />
                </NIcon>
              </template>
            </NButton>
            <NButton size="small" type="error" ghost :title="t('istore.remove')" @click="handleRemove(app)">
              <template #icon
                ><NIcon><TrashOutline /></NIcon
              ></template>
            </NButton>
          </div>
        </article>
      </div>
    </NSpin>

    <div v-if="pageCount > 1" class="library-view__pagination">
      <NPagination
        :page="currentPage"
        :page-size="PAGE_SIZE"
        :page-count="pageCount"
        size="small"
        @update:page="page = $event"
      />
    </div>
  </div>
</template>

<style scoped>
.library-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: 8px var(--content-gutter) 0;
}
.library-view__toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
  margin-bottom: 12px;
}
.library-view__select {
  width: 180px;
}
.library-view__spin {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}
.library-view__list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 100%;
}
.library-view__item {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 12px 16px;
  border: 1px solid var(--panel-border);
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container-lowest);
}
.library-view__avatar {
  flex-shrink: 0;
}
.library-view__main {
  flex: 1;
  min-width: 0;
}
.library-view__title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}
.library-view__title {
  border: 0;
  padding: 0;
  background: none;
  cursor: pointer;
  font-weight: 600;
  font-size: var(--font-size-medium);
  color: var(--m3-on-surface);
}
.library-view__title:hover {
  color: var(--m3-primary);
}
.library-view__description {
  margin: 4px 0;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.library-view__details {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
.library-view__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 6px;
  flex-shrink: 0;
  max-width: 380px;
}
.library-view__empty,
.library-view__error {
  padding: 16px 0;
}
.library-view__pagination {
  flex-shrink: 0;
  display: flex;
  justify-content: center;
  padding-top: 12px;
}
@media (max-width: 760px) {
  .library-view__item {
    flex-wrap: wrap;
  }
  .library-view__actions {
    max-width: none;
    width: 100%;
    justify-content: flex-start;
  }
}
</style>
