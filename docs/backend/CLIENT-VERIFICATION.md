# Проверка локального клиента и VS Code — 2026-11-30

## Выполненные сценарии

- Реальный тестовый Offline-аккаунт; существующая Fabric-сборка (Minecraft26.1.2/Fabric0.20.1). Через UI установлен Fabric API0.155.3+26.1.2.
- Автоматическая Java25 установлена и сохранена. Запущен одиночный мир. F2 создал `2026-11-30_16.14.27.png`; галерея автоматически показала thumbnail360×202 и полный854×480. Открытие файла и папки подтвердили Gwenview и Dolphin.
- Исправлен сброс compatibility query при маршрутизации каталога; regression RED→GREEN6tests.
- Исправлены отсутствующие графические/звуковые библиотеки локального Nix runtime: после этого Minecraft реально открыл мир. Глобальная конфигурация не менялась.
- После перезапуска сохранились аккаунт, сборка, Java25 path и файл мира level.dat.
- Telegram: 14 реальных публикаций с изображениями; UI-ссылка открыла YrodNews в Firefox. С отключённым через per-process HTTPS_PROXY соединением свежий кэш вернул14 публикаций безошибки; просроченный кэш вернул14 и сообщение о недоступности. Кэш после проверки восстановлен, тестовый proxy удалён вместе с transient-service.
- VSCode F5 собрал приложение, CodeLLDB остановился на main.rs:139 с реальным стеком, шаг и продолжение открыли GUI. Исправлены кавычки envFile для путей с пробелами и удаление debug symbols профилем. `-C debuginfo=2 -C strip=none` применяется только к debug-бинарнику приложения. Release-защита не ослаблялась.
- Rust Analyzer и расширения Vue/CodeLLDB/Codex присутствуют; предыдущая проверка224skills сохранена. Полный повтор архитектурного аудита не выполнялся.

## Проверки и ограничения

Java affected unit:8passed/2ignored (сетевые сценарии ранее проверены отдельно). Clippy app/core all-targets --no-deps -Dwarnings PASS. Navigation6passed. Rustfmt применён. Последующая release-проверка записана в Client Tests/logs/verification.json.

Реальная GUI-проверка выполнялась через authenticated debug WebView и локальные Niri/KWin/dotool; отдельного MCP Computer Use локального desktop нет. Windows/macOS не запускались. Microsoft OAuth не проверялся данным этапом. Один прежний GTK advisory остаётся; он не скрыт. Предупреждение Vite о размере SkinsPage chunk сохраняется, несвязанный компонент не оптимизировался.

Скиллы: systematic-debugging, vue, verification-before-completion, tauri-build; предыдущие tauri-ipc/rust-cargo-build использованы при реализации этапа. Коммитов и отправки на GitHub нет.

## Итог release

Сборка PASS за2m23s. SHA256: `9ad9069f5c303e7132d8003047aaf141d5a28d2d7300f839fbae6e682d1dba53`.
В установленном бинарнике отсутствуют строки debug bridge/его IPC/ослабленной script CSP; строгая script CSP присутствует. Работающий release-процесс не слушает TCP. Реальное окно открыто из пользовательской desktop-записи через GIO, screenshot `Client Tests/logs/release-gui.png`. SQLite quick_check=ok, существующая сборка клиента сохранена. Данные QA и тестового клиента намеренно не смешивались. Fuzzel как отдельный интерфейс меню повторно не открывался; desktop-запись валидна и запускает актуальный клиент.

Настройки VSCode: `.vscode/{settings,tasks,launch,extensions}.json`; скрипты `scripts/dev/`. Для F5 необходимы существующая локальная папка Skills and Readme/tools и доверенное рабочее пространство. Подробные команды — README.md тестового клиента. Окно release оставлено открытым пользователю.
