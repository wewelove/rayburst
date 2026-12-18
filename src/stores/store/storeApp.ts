/**
 * @fileoverview Global state for the Rayburst Store feature: backend
 * availability, navigation flags and shared loading indicators.
 *
 * Komi backend-dependent surfaces degrade gracefully: when the backend is
 * unreachable the app still browses and searches via the direct forges.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { backendFetch } from '@/api/store/backend'
import { logger } from '@shared/logger'

/** Minimum interval between backend health probes (ms). */
const PROBE_INTERVAL_MS = 60_000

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

  /** True when enough time has passed since the last probe to probe again. */
  const dueForProbe = computed(() => Date.now() - backendProbedAt.value >= PROBE_INTERVAL_MS)

  function markBackendUnavailable(): void {
    backendAvailable.value = false
    backendProbedAt.value = Date.now()
  }

  function markBackendAvailable(): void {
    backendAvailable.value = true
    backendProbedAt.value = Date.now()
  }

  /**
   * Probes the Komi backend health endpoint (`GET /v1/health`).
   * Returns true when the backend is reachable, false otherwise. Never throws.
   * Callers should respect `dueForProbe` to avoid hammering the backend.
   */
  async function probeBackend(): Promise<boolean> {
    try {
      const health = await backendFetch<{ status?: string }>('/health')
      const ok = health?.status === 'healthy' || health?.status === 'ok'
      if (ok) markBackendAvailable()
      else markBackendUnavailable()
      return ok
    } catch (error) {
      logger.warn('storeApp.probeBackend', error)
      markBackendUnavailable()
      return false
    }
  }

  return {
    backendAvailable,
    backendProbedAt,
    browsing,
    checkingUpdates,
    isOffline,
    dueForProbe,
    markBackendUnavailable,
    markBackendAvailable,
    probeBackend,
  }
})
