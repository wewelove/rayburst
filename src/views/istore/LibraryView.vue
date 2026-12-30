<script setup lang="ts">
/** @fileoverview iStore library page: locally registered GitHub apps. */
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { ref } from 'vue'
import { NCard, NSpace, NButton, NIcon, NEmpty, NSpin, NText, NTag } from 'naive-ui'
import { HeartOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import type { AppDTO } from '@shared/types'

const { t } = useI18n()
const router = useRouter()
const store = useIStoreStore()
const updating = ref<Set<number>>(new Set())
const uninstalling = ref<Set<number>>(new Set())

async function loadLibrary() {
  await store.listLibrary()
  for (const app of store.library) {
    if (app.isFavorite || true) {
      await store.checkUpdates(app.id).then((result) => {
        if (result) {
          const idx = store.library.findIndex((a) => a.id === app.id)
          if (idx >= 0) {
            store.library[idx].isUpdatable = result.hasUpdate
            if (result.currentVersion) {
              store.library[idx].installedVersion = result.currentVersion
            }
          }
        }
      })
    }
  }
}

async function toggleFavorite(app: AppDTO) {
  await store.toggleFavorite(app.id)
}

async function removeApp(app: AppDTO) {
  await store.removeApp(app.id)
}

async function checkAppUpdates(app: AppDTO) {
  await store.checkUpdates(app.id).then((result) => {
    if (result) {
      const idx = store.library.findIndex((a) => a.id === app.id)
      if (idx >= 0) {
        store.library[idx].isUpdatable = result.hasUpdate
        if (result.currentVersion) {
          store.library[idx].installedVersion = result.currentVersion
        }
      }
    }
  })
}

async function updateAppAction(app: AppDTO) {
  updating.value.add(app.id)
  try {
    await store.updateApp({
      appId: app.id,
      installPath: '', // TODO: use stored install path or prompt user
    })
    await store.checkUpdates(app.id)
  } finally {
    updating.value.delete(app.id)
  }
}

async function uninstallAppAction(app: AppDTO) {
  uninstalling.value.add(app.id)
  try {
    await store.uninstallApp({
      appId: app.id,
      keepData: true,
    })
    const idx = store.library.findIndex((a) => a.id === app.id)
    if (idx >= 0) {
      store.library[idx].isUpdatable = false
      store.library[idx].installedVersion = undefined
    }
  } finally {
    uninstalling.value.delete(app.id)
  }
}

function openApp(app: AppDTO) {
  void router.push({ name: 'istore-app-detail', params: { owner: app.owner, repo: app.name } })
}
</script>

<template>
  <div class="library-view">
    <NSpace :size="12" class="library-view__toolbar" style="margin-bottom: 16px">
      <NButton type="primary" size="small" icon="download" @click="loadLibrary">
        {{ t('istore.library') }}
      </NButton>
    </NSpace>

    <NSpin v-if="!!store.libraryLoading" class="library-view__spin">
      <NCard v-if="store.library.length === 0 && !store.libraryLoading" :bordered="false" class="library-view__card">
        <NEmpty :show-image="false">
          <template #default>{{ t('istore.no-results') }}</template>
        </NEmpty>
      </NCard>

      <div v-else class="library-view__list">
        <div v-for="app of store.library" :key="app.id" class="library-view__item" @click="openApp(app)">
          <div class="library-view__item-main">
            <NText strong size="medium">{{ app.name }}</NText>
            <NText type="secondary" size="small">{{ app.owner }} / {{ app.name }}</NText>
          </div>
          <div class="library-view__item-meta">
            <NTag size="small" type="info">{{ app.defaultBranch }}</NTag>
            <span class="library-view__item-stars">
              <NIcon size="14" color="gray"><HeartOutline /></NIcon>
              {{ app.stars }} stars
            </span>
            {{
              app.isUpdatable
                ? `update available: ${app.installedVersion ?? '?'} → latest`
                : app.installedVersion
                  ? `installed: ${app.installedVersion}`
                  : 'not installed'
            }}
            {{ app.installedVersion ? `v${app.installedVersion}` : 'not installed' }}
            {{ app.isUpdatable ? ` (update available)` : '' }}
          </div>
          <div class="library-view__item-actions">
            <NButton
              size="small"
              type="primary"
              ghost
              icon="download"
              :href="`https://github.com/${app.owner}/${app.name}/releases`"
              target="_blank"
              rel="noopener noreferrer"
            >
              {{ t('istore.download') }}
            </NButton>
            <div v-if="app.installedVersion" class="library-view__item-update">
              <NButton
                size="small"
                type="warning"
                ghost
                :disabled="updating.has(app.id)"
                :loading="updating.has(app.id)"
                icon="refresh"
                @click="updateAppAction(app)"
              >
                {{ app.isUpdatable ? t('istore.update') : t('istore.recheck') }}
              </NButton>
              <NButton
                size="small"
                type="error"
                ghost
                :disabled="uninstalling.has(app.id)"
                :loading="uninstalling.has(app.id)"
                icon="delete"
                @click="uninstallAppAction(app)"
              >
                {{ t('istore.uninstall') }}
              </NButton>
            </div>
            <div v-else class="library-view__item-install">
              <NButton size="small" type="primary" ghost icon="refresh" @click="checkAppUpdates(app)">
                {{ t('istore.checkUpdate') }}
              </NButton>
            </div>
            <NButton size="small" ghost @click="() => toggleFavorite(app)">
              <NIcon size="16" :color="app.isFavorite ? 'var(--m3-primary)' : 'gray'">
                <HeartOutline />
              </NIcon>
            </NButton>
            <NButton size="small" type="error" ghost icon="trash" @click="removeApp(app)" />
          </div>
        </div>
      </div>
    </NSpin>
  </div>
</template>

<style scoped>
.library-view {
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.library-view__toolbar {
  width: 100%;
}
.library-view__spin {
  width: 100%;
  min-height: 0;
}
.library-view__card {
  width: 100%;
}
.library-view__list {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: 100%;
}
.library-view__item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  border: 1px solid var(--panel-border);
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container-lowest);
  cursor: pointer;
  transition: background-color 180ms ease;
}
.library-view__item:hover {
  background: var(--m3-surface-container-hover);
}
.library-view__item-main {
  flex: 1;
  min-width: 0;
}
.library-view__item-meta {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
}
.library-view__item-stars {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  white-space: nowrap;
}
.library-view__item-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}
.library-view__item-meta span {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
</style>
