English | [Русский](rxn-format.ru.md)

# The `.rxn` extension format

A Rexon extension is a plain **ZIP archive** with the `.rxn` file extension. It
carries a theme, a wallpaper pack, fonts, a desktop add-on (a KWin script, a GNOME
Shell extension, a Cinnamon applet…) or a small tool, together with a
`manifest.json` that tells Rexon what is inside. Rexon installs the files into
the place the desktop reads them from and, for desktop add-ons, turns them on
with the desktop's own tools.

This page is for people who want to build their own `.rxn`. Everything here
follows the installer in `rust/rexon-core` (`ext_manager.rs`, `ext_exec.rs`) and
the type table in `rust/rexon-core/src/de_customization.rs`.

## Archive layout

```
my-extension.rxn (ZIP):
├── manifest.json     ← required
├── preview.png       ← optional, 620×348: the card picture in the catalog
├── icon.png          ← optional, 128×128: lists in Rexon
├── README.md         ← optional, shown as the description (also readme.md, README.txt, readme.txt)
├── install.sh        ← required for desktop-tool and plugin
├── uninstall.sh      ← required for desktop-tool and plugin
├── app.desktop       ← desktop-tool only: the menu entry
└── data/             ← the payload: what gets installed
```

`manifest.json` may lie in the root of the archive or in a single top-level
folder (`my-extension/manifest.json`), so both `zip -r ../x.rxn .` from inside the
folder and zipping the folder itself work.

Rexon refuses archives with paths that point outside the archive (`../…`,
absolute paths). Symbolic links are kept only if they are relative and stay
inside their own folder; any other link is dropped.

## manifest.json

```json
{
  "format_version": 3,
  "id": "my-cool-theme",
  "name": "My Cool Theme",
  "version": "1.0.0",
  "author": "Me",
  "description": "What the extension does",
  "type": "theme-gtk",
  "tags": ["dark", "modern"],
  "license": "MIT",
  "homepage": "https://github.com/me/my-theme",
  "de_support": ["any"]
}
```

| Field | Required | Meaning |
|---|---|---|
| `id` | yes | Unique identifier. It becomes the folder name of the installed copy, so it must be a non-empty string without `/` and `..`. Use lower case letters, digits and dashes. An extension with the same `id` already installed is refused: remove the old version first. |
| `name` | yes | The name shown on the card. |
| `type` | yes | What the extension is: one of the [types](#types) below. An unknown type is refused. |
| `format_version` | recommended | `3` for this format. Rexon does not check it for version 3 packages, but it is shown in the card details. `4` is the adaptive video wallpaper format (see [`wallpaper-video-adaptive`](#wallpaper-video-adaptive)). |
| `version` | no | Your version string, shown on the card (`0.0.0` if missing). |
| `author` | no | Shown on the card. |
| `description` | no | Shown on the card and in the details window. |
| `tags` | no | A list of words; the catalog search looks at them. |
| `license` | no | Shown in the details window. |
| `homepage` | no | Shown in the details window as a link. |
| `de_support` | no | A list of desktops the extension is meant for, for example `["any"]`, `["kde"]` or `["gnome", "cinnamon"]`. It is **informational only**: Rexon shows it on the card, but never refuses or skips an installation because of it. Whether a type fits the current desktop is decided by Rexon from the type itself. |
| `rexon_version` | no | A minimum (or other) Rexon version: an operator and a version, for example `">=0.1.4"`. Operators: `>=`, `>`, `==`, `<=`, `<`, `!=`. If the running Rexon does not match, the installation is refused. |
| `rexon_min_version` | no | Only **shown** in the details window (`min_rexon_version` is read too). It does not block anything; use `rexon_version` for a real check. |

Some types read extra fields: `wallpaper-pack` (`wallpaper_format`,
`wallpapers`), `font-pack` (`font_families`), `theme-bundle` (`bundle`) and the
version 4 manifest of `wallpaper-video-adaptive`. They are described with their
types below.

## Where the extension goes

On installation Rexon unpacks the archive, checks the manifest and copies the
whole package to `$XDG_CONFIG_HOME/rexon/extensions/<id>` (usually
`~/.config/rexon/extensions/<id>`). Then it installs the contents of `data/`
according to the type. If anything fails, the whole installation is rolled back.

Rexon never overwrites what it did not install: if a theme, a font or a file with
the same name is already in place and does not belong to this package, it is
skipped and the installation result says so. Removing the extension takes away
only what the package put.

Paths below start at `~` for brevity; `~/.config` and `~/.local/share` follow
`$XDG_CONFIG_HOME` and `$XDG_DATA_HOME` when they are set.

## Types

Types fall into three groups, the same as in the in-app help:

* **Appearance**: Rexon copies the files to the right place. Installing does
  not apply anything; the item appears in its section of the "Appearance" tab
  and is applied there with the "Apply" button (fonts are picked up by
  themselves).
* **Desktop customization**: Rexon puts the add-on into that desktop's own
  folder and turns it on with the desktop's own tools (`gsettings`,
  `kwriteconfig6`, `gnome-extensions`, `xfconf-query`…).
* **Extensions with code**: `desktop-tool` and `plugin` run your scripts.

A few words used in the tables:

* **one folder per theme**: every folder inside `data/` is one theme; the
  folder name is the theme name (`data/My-Theme/…` → `~/.themes/My-Theme`).
  Loose files directly in `data/` are not installed for these types.
* **theme folder with `<sub>/`**: every folder inside `data/` is a complete
  theme folder (`data/My-Theme/`) that contains the `<sub>` subfolder; it is
  copied to `~/.themes/My-Theme`.
* **KDE package**: a folder with `metadata.json` (or the older
  `metadata.desktop`). Rexon installs it with `kpackagetool6` (copying is the
  fallback); the installed folder is named after `KPlugin.Id`, not after your
  folder name.
* **uuid folder**: a folder with `metadata.json`; the installed folder is named
  exactly after its `uuid` field, as GNOME and Cinnamon require.

For desktop add-ons, `data/` may also be the add-on itself (for example the
files of a GNOME Shell extension directly in `data/`); then the object is named
after its metadata or, failing that, after the package `id`.

### Appearance

| `type` | What it is | What goes into `data/` | Where Rexon puts it |
|---|---|---|---|
| `theme-gtk` | GTK theme | one folder per theme | `~/.themes` |
| `theme-icons` | Icon theme | one folder per theme (`hicolor` and `locolor` are refused: they are shared by all programs) | `~/.local/share/icons` |
| `theme-cursors` | Cursor theme | one folder per theme | `~/.local/share/icons` |
| `theme-sounds` | Sound theme | one folder per theme | `~/.local/share/sounds` |
| `theme-kvantum` | Kvantum theme (the look of Qt apps on any desktop) | one folder per theme | `~/.config/Kvantum` |
| `theme-kde-global` | Plasma Global Theme (look-and-feel) | one folder per theme | `~/.local/share/plasma/look-and-feel` |
| `theme-kde-colors` | KDE color scheme | `.colors` files (files, not folders) | `~/.local/share/color-schemes` |
| `theme-kde-plasma` | Plasma style (panel, menus, popups) | one folder per theme | `~/.local/share/plasma/desktoptheme` |
| `theme-window-decoration` | Window decorations (Aurorae) | one folder per theme | `~/.local/share/aurorae/themes`; on GNOME, Budgie, Pantheon, Cinnamon and XFCE also copied to `~/.themes` |
| `theme-login-screen` | Login screen theme (SDDM, GDM, LightDM) | one folder per theme; a picture named `background*` or `bg*` (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`) is used as the background, otherwise the biggest picture | the system theme folder of the detected display manager, after asking for the password (folder names: ASCII letters, digits, `.`, `_`, `-`) |
| `theme-plymouth` | Boot splash (Plymouth) | one folder per theme with a `.plymouth` file; without one Rexon generates a simple theme from the first `.png`/`.svg` | the system Plymouth theme folder, after asking for the password (same folder name rule) |
| `theme-conky` | Conky widget | the widget files; the config is `conky.conf`, `.conkyrc` or `*.conkyrc` | `~/.config/conky/<id>` |
| `theme-bundle` | Several themes in one package | see [`theme-bundle`](#theme-bundle) | each part goes where its own type goes |
| `theme-plasmoid` | Plasma widget (plasmoid) | a `.plasmoid` file or a KDE package folder | `~/.local/share/plasma/plasmoids` (via `kpackagetool6`); add it to a panel by hand |
| `wallpaper-pack` | Wallpaper pack | see [`wallpaper-pack`](#wallpaper-pack) | nothing is copied: the wallpapers are applied straight from the package |
| `wallpaper-video-adaptive` | Live wallpapers: a video per screen resolution and audio per language | see [`wallpaper-video-adaptive`](#wallpaper-video-adaptive) | a link `~/.local/share/rexon/wallpapers/<id>` to the package |
| `font-pack` | Fonts | font files anywhere inside `data/`: `.ttf`, `.otf`, `.woff`, `.woff2`, `.ttc`, `.pfb`, `.pfm`, `.pfa`, `.bdf`, `.pcf`, `.pcf.gz`, `.fon`, `.fnt` | `~/.local/share/fonts/rexon-<id>`, then `fc-cache` |

### Desktop customization

| `type` | Desktop | What it is | What goes into `data/` | Where Rexon puts it | How Rexon turns it on |
|---|---|---|---|---|---|
| `theme-kde-splash` | KDE Plasma | Session splash screen (KSplash) | one look-and-feel folder per theme (with `contents/splash`) | `~/.local/share/plasma/look-and-feel` | `ksplashrc`: `[KSplash] Theme` |
| `theme-kde-lockscreen` | KDE Plasma | Lock screen | one look-and-feel folder per theme (with `contents/lockscreen`) | `~/.local/share/plasma/look-and-feel` | `kscreenlockerrc`: `[Greeter] Theme` |
| `kde-kwin-script` | KDE Plasma | KWin script | KDE package | `~/.local/share/kwin/scripts` | `kwinrc`: `[Plugins] <id>Enabled=true`, KWin reconfigure |
| `kde-kwin-effect` | KDE Plasma | KWin effect (QML or JavaScript; C++ effects cannot be shipped) | KDE package | `~/.local/share/kwin/effects` | `kwinrc`: `[Plugins] <id>Enabled=true`, KWin reconfigure |
| `kde-window-switcher` | KDE Plasma | Window switcher (Alt+Tab) | KDE package | `~/.local/share/kwin/tabbox` | `kwinrc`: `[TabBox] LayoutName` |
| `kde-wallpaper-plugin` | KDE Plasma | Plasma wallpaper plugin | KDE package | `~/.local/share/plasma/wallpapers` | not switched automatically: the user picks it in "Configure Desktop" |
| `gnome-shell-extension` | GNOME | GNOME Shell extension | uuid folder | `~/.local/share/gnome-shell/extensions/<uuid>` | `gnome-extensions enable`; on Wayland after the next login |
| `theme-gnome-shell` | GNOME | Shell theme (top bar, menus) | theme folder with `gnome-shell/` | `~/.themes` | `org.gnome.shell.extensions.user-theme name` (needs the User Themes extension) |
| `cinnamon-applet` | Cinnamon | Panel applet | uuid folder | `~/.local/share/cinnamon/applets/<uuid>` | added to `org.cinnamon enabled-applets` |
| `cinnamon-desklet` | Cinnamon | Desklet (a widget on the desktop) | uuid folder | `~/.local/share/cinnamon/desklets/<uuid>` | added to `org.cinnamon enabled-desklets` |
| `cinnamon-extension` | Cinnamon | Cinnamon extension | uuid folder | `~/.local/share/cinnamon/extensions/<uuid>` | added to `org.cinnamon enabled-extensions` |
| `theme-cinnamon` | Cinnamon | Cinnamon Shell theme | theme folder with `cinnamon/` | `~/.themes` | `org.cinnamon.theme name` |
| `nemo-action` | Cinnamon | Nemo context menu action | `.nemo_action` files | `~/.local/share/nemo/actions` | picked up by Nemo by itself |
| `theme-xfwm4` | XFCE | xfwm4 window theme | theme folder with `xfwm4/` | `~/.themes` | `xfconf-query -c xfwm4 -p /general/theme` |
| `theme-marco` | MATE | Marco window theme | theme folder with `metacity-1/` | `~/.themes` | `org.mate.Marco.general theme` |
| `caja-action` | MATE | Caja context menu action (caja-actions) | `.desktop` files | `~/.local/share/file-manager/actions` | picked up by caja-actions by itself |
| `theme-lxqt` | LXQt | LXQt theme (needs `lxqt-panel.qss`) | one folder per theme | `~/.local/share/lxqt/themes` | `lxqt.conf`: `[General] theme`, panel restart |
| `theme-openbox` | Openbox, labwc | Window frame theme (`themerc` and `.xbm` buttons) | theme folder with `openbox-3/` | `~/.themes` | `theme/name` in `openbox/rc.xml` or `labwc/rc.xml`, then reconfigure |

The exact commands, what needs a restart and the pitfalls of each desktop are
listed in [`de_customization_matrix.md`](de_customization_matrix.md), which is
generated from the same table the installer uses. It also lists what cannot be
shipped as `.rxn` at all: native panel plugins of XFCE, MATE, Budgie and LXQt
(they have to be compiled), the GDM theme, COSMIC themes and tiling compositor
configs.

### Extensions with code

| `type` | What it is | What Rexon does |
|---|---|---|
| `desktop-tool` | A utility with a menu entry | runs `install.sh`, then copies `app.desktop` to `~/.local/share/applications/rexon-<id>.desktop` |
| `plugin` | Anything else that needs a script | runs `install.sh` |

Both types must contain `install.sh` and `uninstall.sh`, otherwise the package
is refused. The scripts:

* run with `bash` as the current user (never as root), with the installed
  package folder (`~/.config/rexon/extensions/<id>`) as the working directory;
* get no input, and their output is discarded;
* are stopped after 120 seconds.

`uninstall.sh` runs when the extension is removed; the menu entry of a
`desktop-tool` is removed too. These two types have an on/off switch on their
card.

⚠️ These packages run arbitrary code on the user's machine. Install them only
from authors you trust, and as an author keep the scripts short and readable.

## Type details

### `theme-bundle`

A bundle maps types to folders inside the package with the `bundle` field:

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

Paths are relative to the package root (`gtk/My-Theme/…`, `fonts/*.ttf`). Each
part is installed by its own type's path; unknown types and a nested
`theme-bundle` are skipped. Parts are not applied: each is applied from its own
section, as after a separate installation.

### `wallpaper-pack`

Wallpaper files go into `data/`. Optional fields:

* `wallpaper_format`: the format of the pack, one of `static`, `animated`,
  `video`, `web`, `scene`, `swf`, `application` (default `static`);
* `wallpapers`: a list of wallpapers, each `{"file": "…", "name": "…",
  "format": "…"}`. `file` is relative to `data/` (a path relative to the package
  root works too); `name` and `format` are optional.

```json
"wallpaper_format": "video",
"wallpapers": [
  {"file": "sunset.mp4", "name": "Sunset"},
  {"file": "still.png", "format": "static"}
]
```

Without `wallpapers`, Rexon takes the suitable files from `data/` itself.

### `wallpaper-video-adaptive`

This type uses the version 4 manifest: `"format_version": 4` and
`"type": "wallpaper-video-adaptive"`, plus:

* `title` (required): the name; `id` and `name` are derived from it when missing
  (`v4-<title-in-lower-case>`);
* `videos` (required): a map from resolution (`720p`, `1080p`, `1440p`,
  `2160p`) to a video path inside the package;
* `fallback_video` (required): the video used when no resolution fits;
* `default_locale` (required): a two-letter ISO 639-1 code in lower case;
* `audio_tracks` (optional): a map from language code to an audio file;
* `audio_volume_default` (optional): 0–100.

Keep the media in `data/`: Rexon links the installed package into the
wallpaper folder only when `data/` exists.

### `font-pack`

`font_families` (a list of family names) is optional and only shown on the
card. The number of fonts is counted from the files.

## Packing

```sh
cd my-extension/
zip -r ../my-extension.rxn .
```

## Installing

Drag the `.rxn` file into the Rexon window, or open the "Extensions" tab and
click "＋ Install from File". The result line tells what was installed and what
was skipped. Remove an extension from its card or details window.
