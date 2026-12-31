<script setup lang="ts">
/** @fileoverview Repository card shown in iStore discovery results. */
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { NCard, NTag, NButton, NIcon, NText } from 'naive-ui'
import { StarOutline, GitBranchOutline, LinkOutline, EyeOutline, AlertCircleOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import type { RepositoryDTO } from '@shared/types'

const props = defineProps<{
  repository: RepositoryDTO
  latestVersion?: string
}>()
const emit = defineEmits<{ open: [repository: RepositoryDTO] }>()
const { t } = useI18n()
const store = useIStoreStore()

const added = ref(false)
const inLibrary = computed(() => props.repository.inLibrary || added.value)

async function handleAdd() {
  await store.addApp({
    githubRepoId: props.repository.githubRepoId,
    owner: props.repository.owner,
    repo: props.repository.name,
    name: props.repository.name,
    description: props.repository.description ?? undefined,
    homepage: props.repository.homepage ?? undefined,
    license: props.repository.license ?? undefined,
    defaultBranch: props.repository.defaultBranch,
    stars: props.repository.stars,
    forks: props.repository.forks,
  })
  added.value = true
}
</script>

<template>
  <NCard :bordered="false" class="app-card" hoverable>
    <div class="app-card__header">
      <button type="button" class="app-card__name" @click="emit('open', repository)">
        <NText strong size="medium">{{ repository.fullName }}</NText>
      </button>
      <a
        :href="repository.htmlUrl"
        target="_blank"
        rel="noopener noreferrer"
        class="app-card__link"
        :aria-label="repository.htmlUrl"
      >
        <NIcon size="16"><LinkOutline /></NIcon>
      </a>
    </div>

    <p v-if="repository.description" class="app-card__description">{{ repository.description }}</p>

    <div class="app-card__meta">
      <span class="app-card__meta-item"
        ><NIcon size="14"><StarOutline /></NIcon>{{ repository.stars.toLocaleString() }} {{ t('istore.stars') }}</span
      >
      <span class="app-card__meta-item"
        ><NIcon size="14"><GitBranchOutline /></NIcon>{{ repository.forks.toLocaleString() }}
        {{ t('istore.forks') }}</span
      >
      <span class="app-card__meta-item"
        ><NIcon size="14"><EyeOutline /></NIcon>{{ repository.watchers.toLocaleString() }}
        {{ t('istore.watchers') }}</span
      >
      <span class="app-card__meta-item"
        ><NIcon size="14"><AlertCircleOutline /></NIcon>{{ repository.openIssues.toLocaleString() }}
        {{ t('istore.issues') }}</span
      >
    </div>

    <div class="app-card__footer">
      <NTag v-if="latestVersion" size="small" :bordered="false" type="success">
        {{ t('istore.latest-release') }}: {{ latestVersion }}
      </NTag>
      <NButton type="primary" size="small" :disabled="inLibrary" :loading="store.searchLoading" @click="handleAdd">
        {{ inLibrary ? t('istore.in-library') : t('istore.add-to-library') }}
      </NButton>
    </div>
  </NCard>
</template>

<style scoped>
.app-card {
  min-height: 0;
  display: flex;
  flex-direction: column;
  border: 1px solid #ccc;
}
.app-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 8px;
}
.app-card__name {
  border: 0;
  padding: 0;
  background: none;
  cursor: pointer;
  text-align: left;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  color: var(--m3-on-surface);
}
.app-card__name:hover :deep(.n-text) {
  color: var(--m3-primary);
}
.app-card__link {
  margin-left: 4px;
  text-decoration: none;
  color: var(--m3-on-surface-variant);
}
.app-card__description {
  margin: 4px 0;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.app-card__meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 14px;
  margin: 8px 0 12px;
}
.app-card__meta-item {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
.app-card__footer {
  margin-top: auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
</style>
