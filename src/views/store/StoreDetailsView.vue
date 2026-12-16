<script setup lang="ts">
/** @fileoverview Store repository details page: summary, releases and README. */
import { computed, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import { NButton, NIcon, NSkeleton, NTag, NText } from 'naive-ui'
import { ArrowBackOutline, StarOutline, GitBranchOutline, CalendarOutline } from '@vicons/ionicons5'
import { useStoreDetailsStore } from '@/stores/store/storeDetails'
import { compactNumber, localeDateTimeFormat } from '@shared/utils/format'
import { submitStoreDownload } from '@/composables/store/useStoreDownload'
import StoreRatingStars from '@/components/store/StoreRatingStars.vue'
import { marked } from 'marked'
import DOMPurify from 'dompurify'

const props = defineProps<{ owner: string; name: string }>()

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const details = useStoreDetailsStore()
const renderedReadme = ref('')

const isSameRepo = computed(() => details.owner === props.owner && details.name === props.name)

function renderReadme(raw: string | null): void {
  renderedReadme.value = raw ? DOMPurify.sanitize(marked.parse(raw) as string) : ''
}

watch(
  () => details.readme,
  (raw) => renderReadme(raw),
  { immediate: true },
)

onMounted(() => {
  if (!isSameRepo.value || !details.loaded) {
    void details.load(props.owner, props.name)
  }
})

watch(
  () => route.fullPath,
  () => {
    const nextOwner = String(route.params.owner ?? '')
    const nextName = String(route.params.name ?? '')
    if (nextOwner !== props.owner || nextName !== props.name) {
      void details.load(nextOwner, nextName)
    }
  },
)

function back(): void {
  void router.back()
}
</script>

<template>
  <div class="store-details">
    <div v-if="details.loading && !details.loaded" class="store-details-loading" aria-busy="true">
      <div class="store-details-loading-header">
        <NSkeleton text class="store-skeleton-title" />
        <NSkeleton text class="store-skeleton-subtitle" />
      </div>
      <div class="store-details-loading-body">
        <NSkeleton text :repeat="4" class="store-skeleton-line" />
      </div>
    </div>

    <div v-else-if="details.error && !details.loaded" class="store-details-error">
      <NText depth="3">{{ details.error.message }}</NText>
      <NButton size="small" @click="details.load(props.owner, props.name)">
        {{ t('app.retry') }}
      </NButton>
    </div>

    <template v-else-if="details.repo">
      <header class="store-details-header">
        <NButton quaternary circle size="small" :aria-label="t('store.back')" @click="back">
          <template #icon
            ><NIcon><ArrowBackOutline /></NIcon
          ></template>
        </NButton>
        <div class="store-details-title">
          <h2 class="store-details-name">{{ details.repo.owner }}/{{ details.repo.name }}</h2>
          <p v-if="details.repo.description" class="store-details-desc">{{ details.repo.description }}</p>
        </div>
        <div class="store-details-meta">
          <span class="store-details-stat">
            <NIcon aria-hidden="true"><StarOutline /></NIcon>
            <span>{{ compactNumber(details.repo.stars) }}</span>
          </span>
          <span class="store-details-stat">
            <NIcon aria-hidden="true"><GitBranchOutline /></NIcon>
            <span>{{ compactNumber(details.repo.forks) }}</span>
          </span>
          <NTag v-if="details.repo.language" size="small" round>{{ details.repo.language }}</NTag>
          <span v-if="details.repo.updatedAt" class="store-details-updated">
            <NIcon aria-hidden="true"><CalendarOutline /></NIcon>
            <span>{{ localeDateTimeFormat(details.repo.updatedAt, 'en-US') }}</span>
          </span>
        </div>
      </header>

      <div class="store-details-body">
        <section class="store-details-release">
          <h3 class="store-details-section-title">{{ t('store.latest-release') }}</h3>
          <div v-if="details.latestRelease" class="store-details-release-card">
            <div class="store-details-release-head">
              <strong class="store-details-release-tag">{{ details.latestRelease.tagName }}</strong>
              <NTag v-if="details.latestRelease.prerelease" size="tiny" type="warning" round>
                {{ t('store.prerelease') }}
              </NTag>
              <NButton
                size="small"
                type="primary"
                class="store-details-download"
                :disabled="!details.latestRelease.assets.length"
                @click="
                  submitStoreDownload({
                    repo: details.repo!,
                    releaseTag: details.latestRelease!.tagName,
                    downloadUrl: details.latestRelease!.assets[0]?.downloadUrl ?? '',
                    browserDownloadUrl: details.latestRelease!.assets[0]?.browserDownloadUrl ?? '',
                    assetName: details.latestRelease!.assets[0]?.name ?? '',
                  })
                "
              >
                {{ t('store.download') }}
              </NButton>
            </div>
            <p v-if="details.latestRelease.name" class="store-details-release-name">
              {{ details.latestRelease.name }}
            </p>
            <p class="store-details-release-assets">
              {{ details.latestRelease.assets.length }}
              {{ t('store.assets') }}
            </p>
          </div>
          <NEmpty v-else :description="t('store.no-releases')" size="small" />
        </section>

        <section v-if="details.repo" class="store-details-rating">
          <h3 class="store-details-section-title">{{ t('store.rating') }}</h3>
          <div class="store-details-rating-row">
            <StoreRatingStars :value="0" :count="0" editable :on-select="() => {}" />
            <span class="store-details-rating-note">{{ t('store.rating-requires-signin') }}</span>
          </div>
        </section>

        <section v-if="renderedReadme" class="store-details-readme">
          <h3 class="store-details-section-title">{{ t('store.readme') }}</h3>
          <!-- eslint-disable-next-line vue/no-v-html -- renderedReadme is DOMPurify output from marked -->
          <article class="store-details-markdown" v-html="renderedReadme" />
        </section>
      </div>
    </template>
  </div>
</template>

<style scoped>
.store-details {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
}
.store-details-loading {
  padding: 24px;
}
.store-details-loading-header {
  margin-bottom: 24px;
}
.store-skeleton-title {
  width: 240px;
  height: 28px;
}
.store-skeleton-subtitle {
  width: 180px;
  height: 16px;
  margin-top: 8px;
}
.store-skeleton-line {
  margin-top: 8px;
}
.store-details-error {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 48px 24px;
}
.store-details-header {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  padding: 16px 24px 12px;
  border-bottom: 1px solid var(--m3-outline-variant);
}
.store-details-title {
  flex: 1;
  min-width: 0;
}
.store-details-name {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-details-desc {
  margin: 4px 0 0;
  font-size: 13px;
  color: var(--m3-on-surface-variant);
}
.store-details-meta {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 8px;
}
.store-details-stat {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 13px;
  color: var(--m3-on-surface-variant);
}
.store-details-updated {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-details-body {
  padding: 16px 24px;
}
.store-details-section-title {
  margin: 0 0 8px;
  font-size: 14px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-details-release-card {
  padding: 12px;
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container);
}
.store-details-release-head {
  display: flex;
  align-items: center;
  gap: 8px;
}
.store-details-release-tag {
  font-size: 15px;
  color: var(--m3-on-surface);
}
.store-details-release-name {
  margin: 6px 0 0;
  font-size: 13px;
  color: var(--m3-on-surface-variant);
}
.store-details-release-assets {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-details-readme {
  margin-top: 24px;
}
.store-details-markdown {
  font-size: 14px;
  line-height: 1.6;
  color: var(--m3-on-surface);
}
.store-details-markdown :deep(h1),
.store-details-markdown :deep(h2),
.store-details-markdown :deep(h3) {
  margin: 16px 0 8px;
  font-weight: 600;
}
.store-details-markdown :deep(p) {
  margin: 8px 0;
}
.store-details-markdown :deep(code) {
  font-family: var(--font-mono, ui-monospace, monospace);
  font-size: 0.9em;
  background: var(--m3-surface-container-high);
  padding: 2px 4px;
  border-radius: 4px;
}
.store-details-markdown :deep(pre) {
  background: var(--m3-surface-container-high);
  padding: 12px;
  border-radius: var(--radius-md);
  overflow-x: auto;
}
.store-details-markdown :deep(a) {
  color: var(--m3-primary);
}
.store-details-markdown :deep(img) {
  max-width: 100%;
  height: auto;
  border-radius: var(--radius-md);
}
</style>
