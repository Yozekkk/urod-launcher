<p align="center"><img src="apps/app/icons/128x128.png" alt="Логотип UrodLauncher" width="88"></p>
<p align="center"><img src=".github/readme/banner.png" alt="UrodLauncher — Minecraft-лаунчер Города Уродов" width="1200"></p>
<p align="center"><strong>Сборки Minecraft, моды, миры и скриншоты в одном приложении.</strong></p>
<p align="center">
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release"><img src="https://img.shields.io/badge/Windows-2.9.9_Pre--Release-c12926" alt="Windows 2.9.9 Pre-Release"></a>
  <a href="https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release"><img src="https://img.shields.io/badge/Linux-2.0.0_Pre--Release-333333" alt="Linux 2.0.0 Pre-Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-c12926" alt="GPL-3.0-only"></a>
  <a href="https://youtu.be/nso4jCQ3geQ"><img src="https://img.shields.io/badge/YouTube-промо_2.9.9-c12926?logo=youtube&logoColor=white" alt="Проморолик 2.9.9 на YouTube"></a>
</p>
<p align="center"><a href="README.en.md">English</a> · <a href="docs/RELEASE_NOTES_3.0.0.md">Что нового в 3.0.0</a> · <a href="docs/README.md">Документация</a> · <a href="https://github.com/Yozekkk/urod-launcher/issues">Сообщить об ошибке</a></p>

UrodLauncher — открытый Minecraft-лаунчер Города Уродов на Rust, Tauri 2 и Vue 3. Он создаёт и запускает сборки Vanilla, Fabric, Forge, NeoForge и Quilt, устанавливает моды, модпаки, наборы ресурсов и шейдеры из Modrinth, хранит игровые скриншоты в галерее со встроенным редактором и показывает журнал игры прямо в окне.

<p align="center"><a href="docs/screenshots/2.9.9/library.png"><img src="docs/screenshots/2.9.9/library.png" alt="Библиотека сборок UrodLauncher 2.9.9" width="1000"></a></p>

## UrodLauncher 3.0.0

Новая версия в этой ветке: новогодняя тема, режимы производительности, исправленный вход Microsoft и новости без Telegram. Полный список — в [заметках к версии](docs/RELEASE_NOTES_3.0.0.md) и [CHANGELOG](CHANGELOG.md).

- **Новогодняя тема.** Зимние цвета, падающий снег и Дед Мороз на санях раз в 2–3 минуты. Включается в списке кастомизации рядом с «Город», «Минимализм» и «Светлая».
- **Снежки и снеговик.** Снежок можно скатать мышью, бросить или разбить. Снежки склеиваются, а три друг на друге становятся снеговиком.
- **Режимы производительности.** «Минимальная» отключает эффекты, «Стандартная» оставляет обычные переходы, «Высокая» добавляет пружинные анимации.
- **Вход Microsoft.** Исправлена ошибка сохранения входа в Windows, сообщения об ошибках называют причину.
- **Новости без Telegram.** Лента загружается с сервера `gorodurodov.ru`, страница канала в Telegram осталась запасным вариантом.
- **Меньше памяти.** Свёрнутое окно не рисует страницу, превью галереи занимают меньше места.
- **Кастомизация.** Готовое оформление показано списком с описаниями и отметкой выбранного варианта.

### Файлы 3.0.0 для Windows

| Файл | Назначение |
| --- | --- |
| `UrodLauncher-Setup-3.0.0.exe` | Установщик NSIS для текущего пользователя, ярлык в меню «Пуск» и команда `urodlauncher`. |
| `UrodLauncher-3.0.0-x64.msi` | Установщик MSI для всех пользователей, нужны права администратора. |
| `UrodLauncher-3.0.0.exe` | Отдельный лаунчер без установки. |

Эти файлы создаёт [сборка Windows](docs/WINDOWS-BUILD.md) из этой ветки. Готовые файлы для скачивания ниже относятся к выпуску 2.9.9.

## UrodLauncher 2.9.9 Pre-Release

Предыдущая версия и самое большое обновление интерфейса: новый интерфейс целиком, переработанный раздел контента и галерея с редактором скриншотов. Подробности — в [заметках к выпуску](docs/RELEASE_NOTES_2.9.9.md) и [CHANGELOG](CHANGELOG.md).

- **Новый интерфейс.** Безрамочное окно со своими кнопками, история переходов, переключатель аккаунтов и боковая панель со сборками, их иконками и состоянием запуска.
- **Раздел контента.** Вкладки «Моды», «Модпаки», «Наборы ресурсов» и «Шейдеры», поиск с фильтрами по сборке, версии, загрузчику и категории, страница проекта с совместимостью и списком версий.
- **Страница сборки.** Контент, файлы и миры одиночной игры в одном месте; включение и отключение модов, добавление файлов, живой журнал Minecraft рядом с кнопкой «Играть».
- **Галерея скриншотов.** Фильтр по сборке, сортировка, просмотр в полный размер, переход к файлу в папке.
- **Редактор скриншотов.** Кисть, ластик, размытие, стрелки, линии, прямоугольники, эллипсы и треугольники с заливкой, палитра с цветовым кругом, HEX и недавними цветами, отмена и повтор, масштаб.
- **Экспорт в Full HD.** Сохранённая копия, замена, экспорт и копирование в буфер ограничены 1920×1080 без обрезки и растяжения; исходный файл не меняется, пока вы сами не нажмёте «Заменить».
- **Анимации и микровзаимодействия.** Плавные переходы между разделами, всплывающие меню, подсказки, уведомления и диалоги.
- **Скины.** Анимированная 3D-модель с плащами, определение моделей Steve и Alex, сохранённая библиотека скинов.
- **Исправления и оптимизации.** Настройки оформления снова применяются на всех экранах, иконки проектов Modrinth запрашиваются одним пакетом, кнопки без реализации убраны вместо показа в выключенном виде, описание модов больше не показывает служебные HTML-комментарии авторов.

## Скачать 2.9.9

Для Windows 10 и 11 x64 рекомендуем **[UrodLauncher-Setup-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-Setup-2.9.9.exe)**.

| Файл | Назначение |
| --- | --- |
| [UrodLauncher-Setup-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-Setup-2.9.9.exe) | Установщик NSIS для текущего пользователя, ярлык в меню «Пуск» и команда `urodlauncher`. |
| [UrodLauncher-2.9.9-x64.msi](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9-x64.msi) | Установка для всех пользователей, нужны права администратора. |
| [UrodLauncher-2.9.9.exe](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9.exe) | Портативный запуск без установки. |
| [UrodLauncher-2.9.9-standalone.zip](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/UrodLauncher-2.9.9-standalone.zip) | Портативные GUI и CLI вместе с лицензиями. |
| [SHA256SUMS.txt](https://github.com/Yozekkk/urod-launcher/releases/download/v2.9.9-pre-release/SHA256SUMS.txt) | Контрольные суммы всех файлов выпуска. |

[Страница выпуска 2.9.9](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.9.9-pre-release) · [Все выпуски](https://github.com/Yozekkk/urod-launcher/releases)

### Поддерживаемые системы

| Система | Версия | Пакеты |
| --- | --- | --- |
| Windows 10 / 11 x64 | **2.9.9 Pre-Release** | NSIS, MSI, портативный EXE и ZIP |
| Debian, Ubuntu, Mint · Fedora · Arch · NixOS · AppImage | 2.0.0 Pre-Release | [DEB, RPM, PKG, Nix, AppImage](https://github.com/Yozekkk/urod-launcher/releases/tag/v2.0.0-pre-release) |

Linux-пакеты 2.9.9 пока не собраны и не проверены, поэтому для Linux остаётся выпуск 2.0.0.

### Установка на Windows

1. Закройте запущенный лаунчер.
2. Скачайте `UrodLauncher-Setup-2.9.9.exe` и запустите его. Windows может предупредить о неизвестном издателе: пакеты пока не подписаны Authenticode, сверить файл можно по `SHA256SUMS.txt`.
3. Откройте **UrodLauncher** из меню «Пуск». В новом окне PowerShell или CMD доступны `urodlauncher --version`, `urodlauncher fixer` и `urodlauncher logs`.

Обновление с 2.2.x ставится поверх и сохраняет сборки, миры, аккаунты и настройки. Для игры нужна Java: лаунчер находит установленные версии и позволяет выбрать путь в настройках. WebView2 уже есть в Windows 10 и 11. Автообновление самого лаунчера пока выключено.

## Как это выглядит

Все снимки сделаны в установленной версии 2.9.9 на Windows.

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
- **Диагностика.** Отдельное окно Debug Console, `urodlauncher fixer` с JSON-отчётом и `urodlauncher logs` в терминале. Токены и личные пути в отчёты не попадают.

## Ограничения

- Вход Microsoft проверен на настоящем аккаунте в локальной сборке с этим исправлением. Лицензионный запуск и смена скина на серверах Minecraft отдельно не проверялись.
- Установка NSIS и MSI версии 3.0.0 не проверялась. У MSI 2.9.9 проверены метаданные и версия.
- Пакеты не подписаны Authenticode; автообновление лаунчера выключено до появления ключей проекта.
- Linux-сборки 2.9.9 не публикуются, пакеты 3.0.0 для Linux не проверялись.

## Для разработчиков

Нужны Rust 1.95 MSVC и Visual Studio C++ Build Tools на Windows, Node.js 22+ и pnpm 10.30.3. Установите зависимости командой `pnpm install --frozen-lockfile` и запустите `pnpm app:dev`. Установщики собирает `pnpm app:build`.

[Сборка Windows](docs/WINDOWS-BUILD.md) · [Архитектура](docs/backend/ARCHITECTURE.md) · [Тестирование](docs/TESTING.md) · [Диагностика](docs/DIAGNOSTICS.md) · [Дизайн-система](docs/DESIGN_SYSTEM.md) · [Процесс выпуска](docs/RELEASE.md)

## История выпусков

| Выпуск | Главное |
| --- | --- |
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
