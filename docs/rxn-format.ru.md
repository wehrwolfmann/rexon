[English](rxn-format.md) | Русский

# Формат расширений `.rxn`

Расширение Rexon — это обычный **ZIP-архив** с расширением `.rxn`. В нём лежит
тема, набор обоев, шрифты, дополнение для рабочего стола (скрипт KWin,
расширение GNOME Shell, апплет Cinnamon…) или небольшая программа, а рядом —
`manifest.json`, который говорит Rexon, что внутри. Rexon кладёт файлы туда,
откуда их читает рабочий стол, а дополнения для рабочего стола ещё и включает
средствами самого окружения.

Эта страница — для тех, кто хочет собрать свой `.rxn`. Всё описанное здесь
сверено с установщиком в `rust/rexon-core` (`ext_manager.rs`, `ext_exec.rs`) и
с таблицей типов в `rust/rexon-core/src/de_customization.rs`.

## Устройство архива

```
my-extension.rxn (ZIP):
├── manifest.json     ← обязательно
├── preview.png       ← по желанию, 620×348: картинка карточки в каталоге
├── icon.png          ← по желанию, 128×128: списки в Rexon
├── README.md         ← по желанию, показывается как описание (подходят и readme.md, README.txt, readme.txt)
├── install.sh        ← обязательно для desktop-tool и plugin
├── uninstall.sh      ← обязательно для desktop-tool и plugin
├── app.desktop       ← только desktop-tool: ярлык в меню
└── data/             ← содержимое: то, что устанавливается
```

`manifest.json` может лежать в корне архива или в единственной папке верхнего
уровня (`my-extension/manifest.json`), так что годится и `zip -r ../x.rxn .`
изнутри папки, и упаковка самой папки.

Архивы с путями, выводящими за пределы архива (`../…`, абсолютные пути), Rexon
не принимает. Символические ссылки сохраняются, только если они относительные
и не выходят из своей папки; остальные отбрасываются.

## manifest.json

```json
{
  "format_version": 3,
  "id": "my-cool-theme",
  "name": "Моя крутая тема",
  "version": "1.0.0",
  "author": "Я",
  "description": "Что делает расширение",
  "type": "theme-gtk",
  "tags": ["dark", "modern"],
  "license": "MIT",
  "homepage": "https://github.com/me/my-theme",
  "de_support": ["any"]
}
```

| Поле | Обязательное | Что значит |
|---|---|---|
| `id` | да | Уникальный идентификатор. Из него получается имя папки установленной копии, поэтому это непустая строка без `/` и `..`. Берите строчные латинские буквы, цифры и дефисы. Если расширение с таким `id` уже установлено, установка откажет: сначала удалите старую версию. |
| `name` | да | Название на карточке. |
| `type` | да | Что это за расширение: один из [типов](#типы) ниже. Неизвестный тип не принимается. |
| `format_version` | желательно | `3` для этого формата. У пакетов версии 3 Rexon его не проверяет, но показывает в подробностях карточки. `4` — формат адаптивных видеообоев (см. [`wallpaper-video-adaptive`](#wallpaper-video-adaptive)). |
| `version` | нет | Ваша версия, видна на карточке (без неё — `0.0.0`). |
| `author` | нет | Показывается на карточке. |
| `description` | нет | Показывается на карточке и в окне подробностей. |
| `tags` | нет | Список слов; по ним ищет поиск каталога. |
| `license` | нет | Показывается в окне подробностей. |
| `homepage` | нет | Показывается в окне подробностей ссылкой. |
| `de_support` | нет | Для каких рабочих столов расширение, например `["any"]`, `["kde"]` или `["gnome", "cinnamon"]`. Поле **только справочное**: Rexon показывает его на карточке, но никогда не отказывает в установке и ничего не пропускает из-за него. Подходит ли тип текущему рабочему столу, Rexon решает сам — по типу. |
| `rexon_version` | нет | Требование к версии Rexon: оператор и версия, например `">=0.1.4"`. Операторы: `>=`, `>`, `==`, `<=`, `<`, `!=`. Если запущенный Rexon не подходит, установка откажет. |
| `rexon_min_version` | нет | Только **показывается** в окне подробностей (читается и `min_rexon_version`). Ничего не запрещает; для настоящей проверки используйте `rexon_version`. |

Некоторые типы читают дополнительные поля: `wallpaper-pack` (`wallpaper_format`,
`wallpapers`), `font-pack` (`font_families`), `theme-bundle` (`bundle`) и
манифест версии 4 у `wallpaper-video-adaptive`. Они описаны ниже, вместе со
своими типами.

## Куда попадает расширение

При установке Rexon распаковывает архив, проверяет манифест и копирует весь
пакет в `$XDG_CONFIG_HOME/rexon/extensions/<id>` (обычно
`~/.config/rexon/extensions/<id>`). Затем ставит содержимое `data/` так, как
положено для типа. Если что-то не удалось, вся установка откатывается.

Rexon никогда не перезаписывает то, что ставил не он: если тема, шрифт или файл
с тем же именем уже на месте и принадлежит не этому пакету, они пропускаются, и
итог установки об этом говорит. Удаление расширения убирает только то, что
положил сам пакет.

Пути ниже для краткости начинаются с `~`; `~/.config` и `~/.local/share`
следуют `$XDG_CONFIG_HOME` и `$XDG_DATA_HOME`, если они заданы.

## Типы

Типы делятся на три группы — так же, как в справке программы:

* **Оформление**: Rexon сам раскладывает файлы по местам. Установка ничего не
  применяет: тема появляется в своём разделе вкладки «Оформление» и
  применяется там кнопкой «Применить» (шрифты подхватываются сами).
* **Кастомизация окружений**: Rexon кладёт дополнение в собственную папку
  этого рабочего стола и включает его средствами самого окружения
  (`gsettings`, `kwriteconfig6`, `gnome-extensions`, `xfconf-query`…).
* **Расширения с кодом**: `desktop-tool` и `plugin` запускают ваши скрипты.

Несколько слов, которые встречаются в таблицах:

* **папка на тему**: каждая папка внутри `data/` — одна тема, имя папки — имя
  темы (`data/My-Theme/…` → `~/.themes/My-Theme`). Отдельные файлы прямо в
  `data/` у этих типов не устанавливаются.
* **папка темы с `<sub>/`**: каждая папка внутри `data/` — готовая папка темы
  (`data/My-Theme/`) с подпапкой `<sub>`; она копируется в `~/.themes/My-Theme`.
* **пакет KDE**: папка с `metadata.json` (или старым `metadata.desktop`).
  Rexon ставит её через `kpackagetool6` (запасной путь — копирование);
  установленная папка называется по `KPlugin.Id`, а не по имени вашей папки.
* **папка по uuid**: папка с `metadata.json`; установленная папка называется
  ровно по её полю `uuid`, как требуют GNOME и Cinnamon.

У дополнений для рабочих столов `data/` может быть и самим дополнением
(например, файлы расширения GNOME Shell прямо в `data/`); тогда имя берётся из
его метаданных, а если их нет — из `id` пакета.

### Оформление

| `type` | Что это | Что кладётся в `data/` | Куда ставит Rexon |
|---|---|---|---|
| `theme-gtk` | Тема GTK | папка на тему | `~/.themes` |
| `theme-icons` | Набор значков | папка на тему (`hicolor` и `locolor` не принимаются: они общие для всех программ) | `~/.local/share/icons` |
| `theme-cursors` | Указатели мыши | папка на тему | `~/.local/share/icons` |
| `theme-sounds` | Звуковая тема | папка на тему | `~/.local/share/sounds` |
| `theme-kvantum` | Тема Kvantum (вид Qt-программ в любом окружении) | папка на тему | `~/.config/Kvantum` |
| `theme-kde-global` | Глобальная тема Plasma (look-and-feel) | папка на тему | `~/.local/share/plasma/look-and-feel` |
| `theme-kde-colors` | Цветовая схема KDE | файлы `.colors` (файлы, не папки) | `~/.local/share/color-schemes` |
| `theme-kde-plasma` | Стиль Plasma (панель, меню, всплывающие окна) | папка на тему | `~/.local/share/plasma/desktoptheme` |
| `theme-window-decoration` | Рамки окон (Aurorae) | папка на тему | `~/.local/share/aurorae/themes`; в GNOME, Budgie, Pantheon, Cinnamon и XFCE ещё и в `~/.themes` |
| `theme-login-screen` | Тема экрана входа (SDDM, GDM, LightDM) | папка на тему; картинка с именем `background*` или `bg*` (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`) становится фоном, иначе — самая большая картинка | системная папка тем найденного менеджера входа, после запроса пароля (имена папок: латиница, цифры, `.`, `_`, `-`) |
| `theme-plymouth` | Заставка загрузки (Plymouth) | папка на тему с файлом `.plymouth`; без него Rexon сделает простую тему из первой `.png`/`.svg` | системная папка тем Plymouth, после запроса пароля (то же правило имён) |
| `theme-conky` | Виджет Conky | файлы виджета; конфиг — `conky.conf`, `.conkyrc` или `*.conkyrc` | `~/.config/conky/<id>` |
| `theme-bundle` | Несколько тем в одном пакете | см. [`theme-bundle`](#theme-bundle) | каждая часть — туда же, куда её собственный тип |
| `theme-plasmoid` | Виджет Plasma (плазмоид) | файл `.plasmoid` или папка пакета KDE | `~/.local/share/plasma/plasmoids` (через `kpackagetool6`); на панель добавляется вручную |
| `wallpaper-pack` | Набор обоев | см. [`wallpaper-pack`](#wallpaper-pack) | ничего не копируется: обои применяются прямо из пакета |
| `wallpaper-video-adaptive` | Живые обои: видео под разрешение экрана и звук под язык | см. [`wallpaper-video-adaptive`](#wallpaper-video-adaptive) | ссылка `~/.local/share/rexon/wallpapers/<id>` на пакет |
| `font-pack` | Шрифты | файлы шрифтов где угодно внутри `data/`: `.ttf`, `.otf`, `.woff`, `.woff2`, `.ttc`, `.pfb`, `.pfm`, `.pfa`, `.bdf`, `.pcf`, `.pcf.gz`, `.fon`, `.fnt` | `~/.local/share/fonts/rexon-<id>`, затем `fc-cache` |

### Кастомизация окружений

| `type` | Окружение | Что это | Что кладётся в `data/` | Куда ставит Rexon | Чем Rexon включает |
|---|---|---|---|---|---|
| `theme-kde-splash` | KDE Plasma | Заставка входа в сеанс (KSplash) | папка look-and-feel на тему (с `contents/splash`) | `~/.local/share/plasma/look-and-feel` | `ksplashrc`: `[KSplash] Theme` |
| `theme-kde-lockscreen` | KDE Plasma | Экран блокировки | папка look-and-feel на тему (с `contents/lockscreen`) | `~/.local/share/plasma/look-and-feel` | `kscreenlockerrc`: `[Greeter] Theme` |
| `kde-kwin-script` | KDE Plasma | Скрипт KWin | пакет KDE | `~/.local/share/kwin/scripts` | `kwinrc`: `[Plugins] <id>Enabled=true`, перечитывание настроек KWin |
| `kde-kwin-effect` | KDE Plasma | Эффект KWin (QML или JavaScript; эффекты на C++ так не распространяются) | пакет KDE | `~/.local/share/kwin/effects` | `kwinrc`: `[Plugins] <id>Enabled=true`, перечитывание настроек KWin |
| `kde-window-switcher` | KDE Plasma | Переключатель окон (Alt+Tab) | пакет KDE | `~/.local/share/kwin/tabbox` | `kwinrc`: `[TabBox] LayoutName` |
| `kde-wallpaper-plugin` | KDE Plasma | Модуль обоев Plasma | пакет KDE | `~/.local/share/plasma/wallpapers` | сам не переключается: человек выбирает его в «Настроить рабочий стол» |
| `gnome-shell-extension` | GNOME | Расширение GNOME Shell | папка по uuid | `~/.local/share/gnome-shell/extensions/<uuid>` | `gnome-extensions enable`; в Wayland — после следующего входа |
| `theme-gnome-shell` | GNOME | Тема оболочки (верхняя панель, меню) | папка темы с `gnome-shell/` | `~/.themes` | `org.gnome.shell.extensions.user-theme name` (нужно расширение User Themes) |
| `cinnamon-applet` | Cinnamon | Апплет панели | папка по uuid | `~/.local/share/cinnamon/applets/<uuid>` | добавляется в `org.cinnamon enabled-applets` |
| `cinnamon-desklet` | Cinnamon | Десклет (виджет на рабочем столе) | папка по uuid | `~/.local/share/cinnamon/desklets/<uuid>` | добавляется в `org.cinnamon enabled-desklets` |
| `cinnamon-extension` | Cinnamon | Расширение Cinnamon | папка по uuid | `~/.local/share/cinnamon/extensions/<uuid>` | добавляется в `org.cinnamon enabled-extensions` |
| `theme-cinnamon` | Cinnamon | Тема оболочки Cinnamon | папка темы с `cinnamon/` | `~/.themes` | `org.cinnamon.theme name` |
| `nemo-action` | Cinnamon | Действие в контекстном меню Nemo | файлы `.nemo_action` | `~/.local/share/nemo/actions` | Nemo подхватывает сам |
| `theme-xfwm4` | XFCE | Тема окон xfwm4 | папка темы с `xfwm4/` | `~/.themes` | `xfconf-query -c xfwm4 -p /general/theme` |
| `theme-marco` | MATE | Тема окон Marco | папка темы с `metacity-1/` | `~/.themes` | `org.mate.Marco.general theme` |
| `caja-action` | MATE | Действие в контекстном меню Caja (caja-actions) | файлы `.desktop` | `~/.local/share/file-manager/actions` | caja-actions подхватывает сам |
| `theme-lxqt` | LXQt | Тема LXQt (нужен `lxqt-panel.qss`) | папка на тему | `~/.local/share/lxqt/themes` | `lxqt.conf`: `[General] theme`, перезапуск панели |
| `theme-openbox` | Openbox, labwc | Тема рамок окон (`themerc` и кнопки `.xbm`) | папка темы с `openbox-3/` | `~/.themes` | `theme/name` в `openbox/rc.xml` или `labwc/rc.xml`, затем перечитывание настроек |

Точные команды, что нужно перезапустить и подводные камни каждого окружения —
в [`de_customization_matrix.md`](de_customization_matrix.md) (по-английски); он
собирается из той же таблицы, по которой работает установщик. Там же — что
через `.rxn` не распространяется вовсе: нативные модули панелей XFCE, MATE,
Budgie и LXQt (их надо собирать), тема GDM, темы COSMIC и конфиги тайловых
композиторов.

### Расширения с кодом

| `type` | Что это | Что делает Rexon |
|---|---|---|
| `desktop-tool` | Утилита с ярлыком в меню | запускает `install.sh`, затем копирует `app.desktop` в `~/.local/share/applications/rexon-<id>.desktop` |
| `plugin` | Всё остальное, чему нужен скрипт | запускает `install.sh` |

В обоих типах обязательны `install.sh` и `uninstall.sh`, иначе пакет не
принимается. Скрипты:

* запускаются через `bash` от текущего пользователя (никогда от root), рабочая
  папка — установленный пакет (`~/.config/rexon/extensions/<id>`);
* ничего не получают на вход, их вывод отбрасывается;
* останавливаются через 120 секунд.

`uninstall.sh` запускается при удалении расширения; ярлык `desktop-tool` тоже
убирается. У этих двух типов на карточке есть переключатель «вкл./выкл.».

⚠️ Такие пакеты выполняют произвольный код на компьютере пользователя.
Ставьте их только от авторов, которым доверяете, а если вы автор — пишите
скрипты короткими и понятными.

## Подробности по типам

### `theme-bundle`

Набор сопоставляет типы с папками внутри пакета полем `bundle`:

```json
{
  "format_version": 3,
  "id": "nordic-set",
  "name": "Nordic Set",
  "type": "theme-bundle",
  "bundle": {
    "theme-gtk": "gtk",
    "theme-icons": "icons",
    "theme-cursors": "cursors",
    "font-pack": "fonts"
  }
}
```

Пути отсчитываются от корня пакета (`gtk/My-Theme/…`, `fonts/*.ttf`). Каждая
часть ставится путём своего типа; неизвестные типы и вложенный `theme-bundle`
пропускаются. Части не применяются: каждая применяется из своего раздела, как
после отдельной установки.

### `wallpaper-pack`

Файлы обоев кладутся в `data/`. Необязательные поля:

* `wallpaper_format`: формат набора, один из `static`, `animated`, `video`,
  `web`, `scene`, `swf`, `application` (по умолчанию `static`);
* `wallpapers`: список обоев, каждый — `{"file": "…", "name": "…",
  "format": "…"}`. `file` указывается относительно `data/` (путь от корня
  пакета тоже подходит); `name` и `format` — по желанию.

```json
"wallpaper_format": "video",
"wallpapers": [
  {"file": "sunset.mp4", "name": "Закат"},
  {"file": "still.png", "format": "static"}
]
```

Без `wallpapers` Rexon сам берёт подходящие файлы из `data/`.

### `wallpaper-video-adaptive`

У этого типа манифест версии 4: `"format_version": 4` и
`"type": "wallpaper-video-adaptive"`, а также:

* `title` (обязательно): название; `id` и `name`, если их нет, выводятся из него
  (`v4-<название-строчными>`);
* `videos` (обязательно): соответствие разрешения (`720p`, `1080p`, `1440p`,
  `2160p`) и пути к видео внутри пакета;
* `fallback_video` (обязательно): видео на случай, когда ни одно разрешение не
  подошло;
* `default_locale` (обязательно): двухбуквенный код ISO 639-1 строчными;
* `audio_tracks` (по желанию): соответствие кода языка и звукового файла;
* `audio_volume_default` (по желанию): 0–100.

Держите медиафайлы в `data/`: ссылку на пакет в папке обоев Rexon делает,
только если `data/` существует.

### `font-pack`

`font_families` (список названий семейств) — по желанию и только показывается
на карточке. Число шрифтов считается по файлам.

## Упаковка

```sh
cd my-extension/
zip -r ../my-extension.rxn .
```

## Установка

Перетащите файл `.rxn` в окно Rexon или откройте вкладку «Расширения» и
нажмите «＋ Установить из файла». Строка итога скажет, что установлено, а что
пропущено. Удалить расширение можно с его карточки или из окна подробностей.
