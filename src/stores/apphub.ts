/** @fileoverview Pinia store for Rayburst AppHub state.
 *
 * Manages GitHub search results, the local app library, app details,
 * downloads, and operation status. All mutations go through Tauri commands
 * exposed in @/api/apphub.
 */
import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import {
  searchRepositories as searchRepositoriesApi,
  getRepository as getRepositoryApi,
  getReleases as getReleasesApi,
  getReleaseAssets as getReleaseAssetsApi,
  addApp as addAppApi,
  removeApp as removeAppApi,
  toggleFavorite as toggleFavoriteApi,
  listLibrary as listLibraryApi,
  matchAssets as matchAssetsApi,
  startDownload as startDownloadApi,
  cancelDownload as cancelDownloadApi,
  pauseDownload as pauseDownloadApi,
  resumeDownload as resumeDownloadApi,
  getDownloads as getDownloadsApi,
  installApp as installAppApi,
  uninstallApp as uninstallAppApi,
  checkUpdates as checkUpdatesApi,
  updateApp as updateAppApi,
  updateAllApps as updateAllAppsApi,
} from '@/api/apphub'
import type {
  AppHubApp,
  AppHubRelease,
  AppHubAsset,
  AppHubDownload,
  LibraryItem,
  AssetMatchResult,
  SearchRepositoriesInput,
  ListLibraryInput,
  StartDownloadInput,
  ResumeDownloadInput,
  DownloadIdInput,
  UpdateAppInput,
  UpdateAppOutput,
  LibraryStatus,
  StartInstallInput,
  InstallResultOutput,
  UninstallInput,
  UninstallResultOutput,
  CheckUpdateInput,
  CheckUpdateOutput,
  UpdateAllInput,
  UpdateAllOutput,
} from '@shared/apphub/types'
import { logger } from '@shared/logger'

export const useAppHubStore = defineStore('apphub', () => {
  // Search
  const searchResults = ref<AppHubApp[]>([])
  const searchTotal = ref(0)
  const searchPage = ref(1)
  const searchPerPage = ref(20)
  const searchIncomplete = ref(false)
  const searchEtag = ref<string | null>(null)
  const searchNotModified = ref(false)
  const searchLoading = ref(false)
  const searchError = ref<string | null>(null)
  const searchLicense = ref<string>('')
  const searchLanguage = ref<string>('')
  const searchSort = ref<string>('best-match')

  // Library
  const library = ref<LibraryItem[]>([])
  const libraryFilter = ref<'all' | 'installed' | 'updatable' | 'favorite'>('all')
  const libraryLoading = ref(false)
  const libraryError = ref<string | null>(null)

  // Current app detail
  const currentApp = ref<AppHubApp | null>(null)
  const currentReleases = ref<AppHubRelease[]>([])
  const currentReleasesEtag = ref<string | null>(null)
  const currentAssets = ref<AppHubAsset[]>([])
  const currentAssetsEtag = ref<string | null>(null)
  const detailLoading = ref(false)
  const detailError = ref<string | null>(null)

  // Downloads
  const downloads = ref<AppHubDownload[]>([])
  const downloadsLoading = ref(false)
  const downloadsError = ref<string | null>(null)

  // Asset matching
  const matchResult = ref<AssetMatchResult | null>(null)
  const matchLoading = ref(false)

  // Operations
  const operations = ref<Record<string, { status: string; progress: number }>>({})

  // Search
  async function search(input: SearchRepositoriesInput) {
    if (!input.query.trim()) {
      searchError.value = '请输入关键字'
      searchResults.value = []
      searchTotal.value = 0
      return
    }
    searchLoading.value = true
    searchError.value = null
    try {
      const result = await searchRepositoriesApi(input)
      searchResults.value = result.items
      searchTotal.value = result.total_count
      searchIncomplete.value = result.incomplete_results
      searchPage.value = result.page
      searchPerPage.value = result.per_page
      searchEtag.value = result.etag
      searchNotModified.value = result.not_modified
      return result
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      logger.error('AppHubStore.search', e)
      searchError.value = msg
      throw e
    } finally {
      searchLoading.value = false
    }
  }

  function setSearchPage(page: number) {
    searchPage.value = page
  }

  function setSearchFilters(input: { license?: string; language?: string; sort?: string }) {
    if (input.license !== undefined) searchLicense.value = input.license
    if (input.language !== undefined) searchLanguage.value = input.language
    if (input.sort !== undefined) searchSort.value = input.sort
  }

  function clearSearch() {
    searchResults.value = []
    searchTotal.value = 0
    searchPage.value = 1
    searchEtag.value = null
    searchNotModified.value = false
  }

  // Library
  async function loadLibrary(input?: ListLibraryInput) {
    libraryLoading.value = true
    libraryError.value = null
    try {
      const items = await listLibraryApi(input)
      library.value = items
      if (input?.filter) libraryFilter.value = input.filter
      return items
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      logger.error('AppHubStore.loadLibrary', e)
      libraryError.value = msg
      throw e
    } finally {
      libraryLoading.value = false
    }
  }

  async function addToLibrary(input: {
    githubRepoId: number
    owner: string
    repo: string
    name: string
    description?: string | null
    homepage?: string | null
    license?: string | null
    defaultBranch?: string | null
    stars?: number | null
    forks?: number | null
  }) {
    const app = await addAppApi({
      github_repo_id: input.githubRepoId,
      owner: input.owner,
      repo: input.repo,
      name: input.name,
      description: input.description ?? null,
      homepage: input.homepage ?? null,
      license: input.license ?? undefined,
      default_branch: input.defaultBranch ?? null,
      stars: input.stars ?? null,
      forks: input.forks ?? null,
    })
    library.value.unshift({
      app,
      latest_release: null,
      library_status: 'not_installed' as LibraryStatus,
      installed_version: null,
    })
    return app
  }

  async function removeFromLibrary(appId: number) {
    if (!appId) {
      throw new Error('invalid app id')
    }
    await removeAppApi(appId)
    library.value = library.value.filter((item) => item.app.id !== appId)
  }

  async function toggleFavoriteApp(appId: number, favorite: boolean) {
    await toggleFavoriteApi({ app_id: appId, favorite })
    const item = library.value.find((i) => i.app.id === appId)
    if (item) {
      item.app.is_favorite = favorite
    }
  }

  function setLibraryFilter(filter: 'all' | 'installed' | 'updatable' | 'favorite') {
    libraryFilter.value = filter
  }

  // App detail
  async function loadAppDetail(owner: string, repo: string) {
    detailLoading.value = true
    detailError.value = null
    try {
      const app = await getRepositoryApi(owner, repo)
      currentApp.value = app
      return app
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      logger.error('AppHubStore.loadAppDetail', e)
      // 从本地库中兜底：已添加的应用无需再依赖 GitHub API 即可查看详情。
      const found = library.value.find((item) => item.app.owner === owner && item.app.repo === repo)
      if (found) {
        currentApp.value = found.app
        return found.app
      }
      detailError.value = msg
      throw e
    } finally {
      detailLoading.value = false
    }
  }

  async function loadReleases(owner: string, repo: string, etag?: string | null) {
    const result = await getReleasesApi({ owner, repo, etag })
    if (!result.not_modified) {
      currentReleases.value = result.releases
      currentReleasesEtag.value = result.etag
    }
    return result
  }

  async function loadAssets(releaseId: number, etag?: string | null) {
    const result = await getReleaseAssetsApi({ release_id: releaseId, etag })
    if (!result.not_modified) {
      currentAssets.value = result.assets
      currentAssetsEtag.value = result.etag
    }
    return result
  }

  function clearDetail() {
    currentApp.value = null
    currentReleases.value = []
    currentReleasesEtag.value = null
    currentAssets.value = []
    currentAssetsEtag.value = null
  }

  // Downloads
  async function loadDownloads(appId: number) {
    downloadsLoading.value = true
    downloadsError.value = null
    try {
      const items = await getDownloadsApi(appId)
      downloads.value = items
      return items
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      logger.error('AppHubStore.loadDownloads', e)
      downloadsError.value = msg
      throw e
    } finally {
      downloadsLoading.value = false
    }
  }

  async function beginDownload(input: StartDownloadInput) {
    const dl = await startDownloadApi(input)
    downloads.value.unshift(dl)
    return dl
  }

  async function stopDownload(input: DownloadIdInput) {
    await cancelDownloadApi(input)
    const dl = downloads.value.find((d) => d.id === input.download_id)
    if (dl) dl.status = 'cancelled'
  }

  async function pauseDl(input: DownloadIdInput) {
    await pauseDownloadApi(input)
    const dl = downloads.value.find((d) => d.id === input.download_id)
    if (dl) dl.status = 'paused'
  }

  async function resumeDl(input: ResumeDownloadInput) {
    const dl = await resumeDownloadApi(input)
    const idx = downloads.value.findIndex((d) => d.id === input.download_id)
    if (idx >= 0) downloads.value[idx] = dl
    else downloads.value.unshift(dl)
    return dl
  }

  // Asset matching
  async function installApp(input: StartInstallInput): Promise<InstallResultOutput> {
    return await installAppApi(input)
  }

  async function uninstallApp(input: UninstallInput): Promise<UninstallResultOutput> {
    return await uninstallAppApi(input)
  }

  async function matchReleaseAssets(input: {
    platform?: string | null
    architecture?: string | null
    assets: AppHubAsset[]
  }) {
    matchLoading.value = true
    try {
      const result = await matchAssetsApi(input)
      matchResult.value = result
      return result
    } finally {
      matchLoading.value = false
    }
  }

  // Operations

  // Check updates
  async function checkUpdates(input: CheckUpdateInput): Promise<CheckUpdateOutput> {
    return await checkUpdatesApi(input)
  }

  // Update app
  async function updateApp(input: UpdateAppInput): Promise<UpdateAppOutput> {
    return await updateAppApi(input)
  }

  async function updateAllApps(input: UpdateAllInput): Promise<UpdateAllOutput> {
    return await updateAllAppsApi(input)
  }

  // Operations
  function setOperation(opId: string, status: string, progress: number) {
    operations.value[opId] = { status, progress }
  }

  function clearOperation(opId: string) {
    delete operations.value[opId]
  }

  // Derived
  const filteredLibrary = computed(() => {
    if (libraryFilter.value === 'all') return library.value
    return library.value.filter((item) => item.library_status === libraryFilter.value)
  })

  const searchPageCount = computed(() => Math.ceil(searchTotal.value / searchPerPage.value))

  return {
    // Search
    searchResults,
    searchTotal,
    searchPage,
    searchPerPage,
    searchIncomplete,
    searchEtag,
    searchNotModified,
    searchLoading,
    searchError,
    searchLicense,
    searchLanguage,
    searchSort,
    // Library
    library,
    libraryFilter,
    libraryLoading,
    libraryError,
    // Detail
    currentApp,
    currentReleases,
    currentReleasesEtag,
    currentAssets,
    currentAssetsEtag,
    detailLoading,
    detailError,
    // Downloads
    downloads,
    downloadsLoading,
    downloadsError,
    // Matching
    matchResult,
    matchLoading,
    // Operations
    operations,
    // Actions
    search,
    setSearchPage,
    setSearchFilters,
    clearSearch,
    loadLibrary,
    addToLibrary,
    removeFromLibrary,
    toggleFavoriteApp,
    setLibraryFilter,
    loadAppDetail,
    loadReleases,
    loadAssets,
    clearDetail,
    loadDownloads,
    beginDownload,
    stopDownload,
    pauseDl,
    resumeDl,
    matchReleaseAssets,
    checkUpdates,
    updateApp,
    updateAllApps,
    installApp,
    uninstallApp,
    setOperation,
    clearOperation,
    // Derived
    filteredLibrary,
    searchPageCount,
  }
})
