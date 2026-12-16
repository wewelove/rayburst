<script setup lang="ts">
/** @fileoverview Store preference tab: download directory, auto-open installer, notifications. */
import { useI18n } from 'vue-i18n'
import { usePreferenceStore } from '@/stores/preference'
import { usePreferenceForm } from '@/composables/usePreferenceForm'
import { NForm, NFormItem, NInput, NSwitch, NIcon } from 'naive-ui'
import { FolderOpenOutline } from '@vicons/ionicons5'
import PreferenceActionRegistration from './PreferenceActionRegistration.vue'
import PreferenceHintLabel from './PreferenceHintLabel.vue'

const { t } = useI18n()
const preferenceStore = usePreferenceStore()

type StoreForm = ReturnType<typeof buildForm>

const buildForm = () => ({
  storeDownloadDir: preferenceStore.config.storeDownloadDir,
  storeAutoOpenInstaller: preferenceStore.config.storeAutoOpenInstaller,
  storeNotifyOnComplete: preferenceStore.config.storeNotifyOnComplete,
})

const transformForStore = (form: StoreForm) => ({
  storeDownloadDir: form.storeDownloadDir,
  storeAutoOpenInstaller: form.storeAutoOpenInstaller,
  storeNotifyOnComplete: form.storeNotifyOnComplete,
})

const { form, isDirty, handleSave, handleReset } = usePreferenceForm({
  buildForm,
  transformForStore,
})
</script>

<template>
  <PreferenceActionRegistration :is-dirty="isDirty" @save="handleSave" @discard="handleReset">
    <h2 class="pref-store-title">{{ t('preferences.store') }}</h2>
    <div class="pref-store">
      <NForm size="large" label-width="170px" :gutter="20">
        <NFormItem :label="t('preferences.store-download-dir')" :required="true">
          <template #default>
            <NInput v-model:value="form.storeDownloadDir" placeholder="Rayburst Store" clearable>
              <template #prefix>
                <NIcon aria-hidden="true"><FolderOpenOutline /></NIcon>
              </template>
            </NInput>
            <PreferenceHintLabel
              :label="t('preferences.store-download-dir')"
              :hint="t('preferences.store-download-dir-hint')"
            />
          </template>
        </NFormItem>

        <NFormItem :label="t('preferences.store-auto-open-installer')">
          <template #default>
            <NSwitch v-model:value="form.storeAutoOpenInstaller" />
            <PreferenceHintLabel
              :label="t('preferences.store-auto-open-installer')"
              :hint="t('preferences.store-auto-open-installer-hint')"
            />
          </template>
        </NFormItem>

        <NFormItem :label="t('preferences.store-notify-on-complete')">
          <template #default>
            <NSwitch v-model:value="form.storeNotifyOnComplete" />
            <PreferenceHintLabel
              :label="t('preferences.store-notify-on-complete')"
              :hint="t('preferences.store-notify-on-complete-hint')"
            />
          </template>
        </NFormItem>
      </NForm>
    </div>
  </PreferenceActionRegistration>
</template>

<style scoped>
.pref-store {
  display: flex;
  flex-direction: column;
  gap: 24px;
  min-height: 0;
}
</style>
