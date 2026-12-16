<script setup lang="ts">
/** @fileoverview Store sign-in page (PAT first; OAuth deferred to backend). */
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { NButton, NInput, NCard, useDialog } from 'naive-ui'
import { KeyOutline, AlertCircleOutline } from '@vicons/ionicons5'
import { useStoreAuthStore } from '@/stores/store/storeAuth'

const { t } = useI18n()
const router = useRouter()
const dialog = useDialog()
const auth = useStoreAuthStore()

const token = ref('')
const login = ref('')
const submitError = ref<string | null>(null)

const disabled = computed(() => auth.signingIn)

async function handleSubmit(): Promise<void> {
  submitError.value = null
  const trimmed = token.value.trim()
  if (!trimmed) {
    submitError.value = t('store.token-required')
    return
  }
  try {
    await auth.signInWithPat({
      token: trimmed,
      login: login.value.trim() || 'unknown',
    })
    void router.push({ name: 'store-home' })
  } catch (error) {
    submitError.value = error instanceof Error ? error.message : String(error)
  }
}

async function handleOAuth(): Promise<void> {
  try {
    await auth.signInWithOAuth()
  } catch (error) {
    dialog.error({
      title: t('store.sign-in-error'),
      content: error instanceof Error ? error.message : String(error),
    })
  }
}
</script>

<template>
  <div class="store-login">
    <NCard class="store-login-card" embedded :bordered="false">
      <div class="store-login-head">
        <NIcon aria-hidden="true"><KeyOutline /></NIcon>
        <h2 class="store-login-title">{{ t('store.sign-in') }}</h2>
      </div>

      <div class="store-login-body">
        <p class="store-login-intro">{{ t('store.sign-in-intro') }}</p>

        <NInput
          v-model:value="login"
          size="large"
          :placeholder="t('store.login-placeholder')"
          :label="t('store.login-label')"
          :disabled="disabled"
          clearable
        />

        <NInput
          v-model:value="token"
          type="password"
          size="large"
          :placeholder="t('store.token-placeholder')"
          :label="t('store.token-label')"
          :disabled="disabled"
          clearable
          show-password
        />

        <div v-if="submitError" class="store-login-error">
          <NIcon aria-hidden="true"><AlertCircleOutline /></NIcon>
          <span>{{ submitError }}</span>
        </div>

        <NButton type="primary" size="large" block :disabled="disabled || !token.trim()" @click="handleSubmit">
          {{ t('store.sign-in-button') }}
        </NButton>

        <div class="store-login-divider">{{ t('store.or') }}</div>

        <NButton size="large" block :disabled="disabled" @click="handleOAuth">
          {{ t('store.sign-in-oauth') }}
        </NButton>
      </div>
    </NCard>
  </div>
</template>

<style scoped>
.store-login {
  display: flex;
  justify-content: center;
  align-items: center;
  height: 100%;
  min-height: 0;
  padding: 40px 24px;
  overflow-y: auto;
}
.store-login-card {
  max-width: 420px;
  width: 100%;
}
.store-login-head {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 20px;
}
.store-login-head NIcon {
  font-size: 24px;
}
.store-login-title {
  margin: 0;
  font-size: 20px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-login-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.store-login-intro {
  margin: 0 0 4px;
  font-size: 13px;
  color: var(--m3-on-surface-variant);
}
.store-login-error {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: var(--radius-md);
  font-size: 13px;
  color: var(--m3-error);
  background: var(--m3-error-container);
}
.store-login-divider {
  display: flex;
  align-items: center;
  text-align: center;
  gap: 8px;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-login-divider::before,
.store-login-divider::after {
  content: '';
  flex: 1;
  border-bottom: 1px solid var(--m3-outline-variant);
}
</style>
