<p align="center"><img src="apps/app/icons/128x128.png" alt="Логотип UrodLauncher" width="80"></p>
<p align="center"><img src=".github/readme/banner.png" alt="UrodLauncher — Minecraft-лаунчер Города Уродов" width="1200"></p>
<p align="center"><strong>Ваши сборки Minecraft, моды и игровые миры в одном приложении.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.5-pre-release"><img src="https://img.shields.io/badge/Windows-2.2.5_Pre--Release-c12926" alt="Windows 2.2.5 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/actions/workflows/check.yml?query=branch%3Awindows%2F2.2.5-pre-release"><img src="https://github.com/Yozekkk/urod-launcher/actions/workflows/check.yml/badge.svg?branch=windows%2F2.2.5-pre-release" alt="Проверки CI"></a>
</p>
<p align="center"><a href="README.en.md">English</a> · <a href="docs/README.md">Документация</a> · <a href="docs/RELEASE_NOTES_2.2.5.md">Что нового</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Сообщить об ошибке</a></p>

UrodLauncher — открытый Minecraft-лаунчер на Rust, Tauri 2 и Vue 3. Создавайте собственные сборки, выбирайте версию игры и загрузчик, устанавливайте совместимые моды из Modrinth и управляйте игрой из библиотеки. **2.2.5 — предварительный выпуск для Windows** с отдельной Debug Console, Fixer и CLI.

## Скачать для Windows

Для Windows 10/11 **x64** рекомендуем **[UrodLauncher-Setup-2.2.5.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/UrodLauncher-Setup-2.2.5.exe)**.

| Вариант                                                                                                                | Назначение                                                        |
| ---------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| [NSIS EXE](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/UrodLauncher-Setup-2.2.5.exe) | Обычная установка для текущего пользователя, ярлык в меню «Пуск». |
| [MSI x64](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/UrodLauncher-2.2.5-x64.msi)    | Установка для всех пользователей; нужны права администратора.     |
| [Standalone EXE](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/UrodLauncher-2.2.5.exe) | Портативный GUI; для CLI используйте ZIP. |
| [Standalone ZIP](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/UrodLauncher-2.2.5-standalone.zip) | Портативный GUI и CLI с лицензиями. |
| [Все файлы выпуска](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.5-pre-release)                          | Дополнительные артефакты и исходники соответствующего тега.       |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v2.2.5-pre-release/SHA256SUMS.txt)         | Контрольные суммы опубликованных файлов.                          |

Закройте лаунчер, запустите EXE-установщик и откройте **UrodLauncher** из меню «Пуск». Новый PowerShell/CMD после установки поддерживает `urodlauncher`, `urodlauncher fixer`, `urodlauncher logs` и `urodlauncher --version`. Установщик использует WebView2; для игры также нужна подходящая Java, которую можно выбрать в настройках. Обновление не требует удаления игровых сборок или аккаунтов. Пакеты не подписаны Authenticode; автоматическое обновление самого лаунчера пока отключено.

## Скачать для Linux

**Linux остаётся на [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release).** Linux-пакеты 2.2.5 не публикуются и не заявлены готовыми.

| Система                      | Загрузка                                                                                                                     | Установка                                                         |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| Debian, Ubuntu, Mint         | [DEB](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb)            | `sudo apt install ./UrodLauncher-2.0.0-amd64.deb`                 |
| Fedora                       | [RPM](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm)           | `sudo dnf install ./UrodLauncher-2.0.0-x86_64.rpm`                |
| Arch, EndeavourOS, Manjaro   | [PKG](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst)   | `sudo pacman -U ./UrodLauncher-2.0.0-x86_64.pkg.tar.zst`          |
| NixOS                        | [Архив Nix](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz)   | [Проверка и инструкция 2.0.0](docs/RELEASE_2.0.0_VERIFICATION.md) |
| Другие совместимые Linux x64 | [AppImage](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) | Разрешите выполнение файла и запустите его.                       |

[Контрольные суммы Linux 2.0.0](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/SHA256SUMS.txt).

## Что умеет лаунчер

- **Библиотека:** собственные сборки Vanilla, Fabric, Forge, NeoForge и Quilt; установка, запуск и остановка игры.
- **Modrinth:** поиск контента, подбор по версии игры и загрузчику, установка модов и обязательных зависимостей.
- **Галерея и новости:** скриншоты из сборок, лента YrodNews, открытие публикаций и обновление новостей.
- **Настройки:** Java, память и параметры сборок; сохранение после перезапуска.
- **Аккаунты и статистика:** несколько профилей, локальное время игровых процессов и история запусков. Live-вход Microsoft/Ely.by требует отдельной проверки владельцем аккаунта.

### Настоящий интерфейс Windows 2.2.5

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/windows-2.2.5/readme/library.png"><img src="docs/screenshots/windows-2.2.5/readme/library.png" alt="Библиотека сборок UrodLauncher 2.2.5" width="520"></a><br>**Библиотека сборок** | <a href="docs/screenshots/windows-2.2.5/readme/catalog.png"><img src="docs/screenshots/windows-2.2.5/readme/catalog.png" alt="Каталог модов UrodLauncher 2.2.5" width="520"></a><br>**Каталог модов** |
| <a href="docs/screenshots/windows-2.2.5/readme/gallery.png"><img src="docs/screenshots/windows-2.2.5/readme/gallery.png" alt="Галерея снимков Minecraft в UrodLauncher 2.2.5" width="520"></a><br>**Галерея снимков Minecraft** | <a href="docs/screenshots/windows-2.2.5/readme/debug-console.png"><img src="docs/screenshots/windows-2.2.5/readme/debug-console.png" alt="Отдельное окно Debug Console UrodLauncher 2.2.5" width="520"></a><br>**Отдельная Debug Console** |
| <a href="docs/screenshots/windows-2.2.5/readme/fixer.png"><img src="docs/screenshots/windows-2.2.5/readme/fixer.png" alt="Fixer в PowerShell UrodLauncher 2.2.5" width="520"></a><br>**Fixer в PowerShell** | <a href="docs/screenshots/windows-2.2.5/readme/minecraft-log.png"><img src="docs/screenshots/windows-2.2.5/readme/minecraft-log.png" alt="Игровой журнал при запущенном Minecraft в UrodLauncher 2.2.5" width="520"></a><br>**Игровой журнал при запуске Minecraft** |

### Настоящий интерфейс Windows 2.0.1

<p align="center"><img src="docs/screenshots/windows-2.0.1/catalog.png" alt="Каталог Modrinth в установленном Windows-приложении 2.0.1" width="1000"></p>

| Библиотека                                                                                                        | Галерея                                                                                                        |
| ----------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/windows-2.0.1/library.png" alt="Библиотека установленного лаунчера 2.0.1" width="520"> | <img src="docs/screenshots/windows-2.0.1/gallery.png" alt="Галерея установленного лаунчера 2.0.1" width="520"> |

Снимки сделаны с настоящего нативного окна. Публикуется только область приложения без данных аккаунта и личных сборок. [Проверки Windows](docs/WINDOWS-QA-REPORT.md) отделяют результаты адаптации 2.0.0 от регрессии 2.0.1.

<details>
<summary>Другие экраны и история интерфейса</summary>

Эти сохранённые снимки сделаны ранее в изолированном тестовом профиле; они показывают развитие интерфейса и не являются новыми проверками Windows 2.0.1.

| Библиотека                                                                                                | Каталог                                                                                                 |
| --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/library.png" alt="Исторический нативный снимок библиотеки" width="520"> | <img src="docs/screenshots/readme/catalog.png" alt="Исторический нативный снимок каталога" width="520"> |

| Аккаунты                                                                                                     | Настройки                                                                                            |
| ------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/accounts.png" alt="Тестовые аккаунты в предыдущем интерфейсе" width="520"> | <img src="docs/screenshots/readme/settings.png" alt="Настройки в предыдущем интерфейсе" width="520"> |

| Скины                                                                                     | Кастомизация                                                                                            |
| ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| <img src="docs/screenshots/readme/skins.png" alt="Исторический экран скинов" width="520"> | <img src="docs/screenshots/readme/customization.png" alt="Исторический экран кастомизации" width="520"> |

</details>

## Ограничения предварительного выпуска

MSI собран и проверен по метаданным; полная установка с повышением прав в локальной QA-сессии не проверена. Microsoft OAuth, обновление токенов, лицензия Minecraft, Ely.by и применение лицензированных скинов не заявлены как проверенные. Offline-профиль не предоставляет лицензию Minecraft. Официальные сборки сообщества недоступны до публикации настоящих manifests. Автообновление и подпись пакетов отключены до появления ключей проекта. Итоги текущей проверки указаны в [заметках 2.2.5](docs/RELEASE_NOTES_2.2.5.md).

## История

| Выпуск                                                                                        | Этап                                                                                                 |
| --------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| [1.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0)                         | Первый сохранённый Stable; [исходники](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0). |
| [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) | Разделение backend, развитие библиотеки, контента и игровых процессов; опубликованные Linux-пакеты.  |
| [2.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release) | Windows Native Edition: MSVC, NSIS/MSI, окно с учётом DPI, запуск Java без лишней консоли.           |
| [2.2.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.0-pre-release) | Сборки Vanilla/Fabric/Forge/NeoForge/Quilt и улучшения запуска Minecraft. |
| [2.2.5 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.5-pre-release) | Отдельная Debug Console, Fixer, CLI и исправление PATH. |

[Все выпуски](https://github.com/Yozekkk/urod-launcher/releases) · [CHANGELOG](CHANGELOG.md). Исторические ветки `release-1.0.0` и `release/1.0.0-figma-stable` сохранены.

## Для разработчиков

Нужны Rust 1.95 MSVC и Visual Studio C++ Build Tools на Windows, Node.js 22+ и pnpm **10.30.3**. Начните с `pnpm install --frozen-lockfile`, затем `pnpm app:dev`. [Сборка Windows](docs/WINDOWS-BUILD.md) · [Архитектура](docs/backend/ARCHITECTURE.md) · [Процесс выпуска](docs/RELEASE.md) · [Figma](docs/FIGMA_IMPLEMENTATION_MAP.md) · [Происхождение графики](docs/GRAPHICS_AUDIT.md).

UrodLauncher основан на [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) и модифицированных компонентах [Modrinth App](https://github.com/modrinth/code). Лицензия — [GPL-3.0-only](LICENSE); авторство и обязательные уведомления сохранены в [NOTICE.md](NOTICE.md) и [COPYING.md](COPYING.md). Проект не связан с Mojang или Microsoft.
