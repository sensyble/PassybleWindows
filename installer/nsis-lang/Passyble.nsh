; Passyble's own installer texts, in the installer's languages (bundle.windows.nsis.languages in
; tauri.conf.json). Included by ../installer-hooks.nsh as UTF-8.
;
; Language IDs are numbers, not ${LANG_ENGLISH} and so on: Tauri's template includes the hooks
; file before MUI_LANGUAGE defines LANG_*, and an undefined one files the text under the wrong
; language. NSIS accepts a LangString for a language loaded later; English stays the first
; language, which the installer falls back to.
;
; A new installer language: add it to bundle.windows.nsis.languages, add a define with its ID
; (the "Language ID" line of NSIS's "Contrib\Language files\<Language>.nlf") and its texts here.

!define PASS_LANG_ENGLISH 1033
!define PASS_LANG_SPANISH 1034
!define PASS_LANG_FRENCH 1036
!define PASS_LANG_GERMAN 1031
!define PASS_LANG_SIMPCHINESE 2052
!define PASS_LANG_JAPANESE 1041
!define PASS_LANG_KOREAN 1042
!define PASS_LANG_HINDI 1081
!define PASS_LANG_INDONESIAN 1057

; The browser helper (pass-native-host.exe), as passStillRunning and the install log name it.
LangString passBrowserConnection ${PASS_LANG_ENGLISH} "Passyble browser connection"
LangString passBrowserConnection ${PASS_LANG_SPANISH} "Passyble (conexión con el navegador)"
LangString passBrowserConnection ${PASS_LANG_FRENCH} "Passyble (connexion au navigateur)"
LangString passBrowserConnection ${PASS_LANG_GERMAN} "Passyble-Browserverbindung"
LangString passBrowserConnection ${PASS_LANG_SIMPCHINESE} "Passyble 浏览器连接"
LangString passBrowserConnection ${PASS_LANG_JAPANESE} "Passyble ブラウザー接続"
LangString passBrowserConnection ${PASS_LANG_KOREAN} "Passyble 브라우저 연결"
LangString passBrowserConnection ${PASS_LANG_HINDI} "Passyble ब्राउज़र कनेक्शन"
LangString passBrowserConnection ${PASS_LANG_INDONESIAN} "Koneksi browser Passyble"

; The same for an install under an earlier product name; $R5 holds that name ("SenPass", "Pass").
LangString passOldBrowserConnection ${PASS_LANG_ENGLISH} "$R5 browser connection"
LangString passOldBrowserConnection ${PASS_LANG_SPANISH} "$R5 (conexión con el navegador)"
LangString passOldBrowserConnection ${PASS_LANG_FRENCH} "$R5 (connexion au navigateur)"
LangString passOldBrowserConnection ${PASS_LANG_GERMAN} "$R5-Browserverbindung"
LangString passOldBrowserConnection ${PASS_LANG_SIMPCHINESE} "$R5 浏览器连接"
LangString passOldBrowserConnection ${PASS_LANG_JAPANESE} "$R5 ブラウザー接続"
LangString passOldBrowserConnection ${PASS_LANG_KOREAN} "$R5 브라우저 연결"
LangString passOldBrowserConnection ${PASS_LANG_HINDI} "$R5 ब्राउज़र कनेक्शन"
LangString passOldBrowserConnection ${PASS_LANG_INDONESIAN} "Koneksi browser $R5"

; The connector for AI tools (passyble-mcp.exe), as passStillRunning and the install log name it.
LangString passAiConnector ${PASS_LANG_ENGLISH} "Passyble connector for AI tools"
LangString passAiConnector ${PASS_LANG_SPANISH} "Passyble (conector para herramientas de IA)"
LangString passAiConnector ${PASS_LANG_FRENCH} "Passyble (connecteur pour les outils d'IA)"
LangString passAiConnector ${PASS_LANG_GERMAN} "Passyble-Connector für KI-Tools"
LangString passAiConnector ${PASS_LANG_SIMPCHINESE} "Passyble AI 工具连接器"
LangString passAiConnector ${PASS_LANG_JAPANESE} "Passyble AI ツール用コネクタ"
LangString passAiConnector ${PASS_LANG_KOREAN} "Passyble AI 도구 커넥터"
LangString passAiConnector ${PASS_LANG_HINDI} "Passyble AI टूल कनेक्टर"
LangString passAiConnector ${PASS_LANG_INDONESIAN} "Konektor Passyble untuk alat AI"

; The command-line tool (bin\passyble.exe), as passStillRunning and the install log name it.
LangString passCommandLineTool ${PASS_LANG_ENGLISH} "Passyble command-line tool"
LangString passCommandLineTool ${PASS_LANG_SPANISH} "Passyble (herramienta de línea de comandos)"
LangString passCommandLineTool ${PASS_LANG_FRENCH} "Passyble (outil en ligne de commande)"
LangString passCommandLineTool ${PASS_LANG_GERMAN} "Passyble-Befehlszeilentool"
LangString passCommandLineTool ${PASS_LANG_SIMPCHINESE} "Passyble 命令行工具"
LangString passCommandLineTool ${PASS_LANG_JAPANESE} "Passyble コマンドラインツール"
LangString passCommandLineTool ${PASS_LANG_KOREAN} "Passyble 명령줄 도구"
LangString passCommandLineTool ${PASS_LANG_HINDI} "Passyble कमांड-लाइन टूल"
LangString passCommandLineTool ${PASS_LANG_INDONESIAN} "Alat baris perintah Passyble"

; Interactive installs only, as a last resort: a program could neither be ended nor moved aside
; (Retry / Cancel). $PassCloseName (installer-hooks.nsh) is Passyble, passBrowserConnection,
; passAiConnector, passCommandLineTool or the name of an earlier install.
LangString passStillRunning ${PASS_LANG_ENGLISH} "$PassCloseName is still running and could not be closed. Close it (or end it in Task Manager), then select Retry."
LangString passStillRunning ${PASS_LANG_SPANISH} "$PassCloseName sigue en ejecución y no se pudo cerrar. Ciérrelo (o finalícelo en el Administrador de tareas) y seleccione Reintentar."
LangString passStillRunning ${PASS_LANG_FRENCH} "$PassCloseName est toujours en cours d'exécution et n'a pas pu être fermé. Fermez-le (ou arrêtez-le dans le Gestionnaire des tâches), puis sélectionnez Réessayer."
LangString passStillRunning ${PASS_LANG_GERMAN} "$PassCloseName läuft noch und konnte nicht beendet werden. Beenden Sie es (zum Beispiel im Task-Manager) und wählen Sie dann Wiederholen."
LangString passStillRunning ${PASS_LANG_SIMPCHINESE} "$PassCloseName 仍在运行，无法关闭。请关闭它（或在任务管理器中结束它），然后选择“重试”。"
LangString passStillRunning ${PASS_LANG_JAPANESE} "$PassCloseName はまだ実行中で、終了できませんでした。終了してから (またはタスク マネージャーで終了してから)、[再試行] を選択してください。"
LangString passStillRunning ${PASS_LANG_KOREAN} "$PassCloseName이(가) 아직 실행 중이며 닫을 수 없습니다. 닫은 후(또는 작업 관리자에서 끝낸 후) [다시 시도]를 선택하세요."
LangString passStillRunning ${PASS_LANG_HINDI} "$PassCloseName अभी भी चल रहा है और बंद नहीं हो सका। इसे बंद करें (या टास्क मैनेजर में समाप्त करें), फिर पुनः प्रयास करें चुनें।"
LangString passStillRunning ${PASS_LANG_INDONESIAN} "$PassCloseName masih berjalan dan tidak dapat ditutup. Tutup (atau akhiri di Task Manager), lalu pilih Coba Lagi."

; Setup found Passyble open: title, text and the button that closes it (PassAskClose).
LangString passOpenTitle ${PASS_LANG_ENGLISH} "Passyble is open"
LangString passOpenTitle ${PASS_LANG_SPANISH} "Passyble está abierto"
LangString passOpenTitle ${PASS_LANG_FRENCH} "Passyble est ouvert"
LangString passOpenTitle ${PASS_LANG_GERMAN} "Passyble ist geöffnet"
LangString passOpenTitle ${PASS_LANG_SIMPCHINESE} "Passyble 正在运行"
LangString passOpenTitle ${PASS_LANG_JAPANESE} "Passyble は実行中です"
LangString passOpenTitle ${PASS_LANG_KOREAN} "Passyble이 열려 있어요"
LangString passOpenTitle ${PASS_LANG_HINDI} "Passyble खुला है"
LangString passOpenTitle ${PASS_LANG_INDONESIAN} "Passyble sedang terbuka"
LangString passOpenText ${PASS_LANG_ENGLISH} "It has to close before Setup can continue. Everything you saved is kept."
LangString passOpenText ${PASS_LANG_SPANISH} "Debe cerrarse para que la instalación pueda continuar. Todo lo que guardó se conserva."
LangString passOpenText ${PASS_LANG_FRENCH} "Il doit être fermé pour que l'installation puisse continuer. Tout ce que vous avez enregistré est conservé."
LangString passOpenText ${PASS_LANG_GERMAN} "Es muss beendet werden, damit die Installation fortgesetzt werden kann. Alles, was Sie gespeichert haben, bleibt erhalten."
LangString passOpenText ${PASS_LANG_SIMPCHINESE} "需要先关闭它，安装才能继续。你保存的所有内容都会保留。"
LangString passOpenText ${PASS_LANG_JAPANESE} "セットアップを続けるには、終了する必要があります。保存した内容はそのまま残ります。"
LangString passOpenText ${PASS_LANG_KOREAN} "설치를 계속하려면 먼저 닫아야 해요. 저장한 내용은 모두 그대로 있어요."
LangString passOpenText ${PASS_LANG_HINDI} "सेटअप जारी रखने के लिए इसे बंद करना होगा। आपने जो कुछ सेव किया है, वह सुरक्षित रहेगा।"
LangString passOpenText ${PASS_LANG_INDONESIAN} "Passyble harus ditutup agar pemasangan dapat dilanjutkan. Semua yang sudah Anda simpan tetap ada."
LangString passOpenClose ${PASS_LANG_ENGLISH} "Close Passyble"
LangString passOpenClose ${PASS_LANG_SPANISH} "Cerrar Passyble"
LangString passOpenClose ${PASS_LANG_FRENCH} "Fermer Passyble"
LangString passOpenClose ${PASS_LANG_GERMAN} "Passyble beenden"
LangString passOpenClose ${PASS_LANG_SIMPCHINESE} "关闭 Passyble"
LangString passOpenClose ${PASS_LANG_JAPANESE} "Passyble を終了"
LangString passOpenClose ${PASS_LANG_KOREAN} "Passyble 닫기"
LangString passOpenClose ${PASS_LANG_HINDI} "Passyble बंद करें"
LangString passOpenClose ${PASS_LANG_INDONESIAN} "Tutup Passyble"
