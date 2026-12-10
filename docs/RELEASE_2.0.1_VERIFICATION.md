# Проверка публикации UrodLauncher 2.0.1 Pre-Release

Дата: 2026-12-10. Выпуск: **Windows Native Edition**, статус GitHub `prerelease=true`, `draft=false`. Подпись Authenticode отсутствует. Linux-пакеты в новом выпуске не публикуются.

## Исходники и ссылки

- Исходный 2.0.0: `5a0b4fd12eba5ca02762c2ce877771c29e079e8e`.
- Завершённая Windows-адаптация: `fe74db12c21ea3ab2690c863173e4cca3506c63c`.
- **Точный коммит сборки и тега: `7f4d8955ac95d87f7b4cdbfcc114b848b154d94f`.**
- [Ветка Windows](https://github.com/Yozekkk/urod-launcher/tree/windows/2.0.1-pre-release), [исходники по неизменяемому тегу](https://github.com/Yozekkk/urod-launcher/tree/v2.0.1-pre-release), [коммит](https://github.com/Yozekkk/urod-launcher/commit/7f4d8955ac95d87f7b4cdbfcc114b848b154d94f).
- [GitHub Release и все файлы](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release), [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/SHA256SUMS.txt), [репозиторий](https://github.com/Yozekkk/urod-launcher).

## Артефакты

Все файлы собраны локально из указанного коммита, а не переименованы из версии 2.0.0. Локальная директория: `target/release/publish-2.0.1/`.

| Файл | Байт | SHA-256 |
| --- | ---: | --- |
| [UrodLauncher-2.0.1-Windows-x64.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-2.0.1-Windows-x64.exe) | 24,125,952 | `4a70fd0254f20ead064b877555235397aee58483acee00f06819c33cdb17a177` |
| [UrodLauncher-2.0.1-Windows-x64.zip](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-2.0.1-Windows-x64.zip) | 9,221,248 | `b04f00a69964047cdc3367b5a0571c73e1420f94eb7f82fad0d47319822c76d6` |
| [UrodLauncher-2.0.1-x64.msi](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-2.0.1-x64.msi) | 9,863,168 | `cd53270fc99caa45356cba0602a494bad9e9f022a490ebf00df69ae5a1c0ca77` |
| [UrodLauncher-Setup-2.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-Setup-2.0.1.exe) | 7,339,666 | `d850ebd6a73f4c4f59190255afd6e620f069763164249ebe67df2c3f52bcb86f` |
| [UrodLauncher-v2.0.1-pre-release-source.tar.gz](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.1-pre-release/UrodLauncher-v2.0.1-pre-release-source.tar.gz) | 14,233,103 | `55383cd9202cff3773282fb23e829a62b2028d512eb9c60b4457c97b27eb2f90` |

## Проверки

Все шесть опубликованных файлов повторно скачаны с GitHub. Пять хешей в опубликованном SHA256SUMS.txt совпали, 581 файл архива исходников побайтно соответствует Git-объектам финального коммита, а PAX metadata содержит тот же SHA. Метаданные/наборы файлов исторических релизов и старые refs сравнены до и после публикации: совпадают.

- Новые локальные автоматические тесты: **147 PASS, 0 FAIL, 12 SKIPPED** — 123 Rust, 21 frontend, 3 release staging; opt-in/live Rust tests пропущены явно.
- Новые ручные сценарии: **10 PASS, 0 FAIL, 1 BLOCKED, 3 SKIPPED**. Всего: **157 PASS, 0 FAIL, 1 BLOCKED, 15 SKIPPED**. Подробности и границы учёта: [WINDOWS-QA-REPORT.md](WINDOWS-QA-REPORT.md).
- Rustfmt, Cargo Check, Clippy, TypeScript, ESLint, production build и frozen lockfile install прошли. README: 22 ссылки на PNG и 32 локальные ссылки проверены. Изображения и секции загрузки также проверены в настоящем отображении GitHub.
- [CI полного изменения](https://github.com/Yozekkk/urod-launcher/actions/runs/48574429287) на `620daed29da291ddc6fd17d48fcbaff444fd8e85`: **verify, windows, debian, arch — SUCCESS**, включая Windows packaging и запуск установленного нативного окна. Последующий коммит меняет только форматирование двух release-скриптов; три их теста повторно прошли локально, приложение пересобрано из финального коммита.
- [Повторный CI точного тега/коммита](https://github.com/Yozekkk/urod-launcher/actions/runs/48636518287) запущен автоматически при отправке финальной ветки. Windows job завершился FAIL на двух тестах времени; подробности исправления после публикации приведены ниже. Успешный статус предыдущего запуска не подменяет этот результат.
- Предыдущие **161 PASS / 0 FAIL / 5 BLOCKED / 15 SKIPPED** относятся к адаптации 2.0.0, включая live-матрицу пяти загрузчиков и GUI Fabric/Sodium. Они не добавлены к новым результатам.

## Установленное приложение и данные

NSIS обновил 2.0.0 до 2.0.1 с exit 0. Окончательный NSIS из опубликованного набора также установлен и запущен через меню «Пуск». Окно About показывает 2.0.1 Pre-Release. Контрольные суммы содержимого всех девяти SQLite-таблиц совпали до и после установки; пользовательские аккаунт, сборка и настройки сохранены. Старые пользовательские миры и чужие приложения не удалялись.

Финальный EXE проверен самостоятельным запуском из временной папки с одним EXE, за пределами дерева сборки. Он требует установленный WebView2 и использует общую директорию данных UrodLauncher, поэтому не называется изолированным portable-режимом. Затем запущена установленная NSIS-версия.

Нативными кликами проверены Library, Modrinth, новости, Gallery, Java и статистика; снимки без личных данных опубликованы в [screenshots/windows-2.0.1](screenshots/windows-2.0.1). Полные локальные снимки/логи в `artifacts/windows-qa/2.0.1/` не включены в Git или исходный архив.

## Оформление и main

Обновлены RU/EN README, отдельные загрузки Windows 2.0.1 и Linux 2.0.0, реальные снимки, значки, история, changelog, указатель документации и отчёты Windows. Описание GitHub и 10 topics актуализированы; видимость и владелец не менялись. Отдельный коммит оформления main содержит документацию и проверку README; затем отдельным коммитом обновлён DOMPurify (см. ниже). Метаданные приложения и Linux packaging main остаются 2.0.0. Windows-изменения и новые workflows находятся в Windows-ветке/теге.

Исторические ветки `release-1.0.0`, `release/1.0.0-figma-stable`, теги и релизы 1.0.0/2.0.0 сохраняются. Force-push и замена существующих релизов не использовались. Бинарные пакеты Linux 2.0.0 доступны по прежним адресам (проверены HTTP 200).

## Ограничения

MSI имеет ProductVersion 2.0.1, x64, ALLUSERS=1; установка требует повышения прав и остаётся BLOCKED. Microsoft OAuth/лицензия/Ely.by не подтверждены владельцем. Подпись, updater и официальные manifests не настроены. В новом выпуске не повторялись live-запуски Minecraft и длительный soak; DPI проверен только 150%. Старые предупреждения зависимостей и измерения производительности перечислены в историческом QA, новый прирост производительности не заявлен. Первые вызовы сборки без Cargo в PATH завершались ошибкой окружения; после добавления установленного Cargo сборка прошла.

## Проверки после публикации (2026-12-10)

Тег и опубликованные файлы остаются на `7f4d8955ac95d87f7b4cdbfcc114b848b154d94f`. Последующие исправления CI в ветке не входят в опубликованные установщики или архив исходников.

Windows job запуска `48636518287` завершился FAIL: два OAuth-теста вычитали 601 секунду из `Instant::now()` и переполнялись на свежем runner. Это ошибка тестового времени, а не наблюдавшийся отказ авторизации приложения. Локальные результаты выше сохранены отдельно; они не означают успешность этого CI. Исправление использует явный момент проверки и дополнительно проверяет границу 600 секунд, сохраняя отказ после 601 секунды.

В main после отдельного коммита оформления `14f297b` перенесено узкое обновление DOMPurify 3.4.17 → 3.5.0 (`bd9d5a4`). Оно устраняет обнаруженные CI advisories GHSA-hrxw-jjj6-2g2j и GHSA-qm7q-q8h9-jg8q. Frozen install, аудит production-зависимостей, 21 frontend-тест и production build main прошли локально. Версия приложения main остаётся 2.0.0; Windows-адаптация туда не переносилась.

Исправление времени: коммит `0c66c278ccdb773c3d681898baf42f7910a5658f`; локально **6 целевых тестов PASS**, Clippy и Rustfmt PASS. [CI Windows-ветки после исправления](https://github.com/Yozekkk/urod-launcher/actions/runs/48638553893) и [CI main после обновления DOMPurify](https://github.com/Yozekkk/urod-launcher/actions/runs/48638393164) завершились **SUCCESS**: в каждом запуске прошли verify, Windows, Debian и Arch.

Windows CI после исправления: **124 Rust PASS, 0 FAIL, 12 ignored**, 21 frontend PASS и 3 release staging PASS. NSIS установлен на runner, версия 2.0.1 проверена, нативное окно открыто и штатно закрыто; MSI metadata и контрольные суммы проверены. Это отдельный повторный прогон после тега, его результаты не прибавлены к 157 локальным PASS выпуска. Локальный полный лог: `artifacts/windows-qa/2.0.1/ci-windows-corrected.log`.
