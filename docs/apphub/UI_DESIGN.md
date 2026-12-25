# Rayburst AppHub — UI design

AppHub adds four views and one settings tab to the existing Rayburst shell (Vue 3 + Pinia + Naive UI).

## Views

| View | Route | Purpose |
| --- | --- | --- |
| `DiscoverView` | `/apphub/discover` | Search GitHub repositories, browse releases and assets |
| `AppDetailView` | `/apphub/apps/:id` | App detail, release list, matched installable asset |
| `LibraryView` | `/apphub/library` | Installed apps, versions, uninstall |
| `DownloadsView` | `/apphub/downloads` | Active/completed AppHub downloads |

## Integration

- Sidebar entry opens AppHub views from the main layout.
- `src/components/preference/AppHub.vue` settings tab holds the GitHub token preference.
- 27 locales gain an `apphub` namespace via the batch locale script (`scripts/update_apphub_locales.py`).
- All UI copy is localized; product names and slogans stay untranslated.

## Style

Follows the existing Rayburst design system: semantic Material Design 3 color tokens, component-scoped vanilla CSS, no utility framework, 8 px card radius max, lucide icons in buttons.
