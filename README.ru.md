# The Planet Crafter · Выделенный сервер – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [Сайт проекта](https://t8ls.github.io/pcds-enhanced/ru/) · [Последняя версия](https://github.com/t8ls/pcds-enhanced/releases/latest) · [Сообщить о проблеме](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · **Русский** · [Italiano](README.it.md) · [Türkçe](README.tr.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [Контрольные суммы](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · Обновлены библиотеки HTTP и TLS. Игровая механика и форматы сохранений не изменились.

Любой игрок может отозвать дроны на всех планетах через станцию. `!pcds drones` показывает их количество по уровням. Заявки с более высоким приоритетом могут перехватить ещё не назначенные задания. Откройте список телепортов заново, чтобы увидеть новый порядок.

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → Настройки сервера → Радиус автокрафта (×) (1–10). По умолчанию 1×. При 2× радиус автокрафтера и инкубатора T2 составляет 40 м, стартовой платформы T2 — 30 м. Круг в игре не меняется.

Создайте общий мир The Planet Crafter на Windows или Linux. Пока сервер работает, друзья могут подключаться через Steam, даже когда вас нет в игре.

**The Planet Crafter 2.210 · Сборка Steam 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

В Windows и Linux восстановленные установки на Magnetaris производят алюминий и лёд за 65 секунд, а еду за 80. Магнитный инструмент перемещает объекты при активном луче. Исправлены урон от молний и сбор плазмы. [Руководство по установкам](docs/MAGNETARIS.md)

## 13 языков · The Planet Crafter 2.210

Лаунчер поддерживает все 13 языков интерфейса игры. По умолчанию выбран английский. Язык можно сменить вверху окна без перезапуска сервера и потери несохранённых изменений.

Добавьте файлы JSON в кодировке UTF-8 в папку `Languages` и снова откройте список. Для отсутствующих строк используется английский. Журналы сервера и окна Windows сохраняют свой язык. [Руководство (EN)](packaging/windows/MUI-WORLDS.md)

### Миры → Управление мирами

Остановив сервер, можно создать контрольную точку, восстановить резервную копию или загрузить контрольную точку как отдельный мир.

> Перенос сохранений — экспериментальная функция. Проверяйте её только на копиях и храните отдельную резервную копию. При переносе мира с сервера в игру и обратно на Prime инвентари обоих игроков сохранились, но игра обнулила идентификатор хоста, и сервер назначил хостом второго игрока.

## Изменения в совместной игре

Исправлены рост водорослей на Prime, Skeo и Toxicity, отображение животных и падение новых вездеходов на поверхность. Перенос предметов учитывает фильтры машин. При соединении модулей сервер возвращает ресурсы за удалённые двери и окна. На каждой планете действуют свои правила прогресса.

## Установка

Нужна собственная копия указанной версии игры в Steam. Файлы игры и библиотеки Valve в пакет не входят. Перед обновлением сохраните мир, остановите сервер и создайте резервную копию папки данных.

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. Установите .NET Framework 4.8 и среду выполнения Visual C++ x64. Распакуйте ZIP в новую папку с правом записи и откройте `PCDS-Launcher.exe`.
2. Укажите папку игры Steam и отдельную папку данных. Загрузите настройки папки, примените их и запустите тестовый мир. Отправьте код приглашения личным сообщением и оставьте лаунчер открытым.

**Настройки сервера → Загрузить настройки папки → Применить → Обзор → Запустить**

Лаунчер поможет найти загрузчик Steamworks. Управление доступно только локально. Версия для Windows не поддерживает сторонние плагины WASM и обновления без остановки сервера.

[Руководство (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · Настройки сервера / Обзор</summary>

![Настройки сервера](https://t8ls.github.io/pcds-enhanced/launcher-ru-1.png)

![Обзор](https://t8ls.github.io/pcds-enhanced/launcher-ru-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

Требуется glibc 2.35 или новее. Распакуйте ZIP в новый каталог и выполните `bash pcds-setup.sh` от имени обычного пользователя. Установка системной службы необязательна.

[Руководство (EN)](INSTALL.md) · [Руководство (DE)](INSTALL.de.md)

## Частые вопросы

**Нужны ли моды?**

Достаточно обычного клиента Steam с той же версией игры. На Windows подключение идёт по приглашению Steam. Прямое подключение по IP не поддерживается.

**Можно ли использовать своё сохранение?**

Импортируйте копию JSON в отдельную папку данных. Не используйте папку сохранений игры для данных сервера.

**Можно ли поставить мир на паузу, когда все вышли?**

Пауза без игроков · Включите эту настройку, чтобы остановить время в мире. Сервер останется доступным для подключения.

## [Сообщить о проблеме](https://github.com/t8ls/pcds-enhanced/issues/new)

Укажите ОС, версию игры, планету и шаги для воспроизведения ошибки. Скройте коды приглашений и личные пути к файлам.

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## Лицензия

Неофициальный проект сообщества на основе работы perara и участников PCDS. Проект не связан с Miju Games и Valve.

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [Лицензия](LICENSE) · [Сторонние компоненты](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
