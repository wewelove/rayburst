# Rayburst AppHub — Tauri commands

All AppHub functionality is exposed to the frontend as Tauri commands, registered in `src-tauri/src/commands/mod.rs` and `lib.rs` (`generate_handler!`). The frontend calls them via Tauri `invoke` (see `src/api/apphub.ts`).

## Command groups

| Group | Commands | Purpose |
| --- | --- | --- |
| Discovery | `apphub_search_repositories`, `apphub_get_releases`, `apphub_get_release_assets` | Search GitHub, list releases and assets |
| Library | `apphub_list_library`, `apphub_get_app_detail`, `apphub_toggle_favorite` | Installed apps, details, favorites |
| Download | `apphub_start_download`, `apphub_cancel_download`, `apphub_get_downloads`, `apphub_verify_download` | Start/cancel/download tracking, hash verification |
| Install | `apphub_match_assets`, `apphub_install` | Match assets to platform, install an asset |
| Update | `apphub_check_updates`, `apphub_update` | Check for app updates, apply an update |
| Uninstall | `apphub_uninstall` | Uninstall by install manifest |
| Operations | `apphub_operation_status`, `apphub_get_operation_history` | Operation status and history |

Every command returns `Result<T, AppError>` (see `src-tauri/src/error.rs`); the frontend maps errors through `src/api/apphub.ts`.
