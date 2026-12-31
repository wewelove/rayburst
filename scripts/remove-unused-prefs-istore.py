#!/usr/bin/env python3
"""Remove unused 'preferences.istore' key from all 27 locale files."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    prefs = messages.get("preferences", {})
    if "istore" in prefs:
        del prefs["istore"]
        filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"Removed preferences.istore from {locale_dir.name}")
    else:
        print(f"No preferences.istore in {locale_dir.name}")
