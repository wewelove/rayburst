#!/usr/bin/env python3
"""Update `istore.library` locale key for all 27 locales.

Chinese (simplified/traditional): 资料库/資料庫 -> 应用库/應用庫.
Other locales keep their existing Library translation (already correct per language).
"""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")

UPDATES = {
    "zh-CN": "应用库",
    "zh-TW": "應用庫",
}

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    istore = messages.setdefault("istore", {})
    if locale_dir.name in UPDATES:
        istore["library"] = UPDATES[locale_dir.name]
        filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"Updated {locale_dir.name}: istore.library = {UPDATES[locale_dir.name]!r}")
    else:
        print(f"Skipped {locale_dir.name}: istore.library = {istore.get('library')!r} (unchanged)")
