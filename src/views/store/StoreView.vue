<script setup lang="ts">
/** @fileoverview Store shell: tabbed container for Discovery, Ranking, Library and Profile. */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { NTabs, NTab } from 'naive-ui'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()

const selectedTab = computed(() => String(route.name ?? 'store-home'))
function navigate(name: string) {
  void router.push({ name })
}
</script>

<template>
  <div class="store-view">
    <NTabs class="store-tabs" :value="selectedTab" type="line" @update:value="navigate">
      <NTab name="store-home">{{ t('store.nav-store-home') }}</NTab>
      <NTab name="store-ranking">{{ t('store.nav-store-ranking') }}</NTab>
      <NTab name="store-library">{{ t('store.nav-store-library') }}</NTab>
      <NTab name="store-profile">{{ t('store.profile') }}</NTab>
    </NTabs>
    <div class="panel-body">
      <router-view v-slot="{ Component, route: innerRoute }">
        <Transition name="fade" mode="out-in">
          <component :is="Component" :key="innerRoute.path" />
        </Transition>
      </router-view>
    </div>
  </div>
</template>

<style scoped>
.store-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
}
.store-tabs {
  padding: 8px var(--content-gutter) 0;
  flex-shrink: 0;
}
.panel-body {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
}
</style>
