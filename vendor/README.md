# Локальные security patches Tauri 2

Копии взяты из опубликованных crates.io archives, не из случайной ветки. Исходные лицензии MIT/Apache-2.0, SECURITY.md, notices и исходные Cargo.toml.orig сохранены. Встроенные JS-файлы скопированы без изменений как часть плагинов; frontend проекта не менялся. Единственный lockfile для сборки — корневой Cargo.lock.

| Crate | Исходная версия | SHA-256 опубликованного crate archive |
| --- | --- | --- |
| `tauri-plugin-updater` | 2.13.0 | `fae4783480c5d97373b98ae9f2e70158ca992cdf29e04b236a42b1f82b1b3804` |
| `tauri-plugin-opener` | 2.5.5 | `60d60366174b745b4ef5824b8bbc1c457fd08f0ce101ff643c0a49181a9f4e91` |
| `tauri-plugin-single-instance` | 2.4.5 | `db817fe9295e19b7d8357e900af31edb93703dd9fb6de524b007b47b6afc63b0` |

Изменения:

- updater: зависимость ZIP 4 → ZIP 9.9; поддержка сжатых обновлений сохранена, не отключена feature-флагом. Windows-код требует проверки на Windows.
- opener: Zbus 5 → 6, переход с удалённого blocking API на async API, синхронная внешняя функция использует futures-lite block_on. Вызовы FileManager1 и fallback сохранены.
- single-instance: Zbus 5 → 6, async build/call/release внутри синхронных точек plugin lifecycle. Builder валидирует настройки при build. Callback и D-Bus service name сохранены.

Не изменять эти копии ради обхода advisory. При выпуске исправленных upstream Tauri 2 plugins проверить совместимость и удалить соответствующий patch из корневого Cargo.toml. Пересмотр: перед следующим релизом, не позднее 2026-12-29. Минимальная версия Rust для SQLx 0.9.1 — 1.94; локальные проверки используют 1.95.

Попытка заменить proc-macro-error на proc-macro-error2 отклонена: форк тоже unmaintained (RUSTSEC-2026-0173). Копии GTK-макросов удалены, исходный RUSTSEC-2024-0370 остаётся видимым. Полноценная миграция диагностики GTK-макросов требует upstream-compatible изменений и compile-fail тестов; проверки не подавляются.

OpenDirectory fallback исправлен по контракту XDG Portal (https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.OpenURI.html): service Desktop, interface OpenURI, fd + a{sv}, ответ object path. Regression-тест запускает частную D-Bus session, не обращается к пользовательской. Тестируется из временной отдельной копии crate, поскольку patch-crate не является workspace member.
