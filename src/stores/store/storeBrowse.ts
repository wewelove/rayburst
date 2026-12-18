/**
 * @fileoverview Pinia store for store browsing: home sections, search and
 * repository discovery. Complements the storeApp global state.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { createGithubClient, type GithubSearchResult } from '@/api/store/github'
import type { StoreApiError } from '@/api/store/client'
import { useStoreAppStore } from '@/stores/store/storeApp'
import { logger } from '@shared/logger'
import type { StoreRepoSummary } from '@shared/store/types'

/** Default number of items shown per section. */
const SECTION_SIZE = 12

export const useStoreBrowseStore = defineStore('storeBrowse', () => {
  const storeApp = useStoreAppStore()
  const github = createGithubClient()

  /** Recently updated repositories shown on the home page. */
  const recentRepos = ref<StoreRepoSummary[]>([])
  /** Home page pagination state. */
  const homePage = ref(1)
  const homeTotal = ref(0)
  /** Search results for the current query. */
  const searchResults = ref<StoreRepoSummary[]>([])
  const searchTotal = ref(0)
  const searchQuery = ref('')
  const searchPage = ref(1)
  const searchLoading = ref(false)
  const searchError = ref<StoreApiError | null>(null)
  /** Recent search history persisted via native SQLite (store_search_history). */
  const searchHistory = ref<string[]>([])

  const hasSearchResults = computed(() => searchResults.value.length > 0)
  const homePageCount = computed(() => Math.ceil(homeTotal.value / SECTION_SIZE) || 1)

  /** Loads the home discovery sections for the given page. */
  async function loadHome(page = 1): Promise<void> {
    if (searchLoading.value) return
    homePage.value = page
    searchLoading.value = true
    searchError.value = null
    storeApp.browsing = true
    try {
      const result = await github.searchRepos({
        query: 'stars:>5000',
        sort: 'updated',
        page,
        perPage: SECTION_SIZE,
      })
      recentRepos.value = result.items
      homeTotal.value = result.totalCount
    } catch (error) {
      searchError.value = error as StoreApiError
      logger.warn('storeBrowse.loadHome', error)
    } finally {
      searchLoading.value = false
      storeApp.browsing = false
    }
  }

  /** Loads the next page of home discovery repos. */
  async function loadMoreHome(): Promise<void> {
    if (searchLoading.value || homePage.value >= homePageCount.value) return
    await loadHome(homePage.value + 1)
  }

  /** Loads the previous page of home discovery repos. */
  async function loadPrevHome(): Promise<void> {
    if (searchLoading.value || homePage.value <= 1) return
    await loadHome(homePage.value - 1)
  }

  /** Searches repositories with the given query. */
  async function searchRepos(query: string, page = 1): Promise<void> {
    const trimmed = query.trim()
    if (!trimmed) return
    searchQuery.value = trimmed
    searchPage.value = page
    searchLoading.value = true
    searchError.value = null
    try {
      const result: GithubSearchResult = await github.searchRepos({
        query: trimmed,
        page,
        perPage: 30,
        sort: 'best-match',
      })
      searchResults.value = page === 1 ? result.items : [...searchResults.value, ...result.items]
      searchTotal.value = result.totalCount
      // Persist the search term to native history (best-effort, never blocks search).
      void addSearchHistory(trimmed)
    } catch (error) {
      searchError.value = error as StoreApiError
      logger.warn('storeBrowse.searchRepos', error)
    } finally {
      searchLoading.value = false
    }
  }

  /** Loads recent search history from native storage (newest first). */
  async function loadSearchHistory(): Promise<void> {
    try {
      searchHistory.value = await invoke<string[]>('store_list_search_history', { limit: 20 })
    } catch (error) {
      logger.warn('storeBrowse.loadSearchHistory', error)
    }
  }

  /** Persists a search term to native history and refreshes the list. */
  async function addSearchHistory(query: string): Promise<void> {
    const trimmed = query.trim()
    if (!trimmed) return
    try {
      await invoke('store_add_search_history', { query: trimmed })
      await loadSearchHistory()
    } catch (error) {
      logger.warn('storeBrowse.addSearchHistory', error)
    }
  }

  /** Clears all search history from native storage. */
  async function clearSearchHistory(): Promise<void> {
    try {
      await invoke('store_clear_search_history')
      searchHistory.value = []
    } catch (error) {
      logger.warn('storeBrowse.clearSearchHistory', error)
    }
  }

  /** Loads the next page of the current search, if any. */
  async function loadMore(): Promise<void> {
    if (searchLoading.value || searchResults.value.length >= searchTotal.value) return
    await searchRepos(searchQuery.value, searchPage.value + 1)
  }

  /** Clears the current search state. */
  function clearSearch(): void {
    searchQuery.value = ''
    searchResults.value = []
    searchTotal.value = 0
    searchPage.value = 1
    searchError.value = null
  }

  return {
    recentRepos,
    homePage,
    homeTotal,
    homePageCount,
    searchResults,
    searchTotal,
    searchQuery,
    searchPage,
    searchLoading,
    searchError,
    searchHistory,
    hasSearchResults,
    loadHome,
    loadMoreHome,
    loadPrevHome,
    searchRepos,
    loadMore,
    clearSearch,
    loadSearchHistory,
    addSearchHistory,
    clearSearchHistory,
  }
})
