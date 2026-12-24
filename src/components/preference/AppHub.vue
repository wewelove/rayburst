<script setup lang="ts">
/** @fileoverview AppHub preference tab: GitHub access token for the AppHub API client. */
import { ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { usePreferenceStore } from '@/stores/preference'
import { NInput, NButton, NCard } from 'naive-ui'
import { KeyOutline } from '@vicons/ionicons5'

const { t } = useI18n()
const preferenceStore = usePreferenceStore()

const token = ref(preferenceStore.config.githubToken ?? '')

const saveToken = async () => {
  const ok = await preferenceStore.updateAndSave({ githubToken: token.value })
  if (ok) {
    console.warn(t('apphub.token-saved'))
  } else {
    console.warn(t('apphub.token-save-failed'))
  }
}

watch(
  () => preferenceStore.config.githubToken,
  (val) => {
    if (val != null) token.value = val
  },
)
</script>

<template>
  <div class="preference-apphub">
    <NCard bordered>
      <div class="apphub-pref-section">
        <div class="apphub-pref-title">
          <NIcon :size="18" aria-hidden="true"><KeyOutline /></NIcon>
          <span>{{ t('apphub.github-token') }}</span>
        </div>
        <div class="apphub-pref-desc">{{ t('apphub.github-token-desc') }}</div>
        <NInput
          v-model="token"
          type="password"
          show-password
          :placeholder="t('apphub.github-token-placeholder')"
          class="apphub-token-input"
        />
        <NButton type="primary" size="small" @click="saveToken">
          {{ t('apphub.save') }}
        </NButton>
        <div class="apphub-pref-note">{{ t('apphub.github-token-note') }}</div>
      </div>
    </NCard>
  </div>
</template>

<style scoped>
.preference-apphub {
  height: 100%;
  overflow-y: auto;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.apphub-pref-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.apphub-pref-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-weight: 600;
  font-size: var(--font-size-lg);
}
.apphub-pref-desc {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  margin-bottom: 4px;
}
.apphub-token-input {
  width: 100%;
  max-width: 480px;
}
.apphub-pref-note {
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
  margin-top: 6px;
}
</style>
