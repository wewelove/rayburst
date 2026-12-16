/**
 * @fileoverview Global state for the Rayburst Store feature: backend
 * availability, navigation flags and shared loading indicators.
 *
 * Komi backend-dependent surfaces degrade gracefully: when the backend is
 * unreachable the app still browses and searches via the direct forges.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

export const useStoreAppStore = defineStore('storeApp', () => {
  /** Whether the Komi backend endpoints are reachable right now. */
  const backendAvailable = ref(true)
  /** Last backend health probe time (epoch ms); 0 until probed. */
  const backendProbedAt = ref(0)
  /** True while any store page is fetching its initial payload. */
  const browsing = ref(false)
  /** True when the store library update check is running. */
  const checkingUpdates = ref(false)

  const isOffline = computed(() => !backendAvailable.value)

  function markBackendUnavailable(): void {
    backendAvailable.value = false
    backendProbedAt.value = Date.now()
  }

  function markBackendAvailable(): void {
    backendAvailable.value = true
    backendProbedAt.value = Date.now()
  }

  return {
    backendAvailable,
    backendProbedAt,
    browsing,
    checkingUpdates,
    isOffline,
    markBackendUnavailable,
    markBackendAvailable,
  }
})
