<script setup lang="ts">
/** @fileoverview Store developer profile page: repositories and ratings by a user. */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { NSkeleton, NText } from 'naive-ui'
import { PersonOutline } from '@vicons/ionicons5'
import { useStoreAuthStore } from '@/stores/store/storeAuth'

const { t } = useI18n()
const route = useRoute()
const auth = useStoreAuthStore()
const login = computed(() => String(route.params.login ?? ''))
const isLoading = ref(false)

onMounted(() => {
  void auth.init()
  isLoading.value = false
})
</script>

<template>
  <div class="store-developer">
    <header v-if="login" class="store-developer-head">
      <h2 class="store-developer-title">{{ t('store.developer-profile') }}</h2>
      <NIcon aria-hidden="true"><PersonOutline /></NIcon>
      <h2 class="store-developer-name">{{ login }}</h2>
    </header>

    <section v-if="isLoading" class="store-developer-loading" aria-busy="true">
      <NSkeleton v-for="i in 4" :key="i" height="56px" class="store-developer-skeleton" />
    </section>

    <section v-else class="store-developer-empty">
      <NText depth="3">{{ t('store.developer-empty-hint') }}</NText>
    </section>
  </div>
</template>

<style scoped>
.store-developer {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-developer-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 16px 0;
}
.store-developer-name {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-developer-loading {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.store-developer-skeleton {
  border-radius: var(--radius-md);
}
.store-developer-empty {
  padding: 48px 24px;
  text-align: center;
}
</style>
