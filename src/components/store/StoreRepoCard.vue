<script setup lang="ts">
/** @fileoverview Repository summary card used across store listing surfaces. */
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import { NCard, NTag, NIcon } from 'naive-ui'
import { StarOutline, GitBranchOutline } from '@vicons/ionicons5'
import type { StoreRepoSummary } from '@shared/store/types'
import { compactNumber } from '@shared/utils/format'

const props = defineProps<{ repo: StoreRepoSummary }>()

const { t } = useI18n()
const target = () => ({ name: 'store-repo', params: { owner: props.repo.owner, name: props.repo.name } })

/** Platform tag color by name. */
const platformColor = (platform: string): string => {
  switch (platform.toLowerCase()) {
    case 'windows':
      return '#0078D4'
    case 'macos':
      return '#000000'
    case 'linux':
      return '#FCC624'
    case 'android':
      return '#A4C639'
    case 'ios':
      return '#A2AAAD'
    default:
      return 'var(--m3-outline-variant)'
  }
}
</script>

<template>
  <RouterLink :to="target()" class="repo-card-link">
    <NCard class="repo-card" :bordered="false" embedded>
      <div class="repo-card-head">
        <div class="repo-card-avatar" aria-hidden="true">
          {{ repo.owner.slice(0, 1).toUpperCase() }}
        </div>
        <div class="repo-card-meta">
          <div class="repo-card-name" :title="`${repo.owner}/${repo.name}`">{{ repo.name }}</div>
          <div class="repo-card-owner">{{ repo.owner }}</div>
        </div>
        <NTag v-if="repo.isNew" size="small" type="info" class="repo-card-new"> New </NTag>
      </div>
      <p v-if="repo.description" class="repo-card-desc">{{ repo.description }}</p>

      <!-- Platform badges -->
      <div v-if="repo.platforms?.length" class="repo-card-platforms">
        <NTag
          v-for="platform in repo.platforms"
          :key="platform"
          size="tiny"
          round
          class="repo-card-platform"
          :style="{ color: platformColor(platform) }"
        >
          {{ platform }}
        </NTag>
      </div>

      <div class="repo-card-foot">
        <span class="repo-card-stat" :aria-label="t('store.stars')">
          <NIcon aria-hidden="true"><StarOutline /></NIcon>
          <span>{{ compactNumber(repo.stars) }}</span>
        </span>
        <span v-if="repo.forks > 0" class="repo-card-stat" :aria-label="t('store.forks')">
          <NIcon aria-hidden="true"><GitBranchOutline /></NIcon>
          <span>{{ compactNumber(repo.forks) }}</span>
        </span>
        <NTag v-if="repo.language" size="small" round class="repo-card-lang">{{ repo.language }}</NTag>
      </div>
    </NCard>
  </RouterLink>
</template>

<style scoped>
.repo-card-link {
  display: block;
  height: 100%;
  text-decoration: none;
  color: inherit;
}
.repo-card {
  height: 100%;
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container);
  transition:
    background-color 180ms ease,
    transform var(--navigation-duration) var(--navigation-easing);
}
.repo-card:hover {
  background: var(--m3-surface-container-high);
  transform: translateY(-1px);
}
.repo-card-head {
  display: flex;
  align-items: center;
  gap: 10px;
  position: relative;
}
.repo-card-avatar {
  flex-shrink: 0;
  width: 36px;
  height: 36px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 600;
  font-size: 16px;
  color: var(--m3-on-primary-container);
  background: var(--m3-primary-container);
}
.repo-card-meta {
  min-width: 0;
  flex: 1;
}
.repo-card-name {
  font-weight: 600;
  font-size: 15px;
  color: var(--m3-on-surface);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.repo-card-owner {
  font-size: 12px;
  color: var(--m3-on-surface-variant);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.repo-card-new {
  position: absolute;
  top: 10px;
  right: 10px;
  z-index: 1;
}
.repo-card-desc {
  margin: 10px 0 8px;
  font-size: 13px;
  line-height: 1.45;
  color: var(--m3-on-surface-variant);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.repo-card-platforms {
  display: flex;
  gap: 6px;
  margin-bottom: 8px;
}
.repo-card-platform {
  font-size: 11px;
  font-weight: 500;
  border: 1px solid;
}
.repo-card-foot {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 8px;
}
.repo-card-stat {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.repo-card-lang {
  margin-left: auto;
}
</style>
