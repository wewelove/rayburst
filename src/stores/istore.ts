/** @fileoverview Pinia store for Rayburst iStore: GitHub discovery and local app library.
 *
 * Commands delegate to `src/api/istore.ts`; database-backed mutations initialize
 * the native SQLite owner first. Errors are normalized via `getErrorMessage` and
 * surfaced on `error` for the UI to display.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { getErrorMessage } from '@shared/utils/errorMessage'
import { logger } from '@shared/logger'
import { useDatabaseStore } from '@/stores/database'
import {
  addApp as apiAddApp,
  abortRequest as apiAbortRequest,
  getGitHubToken as apiGetGitHubToken,
  getRelease as apiGetRelease,
  getRepository as apiGetRepository,
  listLibrary as apiListLibrary,
  listReleases as apiListReleases,
  removeApp as apiRemoveApp,
  searchRepositories as apiSearchRepositories,
  setGitHubToken as apiSetGitHubToken,
  toggleFavorite as apiToggleFavorite,
  startDownload as apiStartDownload,
  cancelDownload as apiCancelDownload,
  pauseDownload as apiPauseDownload,
  resumeDownload as apiResumeDownload,
  removeDownload as apiRemoveDownload,
  listDownloads as apiListDownloads,
  getDownload as apiGetDownload,
  verifyDownload as apiVerifyDownload,
  checkUpdates as apiCheckUpdates,
  updateApp as apiUpdateApp,
  uninstallApp as apiUninstallApp,
  getSettings as apiGetSettings,
  setSettings as apiSetSettings,
  matchAssets as apiMatchAssets,
  getOperationHistory as apiGetOperationHistory,
} from '@/api/istore'
import type {
  AddAppInput,
  AppDTO,
  CommandPayload,
  DownloadDTO,
  ListReleasesParams,
  ReleaseDTO,
  ReleaseListDTO,
  RepositoryDTO,
  RepositorySearchDTO,
  SearchRepositoriesParams,
  StartDownloadInput,
  VerifyDownloadParams,
  VerifyDownloadOutput,
  CheckUpdateOutput,
  UpdateAppOutput,
  UninstallAppOutput,
  UpdateAppInput,
  UninstallAppInput,
  IStoreSettings,
  MatchAssetsOutput,
  MatchAssetsParams,
  OperationDTO,
} from '@shared/types'

export const useIStoreStore = defineStore('istore', () => {
  const search = ref<RepositorySearchDTO | null>(null)
  const searchLoading = ref(false)

  const releases = ref<ReleaseListDTO | null>(null)
  const releasesLoading = ref(false)

  const library = ref<AppDTO[]>([])
  const libraryLoading = ref(false)

  const downloads = ref<DownloadDTO[]>([])
  const downloadsLoading = ref(false)

  /** null = not yet probed; true = token present; false = no token. Never plaintext. */
  const tokenConfigured = ref<boolean | null>(null)

  const settings = ref<IStoreSettings | null>(null)
  const matchResult = ref<MatchAssetsOutput | null>(null)

  const error = ref<string | null>(null)

  function setError(message: string | null): void {
    error.value = message
  }

  async function initDatabase(): Promise<void> {
    const database = useDatabaseStore()
    if (database.phase === 'failed' || database.phase === 'resetting') {
      throw new Error('Database is unavailable')
    }
    await database.init()
  }

  async function searchRepositories(params: SearchRepositoriesParams): Promise<void> {
    searchLoading.value = true
    setError(null)
    try {
      const payload: CommandPayload<RepositorySearchDTO> = await apiSearchRepositories(params)
      search.value = payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.searchRepositories', message)
      throw err
    } finally {
      searchLoading.value = false
    }
  }

  async function getRepository(owner: string, repo: string): Promise<RepositoryDTO> {
    await initDatabase()
    setError(null)
    try {
      const payload: CommandPayload<RepositoryDTO> = await apiGetRepository(owner, repo)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getRepository', message)
      throw err
    }
  }

  async function listReleases(owner: string, repo: string, params: ListReleasesParams): Promise<void> {
    await initDatabase()
    releasesLoading.value = true
    setError(null)
    try {
      const payload: CommandPayload<ReleaseListDTO> = await apiListReleases(owner, repo, params)
      releases.value = payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.listReleases', message)
      throw err
    } finally {
      releasesLoading.value = false
    }
  }

  async function getRelease(owner: string, repo: string, tag: string): Promise<ReleaseDTO> {
    await initDatabase()
    setError(null)
    try {
      const payload: CommandPayload<ReleaseDTO> = await apiGetRelease(owner, repo, tag)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getRelease', message)
      throw err
    }
  }

  async function addApp(input: AddAppInput): Promise<AppDTO> {
    await initDatabase()
    setError(null)
    try {
      const payload: CommandPayload<AppDTO> = await apiAddApp(input)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.addApp', message)
      throw err
    }
  }

  async function removeApp(id: number): Promise<void> {
    await initDatabase()
    setError(null)
    try {
      await apiRemoveApp(id)
      library.value = library.value.filter((app) => app.id !== id)
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.removeApp', message)
      throw err
    }
  }

  async function listLibrary(): Promise<void> {
    await initDatabase()
    libraryLoading.value = true
    setError(null)
    try {
      const payload: CommandPayload<AppDTO[]> = await apiListLibrary()
      library.value = payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.listLibrary', message)
      throw err
    } finally {
      libraryLoading.value = false
    }
  }

  async function toggleFavorite(id: number): Promise<boolean> {
    await initDatabase()
    setError(null)
    try {
      const payload: CommandPayload<boolean> = await apiToggleFavorite(id)
      const app = library.value.find((a) => a.id === id)
      if (app) app.isFavorite = payload.data
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.toggleFavorite', message)
      throw err
    }
  }

  async function setGitHubToken(token: string): Promise<void> {
    setError(null)
    try {
      await apiSetGitHubToken(token)
      tokenConfigured.value = true
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.setGitHubToken', message)
      throw err
    }
  }

  async function getGitHubToken(): Promise<boolean> {
    setError(null)
    try {
      const payload: CommandPayload<string | null> = await apiGetGitHubToken()
      tokenConfigured.value = payload.data !== null
      return tokenConfigured.value === true
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getGitHubToken', message)
      throw err
    }
  }

  async function abortRequest(requestId: number): Promise<void> {
    setError(null)
    try {
      await apiAbortRequest(requestId)
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.abortRequest', message)
      throw err
    }
  }

  async function startDownload(input: StartDownloadInput): Promise<void> {
    setError(null)
    try {
      await apiStartDownload(input)
      await listDownloads()
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.startDownload', message)
      throw err
    }
  }

  async function cancelDownload(id: string): Promise<void> {
    setError(null)
    try {
      await apiCancelDownload(id)
      await listDownloads()
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.cancelDownload', message)
      throw err
    }
  }

  async function pauseDownload(id: string): Promise<void> {
    setError(null)
    try {
      await apiPauseDownload(id)
      await listDownloads()
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.pauseDownload', message)
      throw err
    }
  }

  async function resumeDownload(id: string): Promise<void> {
    setError(null)
    try {
      await apiResumeDownload(id)
      await listDownloads()
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.resumeDownload', message)
      throw err
    }
  }

  async function removeDownload(id: string): Promise<void> {
    setError(null)
    try {
      await apiRemoveDownload(id)
      await listDownloads()
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.removeDownload', message)
      throw err
    }
  }

  async function listDownloads(): Promise<void> {
    downloadsLoading.value = true
    setError(null)
    try {
      const payload: CommandPayload<DownloadDTO[]> = await apiListDownloads()
      downloads.value = payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.listDownloads', message)
      throw err
    } finally {
      downloadsLoading.value = false
    }
  }

  async function getDownload(id: string): Promise<DownloadDTO | null> {
    setError(null)
    try {
      const payload: CommandPayload<DownloadDTO> = await apiGetDownload(id)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getDownload', message)
      return null
    }
  }

  async function verifyDownload(params: VerifyDownloadParams): Promise<boolean> {
    setError(null)
    try {
      const payload: CommandPayload<VerifyDownloadOutput> = await apiVerifyDownload(params)
      return payload.data.verified
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.verifyDownload', message)
      return false
    }
  }

  async function getSettings(): Promise<IStoreSettings | null> {
    setError(null)
    try {
      const payload: CommandPayload<IStoreSettings> = await apiGetSettings()
      settings.value = payload.data
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getSettings', message)
      return null
    }
  }

  async function setSettings(next: IStoreSettings): Promise<boolean> {
    setError(null)
    try {
      const payload: CommandPayload<IStoreSettings> = await apiSetSettings(next)
      settings.value = payload.data
      return true
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.setSettings', message)
      return false
    }
  }

  async function matchAssets(params: MatchAssetsParams): Promise<MatchAssetsOutput | null> {
    setError(null)
    try {
      const payload: CommandPayload<MatchAssetsOutput> = await apiMatchAssets(params)
      matchResult.value = payload.data
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.matchAssets', message)
      return null
    }
  }

  async function getOperationHistory(appId: number): Promise<OperationDTO[] | null> {
    setError(null)
    try {
      const payload: CommandPayload<OperationDTO[]> = await apiGetOperationHistory(appId)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.getOperationHistory', message)
      return null
    }
  }

  function clearError(): void {
    setError(null)
  }
  async function checkUpdates(appId: number): Promise<CheckUpdateOutput | null> {
    setError(null)
    try {
      const payload: CommandPayload<CheckUpdateOutput> = await apiCheckUpdates({ appId })
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.checkUpdates', message)
      return null
    }
  }

  async function updateApp(input: UpdateAppInput): Promise<UpdateAppOutput | null> {
    setError(null)
    try {
      const payload: CommandPayload<UpdateAppOutput> = await apiUpdateApp(input)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.updateApp', message)
      return null
    }
  }

  async function uninstallApp(input: UninstallAppInput): Promise<UninstallAppOutput | null> {
    setError(null)
    try {
      const payload: CommandPayload<UninstallAppOutput> = await apiUninstallApp(input)
      return payload.data
    } catch (err: unknown) {
      const message = getErrorMessage(err)
      setError(message)
      logger.error('IStoreStore.uninstallApp', message)
      return null
    }
  }

  return {
    search,
    searchLoading: computed(() => searchLoading.value),
    releases,
    releasesLoading: computed(() => releasesLoading.value),
    library,
    libraryLoading: computed(() => libraryLoading.value),
    downloads,
    downloadsLoading: computed(() => downloadsLoading.value),
    tokenConfigured,
    settings,
    matchResult,
    error,
    searchRepositories,
    getRepository,
    listReleases,
    getRelease,
    addApp,
    removeApp,
    listLibrary,
    toggleFavorite,
    setGitHubToken,
    getGitHubToken,
    abortRequest,
    startDownload,
    cancelDownload,
    pauseDownload,
    resumeDownload,
    removeDownload,
    listDownloads,
    getDownload,
    verifyDownload,
    checkUpdates,
    updateApp,
    uninstallApp,
    getSettings,
    setSettings,
    matchAssets,
    getOperationHistory,
    clearError,
  }
})
