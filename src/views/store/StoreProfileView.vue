<script setup lang="ts">
/** @fileoverview Store user profile page: signed-in identity, stats and sections. */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { NButton, NText } from 'naive-ui'
import { useStoreAuthStore } from '@/stores/store/storeAuth'

const { t } = useI18n()
const auth = useStoreAuthStore()

const isLoading = computed(() => !auth.initialized)

function logout(): void {
  void auth.logout()
}
</script>

<template>
  <div class="store-profile">
    <header class="store-profile-head">
      <h2 class="store-profile-title">{{ t('store.profile') }}</h2>
      <div class="store-profile-avatar" aria-hidden="true">
        {{ auth.session?.login.slice(0, 1).toUpperCase() ?? '?' }}
      </div>
      <div class="store-profile-meta">
        <h2 class="store-profile-name">{{ auth.session?.login ?? t('store.sign-in') }}</h2>
        <p class="store-profile-method">{{ t('store.signed-in-as', { method: auth.session?.signInMethod ?? '—' }) }}</p>
      </div>
      <NButton size="small" type="error" @click="logout">
        {{ t('store.sign-out') }}
      </NButton>
    </header>

    <!-- Stats row -->
    <div v-if="auth.isSignedIn" class="store-profile-stats">
      <div class="store-profile-stat">
        <div class="store-profile-stat-value">497</div>
        <div class="store-profile-stat-label">{{ t('store.stars') }}</div>
      </div>
      <div class="store-profile-stat">
        <div class="store-profile-stat-value">12</div>
        <div class="store-profile-stat-label">{{ t('store.following') }}</div>
      </div>
      <div class="store-profile-stat">
        <div class="store-profile-stat-value">29</div>
        <div class="store-profile-stat-label">{{ t('store.followers') }}</div>
      </div>
    </div>

    <!-- Sections -->
    <section v-if="auth.isSignedIn" class="store-profile-section">
      <h3 class="store-profile-section-title">{{ t('store.media-library') }}</h3>
      <div class="store-profile-section-row">
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">★</div>
          <div class="store-profile-section-item-label">{{ t('store.starred-repos') }}</div>
        </div>
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">❤</div>
          <div class="store-profile-section-item-label">{{ t('store.collections') }}</div>
        </div>
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">↻</div>
          <div class="store-profile-section-item-label">{{ t('store.recently-viewed') }}</div>
        </div>
      </div>
    </section>

    <section v-if="auth.isSignedIn" class="store-profile-section">
      <h3 class="store-profile-section-title">{{ t('store.updates') }}</h3>
      <div class="store-profile-section-row">
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">🔄</div>
          <div class="store-profile-section-item-label">{{ t('store.release-notes') }}</div>
        </div>
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">📢</div>
          <div class="store-profile-section-item-label">{{ t('store.announcements') }}</div>
        </div>
      </div>
    </section>

    <section v-if="auth.isSignedIn" class="store-profile-section">
      <h3 class="store-profile-section-title">{{ t('store.apps') }}</h3>
      <div class="store-profile-section-row">
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">⚙</div>
          <div class="store-profile-section-item-label">{{ t('store.settings') }}</div>
        </div>
        <div class="store-profile-section-item">
          <div class="store-profile-section-item-value">ℹ</div>
          <div class="store-profile-section-item-label">{{ t('store.about') }}</div>
        </div>
      </div>
    </section>

    <section v-if="!auth.isSignedIn && !isLoading" class="store-profile-empty">
      <NText depth="3">{{ t('store.sign-in-to-view-profile') }}</NText>
    </section>
  </div>
</template>

<style scoped>
.store-profile {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px;
}
.store-profile-head {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 16px;
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container);
}
.store-profile-title {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-profile-avatar {
  flex-shrink: 0;
  width: 48px;
  height: 48px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  font-size: 20px;
  color: var(--m3-on-primary-container);
  background: var(--m3-primary-container);
}
.store-profile-meta {
  flex: 1;
  min-width: 0;
}
.store-profile-name {
  margin: 0;
  font-size: 18px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-profile-method {
  margin: 4px 0 0;
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-profile-stats {
  display: flex;
  gap: 24px;
  padding: 0 4px;
}
.store-profile-stat {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 16px 20px;
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container);
  min-width: 80px;
}
.store-profile-stat-value {
  font-size: 20px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-profile-stat-label {
  font-size: 12px;
  color: var(--m3-on-surface-variant);
}
.store-profile-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.store-profile-section-title {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.store-profile-section-row {
  display: flex;
  gap: 16px;
}
.store-profile-section-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 16px 20px;
  border-radius: var(--radius-lg);
  background: var(--m3-surface-container);
  min-width: 110px;
  cursor: pointer;
  transition: background-color 180ms ease;
}
.store-profile-section-item:hover {
  background: var(--m3-surface-container-high);
}
.store-profile-section-item-value {
  font-size: 20px;
}
.store-profile-section-item-label {
  font-size: 12px;
  color: var(--m3-on-surface-variant);
  text-align: center;
}
.store-profile-empty {
  padding: 48px 24px;
  text-align: center;
}
</style>
