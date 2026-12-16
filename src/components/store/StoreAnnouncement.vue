<script setup lang="ts">
/** @fileoverview Store announcements / What's New banner. Reads a static JSON
 * source (deferred to the Komi backend announcements endpoint in M4.2). */
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { NButton, NIcon } from 'naive-ui'
import { InformationOutline, CloseOutline } from '@vicons/ionicons5'

interface Announcement {
  id: string
  title: string
  body?: string
  severity: 'info' | 'success' | 'warning' | 'error'
  link?: string
  linkLabel?: string
}

const { t } = useI18n()
const announcements = ref<Announcement[]>([])
const dismissed = ref<Set<string>>(new Set())
const visible = ref(false)

const activeAnnouncements = computed(() => announcements.value.filter((a) => !dismissed.value.has(a.id)))

onMounted(async () => {
  try {
    const res = await fetch('/announcements.json', { cache: 'no-store' })
    if (res.ok) announcements.value = (await res.json()) as Announcement[]
  } catch {
    // Static announcements are optional; silence failures.
  }
  visible.value = activeAnnouncements.value.length > 0
})

function dismiss(id: string): void {
  dismissed.value.add(id)
  if (activeAnnouncements.value.length === 0) visible.value = false
}
</script>

<template>
  <div v-if="visible && activeAnnouncements.length" class="store-announcement">
    <div
      v-for="ann in activeAnnouncements"
      :key="ann.id"
      class="store-announcement-item"
      :class="`store-announcement-${ann.severity}`"
    >
      <div class="store-announcement-body">
        <NIcon aria-hidden="true" :class="`store-announcement-icon-${ann.severity}`">
          <InformationOutline />
        </NIcon>
        <div class="store-announcement-content">
          <div class="store-announcement-title">{{ ann.title }}</div>
          <div v-if="ann.body" class="store-announcement-body-text">{{ ann.body }}</div>
        </div>
      </div>
      <div class="store-announcement-actions">
        <NButton v-if="ann.link" size="small" :href="ann.link" target="_blank" ghost>
          {{ ann.linkLabel || t('store.read-more') }}
        </NButton>
        <NButton size="small" ghost @click="dismiss(ann.id)">
          <template #icon
            ><NIcon><CloseOutline /></NIcon
          ></template>
        </NButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.store-announcement {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.store-announcement-item {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 10px 14px;
  border-radius: var(--radius-md);
  border: 1px solid var(--m3-outline-variant);
}
.store-announcement-info {
  background: var(--m3-info-container);
  border-color: var(--m3-info-container);
}
.store-announcement-success {
  background: var(--m3-success-container);
  border-color: var(--m3-success-container);
}
.store-announcement-warning {
  background: var(--m3-warning-container);
  border-color: var(--m3-warning-container);
}
.store-announcement-error {
  background: var(--m3-error-container);
  border-color: var(--m3-error-container);
}
.store-announcement-icon-info {
  color: var(--m3-info);
}
.store-announcement-icon-success {
  color: var(--m3-success);
}
.store-announcement-icon-warning {
  color: var(--m3-warning);
}
.store-announcement-icon-error {
  color: var(--m3-error);
}
.store-announcement-body {
  flex: 1;
  min-width: 0;
}
.store-announcement-title {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: inherit;
}
.store-announcement-body-text {
  margin: 2px 0 0;
  font-size: 12px;
  opacity: 0.9;
  color: inherit;
}
.store-announcement-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}
</style>
