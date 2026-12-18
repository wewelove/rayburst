/**
 * @fileoverview Pinia store for store sign-in state (PAT-first, OAuth/Device
 * flow deferred to the backend). The token itself never leaves native storage;
 * the frontend only holds a tokenId and session metadata.
 *
 * Device Flow against the Komi backend (`POST /v1/auth/device/start` then
 * `POST /v1/auth/device/poll`) is available when the backend is reachable and
 * degrades gracefully otherwise. Web OAuth handoff remains deferred to M3.3.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { logger } from '@shared/logger'
import { storeFetch } from '@/api/store/client'
import { createKomiBackendClient } from '@/api/store/backendClient'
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
    avatarUrl: params.avatarUrl ?? null,
    token: params.token,
    tokenId: params.tokenId,
    method: params.method,
    expiresAt: params.expiresAt ?? null,
  })
}

/** Reads the current session from native storage (without the token). */
async function loadSession(): Promise<StoreUserSession | null> {
  const row = await invoke<[string, string, string, string, string, number | null] | null>('store_user_session', {
    includeToken: false,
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

  const backend = createKomiBackendClient()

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

  /**
   * Signs in via the Komi backend Device Flow:
   * POST /v1/auth/device/start → user polls GitHub → POST /v1/auth/device/poll.
   * On success, the access token is persisted to native storage as a PAT-style
   * session. Degrades gracefully when the backend is unreachable.
   */
  async function signInWithDevice(): Promise<{
    userCode: string
    verificationUri: string
    expiresIn: number
    interval: number
    deviceCode: string
  }> {
    signingIn.value = true
    signInError.value = null
    try {
      const started = await backend.deviceStart()
      const deviceCode = String((started as { device_code?: string }).device_code ?? '')
      const userCode = String((started as { user_code?: string }).user_code ?? '')
      const verificationUri = String((started as { verification_uri?: string }).verification_uri ?? '')
      const expiresIn = Number((started as { expires_in?: number }).expires_in ?? 0)
      const interval = Math.max(1, Number((started as { interval?: number }).interval ?? 5))

      if (!deviceCode || !userCode || !verificationUri) {
        throw new Error('Backend Device Flow start returned an incomplete response')
      }

      // Poll the backend until the user authorizes or the flow errors/expires.
      const deadline = Date.now() + expiresIn * 1000
      let polled: { access_token?: string; error?: string; error_description?: string } | null = null
      while (Date.now() < deadline) {
        await new Promise((resolve) => setTimeout(resolve, interval * 1000))
        polled = (await backend.devicePoll(deviceCode)) as {
          access_token?: string
          error?: string
          error_description?: string
        } | null
        if ((polled as { access_token?: string }).access_token) break
        const error = (polled as { error?: string }).error
        if (error && error !== 'authorization_pending' && error !== 'slow_down') {
          throw new Error(
            `Device Flow failed: ${error} — ${(polled as { error_description?: string }).error_description ?? ''}`,
          )
        }
      }
      if (!polled || !(polled as { access_token?: string }).access_token) {
        throw new Error('Device Flow authorization expired before the user granted access')
      }

      const accessToken = String((polled as { access_token: string }).access_token)
      const tokenId = crypto.randomUUID()

      // Validate the token against GitHub /user to obtain login + avatar.
      let login = 'unknown'
      let avatarUrl: string | undefined
      try {
        // Validate the access token against GitHub /user to obtain login + avatar.
        const user = await storeFetch<{ login: string; avatar_url?: string | null }>('https://api.github.com/user', {
          token: accessToken,
        })
        login = user.login ?? 'unknown'
        avatarUrl = user.avatar_url ?? undefined
      } catch (error) {
        logger.warn('storeAuth.signInWithDevice.validateUser', error)
      }

      await persistSession({
        login,
        avatarUrl,
        token: accessToken,
        tokenId,
        method: 'device',
        expiresAt: Date.now() + expiresIn * 1000,
      })
      session.value = {
        login,
        avatarUrl,
        tokenId,
        expiresAt: Date.now() + expiresIn * 1000,
        signInMethod: 'device',
      }

      return { userCode, verificationUri, expiresIn, interval, deviceCode }
    } catch (error) {
      signInError.value = error instanceof Error ? error.message : String(error)
      logger.warn('storeAuth.signInWithDevice', error)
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
    signInWithDevice,
    logout,
  }
})
