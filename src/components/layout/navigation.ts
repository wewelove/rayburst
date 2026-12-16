/** Shared navigation labels and destinations. */
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  ListOutline,
  PlayOutline,
  AlertCircleOutline,
  CheckmarkDoneOutline,
  HomeOutline,
  SearchOutline,
  LibraryOutline,
} from '@vicons/ionicons5'

export function useTaskDestinations() {
  const { t } = useI18n()
  return computed(
    () =>
      [
        { key: 'all', label: t('task.scope-all'), icon: ListOutline },
        { key: 'progress', label: t('task.scope-progress'), icon: PlayOutline },
        { key: 'failed', label: t('task.scope-failed'), icon: AlertCircleOutline },
        { key: 'completed', label: t('task.scope-completed'), icon: CheckmarkDoneOutline },
      ] as const,
  )
}

export function useStoreDestinations() {
  const { t } = useI18n()
  return computed(
    () =>
      [
        { key: 'home', label: t('store.nav-store-home'), icon: HomeOutline, to: { name: 'store-home' } },
        { key: 'search', label: t('store.nav-store-search'), icon: SearchOutline, to: { name: 'store-search' } },
        { key: 'library', label: t('store.nav-store-library'), icon: LibraryOutline, to: { name: 'store-library' } },
      ] as const,
  )
}

export const preferenceDestinations = ['general', 'downloads', 'bt', 'ed2k', 'network', 'advanced'] as const
