/**
 * @fileoverview Pinia store for store browsing: home sections, search and
 * repository discovery. Complements the storeApp global state.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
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
  /** Search results for the current query. */
  const searchResults = ref<StoreRepoSummary[]>([])
  const searchTotal = ref(0)
  const searchQuery = ref('')
  const searchPage = ref(1)
  const searchLoading = ref(false)
  const searchError = ref<StoreApiError | null>(null)

  const hasSearchResults = computed(() => searchResults.value.length > 0)

  /** Loads the home discovery sections. */
  async function loadHome(): Promise<void> {
    if (searchLoading.value || recentRepos.value.length > 0) return
    searchLoading.value = true
    searchError.value = null
    storeApp.browsing = true
    try {
      const result = await github.searchRepos({
        query: 'stars:>5000',
        sort: 'updated',
        perPage: SECTION_SIZE,
      })
      recentRepos.value = result.items
    } catch (error) {
      searchError.value = error as StoreApiError
      if ((error as StoreApiError).kind === 'rate-limit') storeApp.markBackendUnavailable()
    } finally {
      searchLoading.value = false
      storeApp.browsing = false
    }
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
    } catch (error) {
      searchError.value = error as StoreApiError
      logger.warn('storeBrowse.searchRepos', error)
    } finally {
      searchLoading.value = false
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
    searchResults,
    searchTotal,
    searchQuery,
    searchPage,
    searchLoading,
    searchError,
    hasSearchResults,
    loadHome,
    searchRepos,
    loadMore,
    clearSearch,
  }
})
