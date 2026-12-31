#!/usr/bin/env python3
"""Remove unused iStore view keys from all 27 locales."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")
UNUSED = ["recheck", "sort-stars", "keep-data", "open-detail"]

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    istore = messages.get("istore", {})
    changed = False
    for key in UNUSED:
        if key in istore:
            del istore[key]
            changed = True
    if changed:
        filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
