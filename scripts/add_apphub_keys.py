#!/usr/bin/env python3
"""Add missing AppHub i18n keys to all locale files."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")
EXTRA = {
    "unknown-date": "Unknown date",
    "select-asset": "Select asset",
}
LOCALES = [
    "ar", "bg", "ca", "de", "el", "en-US", "es", "fa", "fr", "hi", "hu", "id",
    "it", "ja", "ko", "nb", "nl", "pl", "pt-BR", "ro", "ru", "th", "tr", "uk",
    "vi", "zh-CN", "zh-TW",
]
for locale in LOCALES:
    filepath = LOCALES_DIR / locale / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    apphub = messages.setdefault("apphub", {})
    for key, val in EXTRA.items():
        apphub.setdefault(key, val)
    filepath.write_text(
        json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"updated {locale}")
print("done")
