#!/usr/bin/env python3
"""Batch-update locale files with the AppHub i18n namespace (Section D rule 1)."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")

# English is the schema; other locales receive the same English values as fallback
# so locale-parity (check:repo) passes. Translators can replace them later.
TRANSLATIONS = {
    "apphub": {
        "search": "Search GitHub",
        "search-placeholder": "repo name, keyword or owner/repo",
        "add-to-library": "Add to Library",
        "view-details": "View Details",
        "stars": "stars",
        "forks": "forks",
        "github-source": "GitHub",
        "search-no-results": "No results found",
        "total-results": "{count} results",
        "my-apps": "My Apps",
        "discover-apps": "Discover",
        "download-center": "Downloads",
        "filter-all": "All",
        "filter-installed": "Installed",
        "filter-updatable": "Updatable",
        "filter-favorite": "Favorites",
        "no-apps": "No apps in your library yet",
        "status": "Status",
        "status-not_installed": "Not Installed",
        "status-installed": "Installed",
        "status-updatable": "Updatable",
        "status-unknown_version": "Unknown Version",
        "status-install_failed": "Install Failed",
        "not-installed": "Not installed",
        "open": "Open",
        "install": "Install",
        "view-on-github": "View on GitHub",
        "added-to-library": "Added to library",
        "added": "Added",
        "back": "Back",
        "app-not-found": "App not found",
        "releases": "Releases",
        "pre-release": "Pre-release",
        "stable": "Stable",
        "no-releases": "No releases",
        "assets-for-release": "Assets for release {tag}",
        "no-assets": "No installable assets",
        "unknown-format": "Unknown format",
        "asset-selected": "Selected {name}",
        "download": "Download",
        "no-downloads": "No AppHub downloads",
        "unknown-file": "Unknown file",
        "cancel": "Cancel",
        "resume": "Resume",
        "download-status-pending": "Pending",
        "download-status-downloading": "Downloading",
        "download-status-paused": "Paused",
        "download-status-verifying": "Verifying",
        "download-status-completed": "Completed",
        "download-status-failed": "Failed",
        "download-status-cancelled": "Cancelled",
        "github-token": "GitHub Token",
        "github-token-desc": "Personal access token for the GitHub API client (optional, raises the rate limit).",
        "github-token-placeholder": "ghp_...",
        "save": "Save",
        "github-token-note": "Stored in the existing credentials store; never sent to third parties.",
        "token-saved": "Token saved",
        "token-save-failed": "Failed to save token",
        "remove": "Remove",
        "remove-confirm": "Remove {name} from your library?",
    },
}

LOCALES = [
    "ar", "bg", "ca", "de", "el", "en-US", "es", "fa", "fr", "hi", "hu", "id",
    "it", "ja", "ko", "nb", "nl", "pl", "pt-BR", "ro", "ru", "th", "tr", "uk",
    "vi", "zh-CN", "zh-TW",
]

def update_locale(locale_dir):
    filepath = LOCALES_DIR / locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    # Preserve existing namespaces; add apphub at the end.
    messages.update(TRANSLATIONS)
    filepath.write_text(
        json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )

for locale in sorted(LOCALES):
    update_locale(locale)
    print(f"updated {locale}")

print("done: apphub namespace added to all", len(LOCALES), "locales")
