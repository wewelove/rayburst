/** @fileoverview Vue Router configuration with task and preference routes. */
import { createRouter, createWebHistory } from 'vue-router'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/',
      component: () => import('@/layouts/MainLayout.vue'),
      children: [
        {
          path: '',
          redirect: '/task/all',
        },
        {
          path: '/task/:status(all|progress|failed|completed)?',
          name: 'task',
          component: () => import('@/views/TaskView.vue'),
          props: true,
        },
        {
          path: '/preference',
          name: 'preference',
          component: () => import('@/views/PreferenceView.vue'),
          children: [
            {
              path: 'general',
              alias: '',
              name: 'preference-general',
              component: () => import('@/components/preference/General.vue'),
            },
            {
              path: 'downloads',
              name: 'preference-downloads',
              component: () => import('@/components/preference/Downloads.vue'),
            },
            {
              path: 'bt',
              name: 'preference-bt',
              component: () => import('@/components/preference/BitTorrent.vue'),
            },
            {
              path: 'ed2k',
              name: 'preference-ed2k',
              component: () => import('@/components/preference/Ed2k.vue'),
            },
            {
              path: 'network',
              name: 'preference-network',
              component: () => import('@/components/preference/Network.vue'),
            },
            {
              path: 'advanced',
              name: 'preference-advanced',
              component: () => import('@/components/preference/Advanced.vue'),
            },
            {
              path: 'store',
              name: 'preference-store',
              component: () => import('@/components/preference/Store.vue'),
              meta: { titleKey: 'preferences.store' },
            },
          ],
        },
        {
          path: '/store',
          name: 'store',
          component: () => import('@/views/store/StoreView.vue'),
          meta: { titleKey: 'store.nav-store' },
          children: [
            {
              path: '',
              name: 'store-home',
              component: () => import('@/views/store/StoreHomeView.vue'),
              meta: { titleKey: 'store.nav-store-home' },
            },
            {
              path: 'ranking',
              name: 'store-ranking',
              component: () => import('@/views/store/StoreRankingView.vue'),
              meta: { titleKey: 'store.nav-store-ranking' },
            },
            {
              path: 'library',
              name: 'store-library',
              component: () => import('@/views/store/StoreLibraryView.vue'),
              meta: { titleKey: 'store.nav-store-library' },
            },
            {
              path: 'profile',
              name: 'store-profile',
              component: () => import('@/views/store/StoreProfileView.vue'),
              meta: { titleKey: 'store.profile' },
            },
          ],
        },
        {
          path: '/store/login',
          name: 'store-login',
          component: () => import('@/views/store/StoreLoginView.vue'),
          meta: { titleKey: 'store.sign-in' },
        },
        {
          path: '/store/search',
          name: 'store-search',
          component: () => import('@/views/store/StoreSearchView.vue'),
          meta: { titleKey: 'store.nav-store-search' },
        },
        {
          path: '/store/developer/:login',
          name: 'store-developer',
          component: () => import('@/views/store/StoreDeveloperView.vue'),
          meta: { titleKey: 'store.developer-profile' },
        },
        {
          path: '/store/repo/:owner/:name',
          name: 'store-repo',
          component: () => import('@/views/store/StoreDetailsView.vue'),
          meta: { titleKey: 'store.nav-store-home' },
        },
      ],
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/',
    },
  ],
})

export default router
