<script setup lang="ts">
/** @fileoverview iStore preference tab: GitHub token, download/install directories, default format. */
import { ref, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { NForm, NFormItem, NInput, NInputGroup, NSelect, NDivider, NButton, NIcon, NText } from 'naive-ui'
import { FolderOutline } from '@vicons/ionicons5'
import { useIStoreStore } from '@/stores/istore'
import { useAppMessage } from '@/composables/useAppMessage'
import { getErrorMessage } from '@shared/utils/errorMessage'
import PreferenceActionRegistration from './PreferenceActionRegistration.vue'
import type { IStoreSettings } from '@shared/types'

const { t } = useI18n()
const store = useIStoreStore()
const message = useAppMessage()

const form = ref<IStoreSettings>({
  downloadDir: '',
  installDir: '',
  defaultPackageFormat: 'auto',
})
const saved = ref<IStoreSettings>({ ...form.value })
const isDirty = ref(false)
const tokenInput = ref('')
const saving = ref(false)

const formatOptions = [
  { label: t('istore.settings.format-auto'), value: 'auto' },
  { label: 'ZIP', value: 'zip' },
  { label: 'EXE', value: 'exe' },
  { label: 'MSI', value: 'msi' },
  { label: 'DMG', value: 'dmg' },
  { label: 'PKG', value: 'pkg' },
  { label: 'AppImage', value: 'appimage' },
  { label: 'DEB', value: 'deb' },
  { label: 'RPM', value: 'rpm' },
]

function checkDirty(): void {
  isDirty.value =
    form.value.downloadDir !== saved.value.downloadDir ||
    form.value.installDir !== saved.value.installDir ||
    form.value.defaultPackageFormat !== saved.value.defaultPackageFormat
}

async function pickDir(target: 'downloadDir' | 'installDir'): Promise<void> {
  try {
    const selected = await openDialog({ directory: true, multiple: false })
    if (typeof selected === 'string' && selected.trim()) {
      form.value[target] = selected
      checkDirty()
    }
  } catch (error) {
    message.error(getErrorMessage(error))
  }
}

async function loadSettings(): Promise<void> {
  const loaded = await store.getSettings()
  if (loaded) {
    form.value = { ...loaded }
  } else {
    form.value = {
      downloadDir: '',
      installDir: '',
      defaultPackageFormat: 'auto',
    }
  }
  saved.value = { ...form.value }
  checkDirty()
  await store.getGitHubToken().catch(() => undefined)
}

async function handleSave(): Promise<void> {
  saving.value = true
  try {
    if (tokenInput.value.trim()) {
      await store.setGitHubToken(tokenInput.value.trim())
      tokenInput.value = ''
      message.success(t('istore.settings.token-saved'))
    }
    const ok = await store.setSettings({ ...form.value })
    if (!ok) {
      message.error(t('preferences.save-fail-message'))
      return
    }
    saved.value = { ...form.value }
    checkDirty()
    message.success(t('preferences.save-success-message'))
  } finally {
    saving.value = false
  }
}

function handleReset(): void {
  form.value = { ...saved.value }
  tokenInput.value = ''
  checkDirty()
}

onMounted(() => {
  void loadSettings()
})
</script>

<template>
  <div class="preference-form-wrapper">
    <div class="preference-form-scroll">
      <NForm label-placement="left" label-align="left" label-width="260px" size="small" class="form-preference">
        <NDivider title-placement="left">{{ t('istore.settings.token-section') }}</NDivider>
        <NFormItem :label="t('istore.settings.github-token')">
          <NInputGroup>
            <NInput
              v-model:value="tokenInput"
              type="password"
              show-password-on="click"
              :placeholder="
                store.tokenConfigured ? t('istore.settings.token-configured') : t('istore.settings.token-placeholder')
              "
            />
            <NButton :loading="saving" @click="handleSave">{{ t('istore.settings.save-token') }}</NButton>
          </NInputGroup>
        </NFormItem>
        <NFormItem label=" ">
          <NText depth="3">{{ t('istore.settings.token-hint') }}</NText>
        </NFormItem>

        <NDivider title-placement="left">{{ t('istore.settings.download-section') }}</NDivider>
        <NFormItem :label="t('istore.settings.download-dir')">
          <NInputGroup>
            <NInput v-model:value="form.downloadDir" @update:value="checkDirty" />
            <NButton :title="t('app.choose-folder')" @click="pickDir('downloadDir')">
              <template #icon
                ><NIcon><FolderOutline /></NIcon
              ></template>
            </NButton>
          </NInputGroup>
        </NFormItem>
        <NFormItem :label="t('istore.settings.default-format')">
          <NSelect
            v-model:value="form.defaultPackageFormat"
            :options="formatOptions"
            class="pref-control-full"
            @update:value="checkDirty"
          />
        </NFormItem>

        <NDivider title-placement="left">{{ t('istore.settings.install-section') }}</NDivider>
        <NFormItem :label="t('istore.settings.install-dir')">
          <NInputGroup>
            <NInput v-model:value="form.installDir" @update:value="checkDirty" />
            <NButton :title="t('app.choose-folder')" @click="pickDir('installDir')">
              <template #icon
                ><NIcon><FolderOutline /></NIcon
              ></template>
            </NButton>
          </NInputGroup>
        </NFormItem>
      </NForm>
    </div>
    <PreferenceActionRegistration :is-dirty="isDirty" @save="handleSave" @discard="handleReset" />
  </div>
</template>

<style scoped>
.form-preference {
  padding: 8px var(--content-gutter);
}
</style>
