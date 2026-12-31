#!/usr/bin/env python3
"""Add install-path-missing locale key to all 27 locales."""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")
VALUES = {
    "en-US": "Install path is missing; reinstall this app before updating.",
    "zh-CN": "缺少安装路径，请重新安装该应用后再更新。",
    "zh-TW": "缺少安裝路徑，請重新安裝該應用程式後再更新。",
    "ja": "インストール先が不明です。更新する前に再インストールしてください。",
    "ko": "설치 경로가 없습니다. 업데이트 전에 다시 설치하세요.",
    "fr": "Chemin d'installation manquant ; réinstallez l'application avant de mettre à jour.",
    "de": "Installationspfad fehlt; installieren Sie die App vor dem Update erneut.",
    "es": "Falta la ruta de instalación; vuelva a instalar la aplicación antes de actualizar.",
    "pt-BR": "Caminho de instalação ausente; reinstale o aplicativo antes de atualizar.",
    "ru": "Путь установки отсутствует; переустановите приложение перед обновлением.",
    "tr": "Yükleme yolu eksik; güncellemeden önce uygulamayı yeniden yükleyin.",
    "ar": "مسار التثبيت مفقود؛ أعد تثبيت التطبيق قبل التحديث.",
    "bg": "Липсва път на инсталацията; преинсталирайте приложението преди обновление.",
    "ca": "Falta el camí d'instal·lació; torna a instal·lar l'aplicació abans d'actualitzar.",
    "el": "Λείπει η διαδρομή εγκατάστασης· επανεγκαταστήστε την εφαρμογή πριν την ενημέρωση.",
    "fa": "مسیر نصب موجود نیست؛ پیش از به‌روزرسانی، برنامه را دوباره نصب کنید.",
    "hu": "Hiányzik a telepítési út; a frissítés előtt telepítse újra az alkalmazást.",
    "hi": "इंस्टॉल पथmissing है; अपडेट करने से पहले ऐप को फिर से इंस्टॉल करें।",
    "id": "Jalur instalasi tidak ada; instal ulang aplikasi sebelum memperbarui.",
    "it": "Percorso di installazione mancante; reinstalla l'app prima di aggiornare.",
    "nb": "Installasjonsstien mangler; installer appen på nytt før oppdatering.",
    "nl": "Installatiemap ontbreekt; installeer de app opnieuw vóór het bijwerken.",
    "pl": "Brak ścieżki instalacji; zainstaluj ponownie aplikację przed aktualizacją.",
    "ro": "Calea de instalare lipsește; reinstalați aplicația înainte de actualizare.",
    "th": "ไม่พบตำแหน่งการติดตั้ง กรุณาติดตั้งแอปใหม่ก่อนอัปเดต",
    "uk": "Шлях встановлення відсутній; перевстановіть застосунок перед оновленням.",
    "vi": "Thiếu đường dẫn cài đặt; hãy cài lại ứng dụng trước khi cập nhật.",
}
VALUES["hi"] = "इंस्टॉल पथ नहीं मिला; अपडेट करने से पहले ऐप को फिर से इंस्टॉल करें।"

for locale_dir in sorted(LOCALES_DIR.iterdir()):
    if not locale_dir.is_dir():
        continue
    filepath = locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    messages.setdefault("istore", {})["install-path-missing"] = VALUES[locale_dir.name]
    filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
