#!/usr/bin/env python3
"""Fix iStore preference locale keys: add missing token-saved/install-dir, remove unused pref key."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")
MISSING = {
    "token-saved": {
        "en-US": "Token saved", "zh-CN": "令牌已保存", "zh-TW": "權杖已儲存",
        "ja": "トークンを保存しました", "ko": "토큰이 저장되었습니다", "fr": "Jeton enregistré",
        "de": "Token gespeichert", "es": "Token guardado", "pt-BR": "Token salvo",
        "ru": "Токен сохранён", "tr": "Belirteç kaydedildi", "ar": "تم حفظ الرمز",
        "bg": "Токенът е запазен", "ca": "Token desat", "el": "Το διακριτικό αποθηκεύτηκε",
        "fa": "توکن ذخیره شد", "hu": "Token elmentve", "hi": "टोकन सहेजा गया",
        "id": "Token disimpan", "it": "Token salvato", "nb": "Token lagret",
        "nl": "Token opgeslagen", "pl": "Token zapisany", "ro": "Token salvat",
        "th": "บันทึกโทเค็นแล้ว", "uk": "Токен збережено", "vi": "Đã lưu mã",
    },
    "install-dir": {
        "en-US": "Install directory", "zh-CN": "安装目录", "zh-TW": "安裝目錄",
        "ja": "インストール先フォルダー", "ko": "설치 폴더", "fr": "Dossier d'installation",
        "de": "Installationsverzeichnis", "es": "Carpeta de instalación", "pt-BR": "Pasta de instalação",
        "ru": "Папка установки", "tr": "Kurulum klasörü", "ar": "مجلد التثبيت",
        "bg": "Папка за инсталиране", "ca": "Carpeta d'instal·lació", "el": "Φάκελος εγκατάστασης",
        "fa": "پوشه نصب", "hu": "Telepítési mappa", "hi": "इंस्टॉल फ़ोल्डर",
        "id": "Folder instalasi", "it": "Cartella di installazione", "nb": "Installasjonsmappe",
        "nl": "Installatiemap", "pl": "Folder instalacji", "ro": "Folder de instalare",
        "th": "โฟลเดอร์ติดตั้ง", "uk": "Папка встановлення", "vi": "Thư mục cài đặt",
    },
}

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    messages.get("preferences", {}).pop("istore", None)
    istore = messages.setdefault("istore", {})
    istore.pop("no-file-path", None)
    settings = istore.setdefault("settings", {})
    for key, translations in MISSING.items():
        if key not in settings:
            settings[key] = translations[locale_dir.name]
    filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
