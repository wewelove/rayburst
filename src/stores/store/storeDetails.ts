/**
 * @fileoverview Pinia store for the store repository details page: loads the
 * repository summary, releases and README, tracking loading/error state.
 */
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { createGithubClient } from '@/api/store/github'
import type { StoreApiError } from '@/api/store/client'
import { logger } from '@shared/logger'
import type { StoreRelease, StoreRepoSummary } from '@shared/store/types'

export const useStoreDetailsStore = defineStore('storeDetails', () => {
  const github = createGithubClient()

  const owner = ref('')
  const name = ref('')
  const repo = ref<StoreRepoSummary | null>(null)
  const releases = ref<StoreRelease[]>([])
  const readme = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<StoreApiError | null>(null)

  const loaded = computed(() => repo.value !== null)
  const latestRelease = computed(
    () => releases.value.find((release) => !release.prerelease && !release.draft) ?? releases.value[0] ?? null,
  )

  /** Loads the full details payload for a repository. */
  async function load(o: string, n: string): Promise<void> {
    const nextOwner = decodeURIComponent(o)
    const nextName = decodeURIComponent(n)
    if (nextOwner === owner.value && nextName === name.value && repo.value) return

    owner.value = nextOwner
    name.value = nextName
    loading.value = true
    error.value = null
    repo.value = null
    releases.value = []
    readme.value = null

    try {
      const [repoSummary, releaseList, readmeText] = await Promise.all([
        github.getRepo(nextOwner, nextName),
        github.listReleases(nextOwner, nextName),
        github.getReadme(nextOwner, nextName),
      ])
      repo.value = repoSummary
      releases.value = releaseList
      readme.value = readmeText
    } catch (loadError) {
      error.value = loadError as StoreApiError
      logger.warn('storeDetails.load', loadError)
    } finally {
      loading.value = false
    }
  }

  /** Clears the loaded details state. */
  function clear(): void {
    owner.value = ''
    name.value = ''
    repo.value = null
    releases.value = []
    readme.value = null
    error.value = null
  }

  return {
    owner,
    name,
    repo,
    releases,
    readme,
    loading,
    error,
    loaded,
    latestRelease,
    load,
    clear,
  }
})
