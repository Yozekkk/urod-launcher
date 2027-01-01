<p align="center"><img src="apps/app/icons/128x128.png" alt="Логотип UrodLauncher" width="88"></p>
<p align="center"><img src=".github/readme/banner.png" alt="UrodLauncher — Minecraft-лаунчер Города Уродов" width="1200"></p>
<p align="center"><strong>Сборки Minecraft, моды, миры и скриншоты в одном приложении.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release"><img src="https://img.shields.io/badge/Windows-3.0.1_Pre--Release-c12926" alt="Windows 3.0.1 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.shields.io/badge/YouTube-промо_2.9.9-c12926?logo=youtube&logoColor=white" alt="Проморолик 2.9.9 на YouTube"></a>
</p>
<p align="center"><a href="README.en.md">English</a> · <a href="docs/RELEASE_NOTES_3.0.1.md">Что нового в 3.0.1</a> · <a href="docs/README.md">Документация</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Сообщить об ошибке</a></p>

UrodLauncher — открытый Minecraft-лаунчер Города Уродов на Rust, Tauri 2 и Vue 3. Он создаёт и запускает сборки Vanilla, Fabric, Forge, NeoForge и Quilt, устанавливает моды, модпаки, наборы ресурсов и шейдеры из Modrinth, хранит игровые скриншоты в галерее со встроенным редактором и показывает журнал игры прямо в окне.

<p align="center"><a href="docs/screenshots/2.9.9/library.png"><img src="docs/screenshots/2.9.9/library.png" alt="Библиотека сборок UrodLauncher 2.9.9" width="1000"></a></p>

## Скачать 3.0.1

**[Скачать установщик для Windows 10 и 11 x64](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-Setup-3.0.1.exe)**

| Файл | Назначение |
| --- | --- |
| [UrodLauncher-Setup-3.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-Setup-3.0.1.exe) | **Рекомендуем.** Установщик для текущего пользователя, ярлык в меню «Пуск» и команда `urodlauncher`. |
| [UrodLauncher-3.0.1-x64.msi](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1-x64.msi) | Установка для всех пользователей, нужны права администратора. |
| [UrodLauncher-3.0.1.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1.exe) | Лаунчер одним файлом, без установки. |
| [UrodLauncher-3.0.1-standalone.zip](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/UrodLauncher-3.0.1-standalone.zip) | Лаунчер и команда `urodlauncher` без установки, вместе с лицензиями. |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v3.0.1-pre-release/SHA256SUMS.txt) | Контрольные суммы файлов. |

3.0.1 — предварительная версия. Установщики не подписаны, поэтому Windows может предупредить о неизвестном издателе; сверить файл можно по `SHA256SUMS.txt`.

[Страница выпуска 3.0.1](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release) · [Все выпуски](https://github.com/Yozekkk/urod-launcher/releases) · [Linux: выпуск 2.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release)

### Установка

1. Закройте запущенный лаунчер.
2. Запустите `UrodLauncher-Setup-3.0.1.exe`.
3. Откройте **UrodLauncher** из меню «Пуск».

### Системные требования

- Windows 10 или 11 x64. WebView2 обычно уже есть в системе.
- Java для игры: лаунчер находит установленные версии и позволяет выбрать путь в настройках.
- Linux: DEB, RPM, Arch, Nix и AppImage есть только для версии 2.0.0.

## Что нового в 3.0.1

- **Новый каталог.** Колонка фильтров, поиск по мере ввода, страницы и установка в выбранную сборку одним нажатием.
- **Миры и серверы.** Копии миров, список серверов с числом игроков и запуск сразу в мир или на сервер.
- **Свои файлы.** Моды, наборы ресурсов и шейдеры добавляются с диска или перетаскиванием в окно.
- **Порядок в библиотеке.** Избранное, группы, заметки, мелкая сетка и смена версии готовой сборки.
- **Журнал с подсказками.** Поиск, фильтры и объяснение частых причин вылета.
- **Оформление.** Четыре новых варианта, свои сохранённые оформления и поиск по параметрам.
- **Быстрый поиск.** `Ctrl+K` находит сборку, раздел или действие.

Полный список — в [заметках к версии](docs/RELEASE_NOTES_3.0.1.md) и [CHANGELOG](CHANGELOG.md).

## Как это выглядит

Снимки сделаны в версии 2.9.9 на Windows. Новогодней темы и режимов производительности на них ещё нет.

### Раздел контента

<p align="center"><a href="docs/screenshots/2.9.9/content.png"><img src="docs/screenshots/2.9.9/content.png" alt="Каталог модов Modrinth в разделе контента UrodLauncher 2.9.9" width="1000"></a></p>

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/project.png"><img src="docs/screenshots/2.9.9/project.png" alt="Страница проекта Sodium с совместимостью и версиями" width="490"></a><br>**Страница проекта: совместимость и версии** | <a href="docs/screenshots/2.9.9/instance.png"><img src="docs/screenshots/2.9.9/instance.png" alt="Контент сборки и журнал Minecraft" width="490"></a><br>**Контент сборки и журнал игры** |

### Галерея и редактор скриншотов

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/gallery.png"><img src="docs/screenshots/2.9.9/gallery.png" alt="Галерея скриншотов UrodLauncher 2.9.9" width="490"></a><br>**Галерея с фильтром по сборке** | <a href="docs/screenshots/2.9.9/editor.png"><img src="docs/screenshots/2.9.9/editor.png" alt="Редактор скриншотов с кистью, фигурами и палитрой" width="490"></a><br>**Редактор: кисть, фигуры и палитра** |

### Аккаунты и настройки

|  |  |
| :---: | :---: |
| <a href="docs/screenshots/2.9.9/accounts.png"><img src="docs/screenshots/2.9.9/accounts.png" alt="Аккаунты Microsoft, Ely.by и офлайн" width="490"></a><br>**Аккаунты Microsoft, Ely.by и офлайн** | <a href="docs/screenshots/2.9.9/settings.png"><img src="docs/screenshots/2.9.9/settings.png" alt="Настройки окна игры и памяти" width="490"></a><br>**Настройки окна и памяти** |

## Возможности

- **Сборки.** Vanilla, Fabric, Forge, NeoForge и Quilt; установка, запуск, остановка, переименование, копирование, удаление и импорт `.mrpack`.
- **Modrinth.** Поиск модов, модпаков, наборов ресурсов и шейдеров с подбором под версию игры и загрузчик, установка с обязательными зависимостями.
- **Java и память.** Поиск установленных Java, выбор пути, лимит памяти с учётом объёма ОЗУ, размер окна и полноэкранный режим для каждой сборки.
- **Аккаунты.** Microsoft, Ely.by и офлайн-профили, статистика игрового времени и история запусков.
- **Новости.** Лента Telegram-канала Города Уродов рядом с библиотекой, доступная и без Telegram.
- **Оформление.** Темы, цвета, шрифт и масштаб, готовые варианты вплоть до новогоднего и три режима производительности.
- **Галерея и редактор.** Скриншоты с фильтром по сборке; кисть, размытие, фигуры, палитра, отмена и экспорт до Full HD без изменения оригинала.
- **Скины.** 3D-модель с плащами и сохранённая библиотека скинов.
- **Диагностика.** Отдельное окно Debug Console, `urodlauncher fixer` с JSON-отчётом и `urodlauncher logs` в терминале. Токены и личные пути в отчёты не попадают.

## Ограничения

- Вход Microsoft проверен на настоящем аккаунте в локальной сборке с этим исправлением. Лицензионный запуск и смена скина на серверах Minecraft отдельно не проверялись.
- Установка NSIS и MSI версии 3.0.1 не проверялась. У MSI проверены метаданные и версия.
- Пакеты не подписаны Authenticode; автообновление лаунчера выключено до появления ключей проекта.
- Пакеты 3.0.1 для Linux не публикуются.

## Сборка из исходников

Нужны Rust 1.95 MSVC и Visual Studio C++ Build Tools на Windows, Node.js 22+ и pnpm 10.30.3. Установите зависимости командой `pnpm install --frozen-lockfile` и запустите `pnpm app:dev`. Установщики собирает `pnpm app:build`.

[Сборка Windows](docs/WINDOWS-BUILD.md) · [Архитектура](docs/backend/ARCHITECTURE.md) · [Тестирование](docs/TESTING.md) · [Диагностика](docs/DIAGNOSTICS.md) · [Дизайн-система](docs/DESIGN_SYSTEM.md) · [Процесс выпуска](docs/RELEASE.md)

## История выпусков

| Выпуск | Главное |
| --- | --- |
| [3.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.1-pre-release) | Новый каталог, миры и серверы, свои файлы, быстрый поиск и персонализация. |
| [3.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v3.0.0-pre-release) | Новогодняя тема, снеговик, режимы производительности, исправленный вход Microsoft. |
| [2.9.9 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release) | Новый интерфейс, раздел контента, галерея и редактор скриншотов. |
| [2.2.5 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.5-pre-release) | Debug Console, Fixer, CLI и исправление PATH. |
| [2.2.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.2.0-pre-release) | Сборки Vanilla, Fabric, Forge, NeoForge и Quilt, улучшения запуска. |
| [2.0.1 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.1-pre-release) | Windows Native Edition: MSVC, NSIS и MSI. |
| [2.0.0 Pre-Release](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) | Новый backend и Linux-пакеты. |
| [1.0.0](https://github.com/Yozekkk/urod-launcher/releases/tag/v1.0.0) | Первый Stable; [исходники](https://github.com/Yozekkk/urod-launcher/tree/release-1.0.0). |

## Официальный проморолик

<p align="center"><strong>UrodLauncher 2.9.9 Pre-Release — Official Promo</strong></p>
<p align="center"><a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.youtube.com/vi/nso4jCQ3geQ/maxresdefault.jpg" alt="Смотреть проморолик UrodLauncher 2.9.9 Pre-Release на YouTube" width="860"></a></p>
<p align="center"><a href="https://youtu.be/nso4jCQ3geQ">Смотреть на YouTube</a></p>

## Лицензия

UrodLauncher основан на [NCreate Launcher](https://github.com/Yozekkk/ncreate-launcher) и модифицированных компонентах [Modrinth App](https://github.com/modrinth/code). Лицензия — [GPL-3.0-only](LICENSE); авторство и обязательные уведомления сохранены в [NOTICE.md](NOTICE.md) и [COPYING.md](COPYING.md). Проект не связан с Mojang и Microsoft.
