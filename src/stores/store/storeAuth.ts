/**
 * @fileoverview Pinia store for store sign-in state (PAT-first, OAuth/Device
 * flow deferred to the backend). The token itself never leaves native storage;
 * the frontend only holds a tokenId and session metadata.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { logger } from '@shared/logger'
import type { StoreUserSession } from '@shared/store/types'

/** Persists a user session through native storage, replacing any prior one. */
async function persistSession(params: {
  login: string
  avatarUrl?: string
  token: string
  tokenId: string
  method: StoreUserSession['signInMethod']
  expiresAt?: number
}): Promise<void> {
  await invoke('store_save_user_session', {
    login: params.login,
    avatar_url: params.avatarUrl ?? null,
    token: params.token,
    token_id: params.tokenId,
    method: params.method,
    expires_at: params.expiresAt ?? null,
  })
}

/** Reads the current session from native storage (without the token). */
async function loadSession(): Promise<StoreUserSession | null> {
  const row = await invoke<[string, string, string, string, string, number | null] | null>('store_user_session', {
    include_token: false,
  })
  if (!row) return null
  const [login, avatarUrl, , tokenId, method, expiresAt] = row
  return {
    login,
    avatarUrl: avatarUrl || undefined,
    tokenId,
    expiresAt: expiresAt ?? undefined,
    signInMethod: method as StoreUserSession['signInMethod'],
  }
}

/** Clears the current session (logout). */
async function clearSession(): Promise<void> {
  await invoke('store_clear_user_session')
}

export const useStoreAuthStore = defineStore('storeAuth', () => {
  const session = ref<StoreUserSession | null>(null)
  const signingIn = ref(false)
  const signInError = ref<string | null>(null)
  const initialized = ref(false)

  const isSignedIn = computed(() => session.value !== null)

  /** Hydrates session from native storage on app start. */
  async function init(): Promise<void> {
    if (initialized.value) return
    initialized.value = true
    try {
      session.value = await loadSession()
    } catch (error) {
      logger.warn('storeAuth.init', error)
    }
  }

  /** Signs in with a Personal Access Token (validated against GitHub /user). */
  async function signInWithPat(params: {
    token: string
    login: string
    avatarUrl?: string
    expiresAt?: number
  }): Promise<void> {
    signingIn.value = true
    signInError.value = null
    const tokenId = crypto.randomUUID()
    try {
      await persistSession({
        login: params.login,
        avatarUrl: params.avatarUrl,
        token: params.token,
        tokenId,
        method: 'pat',
        expiresAt: params.expiresAt,
      })
      session.value = {
        login: params.login,
        avatarUrl: params.avatarUrl,
        tokenId,
        expiresAt: params.expiresAt,
        signInMethod: 'pat',
      }
    } catch (error) {
      signInError.value = error instanceof Error ? error.message : String(error)
      logger.warn('storeAuth.signInWithPat', error)
      throw error
    } finally {
      signingIn.value = false
    }
  }

  /** OAuth / Device flow — delegates to the backend when available. */
  async function signInWithOAuth(): Promise<void> {
    signingIn.value = true
    signInError.value = null
    try {
      // Backend-mediated OAuth handoff: the backend issues the token and the
      // client persists the resulting session. Deferred until M3.3.
      throw new Error('OAuth sign-in is not yet available without a backend')
    } catch (error) {
      signInError.value = error instanceof Error ? error.message : String(error)
      throw error
    } finally {
      signingIn.value = false
    }
  }

  /** Logs out by clearing the native session. */
  async function logout(): Promise<void> {
    await clearSession()
    session.value = null
    signInError.value = null
  }

  return {
    session,
    signingIn,
    signInError,
    initialized,
    isSignedIn,
    init,
    signInWithPat,
    signInWithOAuth,
    logout,
  }
})
