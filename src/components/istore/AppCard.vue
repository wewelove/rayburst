<script setup lang="ts">
/** @fileoverview Repository card shown in iStore discovery results. */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { NCard, NSpace, NTag, NButton, NIcon, NText } from 'naive-ui'
import { StarOutline, GitBranchOutline, LinkOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import type { RepositoryDTO } from '@shared/types'

const props = defineProps<{ repository: RepositoryDTO }>()
const { t } = useI18n()
const store = useIStoreStore()

const inLibrary = computed(() => props.repository.inLibrary)

async function handleAdd() {
  await store.addApp({
    githubRepoId: props.repository.githubRepoId,
    owner: props.repository.owner,
    repo: props.repository.name,
    name: props.repository.name,
    description: props.repository.description ?? '',
    homepage: props.repository.homepage ?? '',
    license: props.repository.license ?? '',
    defaultBranch: props.repository.defaultBranch,
    stars: props.repository.stars,
    forks: props.repository.forks,
  })
}
</script>

<template>
  <NCard :bordered="false" class="app-card">
    <div class="app-card__header">
      <div class="app-card__name">
        <NText strong size="large">
          {{ repository.fullName }}
        </NText>
        <a :href="repository.htmlUrl" target="_blank" rel="noopener noreferrer" class="app-card__link">
          <NIcon size="16"><LinkOutline /></NIcon>
        </a>
      </div>
      <NTag size="small" :bordered="false" type="info">
        {{ repository.defaultBranch }}
      </NTag>
    </div>

    <div v-if="repository.description" class="app-card__description">
      {{ repository.description }}
    </div>

    <NSpace class="app-card__meta" size="large" wrap>
      <span class="app-card__meta-item">
        <NIcon size="14" color="gray"><StarOutline /></NIcon>
        {{ repository.stars }}
      </span>
      <span class="app-card__meta-item">
        <NIcon size="14" color="gray"><GitBranchOutline /></NIcon>
        {{ repository.forks }}
      </span>
      <span class="app-card__meta-item">{{ repository.watchers }} watchers</span>
      <span class="app-card__meta-item">{{ repository.openIssues }} issues</span>
    </NSpace>

    <div class="app-card__actions">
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
}
.app-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 8px;
}
.app-card__name {
  display: flex;
  align-items: center;
  gap: 6px;
}
.app-card__link {
  margin-left: 4px;
  text-decoration: none;
}
.app-card__description {
  margin: 4px 0;
  font-size: var(--font-size-sm);
  opacity: 0.85;
}
.app-card__meta {
  margin: 8px 0 12px;
}
.app-card__meta-item {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.app-card__actions {
  margin-top: auto;
  display: flex;
  justify-content: flex-end;
}
</style>
