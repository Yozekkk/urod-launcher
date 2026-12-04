<p align="center"><img src=".github/readme/banner.png" alt="UrodLauncher — Minecraft-лаунчер Города Уродов" width="1200"></p>

<p align="center"><strong>Сборки, контент и скины в одном лаунчере для Города Уродов и собственных миров.</strong></p>

<p align="center"><a href="README.en.md">English</a> · <a href="docs/FIGMA_IMPLEMENTATION_MAP.md">Дизайн из Figma</a> · <a href="docs/TEST-REPORT.md">Результаты тестов</a></p>

UrodLauncher **2.0.0 Pre-Release** — актуальная версия в `main`. [Проверки и ограничения](docs/backend/PRE-RELEASE-2.md). Неизменённые исходники 1.0.0 Stable сохранены в [release-1.0.0](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0).

## Скачать

**[UrodLauncher 2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) опубликован.** [Windows EXE](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-Setup-2.0.0.exe) · [DEB](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb) · [Fedora RPM](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm) · [Arch PKG](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst) · [NixOS](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz) · [AppImage](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) · [SHA-256](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/SHA256SUMS.txt).

 Сохранённые графические кнопки ниже скачивают именно **1.0.0 Stable**: на оригинальных изображениях указан этот номер версии.

<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-Setup-1.0.0.exe"><img src=".github/readme/download-windows.png" alt="Windows — EXE" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-1.0.0-amd64.deb"><img src=".github/readme/download-debian.png" alt="Debian, Ubuntu, Linux Mint — DEB" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/UrodLauncher-1.0.0-x86_64.pkg.tar.zst"><img src=".github/readme/download-arch.png" alt="Arch, EndeavourOS, Manjaro — PKG" width="290"></a>
</p>

Кнопки скачивают установщики из [официального релиза v1.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0). Сверьте файл с [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v1.0.0/SHA256SUMS.txt). Пакеты не подписаны Authenticode; автоматическое обновление лаунчера отключено.

## Библиотека — стартовый экран

При каждом запуске открывается Библиотека. В ней можно создать сборку, выбрать Vanilla, Fabric, Forge, NeoForge или Quilt, установить Minecraft, запустить игру и остановить процесс. Поиск, сортировка, импорт и экспорт сборок доступны из этого же раздела.

<p align="center"><img src="docs/screenshots/readme/library.png" alt="Настоящее окно UrodLauncher: Библиотека с двумя тестовыми сборками" width="1000"></p>

<sub>Все старые скриншоты предыдущей версии интерфейса сохранены без изменений. Снимок 1280×720 сделан с работающего Tauri-приложения в изолированном тестовом профиле. Пустые обложки соответствуют сборкам без пользовательских иконок.</sub>

## Возможности

| Каталог | Аккаунты |
| --- | --- |
| <img src="docs/screenshots/readme/catalog.png" alt="Каталог Modrinth в UrodLauncher" width="520"> | <img src="docs/screenshots/readme/accounts.png" alt="Microsoft, Ely.by и тестовый Offline-аккаунт" width="520"> |
| Поиск модов, шейдеров, наборов ресурсов и сборок через Modrinth. Совместимость проверяется по версии Minecraft и загрузчику. | Microsoft, Ely.by и Offline. Можно хранить несколько профилей и переключаться между ними. Live-вход без разрешённых учётных данных не заявлен как проверенный. |

У выбранной сборки доступны управление установленным контентом, журнал запуска, настройки Java и памяти. Движок проверяет хеши загрузок, поддерживает отмену операций и восстановление там, где это предусмотрено архитектурой.


У каждого аккаунта есть локальная статистика: наблюдаемое время игровых процессов, количество запусков, последняя сессия и время по сборкам. Скачивания и простой лаунчера не учитываются; повторяемые checkpoints не дублируют время и не выдумывают старые сессии.

Галерея объединяет игровые скриншоты всех сборок: миниатюры, увеличенный просмотр, открытие файла/папки и сортировка новые/старые. Каталог Modrinth сохранён отдельно; установленный контент управляется внутри целевой сборки с учётом версии игры, загрузчика и зависимостей.

Блок новостей показывает реальные публикации YrodNews: новые сверху, изображения, даты, раскрытие текста, ссылки и принудительное обновление. Кэш на пять минут сохраняет последнюю ленту без интернета; изменение HTML Telegram может потребовать адаптации парсера.

## Скины

<p align="center"><img src="docs/screenshots/readme/skins.png" alt="Библиотека скинов и 3D-просмотр в работающем UrodLauncher" width="1000"></p>

Добавьте PNG 64×64 или 64×32 размером до 1 МБ, выберите Classic/Steve либо Slim/Alex, поверните 3D-модель, переименуйте скин или замените текстуру. История применения хранится на диске отдельно для каждого аккаунта.

<details>
<summary>Посмотреть историю скинов</summary>
<p align="center"><img src="docs/screenshots/figma-rc/skin-history-860.png" alt="История скинов тестового аккаунта после перезапусков" width="700"></p>
</details>

Управление скинами перенесено в выбранный профиль раздела «Аккаунты». Оно доступно только Microsoft-аккаунтам с подтверждённым backend правом на Minecraft. Для Offline и Ely.by управление недоступно. Существующая библиотека и 3D-просмотр сохранены; реальная загрузка скина и Microsoft/Ely.by-вход без разрешённого аккаунта остаются непроверенными.

## Настройки и кастомизация

| Настройки по Figma | Дополнительная кастомизация |
| --- | --- |
| <img src="docs/screenshots/readme/settings.png" alt="Глобальные настройки UrodLauncher по Figma" width="520"> | <img src="docs/screenshots/readme/customization.png" alt="Редактор кастомизации в работающем UrodLauncher" width="520"> |

Java автоматически подбирается для версии Minecraft, скачивается, проверяется, распаковывается и тестируется перед использованием; ручной выбор сохранён. На NixOS используются локальный Nix runtime и при необходимости совместимый wrapper. Глобальные настройки включают обнаружение Java, параметры памяти и окна, управление ресурсами и лимит одновременных загрузок. Отдельные сборки могут переопределять Java и размер окна. В дополнительном редакторе доступны 37 элементов кастомизации; ещё три поля старой главной страницы читаются для совместимости с сохранёнными настройками. Значения сохраняются после перезапуска. Неподдерживаемые синхронизация, команды запуска и отдельные параметры честно отключены в интерфейсе.

## Установка

Скачайте опубликованные файлы 2.0.0 по ссылкам ниже и сверьте SHA256SUMS.txt. Сохранённые выше графические кнопки с номером 1.0.0 остаются архивными загрузками.

| Платформа | Файл / формат | Команда |
| --- | --- | --- |
| Windows 10/11 x64 | [`UrodLauncher-Setup-2.0.0.exe`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-Setup-2.0.0.exe) | Запустите NSIS-установщик; Authenticode-подпись отсутствует. |
| Debian / Ubuntu / Linux Mint x64 | [`UrodLauncher-2.0.0-amd64.deb`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-amd64.deb) | `sudo apt install ./UrodLauncher-2.0.0-amd64.deb` |
| Fedora x64 | [`UrodLauncher-2.0.0-x86_64.rpm`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm) | `sudo dnf install ./UrodLauncher-2.0.0-x86_64.rpm` |
| Arch / EndeavourOS / Manjaro x64 | [`UrodLauncher-2.0.0-x86_64.pkg.tar.zst`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.pkg.tar.zst) | `sudo pacman -U ./UrodLauncher-2.0.0-x86_64.pkg.tar.zst` |
| NixOS x64 | [Nix / flake](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz) | `nix --extra-experimental-features "nix-command flakes" profile install github:Yozekkk/urod-launcher/main` |
| Совместимые Linux x64 | [`UrodLauncher-2.0.0-x86_64.AppImage`](https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.AppImage) | `chmod +x UrodLauncher-2.0.0-x86_64.AppImage`, затем `./UrodLauncher-2.0.0-x86_64.AppImage` |


<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-x86_64.rpm"><img src=".github/readme/download-fedora.png" alt="Fedora RPM — 2.0.0 Pre-Release" width="290"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/download/v2.0.0-pre-release/UrodLauncher-2.0.0-nixos.tar.gz"><img src=".github/readme/download-nixos.png" alt="NixOS — 2.0.0 Pre-Release" width="290"></a>
</p>

NixOS: запуск без установки — `nix --extra-experimental-features "nix-command flakes" run github:Yozekkk/urod-launcher/main`; после установки в профиль — `urod-launcher` или меню приложений. Можно распаковать Nix-архив, перейти в его каталог и заменить GitHub-ссылку на `.`. Flake закрепляет nixpkgs и SHA-256 реально опубликованного DEB, исправляет ELF-пути и подключает GTK/WebKit. Это упаковка проверенного release-бинарника, а не повторная компиляция Rust. Глобальную конфигурацию NixOS менять не требуется.

Проверки пакетов: тихая установка NSIS на Windows; установка DEB в Ubuntu 22.04; RPM в Fedora; Pacman в Arch; извлечение AppImage, проверка AppRun и desktop-файла. Nix-пакет собран и реально запущен с GUI и инициализацией backend на NixOS. Полное интерактивное тестирование GUI/игры на других дистрибутивах и Windows **не заявляется**. Требуется графическая среда с поддержкой WebKitGTK 4.1; остальные версии дистрибутивов отдельно не проверялись. См. [отчёт о публикации](docs/RELEASE_2.0.0_VERIFICATION.md).

Backend разделён на Tauri IPC-адаптеры, авторизацию/сессии `app-lib` и движок игры/контента/процессов `launcher-core`. Credentials хранятся в системном vault. Подробнее: [архитектура](docs/backend/ARCHITECTURE.md).

Для разработки нужны Rust, Node.js 22, pnpm и WebKitGTK 4.1 на Linux. Команды: `pnpm install --frozen-lockfile`, `pnpm app:dev`, `pnpm app:build --bundles deb,rpm,appimage`. В подготовленной NixOS-среде есть `.vscode/`, задачи и CodeLLDB F5 через `scripts/dev/`; эти скрипты требуют соседнюю локальную среду `Skills and Readme/tools`, которая не публикуется в Git. См. [DEVELOPMENT.md](docs/DEVELOPMENT.md) и [RELEASE.md](docs/RELEASE.md).

Сохранённые проверки 2.0.0: 21 frontend-тест, 64 core-теста и 41 тест приложения прошли; 7 opt-in тестов пропущены. Clippy, форматирование и release-сборка успешны. На NixOS реально проверены лаунчер/Minecraft/Fabric, скриншоты, новости и сохранение данных. Microsoft/Ely.by live-вход и Windows/macOS GUI не заявляются проверенными. Известный GTK advisory и предупреждение Vite о размере chunk сохраняются; автообновление лаунчера отключено.

## Частые вопросы

<details>
<summary>Нужна ли лицензия Minecraft для Offline-профиля?</summary>
<p>Offline-профиль подходит для одиночной игры и серверов, допускающих такой вход. Он не предоставляет лицензию Minecraft.</p>
</details>

<details>
<summary>Можно ли установить сборку сообщества?</summary>
<p>Проверенный manifest сборки «Города Уродов» пока не опубликован. Свои сборки создавать и запускать можно.</p>
</details>

<details>
<summary>Сохраняются ли аккаунты, скины и настройки?</summary>
<p>В предыдущей версии изолированный нативный тест прошёл 20 запусков с 10 Offline-аккаунтами, 15 скинами, раздельной историей и 40 сохранёнными значениями настроек. Live-сценарии Microsoft и Ely.by остаются в списке ограничений. Подробности: <a href="docs/TEST-REPORT.md">отчёт о тестировании</a>.</p>
</details>

## Документация и лицензия

[Карта переноса Figma](docs/FIGMA_IMPLEMENTATION_MAP.md) · [Дизайн-система](docs/DESIGN_SYSTEM.md) · [Тестирование](docs/TESTING.md) · [Аудит безопасности](docs/SECURITY_REVIEW.md) · [Происхождение графики](docs/GRAPHICS_AUDIT.md)

UrodLauncher основан на [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) с модифицированными компонентами [Modrinth App](https://github.com/modrinth/code). Код распространяется по [GPL-3.0-only](LICENSE); обязательные сведения об авторах и лицензиях сохранены в [NOTICE.md](NOTICE.md) и [COPYING.md](COPYING.md). Проект не связан с Mojang или Microsoft.
