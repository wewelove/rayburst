/** @fileoverview storeAuth tests (backendFetch and storeFetch mocked). */
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { invoke } from '@tauri-apps/api/core'
import { useStoreAuthStore } from '@/stores/store/storeAuth'
import { backendFetch } from '@/api/store/backend'
import { storeFetch } from '@/api/store/client'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}))
vi.mock('@/api/store/backend', () => ({
  backendFetch: vi.fn(),
}))
vi.mock('@/api/store/client', () => ({
  storeFetch: vi.fn(),
}))

describe('storeAuth', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.resetAllMocks()
    vi.mocked(invoke).mockResolvedValue(undefined)
    vi.mocked(storeFetch).mockResolvedValue({
      login: 'komi-store',
      avatar_url: 'https://avatars.githubusercontent.com/u/1?v=4',
    })
  })

  it('starts unsigned in and uninitialized', () => {
    const store = useStoreAuthStore()
    expect(store.isSignedIn).toBe(false)
    expect(store.session).toBeNull()
    expect(store.initialized).toBe(false)
  })

  it('signInWithOAuth defers with a backend error', async () => {
    const store = useStoreAuthStore()
    await expect(store.signInWithOAuth()).rejects.toThrow('without a backend')
    expect(store.signInError).toContain('without a backend')
    expect(store.signingIn).toBe(false)
  })

  it('signInWithDevice persists session and returns device flow data', async () => {
    vi.mocked(backendFetch)
      .mockResolvedValueOnce({
        device_code: 'dc_1',
        user_code: 'USER-CODE',
        verification_uri: 'https://github.com/login/device',
        expires_in: 900,
        interval: 5,
      })
      .mockResolvedValueOnce({ access_token: 'gho_token_123' })

    const store = useStoreAuthStore()
    const result = await store.signInWithDevice()

    expect(result).toEqual({
      userCode: 'USER-CODE',
      verificationUri: 'https://github.com/login/device',
      expiresIn: 900,
      interval: 5,
      deviceCode: 'dc_1',
    })
    expect(store.isSignedIn).toBe(true)
    expect(store.session?.login).toBe('komi-store')
    expect(store.session?.signInMethod).toBe('device')
    expect(store.signingIn).toBe(false)
    expect(store.signInError).toBeNull()

    // backendFetch: deviceStart POST then devicePoll POST form
    const [startPath, startOpts] = vi.mocked(backendFetch).mock.calls[0] as [string, unknown]
    expect(startPath).toBe('/auth/device/start')
    expect(startOpts).toMatchObject({ method: 'POST', body: {} })

    const [pollPath, pollOpts] = vi.mocked(backendFetch).mock.calls[1] as [string, unknown]
    expect(pollPath).toBe('/auth/device/poll')
    expect(pollOpts).toMatchObject({ method: 'POST', body: 'device_code=dc_1' })

    // storeFetch validates token against GitHub /user
    expect(vi.mocked(storeFetch)).toHaveBeenCalledWith('https://api.github.com/user', { token: 'gho_token_123' })
    // invoke persists the session to native storage
    expect(vi.mocked(invoke)).toHaveBeenCalledWith('store_save_user_session', {
      login: 'komi-store',
      avatarUrl: 'https://avatars.githubusercontent.com/u/1?v=4',
      token: 'gho_token_123',
      tokenId: expect.any(String),
      method: 'device',
      expiresAt: expect.any(Number),
    })
  })

  it('signInWithDevice degrades gracefully when backendStart fails', async () => {
    vi.mocked(backendFetch).mockRejectedValueOnce(new Error('backend unreachable'))
    const store = useStoreAuthStore()
    await expect(store.signInWithDevice()).rejects.toThrow('backend unreachable')
    expect(store.signInError).toContain('backend unreachable')
    expect(store.isSignedIn).toBe(false)
    expect(store.signingIn).toBe(false)
  })

  it('signInWithPat persists a PAT session', async () => {
    const store = useStoreAuthStore()
    await store.signInWithPat({ token: 'pat_token', login: 'alice' })
    expect(store.isSignedIn).toBe(true)
    expect(store.session?.login).toBe('alice')
    expect(store.session?.signInMethod).toBe('pat')
    expect(store.signingIn).toBe(false)
    expect(vi.mocked(invoke)).toHaveBeenCalledWith('store_save_user_session', {
      login: 'alice',
      avatarUrl: null,
      token: 'pat_token',
      tokenId: expect.any(String),
      method: 'pat',
      expiresAt: null,
    })
  })

  it('logout clears the session', async () => {
    const store = useStoreAuthStore()
    await store.signInWithPat({ token: 'pat_token', login: 'alice' })
    expect(store.isSignedIn).toBe(true)
    await store.logout()
    expect(store.isSignedIn).toBe(false)
    expect(store.session).toBeNull()
    expect(vi.mocked(invoke)).toHaveBeenCalledWith('store_clear_user_session')
  })
})
