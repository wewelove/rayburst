/** @fileoverview Rayburst AppHub shared constants. */

/** Default page size for GitHub search results. */
export const APH_DEFAULT_PER_PAGE = 20
export const APH_MAX_PER_PAGE = 100

/** AppHub download statuses. */
export const APH_DOWNLOAD_STATUS: Record<string, string> = {
  pending: 'pending',
  downloading: 'downloading',
  paused: 'paused',
  verifying: 'verifying',
  completed: 'completed',
  failed: 'failed',
  cancelled: 'cancelled',
}

/** Library filter values. */
export const APH_LIBRARY_FILTER: Record<string, string> = {
  all: 'all',
  installed: 'installed',
  updatable: 'updatable',
  favorite: 'favorite',
}

/** Supported install types (first version: portable formats). */
