# UrodLauncher 2.0.0 Pre-Release: публикация

## История и ветки

- `release-1.0.0` точно сохраняет прежний `main`: `44e24d0818acc5b95abcaf7236245ffa60055c1f`.
- `main` fast-forward перенесён на проверенный `e69f130530d7081f43dbc81a2f1c2feb573cea71`, затем дополнен только упаковкой, CI и документацией. Rust/Vue исходники не менялись.
- Старую `UrodLauncher-pre-release-2.0.0` удалили после проверки включения её истории в main и сохранности архива. Локальная рабочая ветка — main. Остальные ветки и v1.0.0 Stable сохранены; force push не использовался.
- Тег `v2.0.0-pre-release` указывает на `5a0b4fd12eba5ca02762c2ce877771c29e079e8e`. Nix-упаковка добавлена коммитом `5371565678b34c5e41e997923db2c1324ff6c05e`; она использует тот же опубликованный DEB, закреплённый хешем.

## Проверки

[Основной CI](https://github.com/Yozekkk/urod-launcher/actions/runs/47121240761) — все jobs success. Первая попытка остановилась из-за Rustfmt 1.100 вместо локально проверенного Rust 1.95; закрепление toolchain решило несовместимость без изменения исходников или отключения проверки.

| Платформа | Подтверждённый результат | Не проверено |
| --- | --- | --- |
| Windows | EXE/NSIS собран, тихая установка и версия установленного приложения проверены | Интерактивный GUI и Minecraft |
| Ubuntu 22.04 | DEB собран и установлен через APT, executable/desktop entry проверены | Полный GUI; отдельные Debian/Mint версии |
| Fedora | RPM собран и установлен DNF в Fedora-контейнере | Интерактивный GUI и игра |
| Arch | PKG собран и установлен Pacman, executable/desktop entry проверены | GUI; отдельные EndeavourOS/Manjaro среды |
| AppImage | Собран, успешно извлечён; AppRun и desktop entry проверены | Полный запуск на каждом совместимом дистрибутиве |
| NixOS | Nix build, autoPatchelf/wrapping, реальное окно GUI и SQLite quick_check=ok; оригинальные иконки и валидный desktop entry | Игровой сценарий именно нового Nix-пакета повторно не запускался |

Первый запуск Nix-пакета обнаружил недостающий desktop-file-utils: добавлен в PATH обёртки, повторный запуск открыл нативное окно. Debug bridge/его IPC/unsafe-eval отсутствуют, строгая script CSP присутствует. Прежние реальные Minecraft/Fabric сценарии описаны в docs/backend/PRE-RELEASE-2.md и не подменяют проверки других ОС.

[Публикация Nix-архива](https://github.com/Yozekkk/urod-launcher/actions/runs/47184461826) — success. Архив содержит flake.nix, flake.lock, Nix-выражение, лицензии и BUILDINFO; его определения побайтово совпали с локально проверенными. Nix скачивает release DEB, а не неподтверждённый сторонний бинарник. SHA-256 DEB: `3af641af17e39c7eb8e5b24a267dba203710f786ea5f5eda13564e9d379cdbbb`.

## Артефакты и оформление

[GitHub Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) содержит EXE, DEB, RPM, PKG, AppImage, Nix-архив и GPL source archive. SHA256SUMS.txt включает семь файлов; все значения сверены с GitHub asset digests, скачанные DEB и Nix-архив проверены непосредственно.

Оригинальные README PNG и скриншоты сохранены побайтово. Две дополнительные кнопки Fedora/NixOS созданы тем же существующим генератором, шрифтом, палитрой и оригинальным знаком. Старые кнопки имеют встроенную надпись 1.0.0 и честно оставлены архивными ссылками; новые 2.0.0 ссылки явно вынесены в текст и таблицы. Существующий релиз 1.0.0 не менялся.

Известные ограничения: пакеты не подписаны Authenticode, автообновление отключено, MS/Ely.by live sign-in не проверен, сохраняются GTK advisory и Vite chunk warning. Источники Modrinth и GPL notices сохранены. Скилл: tauri-build; использованы прежние отчёты без повторного архитектурного аудита. Локальные данные, credentials, логи и внешние рабочие папки не публиковались.
