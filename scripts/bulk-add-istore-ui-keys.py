#!/usr/bin/env python3
"""Batch-add iStore UI keys (recommended/pause/resume) to all 27 locale files."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")
KEYS = ["recommended", "pause", "resume"]

TRANSLATIONS = {
    "en-US": ("Recommended", "Pause", "Resume"),
    "zh-CN": ("推荐", "暂停", "恢复"),
    "zh-TW": ("推薦", "暫停", "繼續"),
    "ja": ("推奨", "一時停止", "再開"),
    "ko": ("추천", "일시정지", "재개"),
    "fr": ("Recommandé", "Pause", "Reprendre"),
    "de": ("Empfohlen", "Pausieren", "Fortsetzen"),
    "es": ("Recomendado", "Pausar", "Reanudar"),
    "pt-BR": ("Recomendado", "Pausar", "Retomar"),
    "ru": ("Рекомендуется", "Пауза", "Возобновить"),
    "tr": ("Önerilen", "Duraklat", "Devam Et"),
    "ar": ("موصى به", "إيقاف مؤقت", "استئناف"),
    "bg": ("Препоръчано", "Пауза", "Продължи"),
    "ca": ("Recomanat", "Pausa", "Reprèn"),
    "el": ("Προτεινόμενο", "Παύση", "Συνέχεια"),
    "fa": ("توصیه‌شده", "توقف موقت", "ادامه"),
    "hu": ("Ajánlott", "Szüneteltetés", "Folytatás"),
    "hi": ("अनुशंसित", "रोकें", "फिर से शुरू करें"),
    "id": ("Direkomendasikan", "Jeda", "Lanjutkan"),
    "it": ("Consigliato", "Pausa", "Riprendi"),
    "nb": ("Anbefalt", "Pause", "Gjenoppta"),
    "nl": ("Aanbevolen", "Pauzeren", "Hervatten"),
    "pl": ("Zalecane", "Wstrzymaj", "Wznów"),
    "ro": ("Recomandat", "Pauză", "Continuă"),
    "th": ("แนะนำ", "หยุดชั่วคราว", "ดำเนินการต่อ"),
    "uk": ("Рекомендовано", "Пауза", "Продовжити"),
    "vi": ("Đề xuất", "Tạm dừng", "Tiếp tục"),
}


def update_locale(locale_dir: str, values: tuple[str, ...]) -> None:
    filepath = LOCALES_DIR / locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    istore = messages.setdefault("istore", {})
    for key, value in zip(KEYS, values):
        istore[key] = value
    filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


for locale, vals in sorted(TRANSLATIONS.items()):
    assert len(vals) == len(KEYS), locale
    update_locale(locale, vals)
