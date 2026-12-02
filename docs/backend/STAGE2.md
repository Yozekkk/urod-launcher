# Стабилизация backend UrodLauncher — этап 2

Работа локальная, без коммитов и отправки на GitHub. Глобальная NixOS не менялась.
Сохранены три основных crate, IPC и пользовательская функциональность. Основная карта и дерево: [ARCHITECTURE.md](ARCHITECTURE.md). Исходный результат: [STAGE1-REPORT.md](STAGE1-REPORT.md).

## Изменения

- SQLx 0.9.1 и libsqlite3-sys 0.39.1 устраняют проблему SQLite. Статические DELETE-запросы совместимы с новым API; схема БД не менялась. Требуется Rust ≥1.94; локально 1.95.
- p256 0.14 и crypto-bigint 0.7.11 обновляют криптографические зависимости. Генерация ключа возвращает ошибку; Windows timestamp вычисляется с проверкой переполнения.
- ZIP 9.9.0 используется ядром и локальным updater; проверяются имена файлов, traversal и symlink. Поддержка ZIP не отключалась.
- chrono заменён jiff 0.2.37. Сохранено чтение прежнего RFC3339 vault; HTTP-даты используют RFC2822. UTC может сериализоваться с Z вместо +00:00, сохраняя тип и значение.
- Локальные opener/single-instance переведены на zbus 6. У opener дополнительно исправлен fallback OpenDirectory: правильные service/interface, файловый дескриптор, словарь вариантов и object-path ответа. Изолированный D-Bus regression-тест воспроизвёл ServiceUnknown до исправления и прошёл после.
- В release-регистрации IPC исправлен неквалифицированный cancel_login. Это реальная ошибка, обнаруженная диагностикой, несмотря на совпадение имён команд при статической проверке.
- Добавлены тесты установки Vanilla, запуска/остановки, повторного запуска, отмены, повреждённых загрузок, Java staging/links, native ZIP и правил аргументов. Отдельный live_matrix проверяет пять загрузчиков.

Локальные патчи, версии и SHA-256 исходных архивов: [vendor/README.md](../../vendor/README.md). Windows-ветка updater требует проверки на Windows; Linux-компиляция её не доказывает.

## Все 13 исходных advisories

| Advisory | Результат |
| --- | --- |
| RUSTSEC-2026-0543 (chrono) | Удалена зависимость, переход на jiff |
| RUSTSEC-2026-0387 (crypto-bigint) | Обновление через p256 |
| RUSTSEC-2026-0459 (SQLite) | SQLx/libsqlite3-sys обновлены |
| RUSTSEC-2026-0371 (zbus_names) | Переход на zbus 6 |
| RUSTSEC-2026-0370 (zvariant) | Переход на zbus 6 |
| RUSTSEC-2026-0372 (zvariant_derive) | Переход на zbus 6 |
| RUSTSEC-2026-0367, 0368, 0369, 0429, 0545, 0548 (zip) | Обе ветки зависимостей обновлены до 9.9.0 |
| RUSTSEC-2024-0370 (proc-macro-error) | Остался транзитивно через GTK macros; Cargo Deny продолжает падать |

Итого: **13 → 1**, без ignore/allowlist. Попытка proc-macro-error2 отвергнута: у форка тоже advisory об отсутствии сопровождения (2026-0173). Такие патчи отменены. Переписывание GTK macro diagnostics требует отдельной совместимости и compile-fail тестов и непропорционально текущему этапу.

## Microsoft, Xbox Live / XSTS и Minecraft

Minecraft-сессия теперь использует expires_in именно игрового токена; недопустимые TTL и пустые OAuth-токены отклоняются. Ответ лицензии обязан содержать game_minecraft. При отказе лицензии/несовпадении UUID прежние credentials не заменяются. Vault привязан к использованному client ID; смена ID требует нового входа. Проверена совместимость прежних timestamp credentials. Секреты не передаются frontend.

Остаётся legacy Client ID `00000000402b5328`. Поддержан compile-time `UROD_MICROSOFT_CLIENT_ID`, но владение ID и разрешение Minecraft Services для приложения не подтверждены. Redirect остаётся `https://login.live.com/oauth20_desktop.srf`; произвольный Entra ID нельзя считать совместимым с текущим Live/SISU flow без регистрации и проверки. Запрошены публичный собственный Client ID и redirect URI; секреты не нужны.

Контракты сверены с первичными исходниками [Prism LauncherLoginStep](https://github.com/PrismLauncher/PrismLauncher/blob/develop/launcher/minecraft/auth/steps/LauncherLoginStep.cpp), [EntitlementsStep](https://github.com/PrismLauncher/PrismLauncher/blob/develop/launcher/minecraft/auth/steps/EntitlementsStep.cpp), [Parsers](https://github.com/PrismLauncher/PrismLauncher/blob/develop/launcher/minecraft/auth/Parsers.cpp) и локальными upstream Modrinth/Daedalus. Общие требования OAuth: [Microsoft auth-code flow](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-auth-code-flow). Это не доказательство допуска Client ID.

**Полный реальный Microsoft-вход, XSTS, лицензия и refresh с аккаунтом пользователя не проверены.** Успешные fixture-тесты проверяют логику и ошибки, а не доступ Microsoft. Для окончательной проверки нужен интерактивный вход владельца лицензии; токены передавать в чат не следует. Межпроцессная синхронизация refresh и атомарность удалённой ротации с локальным vault по-прежнему ограничены.

## Проверки и сравнение

| Проверка | Этап 1 | Этап 2 |
| --- | --- | --- |
| Nextest debug | 114 passed / 11 skipped | 123 passed / 12 skipped до трёх поздних тестов |
| Последние app-lib/core | 19 / 56 passed | 25 / 62 passed, 1 / 5 ignored |
| Workspace release | Не проверен | 118 passed / 12 ignored, включая 29 тестов приложения и 2 pathutil |
| Release all-targets check | Не проверен | PASS с настоящими assets |
| Clippy / Rustfmt | PASS | PASS повторно после последней правки opener |
| Cargo Expand | PASS | PASS |
| Cargo Deny | FAIL, 13 advisories | FAIL, 1 advisory |
| Rust Analyzer | Ошибки | PASS с rust-src и собранными assets; без assets CLI всё ещё сообщает macro-error |
| LLVM Cov lines, app-lib/core | 63.37% | 71.68% |
| minecraft.rs lines | 19.73% | 49.67% |
| java.rs lines | 54.05% | 62.26% |
| Mutation core (выборка) | — | Первоначально 27 caught / 1 missed из 28; после 39-hex и 40-nonhex regression cases оставшийся мутант пойман (1/1), baseline тоже PASS |
| Mutation auth (выборка) | — | 2 / 2 caught; это не полный mutation-аудит auth |

Coverage измерено до двух последних auth-тестов и исправления opener; не объявляется покрытием всего приложения. Успешные неизменённые проверки повторно не запускались. Обновлённый analyzer 2026-11-23 установлен локально с проверкой SHA-256 официального архива. CLI не использовал dev-настройку rust-analyzer.toml так, чтобы убрать необходимость assets; это ограничение явно сохранено. Диагностика с настоящими assets прошла, проверки не отключались.

## Реальные загрузчики и Java

`live_matrix` завершился успешно за 266.16 s: Minecraft 1.21.1, Vanilla, Forge 52.1.21, NeoForge 21.1.268, Fabric 0.20.1, Quilt 0.31.0-beta.6. Для каждого выполнены install → launch → 20 s running → stop. Использована Nix Java 21.0.12.1. Это process smoke, без подтверждения игрового меню или сетевой игры. Offline-профиль не выдаётся за успешную Microsoft-авторизацию.

`real_managed_generations` **FAILED** на первой Java (8) при проверке запуска после скачивания; до 16/17/21 этот тест не дошёл. Backend не публиковал неработающий runtime. Точная причина отказа не доказана: probe возвращает обобщённую ошибку, staging удалён. Несовместимость загруженного ELF с NixOS — гипотеза, не установленный факт. Управляемая Java на NixOS остаётся нерешённой; успешный запуск через установленную Nix Java не подменяет этот результат.

## Производительность и архитектура

Архитектура сохраняет IPC adapters → AuthEngine/Engine → vault/transport/SQLite; отдельного нового слоя ради слоя нет. Новые tests отделены от orchestration. Timestamp и dependency migrations не сопровождаются неподтверждёнными обещаниями ускорения.

Повтор имеющегося benchmark (100 экземпляров, 5000 модов, 20 listings) дал original=20.2281 s, grouped=0.8827 s, около 22.9× внутри этого запуска. Во время измерения выполнялись другие проверки: абсолютные числа нельзя сравнивать с этапом 1 (3.1807 / 0.1788 s). Это подтверждение сохранения эффекта агрегирующего SQL, а не новая оптимизация этапа 2. Память и производительность игры не измерялись.

## Использованные скиллы

Выборочно применялись Actionbook m06-error-handling, Full Stack rust-supply-chain, Superpowers systematic-debugging и verification-before-completion, Ruicore architecture-review, Clean Architecture, Rust Best Practices, Rewrite rust-testing, Tauri security и Agentic Legibility. Они использованы соответственно для ошибок, dependencies, воспроизведения/проверок, оценки границ, минимальности изменений, Rust API, regression/mutation, IPC и документации. Все 224 скилла одновременно не загружались.

## Оставшиеся ограничения

- GTK proc-macro-error advisory; общий Cargo Deny не зелёный.
- Реальная Microsoft-авторизация требует собственного подтверждённого Client ID и участия пользователя.
- Управляемые Mojang Java на NixOS не прошли реальный тест.
- Windows/macOS нативные ветки не проверены; release-тесты Linux не равны проверке установщика.
- Полное mutation-покрытие, визуальное игровое взаимодействие и полный GUI smoke не выполнялись.
- Базовые ограничения официальных editions/updater signing из этапа 1 сохраняются.

Журналы сохраняются в `evidence/stage2/`; состояние продолжения — `../../PROGRESS.md`. Новые этапы самостоятельно не начаты.

## Контроль границ изменений

142 frontend-файла совпадают по SHA-256 со снимком начала этапа 2. Все 69 нормализованных IPC-сигнатур совпадают с HEAD; списки handler: 69 debug / 68 release, без изменений имён/порядка. HEAD остаётся `44e24d0818acc5b95abcaf7236245ffa60055c1f`, ветка main. `git diff --check` прошёл. Новых коммитов и отправок нет.

Финальная проверка затронутого кода: Rustfmt PASS, Clippy workspace/all-targets с -D warnings PASS (4.48 s), release all-targets check с реальными assets PASS (10.22 s). Журнал: `evidence/stage2/final-delta.log`. Release-тесты ранее прошли до последней правки opener; сама правка проверена отдельным D-Bus тестом и финальной release-компиляцией.
