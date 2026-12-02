# Архитектура backend UrodLauncher

## Уточнения этапа 2

Credentials содержит внутреннюю привязку client_id; срок сессии определяется Minecraft TTL, публикация credentials требует game_minecraft и прежнего UUID при refresh. Используются jiff, SQLx 0.9, ZIP 9.9 и p256 0.14.
`packages/launcher-core/tests/live_matrix.rs` — opt-in smoke пяти загрузчиков; `minecraft_tests.rs` — fixture install/launch и архивы. Три `vendor/tauri-plugin-*` содержат локальные dependency patches; источники и обслуживание описаны в `vendor/README.md`.
Полные результаты и ограничения: [STAGE2.md](STAGE2.md).

## Область и контракты

Backend состоит из трёх существующих crates. Новые crates и слои абстракций не добавлены: текущие границы уже отделяют Tauri, учётные данные и установку игры. На исходном backend-этапе frontend и 69 IPC-команд сохранялись. В Pre-Release 2.0.0 добавлены IPC галереи, новостей и статистики; команды управления скинами требуют выбранный Microsoft account и проверяют лицензию. Vue-клиент обновлён согласованно. Таблица launcher_sessions хранит наблюдаемое игровое время.

```mermaid
flowchart TD
    UI[Существующий Vue frontend] --> IPC[Tauri IPC adapters]
    IPC --> Store[Store: настройки и метаданные аккаунтов]
    IPC --> Auth[AuthEngine: жизненный цикл Microsoft-сессии]
    IPC --> Core[Engine: экземпляры и установка игры]
    Auth --> Vault[Native OS credential vault]
    Auth --> Protocol[OAuth / SISU / XSTS / Minecraft Services]
    Core --> DB[SQLite]
    Core --> Downloads[Ограниченные HTTPS-загрузки]
    Core --> Files[Файловые транзакции]
```

## Владельцы ответственности

| Модуль | Ответственность |
| --- | --- |
| `apps/app/src/main.rs` | Composition root: состояние приложения, Tauri plugins, регистрация IPC, маршруты и запуск |
| `account_commands.rs` | IPC аккаунтов, окно Microsoft OAuth, отмена входа и преобразование ошибок в безопасные сообщения |
| `settings_commands.rs` | IPC настроек, проверка выбранной Java и ограничений кастомизации |
| `skin_commands.rs` | IPC скинов; управление только после свежей проверки Minecraft entitlement Microsoft-аккаунта |
| `news.rs` | Публичная Telegram-лента, сортировка, дедупликация, TTL и offline cache |
| `gallery.rs` | Скриншоты всех сборок, проверка изображений и миниатюры |
| `linux_display.rs` | Обработка некорректного GTK DPI в Linux |
| `statistics.rs` (launcher-core) | Абсолютные monotonic checkpoints процессов, восстановление после сбоя, статистика по аккаунту |
| `core_commands.rs` | IPC установки и запуска, проверка окна и разрешений на выбранные файлы |
| `storage.rs` | SQLite, миграции, настройки и публичные метаданные аккаунтов |
| `skins.rs`, `skin_library.rs` | Получение и проверка текстур, локальная библиотека и операции профиля |
| `launcher_updates.rs` | Проверка и установка обновлений; включение требует настоящей конфигурации подписания |
| `dev_bridge.rs` | Существующий мост разработки, компилируется только с debug assertions |
| `packages/app-lib/src/lib.rs` | Публичный API авторизации и общий тип безопасной ошибки |
| `session.rs` | Microsoft-сессии: загрузка, проверка identity, обновление, фиксация в vault и удаление |
| `minecraft_auth/mod.rs` | Протокол Microsoft/SISU/XSTS/Minecraft и OAuth callback/PKCE |
| `minecraft_auth/error.rs` | Стадии ошибок и исключение значений ответов из диагностики |
| `minecraft_auth/profile.rs` | Wire-модели Minecraft profile, skins и capes |
| `minecraft_auth/signing.rs` | Xbox proof key, ECDSA envelope и подписанные запросы |
| `ely_auth.rs` | Существующие OAuth и legacy потоки Ely.by |
| `transport.rs` | Создание запросов; task-local HTTP fixtures существуют только в тестах |
| `vault.rs` | Native keyring, блокирующие обращения вынесены в spawn_blocking; plaintext fallback отсутствует |
| `models.rs` | Публичные безопасные модели identity/provider и backend-only GameSession |
| `packages/launcher-core/src/lib.rs` | Создание Engine, зависимости, схема БД, восстановление и операции |
| `instances.rs` | CRUD экземпляров, валидация параметров и вычисление состояния запущенной игры |
| `content.rs` | Каталог Modrinth, содержимое экземпляров и обновления |
| `download.rs` | Разрешённые источники, ограничение параллелизма, проверки хешей, отмена и прогресс |
| `files.rs` | Файловые изменения, staging, rollback и ограничения путей |
| `editions.rs` | Управляемые сборки, manifests, обновление и восстановление |
| `java.rs` | Поиск, проверка и установка Java |
| `minecraft.rs` | Версии игры и загрузчиков, установка, аргументы и жизненный цикл процесса |
| `packs.rs` | Импорт/экспорт modpack и дублирование экземпляров |

## Решения и инварианты

1. Сохраняется направление зависимостей: Tauri использует `urod-app-lib` и `urod-launcher-core`; библиотеки не зависят от Tauri. Не вводятся интерфейсы без реального альтернативного адаптера.
2. Публичные re-export авторизации остаются стабильными. Перемещённый код удалён из прежних владельцев, дублирующих реализаций нет.
3. Один Microsoft UUID имеет одну выполняющуюся операцию refresh/read/write/delete внутри процесса, даже при нескольких AuthEngine. Асинхронная блокировка удерживается на время транзакции аккаунта; краткая стандартная блокировка защищает только реестр weak-ссылок, без await. Разные UUID не блокируют друг друга. Это не межпроцессная блокировка.
4. До записи обновлённых credentials проверяются entitlement endpoint и UUID профиля. На ошибке локальный vault остаётся прежним. Удалённую ротацию refresh token и запись в OS vault невозможно сделать одной атомарной транзакцией; при сбое после ротации может потребоваться повторный вход.
5. Действующая игровая сессия загружается без сети и повторной записи в vault. Явный refresh профиля по-прежнему проверяет онлайн-профиль.
6. Список экземпляров получает число модов одним SQL-запросом с агрегированием. Disabled mods учитываются как раньше; resource packs не учитываются; экземпляры без модов возвращают ноль. Полные InstalledContent не десериализуются ради счётчика. SQLite сообщает об ошибке синтаксически повреждённого JSON; подробная проверка остальных полей выполняется при чтении content.
7. Protocol endpoints не заменены предположительными аналогами. Проверка entitlement наследует upstream endpoint `/entitlements/license`; синтетический HTTP 200 не доказывает наличие лицензии у реального пользователя.

## Дерево активного backend

```text
apps/app/Cargo.toml
apps/app/build.rs
apps/app/src/account_commands.rs
apps/app/src/core_commands.rs
apps/app/src/dev_bridge.rs
apps/app/src/gallery.rs
apps/app/src/news.rs
apps/app/src/linux_display.rs
apps/app/src/launcher_updates.rs
apps/app/src/main.rs
apps/app/src/settings_commands.rs
apps/app/src/skin_commands.rs
apps/app/src/skin_library.rs
apps/app/src/skins.rs
apps/app/src/storage.rs

packages/app-lib/Cargo.toml
packages/app-lib/examples/auth_probe.rs
packages/app-lib/examples/vault_probe.rs
packages/app-lib/src/auth_tests.rs
packages/app-lib/src/ely_auth.rs
packages/app-lib/src/lib.rs
packages/app-lib/src/minecraft_auth/error.rs
packages/app-lib/src/minecraft_auth/mod.rs
packages/app-lib/src/minecraft_auth/profile.rs
packages/app-lib/src/minecraft_auth/signing.rs
packages/app-lib/src/models.rs
packages/app-lib/src/session.rs
packages/app-lib/src/transport.rs
packages/app-lib/src/vault.rs

packages/launcher-core/Cargo.toml
packages/launcher-core/src/content.rs
packages/launcher-core/src/download.rs
packages/launcher-core/src/editions.rs
packages/launcher-core/src/files.rs
packages/launcher-core/src/instances.rs
packages/launcher-core/src/integration_tests.rs
packages/launcher-core/src/java.rs
packages/launcher-core/src/lib.rs
packages/launcher-core/src/minecraft.rs
packages/launcher-core/src/minecraft_tests.rs
packages/launcher-core/src/models.rs
packages/launcher-core/src/statistics.rs
packages/launcher-core/src/packs.rs
packages/launcher-core/tests/live_fabric_quilt.rs
packages/launcher-core/tests/live_forge.rs
packages/launcher-core/tests/live_neoforge.rs
```

`packages/app-lib/src/upstream/` — неактивный материал сравнения, не компилируется. В `packages/launcher-core/upstream/` находятся сохранённые локальные зависимости daedalus, path-util и modrinth-content-management; их исходники этим изменением не перерабатывались. Внешние справочные clones остаются в `../Skills and Readme/references/`.

## Навигация и проверка

Перед изменениями читать корневой AGENTS.md и каталог `../Skills and Readme/SKILLS.md`, затем конкретные скиллы под задачу. Для авторизации начинать с `session.rs`, для IPC — с адаптера соответствующей области, для операций с экземплярами — с `instances.rs`. Команды, результаты, ограничения и ссылки на Microsoft приведены в `REPORT.md` рядом с этим документом.
