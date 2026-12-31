#!/usr/bin/env python3
"""Fix iStore preference locale key->value mapping for all 27 locales.

The original bulk-add script misaligned keys: values[0] was used as
preferences.istore, and values[1:] (11 items) was zipped onto KEYS (12 items),
shifting every key one position to the right and dropping install-dir.
This script reassigns each translation value to its correct key and adds
the missing token-saved key.
"""
import json
from pathlib import Path

LOCALES_DIR = Path("src/shared/locales")

KEYS_AND_VALUES_ORDER = [
    "token-section",
    "github-token",
    "token-configured",
    "token-placeholder",
    "save-token",
    "token-hint",
    "download-section",
    "download-dir",
    "default-format",
    "format-auto",
    "install-section",
    "install-dir",
    "token-saved",
]

# Original translation values from bulk-add-istore-preference-keys.py,
# in the correct order matching KEYS_AND_VALUES_ORDER[:12].
# token-saved is appended from fix-istore-locale-keys.py.
TRANSLATIONS = {
    "en-US": (
        "GitHub Access Token", "Access token", "Token configured",
        "Enter GitHub personal access token", "Save Token",
        "Stored securely in the local credentials database; leave empty to use the API without authentication.",
        "Downloads", "Download directory", "Default package type", "Auto-detect",
        "Installation", "Install directory", "Token saved",
    ),
    "zh-CN": (
        "GitHub 访问令牌", "访问令牌", "已配置令牌", "输入 GitHub 个人访问令牌", "保存令牌",
        "安全保存在本地凭据数据库中；留空则匿名访问 GitHub API。",
        "下载", "下载目录", "默认安装包类型", "自动识别", "安装", "安装目录", "令牌已保存",
    ),
    "zh-TW": (
        "GitHub 存取權杖", "存取權杖", "已設定權杖", "輸入 GitHub 個人存取權杖", "儲存權杖",
        "安全儲存於本機憑證資料庫；留空則以匿名方式存取 GitHub API。",
        "下載", "下載目錄", "預設安裝包類型", "自動偵測", "安裝", "安裝目錄", "權杖已儲存",
    ),
    "ja": (
        "GitHub アクセストークン", "アクセストークン", "トークン設定済み",
        "GitHub パーソナルアクセストークンを入力", "トークンを保存",
        "ローカルの認証情報データベースに安全に保存されます。空欄の場合は認証なしで GitHub API を使用します。",
        "ダウンロード", "ダウンロードフォルダー", "既定のパッケージ形式", "自動検出",
        "インストール", "インストール先フォルダー", "トークンを保存しました",
    ),
    "ko": (
        "GitHub 액세스 토큰", "액세스 토큰", "토큰 구성됨", "GitHub 개인 액세스 토큰 입력", "토큰 저장",
        "로컬 자격 증명 데이터베이스에 안전하게 저장됩니다. 비워 두면 인증 없이 GitHub API를 사용합니다.",
        "다운로드", "다운로드 폴더", "기본 패키지 유형", "자동 감지", "설치", "설치 폴더", "토큰이 저장되었습니다",
    ),
    "fr": (
        "Jeton d'accès GitHub", "Jeton d'accès", "Jeton configuré",
        "Saisir un jeton d'accès personnel GitHub", "Enregistrer le jeton",
        "Stocké en toute sécurité dans la base locale d'identifiants ; laissez vide pour utiliser l'API GitHub sans authentification.",
        "Téléchargements", "Dossier de téléchargement", "Type de paquet par défaut", "Détection automatique",
        "Installation", "Dossier d'installation", "Jeton enregistré",
    ),
    "de": (
        "GitHub-Zugriffstoken", "Zugriffstoken", "Token konfiguriert",
        "GitHub-Personal-Access-Token eingeben", "Token speichern",
        "Sicher in der lokalen Anmeldedatenbank gespeichert; leer lassen für anonymen GitHub-API-Zugriff.",
        "Downloads", "Download-Verzeichnis", "Standard-Pakettyp", "Automatisch erkennen",
        "Installation", "Installationsverzeichnis", "Token gespeichert",
    ),
    "es": (
        "Token de acceso de GitHub", "Token de acceso", "Token configurado",
        "Introduce un token de acceso personal de GitHub", "Guardar token",
        "Almacenado de forma segura en la base de credenciales local; déjalo vacío para usar la API de GitHub sin autenticación.",
        "Descargas", "Carpeta de descargas", "Tipo de paquete predeterminado", "Detección automática",
        "Instalación", "Carpeta de instalación", "Token guardado",
    ),
    "pt-BR": (
        "Token de acesso do GitHub", "Token de acesso", "Token configurado",
        "Informe um token de acesso pessoal do GitHub", "Salvar token",
        "Armazenado com segurança no banco de credenciais local; deixe vazio para usar a API do GitHub sem autenticação.",
        "Downloads", "Pasta de downloads", "Tipo de pacote padrão", "Detecção automática",
        "Instalação", "Pasta de instalação", "Token salvo",
    ),
    "ru": (
        "Токен доступа GitHub", "Токен доступа", "Токен настроен",
        "Введите личный токен доступа GitHub", "Сохранить токен",
        "Безопасно хранится в локальной базе учётных данных; оставьте пустым для анонимного доступа к GitHub API.",
        "Загрузки", "Папка загрузок", "Тип пакета по умолчанию", "Автоопределение",
        "Установка", "Папка установки", "Токен сохранён",
    ),
    "tr": (
        "GitHub Erişim Belirteci", "Erişim belirteci", "Belirteç yapılandırıldı",
        "GitHub kişisel erişim belirtecini girin", "Belirteci Kaydet",
        "Yerel kimlik bilgileri veritabanında güvenle saklanır; kimlik doğrulamasız GitHub API için boş bırakın.",
        "İndirmeler", "İndirme klasörü", "Varsayılan paket türü", "Otomatik algılama",
        "Kurulum", "Kurulum klasörü", "Belirteç kaydedildi",
    ),
    "ar": (
        "رمز وصول GitHub", "رمز الوصول", "تم إعداد الرمز", "أدخل رمز الوصول الشخصي لـ GitHub", "حفظ الرمز",
        "يُحفظ بأمان في قاعدة بيانات البيانات المحلية؛ اتركه فارغًا لاستخدام GitHub API دون مصادقة.",
        "التنزيلات", "مجلد التنزيلات", "نوع الحزمة الافتراضي", "الاكتشاف التلقائي",
        "التثبيت", "مجلد التثبيت", "تم حفظ الرمز",
    ),
    "bg": (
        "Токен за достъп до GitHub", "Токен за достъп", "Токенът е конфигуриран",
        "Въведете личен токен за достъп до GitHub", "Запази токена",
        "Съхранява се сигурно в локалната база данни с идентификационни данни; оставете празно за анонимно използване на GitHub API.",
        "Изтегляния", "Папка за изтегляния", "Тип пакет по подразбиране", "Автоматично откриване",
        "Инсталиране", "Папка за инсталиране", "Токенът е запазен",
    ),
    "ca": (
        "Token d'accés a GitHub", "Token d'accés", "Token configurat",
        "Introdueix un token d'accés personal de GitHub", "Desa el token",
        "Emmagatzemat de manera segura a la base de dades local de credencials; deixa'n buit per utilitzar l'API de GitHub sense autenticació.",
        "Descàrregues", "Carpeta de descàrregues", "Tipus de paquet predeterminat", "Detecció automàtica",
        "Instal·lació", "Carpeta d'instal·lació", "Token desat",
    ),
    "el": (
        "Διακριτικό πρόσβασης GitHub", "Διακριτικό πρόσβασης", "Το διακριτικό έχει ρυθμιστεί",
        "Εισαγάγετε προσωπικό διακριτικό πρόσβασης GitHub", "Αποθήκευση διακριτικού",
        "Αποθηκεύεται με ασφάλεια στην τοπική βάση διαπιστευτηρίων· αφήστε το κενό για ανώνυμη χρήση του GitHub API.",
        "Λήψεις", "Φάκελος λήψεων", "Προεπιλεγμένος τύπος πακέτου", "Αυτόματη ανίχνευση",
        "Εγκατάσταση", "Φάκελος εγκατάστασης", "Το διακριτικό αποθηκεύτηκε",
    ),
    "fa": (
        "توکن دسترسی GitHub", "توکن دسترسی", "توکن پیکربندی شد",
        "توکن دسترسی شخصی GitHub را وارد کنید", "ذخیره توکن",
        "به‌صورت ایمن در پایگاه داده اعتبارنامه محلی ذخیره می‌شود؛ برای استفاده ناشناس از GitHub API خالی بگذارید.",
        "بارگیری‌ها", "پوشه بارگیری", "نوع بسته پیش‌فرض", "تشخیص خودکار",
        "نصب", "پوشه نصب", "توکن ذخیره شد",
    ),
    "hu": (
        "GitHub hozzáférési token", "Hozzáférési token", "Token beállítva",
        "Adja meg a GitHub személyes hozzáférési tokenjét", "Token mentése",
        "Biztonságosan tárolódik a helyi hitelesítőadat-adatbázisban; hagyja üresen a GitHub API hitelesítés nélküli használatához.",
        "Letöltések", "Letöltési mappa", "Alapértelmezett csomagtípus", "Automatikus észlelés",
        "Telepítés", "Telepítési mappa", "Token elmentve",
    ),
    "hi": (
        "GitHub एक्सेस टोकन", "एक्सेस टोकन", "टोकन कॉन्फ़िगर किया गया",
        "GitHub व्यक्तिगत एक्सेस टोकन दर्ज करें", "टोकन सहेजें",
        "स्थानीय क्रेडेंशियल डेटाबेस में सुरक्षित रूप से संग्रहीत; बिना प्रमाणीकरण के GitHub API के लिए खाली छोड़ें।",
        "डाउनलोड", "डाउनलोड फ़ोल्डर", "डिफ़ॉल्ट पैकेज प्रकार", "स्वतः पहचान",
        "इंस्टॉल", "इंस्टॉल फ़ोल्डर", "टोकन सहेजा गया",
    ),
    "id": (
        "Token Akses GitHub", "Token akses", "Token dikonfigurasi",
        "Masukkan token akses pribadi GitHub", "Simpan Token",
        "Disimpan dengan aman di database kredensial lokal; kosongkan untuk menggunakan API GitHub tanpa autentikasi.",
        "Unduhan", "Folder unduhan", "Jenis paket bawaan", "Deteksi otomatis",
        "Instalasi", "Folder instalasi", "Token disimpan",
    ),
    "it": (
        "Token di accesso GitHub", "Token di accesso", "Token configurato",
        "Inserisci un token di accesso personale GitHub", "Salva token",
        "Archiviato in modo sicuro nel database locale delle credenziali; lascia vuoto per usare l'API GitHub senza autenticazione.",
        "Download", "Cartella di download", "Tipo di pacchetto predefinito", "Rilevamento automatico",
        "Installazione", "Cartella di installazione", "Token salvato",
    ),
    "nb": (
        "GitHub-tilgangstoken", "Tilgangstoken", "Token konfigurert",
        "Skriv inn et personlig GitHub-tilgangstoken", "Lagre token",
        "Lagres sikkert i den lokale legitimasjonsdatabasen; lauk tomt for å bruke GitHub API uten autentisering.",
        "Nedlastinger", "Nedlastingsmappe", "Standard pakketype", "Automatisk gjenkjenning",
        "Installasjon", "Installasjonsmappe", "Token lagret",
    ),
    "nl": (
        "GitHub-toegangstoken", "Toegangstoken", "Token geconfigureerd",
        "Voer een persoonlijk GitHub-toegangstoken in", "Token opslaan",
        "Veilig opgeslagen in de lokale referentiedatabase; laat leeg voor anoniem gebruik van de GitHub API.",
        "Downloads", "Downloadmap", "Standaard pakkettype", "Automatisch detecteren",
        "Installatie", "Installatiemap", "Token opgeslagen",
    ),
    "pl": (
        "Token dostępu GitHub", "Token dostępu", "Token skonfigurowany",
        "Wprowadź osobisty token dostępu GitHub", "Zapisz token",
        "Bezpiecznie przechowywany w lokalnej bazie poświadczeń; pozostaw puste, aby korzystać z GitHub API bez uwierzytelniania.",
        "Pobrania", "Folder pobrań", "Domyślny typ pakietu", "Automatyczne wykrywanie",
        "Instalacja", "Folder instalacji", "Token zapisany",
    ),
    "ro": (
        "Token de acces GitHub", "Token de acces", "Token configurat",
        "Introduceți un token de acces personal GitHub", "Salvează tokenul",
        "Stocat în siguranță în baza locală de credențiale; lăsați gol pentru utilizarea anonimă a API-ului GitHub.",
        "Descărcări", "Folder de descărcare", "Tip de pachet implicit", "Detecție automată",
        "Instalare", "Folder de instalare", "Token salvat",
    ),
    "th": (
        "โทเค็นการเข้าถึง GitHub", "โทเค็นการเข้าถึง", "กำหนดค่าโทเค็นแล้ว",
        "ป้อนโทเค็นการเข้าถึงส่วนตัวของ GitHub", "บันทึกโทเค็น",
        "จัดเก็บอย่างปลอดภัยในฐานข้อมูลข้อมูลรับรองในเครื่อง เว้นว่างไว้เพื่อใช้ GitHub API โดยไม่ต้องยืนยันตัวตน",
        "การดาวน์โหลด", "โฟลเดอร์ดาวน์โหลด", "ประเภทแพ็กเกจเริ่มต้น", "ตรวจจับอัตโนมัติ",
        "การติดตั้ง", "โฟลเดอร์ติดตั้ง", "บันทึกโทเค็นแล้ว",
    ),
    "uk": (
        "Токен доступу GitHub", "Токен доступу", "Токен налаштовано",
        "Введіть персональний токен доступу GitHub", "Зберегти токен",
        "Безпечно зберігається в локальній базі облікових даних; залиште порожнім для анонімного доступу до GitHub API.",
        "Завантаження", "Папка завантажень", "Тип пакета за замовчуванням", "Автовизначення",
        "Встановлення", "Папка встановлення", "Токен збережено",
    ),
    "vi": (
        "Mã truy cập GitHub", "Mã truy cập", "Đã cấu hình mã",
        "Nhập mã truy cập cá nhân GitHub", "Lưu mã",
        "Lưu an toàn trong cơ sở dữ liệu thông tin xác thực cục bộ; để trống để dùng GitHub API ẩn danh.",
        "Tải xuống", "Thư mục tải xuống", "Loại gói mặc định", "Tự động nhận diện",
        "Cài đặt", "Thư mục cài đặt", "Đã lưu mã",
    ),
}

assert len(KEYS_AND_VALUES_ORDER) == 13
for locale, vals in TRANSLATIONS.items():
    assert len(vals) == 13, f"{locale}: {len(vals)} != 13"


def update_locale(locale_dir: str, values: tuple[str, ...]) -> None:
    filepath = LOCALES_DIR / locale_dir / "messages.json"
    messages = json.loads(filepath.read_text(encoding="utf-8"))
    messages.setdefault("preferences", {})["istore"] = values[0]
    istore = messages.setdefault("istore", {})
    for key, value in zip(KEYS_AND_VALUES_ORDER, values):
        istore["settings"][key] = value
    filepath.write_text(json.dumps(messages, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


for locale, vals in sorted(TRANSLATIONS.items()):
    update_locale(locale, vals)
    print(f"Fixed {locale}")
