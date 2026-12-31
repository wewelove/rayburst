#!/usr/bin/env python3
"""Add missing preferences.istore key to all 27 locale files.

Preferences.istore is the label shown on the Settings tab for iStore.
Per brand guidelines, product names remain untranslated, so every locale
uses "iStore".
"""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    prefs = messages.setdefault("preferences", {})
    prefs["istore"] = "iStore"
    filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"Added preferences.istore to {locale_dir.name}")
