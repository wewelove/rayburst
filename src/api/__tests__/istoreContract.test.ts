import { readFileSync } from 'node:fs'
import { describe, expect, it, vi } from 'vitest'

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }))

import api from '@/api/istore'

/** Parse the non-State/non-AppHandle argument names of each iStore Tauri command. */
function rustCommandArgs(): Map<string, string[]> {
  const source = readFileSync('src-tauri/src/commands/istore.rs', 'utf-8')
  const result = new Map<string, string[]>()
  const re = /#\[tauri::command\]\s*pub async fn (\w+)\s*\(([\s\S]*?)\)\s*->/g
  for (const match of source.matchAll(re)) {
    const name = match[1]
    const args = match[2]
      .split('\n')
      .map((line) => line.trim())
      .filter(Boolean)
      .filter((part) => !/^(?:_?app|database|cancel|engine|state)\s*:/.test(part))
      .map((part) => {
        const param = part.match(/(\w+)\s*:/)
        if (!param) throw new Error(`Cannot parse arg: ${part}`)
        // Tauri converts snake_case Rust arg names to camelCase JS keys.
        return param[1].replace(/_([a-z])/g, (_, c: string) => c.toUpperCase())
      })
    result.set(name, args)
  }
  return result
}

describe('iStore Tauri command payload contract', () => {
  it('sends every required argument key matching the Rust command signature', async () => {
    const signatures = rustCommandArgs()
    expect(signatures.size).toBeGreaterThan(20)

    invokeMock.mockResolvedValue({ requestId: 0, data: null })

    const calls: Array<[string, () => Promise<unknown>]> = [
      ['istore_search_repositories', () => api.searchRepositories({ q: 'rust', page: 1, perPage: 20 })],
      ['istore_get_repository', () => api.getRepository('o', 'r')],
      ['istore_list_releases', () => api.listReleases('o', 'r', { page: 1, perPage: 20 })],
      ['istore_get_release', () => api.getRelease('o', 'r', 'v1')],
      ['istore_add_app', () => api.addApp({ githubRepoId: 1, owner: 'o', repo: 'r', name: 'r', stars: 1, forks: 0 })],
      ['istore_remove_app', () => api.removeApp(1)],
      ['istore_list_library', () => api.listLibrary()],
      ['istore_toggle_favorite', () => api.toggleFavorite(1)],
      ['istore_github_token_set', () => api.setGitHubToken('t')],
      ['istore_github_token_get', () => api.getGitHubToken()],
      ['istore_abort_request', () => api.abortRequest(1)],
      ['istore_start_download', () => api.startDownload({ downloadUrl: 'https://x', fileName: 'a.zip' })],
      ['istore_cancel_download', () => api.cancelDownload('id')],
      ['istore_pause_download', () => api.pauseDownload('id')],
      ['istore_resume_download', () => api.resumeDownload('id')],
      ['istore_remove_download', () => api.removeDownload('id')],
      ['istore_list_downloads', () => api.listDownloads()],
      ['istore_get_download', () => api.getDownload('id')],
      ['istore_verify_download', () => api.verifyDownload({ id: 'id' })],
      ['istore_check_updates', () => api.checkUpdates({ appId: 1 })],
      ['istore_update', () => api.updateApp({ appId: 1, installPath: '/tmp' })],
      ['istore_uninstall', () => api.uninstallApp({ appId: 1, keepData: true })],
      ['istore_get_settings', () => api.getSettings()],
      ['istore_set_settings', () => api.setSettings({ downloadDir: '', installDir: '', defaultPackageFormat: 'auto' })],
      ['istore_get_operation_history', () => api.getOperationHistory(1)],
      ['istore_match_assets', () => api.matchAssets({ owner: 'o', repo: 'r', tag: 'v1' })],
    ]

    for (const [command, run] of calls) {
      invokeMock.mockClear()
      await run()
      expect(invokeMock).toHaveBeenCalledTimes(1)
      const [calledCommand, payload] = invokeMock.mock.calls[0] as [string, Record<string, unknown>]
      expect(calledCommand).toBe(command)
      const expected = signatures.get(command)
      expect(expected, `missing Rust signature for ${command}`).toBeDefined()
      for (const key of expected!) {
        expect(Object.keys(payload), `${command} payload keys`).toContain(key)
      }
    }
  })
})
