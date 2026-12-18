English | [Русский](README.ru.md) | [Deutsch](README.de.md) | [简体中文](README.zh-CN.md) | [Français](README.fr.md) | [Español](README.es.md) | [Українська](README.uk.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md)

[![Release](https://img.shields.io/github/v/release/wehrwolfmann/rexon)](https://github.com/wehrwolfmann/rexon/releases/latest) [![CI](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml/badge.svg)](https://github.com/wehrwolfmann/rexon/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/wehrwolfmann/rexon)](LICENSE)

# Rexon

![Rexon: a live Wallpaper Engine wallpaper applied to the whole desktop](.github/screenshots/live-wallpaper.gif)

[![Download](https://img.shields.io/badge/Download-Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora%20%C2%B7%20openSUSE%20%C2%B7%20Arch%20%C2%B7%20AppImage-2EA043?style=for-the-badge)](#installing)

Rexon is a free desktop environment manager for Linux. In one window it installs,
switches and removes desktop environments, and applies themes, extensions and live
wallpapers to them — including Wallpaper Engine wallpapers from your Steam library.
It is also designed for SteamOS (Steam Deck), where the system is read-only.

It is meant for people who want to try another desktop — KDE Plasma, GNOME,
Cinnamon, Hyprland and others — or change how their current one looks, without
learning each desktop's package names, config files and theme folders first.

Rexon is written in Rust with a Qt 6 / QML interface (via [cxx-qt](https://github.com/KDAB/cxx-qt)).
It is early software: the version number is still 0.x, and the main development
and test platform is Arch Linux / CachyOS.

⭐ If Rexon is useful to you, star it on GitHub — that helps others find it, and tells me the work is needed.

![Rexon: a MATE global theme applied — the whole desktop changes its look](.github/screenshots/global-theme.gif)

<details>
<summary>▶ The Desktops tab in motion</summary>
<img src=".github/screenshots/desktops.gif" alt="The Desktops tab in motion" loading="lazy">
</details>

<details>
<summary>▶ The Steam tab in motion</summary>
<img src=".github/screenshots/steam.gif" alt="The Steam tab in motion" loading="lazy">
</details>

<table>
  <tr>
    <td><img src=".github/screenshots/desktops.png" alt="The list of desktop environments with details of MATE"></td>
    <td><img src=".github/screenshots/global-themes.png" alt="Rexon: Global Themes on MATE — the desktop's own themes first, with real previews"></td>
    <td><img src=".github/screenshots/wallpaper-engine.png" alt="The Wallpaper Engine tab with a library of live wallpapers"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/screen-effects.png" alt="Screen effects with live previews"></td>
    <td><img src=".github/screenshots/conky.png" alt="Catalog of Conky widgets"></td>
    <td><img src=".github/screenshots/app-style.png" alt="The Application Style section: Qt styles with live samples of controls"></td>
  </tr>
  <tr>
    <td><img src=".github/screenshots/steam.png" alt="Steam startup movies at login"></td>
    <td></td>
    <td></td>
  </tr>
</table>

## User guide

A step-by-step guide to every tab — Desktops, Appearance, Extensions,
Wallpaper Engine, Steam and Settings — in English, Russian, German, Chinese,
French, Spanish, Ukrainian, Polish and Brazilian Portuguese: [guide/](guide/README.md).

## Features

**Desktops**

- Install, switch and remove desktop environments: KDE Plasma, GNOME, Cinnamon,
  Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin (Treeland session only,
  experimental, Arch-based systems), Hyprland, Sway, niri, River and Wayfire.
  You can choose an X11 or a Wayland session when installing.
- On Fedora, openSUSE, Debian, Ubuntu and Linux Mint, desktops are installed and
  removed through PackageKit — the same service your software center uses — with progress shown in the Rexon window (on Fedora, except for desktops installed as package groups). Packages that other programs need stay in
  place when a desktop is removed.
- On SteamOS (Steam Deck, Steam Machine), `/usr` is read-only and replaced on every
  OS update, so Rexon installs desktops as `systemd-sysext` images and leaves the
  package manager alone.
- On bare compositors (Sway, Hyprland, niri, River, Wayfire), Rexon installs a
  polkit agent right away so that password prompts show up at all, and River
  gets a screen locker.
- The desktop you are logged into can't be removed, and neither can anything the
  system needs to boot (see [What Rexon does with root](#what-rexon-does-with-root)).
- Login manager: install, enable or switch between SDDM, Plasma Login Manager, GDM,
  LightDM, LXDM, COSMIC Greeter and others, with a written-down way back.
- Side-by-side comparison of desktops (memory use, toolkit, compositor, defaults).
- Checks of the current desktop (missing packages, settings) with one-click repair.
- Distro Looks: apply a complete set (currently SteamOS and Garuda
  Dr460nized) and revert to how it was. Rexon builds the missing parts from the
  AUR by itself, and with the "Also turn on game mode" box ticked it also sets up the SteamOS
  gaming session.
- Protection of your default apps (browser, terminal, viewer) that desktops tend to
  reset when you switch between them. On by default.

**Appearance**

- The appearance settings of KDE Plasma's System Settings on every supported
  desktop, written to that desktop's own settings: global themes (applied whole or
  part by part, and "Save Current Appearance…" to keep your current look as a theme),
  color schemes with a color scheme editor, accent color, "Light and dark" —
  switching between light and dark themes on a schedule, application style, window
  decorations and title-bar buttons, fonts and a font manager with font groups,
  wallpaper blur, event sounds and ambient sounds.
- GTK themes are carried over to GTK 4 / libadwaita apps when the theme ships a
  GTK 4 version, and theme tiles show real widgets drawn in that theme.
- Themes for GTK, Qt / Kvantum, icons, cursors, fonts, window buttons, animations,
  KDE Plasma, Cinnamon, MATE panel layouts and Deepin, from the OpenDesktop / Pling
  catalog, Cinnamon Spices and the AUR (AUR packages show risk signs before you
  install them).
- Nemo and Caja actions (your own entries in the file manager's menu), MATE panel
  applets and the "Application Menu" section — a menu button on the panel of any
  desktop. A ready-made MATE panel layout installs the applets it is missing by
  itself.
- Windows cursors (`.cur` / `.ani`) converted to Xcursor.
- Login screen (SDDM) and boot splash (Plymouth) themes; Rexon can install SDDM
  and make it the default login screen.
- Conky widgets with previews, a screen map where you place them with the mouse,
  a color palette, export to `.rxn` and Conky Studio themes; on Wayland they run
  through XWayland. The parts of a widget are labeled by what they show ("Time and
  system", "Disks and Wi-Fi"), and if a part needs a program you don't have, Rexon
  names it and installs it with an "Install" button. Rexon never runs install
  scripts that come with widgets.
- Descriptions and comments from the stores are translated into the interface
  language right on your computer, without online translators; the translation
  models are downloaded on request.
- Screen effects (scanlines, CRT, VHS, film and others) with live previews. Rexon applies
  them to the whole screen on Hyprland, GNOME and Cinnamon and turns on the built-in black and
  white filter on KDE Plasma, Pantheon and COSMIC; on other desktops the section
  says honestly what the compositor allows there.
- Backups of desktop settings and an emergency "Recover desktop appearance" menu
  entry (every supported desktop) for when a theme breaks the desktop.
- GNOME Shell and Cinnamon extensions.

**HD Wallpapers**

Appearance → HD Wallpapers: pictures for your desktop.

- Two stores: the KDE Store and [Wallhaven](https://wallhaven.cc), plus wallpaper
  packs from the AUR on Arch. Search, sorting, and for Wallhaven a filter by screen
  orientation. One button downloads a picture and sets it as the background.
- "All" shows the KDE Store and Wallhaven in one list (plus the AUR on Arch). So you
  can tell where a picture comes from, Wallhaven wallpapers carry a "Wallhaven"
  label in the corner, and AUR packages are marked
  "📦 Set · system package · password".
- Only pictures that are safe for work (SFW) come from Wallhaven. Wallhaven shows
  comments on a picture only to its members — you can see them by signing in to
  your Wallhaven account right from the card.
- The large view shows the wallpaper itself, not a stretched preview: if the file
  is a single picture, Rexon downloads it and opens the original (4K, for example).
  When you then install it, the file isn't downloaded a second time.
- Wallpaper packs from the AUR show real pictures. If the wallpapers live only
  inside the source archive (as with `ubuntu-wallpapers`), a "Show pictures"
  button tells you the download size: Rexon pulls up to six pictures out of the
  archive and installs nothing. The second frame on a pack's card is a 2×2 collage
  of other wallpapers from the pack.
- If you have Razer Axon installed in Wine, its wallpaper library is one more
  source in this section. Rexon only reads it.
- Wallpaper playlist (the section's "⚙️ Settings" button): videos, web pages,
  Flash, pictures from HD Wallpapers and Razer Axon wallpapers take turns from a
  single list on their own. The rows show thumbnails, the titles of the works and
  an "On screen now" mark; clicking a thumbnail opens the large view. Wallpaper
  Engine wallpapers have their own playlist in the Wallpaper Engine tab.

**Extensions**

- Rexon's own `.rxn` packages (themes, wallpaper packs, fonts, desktop tools and
  plugins): install from a file or by dragging it into the window, turn on and
  off, remove. While nothing is installed, the page shows only the
  "＋ Install from File" button and help on how to build your own package.
- Windows themes are converted for Linux when you install them: themes
  (`.themepack`, `.deskthemepack`, `.theme`, `.msstyles`), cursors (`.cur`, `.ani`,
  `.inf`, `.CurXPTheme`) and icons (`.ico`, `.icl`, `.7tsp`). The original Windows
  files — the theme with all its pictures, visual styles, cursors and icons — are
  kept inside the package, so all of it can be converted again once the converter
  gets better, without downloading anything again.
- To make your own extension, see the
  [`.rxn` format reference](docs/rxn-format.md): the package layout, every type
  and where Rexon installs it.

**Live wallpapers**

- Video, web and scene wallpapers, including Wallpaper Engine wallpapers you own on
  Steam. They are rendered by the [waywallen](https://github.com/hypengw/waywallen)
  engine, and Wallpaper Engine scenes and web wallpapers by its
  [Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine) plugin.
- [waywallen-display](https://github.com/waywallen/waywallen-display) puts the
  wallpapers on the desktop: on KDE Plasma as a wallpaper plugin, on X11 desktops
  (MATE, Cinnamon, Xfce) through its own X11 client. On wlroots-style compositors such
  as Hyprland, Sway and niri, wallpapers go on a layer-shell layer, and on GNOME and
  Cinnamon under Wayland through shell extensions.
- Video and web wallpapers that are not from Wallpaper Engine are played on X11 by
  Rexon's own wallpaper host. Buttons inside a wallpaper can be clicked even under
  the desktop icons.
- Any waywallen engine will do: the one bundled with the package, the AUR one or the
  Flathub one (`org.waywallen.waywallen`).
- Flash (`.swf`) wallpapers through a built-in [Ruffle](https://ruffle.rs) player.
- Video from YouTube and similar sites as a wallpaper (optional, needs `yt-dlp`).

**Steam**

- A startup movie after login, like on the Steam Deck, chosen from the movies in
  your Steam library; movies bought in the Steam Points Shop come first, and a card
  plays its movie when you hover over it.
- Steam profile backgrounds you own, as wallpapers.
- Profile Showcases: Rexon cuts your picture (PNG, JPG or animated GIF) to fit a
  Steam profile showcase, shows how the profile will look and walks you through
  the upload step by step. It uploads nothing to Steam itself.
- A Screensaver for Steam Big Picture: a slideshow of artwork from your recent
  games and your screenshots, or a bouncing logo. Rexon puts it into the Steam
  folder; you turn it on in the Steam settings.

**Settings**

- Rexon's interface language and skin, tray icon, a wallpaper library.
- Saved copies of the panels, applets and keyboard shortcuts of every desktop
  (taken automatically before installing or switching), the default-app protection switch and
  import of Windows themes.

**Autostart**

- "Start at login" works on any desktop, including compositors where the usual
  autostart works only sometimes or not at all (Sway, Hyprland, niri, River, labwc,
  Wayfire): Rexon adds a launch line to their config and makes sure the program
  doesn't start twice. Conky widgets are started the same way.
- After login, Rexon checks that everything started exactly once, fixes what it
  can and tells you about the rest. There is nothing to set up.
- When Rexon is removed, it takes its autostart entries with it; Conky widgets keep
  starting.

**Accessibility**

- Every button, slider and tile has a name for the screen reader (Orca) — in the
  packages and in the AppImage alike.
- The focus frame appears only when you use the keyboard, not after a mouse click.
- The window fits on 1366×768 and 1280×800 screens too.

**System safety**

- Before a system update, Rexon warns if the update would install a mismatched set
  of Qt packages (the kind of partial update that leaves a black login screen).
- If the login screen fails anyway, a text explanation appears on the console
  instead of a black screen; `rexon doctor` prints the same report.

## Supported systems

| Platform | State |
|---|---|
| Arch Linux, CachyOS and other Arch-based distributions | Primary platform: developed and tested here. See [Installing](#installing). |
| SteamOS (Steam Deck, Steam Machine) | Desktops are installed as `systemd-sysext` images, because `/usr` is read-only and replaced on every OS update. |
| Debian testing, Ubuntu 26.04, Fedora 45, openSUSE Tumbleweed | Ready-made packages for every release; CI installs them in a clean container. See [Installing](#installing). |
| Astra Linux CE, ALT Linux, Simply Linux, ROSA, RED OS, Calculate Linux | Rexon knows the quirks of each of these systems and installs desktops from their repositories. On Astra Linux SE, the closed software environment blocks unsigned packages, and without it the stock repositories only carry Fly, so Debian repositories are needed. OSnova's repositories are closed, so Rexon does not install desktops there. Not yet tested in virtual machines. |
| Gentoo, Alpine, Void, Solus | Rexon knows how to install software on these systems, but this is tested less. Try the AppImage. |
| NixOS | Rexon does not install desktops itself; it gives you a `configuration.nix` snippet. |

Everything is built for x86_64. The deb, rpm and Arch packages need Qt 6.9 or newer;
the AppImage carries its own Qt and suits older systems — for example Debian 13,
Ubuntu 24.04 and Linux Mint 22.

## Installing

[![Debian testing](https://img.shields.io/badge/Debian_testing-.deb-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Ubuntu 26.04](https://img.shields.io/badge/Ubuntu_26.04-.deb-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Fedora 45](https://img.shields.io/badge/Fedora_45-.rpm-51A2DA?style=for-the-badge&logo=fedora&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![openSUSE Tumbleweed](https://img.shields.io/badge/openSUSE_Tumbleweed-.rpm-73BA25?style=for-the-badge&logo=opensuse&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)
[![Arch Linux / CachyOS](https://img.shields.io/badge/Arch_Linux_%7C_CachyOS-AUR-1793D1?style=for-the-badge&logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/rexon)
[![AppImage](https://img.shields.io/badge/Other_systems-AppImage-4B5563?style=for-the-badge&logo=appimage&logoColor=white)](https://github.com/wehrwolfmann/rexon/releases/latest)

The buttons lead to the latest release page (the Arch button leads to the
package page in the AUR): download the file for your system and run the command
in the folder where it was saved. The packages for Debian, Ubuntu, Fedora and
openSUSE already include the live wallpaper engine (`waywallen` and Open
Wallpaper Engine). On Arch, Rexon is installed from the AUR together with the
engine — the command is below.

**Which file to download**

| System | File |
|---|---|
| Arch Linux, CachyOS and other Arch-based systems (the engine comes from the AUR, command below) | `rexon-*-x86_64.pkg.tar.zst` |
| Debian testing (forky) | `rexon_*+forky_amd64.deb` |
| Ubuntu 26.04 and its official flavors (Kubuntu, Xubuntu, etc.) | `rexon_*+ubuntu26.04_amd64.deb` |
| Fedora 45 | `rexon-*.fc45.x86_64.rpm` |
| openSUSE Tumbleweed | `rexon-*.tw.x86_64.rpm` |
| Debian 13, Ubuntu 24.04, Linux Mint 22 and every other system | `Rexon-*-x86_64.AppImage` |
| ARM64 (aarch64) computers, if the release has a file for your architecture | `Rexon-*-aarch64.AppImage` |

A package fits only the system release it was built for: each one is built against that release's Qt. So the Debian testing package does not install on Debian 13.

**Debian testing, Ubuntu 26.04**

```sh
sudo apt install ./rexon_*+forky_amd64.deb         # Debian testing
sudo apt install ./rexon_*+ubuntu26.04_amd64.deb   # Ubuntu 26.04
```

**Fedora 45**

```sh
sudo dnf install ./rexon-*.fc45.x86_64.rpm
```

**openSUSE Tumbleweed**

```sh
sudo zypper install --allow-unsigned-rpm ./rexon-*.tw.x86_64.rpm
```

**Arch Linux / CachyOS** — Rexon is in the [AUR](https://aur.archlinux.org/packages/rexon).
An AUR helper (`paru`, `yay` or any other) installs it together with the engine:

```sh
paru -S rexon
```

If you use Rexon on Arch, vote for [the AUR package](https://aur.archlinux.org/packages/rexon) — votes are how it gets into ready-built repositories like Chaotic-AUR.

You can also install the file from the release — then the engine from the AUR
is installed separately:

```sh
paru -S waywallen open-wallpaper-engine
sudo pacman -U ./rexon-*-x86_64.pkg.tar.zst
```

If you have `waywallen-bin` installed, Rexon works with it, but `rexon` and
`open-wallpaper-engine` from the AUR do not install alongside it: they require
`waywallen` with a version number, and `waywallen-bin` does not declare one. In
that case, replace `waywallen-bin` with `waywallen`. On Plasma, Rexon installs the
`plasma-wallpaper-waywallen` wallpaper plugin by itself. The latest code from
`main` is the `rexon-git` package, see [Building from source](#building-from-source).

**Other systems — AppImage**

```sh
chmod +x Rexon-*-x86_64.AppImage
./Rexon-*-x86_64.AppImage
```

To keep the AppImage updated, use AppImageUpdate or Gear Lever. A screen reader
(Orca, for example) works with both the packages and the AppImage.

**Checking the file.** The release has one `SHA256SUMS` file for all its files;
download it into the same folder and run `sha256sum -c SHA256SUMS --ignore-missing` —
every file you downloaded should say `OK`. The release tag is signed with the key
`B4505C7C7841ECC12D7A0E9D0083083C32159A72`.

## Building from source

On Arch Linux / CachyOS, install the build dependencies (the list follows
`makedepends` and `depends` in [`packaging/aur/PKGBUILD`](packaging/aur/PKGBUILD)):

```sh
sudo pacman -S --needed base-devel git rust protobuf gettext \
    qt6-base qt6-declarative qt6-websockets qt6-multimedia qt6-svg qt6-webengine \
    qt6-grpc qt6-shadertools layer-shell-qt wayland libglvnd mpv alsa-lib \
    vulkan-icd-loader openssl polkit pacman-contrib cmake ninja \
    jre-openjdk-headless
```

Java is only needed at build time: the Flash player compiles its ActionScript
classes with it.

Then build. All cargo commands run from the `rust/` directory:

```sh
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/rust
cargo build-app       # core + the window + its QML libraries (release)
cargo build-splash    # login startup-movie player (separate on purpose)
cargo test-core       # core tests, no Qt needed
```

> **Don't use plain `cargo build --release`.** The workspace sets
> `default-members = ["rexon-core"]` so that the core tests don't need Qt, and plain
> `cargo build` therefore builds only the core. The aliases above are defined in
> [`rust/.cargo/config.toml`](rust/.cargo/config.toml) (`cargo --list` shows them).
> They only work when cargo is run from `rust/`.

The Wallpaper Engine tab also needs three QML plugins built with CMake. The scripts
in `tools/` put them into `~/.local/share/rexon/qml_modules`:

```sh
tools/build_qml_material.sh
tools/build_qml_control.sh
tools/build_qml_qextra.sh    # needs lito >= 0.8.11, clang, lld (AUR: lito or lito-bin)
```

You can also build the Arch Linux / CachyOS release package yourself:
[`packaging/rexon/`](packaging/rexon/) is built from the signed release tag,
and `makepkg` checks the tag's signature against the key above. Import the key
once and build (`lito` is only needed at build time):

```sh
curl -s https://github.com/wehrwolfmann.gpg | gpg --import
paru -S waywallen open-wallpaper-engine lito
git clone https://github.com/wehrwolfmann/rexon.git
cd rexon/packaging/rexon
makepkg -si
```

Without an AUR helper, build each of the three the same way, `waywallen`
before `open-wallpaper-engine`:
`git clone https://aur.archlinux.org/<name>.git && cd <name> && makepkg -si`.

To get everything at once — the plugins, the privileged helpers and their
polkit policies — build the package instead (the engine packages above are
needed here too):

```sh
cd packaging/aur
makepkg -si
```

## Running

From a source tree:

```sh
rust/target/release/rexon-main-window
```

When installed from the package, the command is `rexon`. Useful options:

- `rexon --tray` — start in the system tray without a window;
- `rexon --page=<name>` — open a specific page;
- `rexon doctor` — print a report about the login screen and session, without Qt
  (useful from a text console).

To run Rexon in another language, set `LANGUAGE`, for example
`LANGUAGE=de rust/target/release/rexon-main-window`, or pick the language in
Settings.

A run from the source tree has no privileged helpers installed, so system changes
fall back to plain `pkexec` and ask for the password every time.

## What Rexon does with root

Rexon itself always runs as your user. Everything that needs root goes through a
small set of helper programs, started with `pkexec` under named polkit actions, and
only for a closed list of operations. This section describes exactly what they are
and what they refuse to do.

The exception is Fedora, openSUSE, Debian, Ubuntu and Linux Mint: if the PackageKit
service is running, it installs and removes desktops, shells and login managers,
and the password is asked by polkit for PackageKit's own action rather than by
Rexon's helpers. Rexon first does a dry run of the operation, without a password,
and if it would remove other packages, Rexon refuses before the password is even
asked. PackageKit can't install Fedora package groups (such as
`@kde-desktop-environment`), so those desktops take the old path, through the
helpers.

### The session helper: one password per window

`rexon-priv-helper` (polkit action `org.rexon.session`) is the main path.

- When you first do something that needs root, Rexon starts the helper once with
  `pkexec`. The policy is `auth_admin` **without** "keep": polkit does not remember
  the password. The helper itself stays alive for the window, so you enter the
  password once per window session rather than once per operation.
- While it is alive, Settings and the tray menu show
  "Rexon can change the system until the window is closed", with a
  **Revoke Now** button.
- The right to change the system ends when:
  1. the Rexon window is closed, including when it is minimized to the tray, or Rexon
     quits;
  2. 15 minutes pass without a privileged action;
  3. the screen is locked (checked through `loginctl`);
  4. the computer goes to sleep.

  An operation already running is finished; new ones are refused, and the next one
  asks for the password again.
- The window talks to the helper over a private socket pair. The helper checks that
  the other end is the same user who confirmed the password (`PKEXEC_UID`), and the
  window refuses to start a helper whose file or directory is writable by anyone but
  root.
- The window sends **operations, not commands**: for example "install these packages
  from the desktop table" or "put this theme folder into the login-screen theme
  directory". The helper builds the command itself from the tables compiled into its
  own binary. No argument may start with `-` or contain shell syntax, and files from
  your home folder are passed as already-open file descriptors, never as paths for
  root to open. Destination directories are constants in the helper.
- The helper's build must match the window's; after an update you are asked to
  restart Rexon rather than talking to a different version.
- If the helper refuses an operation, nothing is done, and Rexon does **not** retry
  it through plain `pkexec`.
- Every operation is logged to the system journal (`journalctl -t rexon-priv-helper`).

### Older per-purpose helpers

Some operations are not handled by the session helper yet (for example Gentoo
overlays, resetting Plasma forks, resetting the Plymouth or SDDM theme). They go
through four older helpers, each with its own polkit action and policy
`auth_admin_keep` (polkit remembers the password for a few minutes for that Rexon
process):

| Helper | Action | Purpose |
|---|---|---|
| `rexon-de-helper` | `org.rexon.de-install` | install a desktop from Rexon's table |
| `rexon-pkg-helper` | `org.rexon.pkg` | package manager operations |
| `rexon-stage-helper` | `org.rexon.stage` | copy theme folders into `/usr/share` |
| `rexon-system-helper` | `org.rexon.system-install` | login screen and boot splash themes |

They use the same allow-lists and the same "never remove" list as the session helper.
The package installs them in `/usr/lib`; policies go to
`/usr/share/polkit-1/actions/`.

**Optional: no password at all.** The first-run wizard offers a polkit rule
(`/etc/polkit-1/rules.d/49-rexon-nopasswd.rules`) that lets administrators in an
active local session install desktops from Rexon's list without a password. It is
**off by default**, covers only `org.rexon.de-install`, and the package never
installs it. Login and boot themes and any other software still ask for the
password. The session action `org.rexon.session` is never part of that rule.

### What can be installed

Packages are installed only from tables built into Rexon: desktops and their parts,
login managers, video wallpaper dependencies, shells, Conky, MATE panel parts,
icon and cursor themes, Distro Looks. The window names the table;
the helper checks every package name against its own copy of that table.

**AUR packages are never installed automatically.** You start each AUR build
yourself; it runs as your user with `paru` or `yay`. Their `sudo` is replaced inside
Rexon by `rexon-sudo-shim`, which has no rights of its own: it only forwards the
`pacman` call to the session helper. The helper installs only build dependencies
that exist in the official repositories, and only the packages you asked to build
(it reads the package name from each built package).

Rexon never runs a third-party installer script as root. The `install.sh` that some
theme authors ship is ignored. The only third-party scripts Rexon runs at all are
the install and uninstall scripts of `.rxn` extension packages of the
`desktop-tool` and `plugin` types, and those run as your user.

### What is never removed

- **The desktop you are logged into.** The button is disabled in the window, and the
  helper refuses as well.
- **Anything needed to boot and to manage the system**: kernels and their headers,
  firmware and microcode, boot loaders (GRUB, systemd-boot, Limine), initramfs
  generators (mkinitcpio, dracut, booster), DKMS modules, graphics drivers (NVIDIA,
  Mesa, Vulkan, `xf86-video-*`), `glibc`, `systemd`, `dbus`, `bash`, `coreutils`,
  package managers, `sudo`, `polkit`, `openssl` — and Rexon itself.
- When a desktop is removed, its dependencies are removed only if nothing else on
  the system still needs them.
- A login screen or boot splash theme that ships its own binary code (for example a
  Plymouth theme pointing at its own `.so` module) is refused before the password
  is asked.
- On read-only systems Rexon does not touch the package manager. On SteamOS,
  desktops are built as `systemd-sysext` images under `/home/.rexon/sysext`; the
  helper for that is placed in `/var/lib/rexon/bin`, because `/usr` is read-only.

### Undo and recovery

- **Login manager switch:** if enabling the new login manager fails, the previous
  one is restored. Rexon also writes down a command to bring the previous one back
  from a text console.
- **Login screen failure:** while Rexon is installed, every login manager has a
  systemd `OnFailure=` drop-in (`rexon-login-rescue`) that shows a plain-text
  explanation on the console instead of a black screen.
- **Appearance:** what Rexon changes can be undone with "Put Back as It Was". The
  panel layout, applets and keyboard shortcuts of any desktop can be saved and
  restored in Desktops → Tools ("Save Panel" / "Restore Panel") and in Settings →
  Panel Protection. Every supported desktop has an emergency "Recover desktop
  appearance" menu entry (`rexon --recover`) that works even if the Rexon window
  doesn't start.
- **Distro Looks** remember what they changed and can be reverted.
- **Login screen and boot splash** themes can be reset to the distribution default.
- **Theme forks of Plasma** (such as AeroThemePlasma) can be replaced with the stock
  packages, and after a Plasma update that breaks them Rexon can log you in once
  without them.

Removing the Rexon package removes its helpers, policies and the login-rescue units
(they are files owned by the package).

## Questions and answers

### Won't the desktops get in each other's way? Why not a container?

Rexon installs desktops as regular packages from your distribution's
repositories, through its package manager (pacman, apt, dnf, zypper or
PackageKit), the same way the distribution itself does. A container does not
suit a desktop: it needs the login screen, GPU drivers, systemd services, polkit,
sound and network, and from a container these work poorly or not at all. Each
desktop would also carry its own copy of Qt or GTK.

The exception is SteamOS: there `/usr` is read-only and replaced on every OS
update, so desktops are built as `systemd-sysext` images.

### What if Qt or GTK is updated and another desktop expects the old version?

Within one repository this does not happen: all packages are built against the
same Qt and GTK. When Qt changes, the distribution rebuilds KDE Plasma, LXQt and
the rest and releases them together.

What breaks is an update that arrives halfway: for example, `qt6-base` is
already new while `qt6-declarative` is still old, and the login screen shows a
black screen. On Arch-based systems Rexon checks this before the update: if
package sets (Qt modules, Plasma) would end up at different versions, it warns
and can restore the set from the pacman cache. Plasma theme forks from the AUR
(for example, AeroThemePlasma) that break after a Plasma update can be rebuilt
from Rexon.

### If I remove GNOME, will my XFCE break?

No. When removing a desktop, Rexon:

- does not let you remove the desktop you are working in, or its packages;
- skips everything the system needs to run and a shared login screen (for
  example, `lightdm` for Cinnamon and Xfce);
- keeps every package that something outside the removed desktop needs, together
  with its dependencies, so GTK and the XFCE libraries stay;
- shows a list of what was skipped because other desktops need it. If everything
  turns out to be shared, Rexon removes nothing.

More in [What is never removed](#what-is-never-removed).

### Do I have to reinstall the system to try another desktop?

No. The new desktop is installed next to the current one, the login screen gets
another session, and Rexon keeps your default applications when you switch. A
desktop you did not like is removed with a button on the **Desktops** tab.

## Translations

The interface is translated with GNU gettext: one catalog for both the Rust code and
the QML pages. The template is [`po/rexon.pot`](po/rexon.pot), and each language is
one file in [`po/`](po/). English is the base language, and translations are
available in Russian, German, Simplified Chinese, French, Spanish, Ukrainian, Polish
and Brazilian Portuguese. See [`po/README.md`](po/README.md) to add a language — no
code changes are needed.

## Credits

Rexon's live wallpapers are built on the work of others:

- **[waywallen](https://github.com/hypengw/waywallen)** by hypengw — MIT. The
  wallpaper engine (a separate daemon); Rexon's package depends on the
  `waywallen` package, and the bundled-engine build ships its official release
  unmodified. The Wallpaper Engine tab uses waywallen's QML interface with small
  patches kept in `data/qt_wallpaper_engine/qml_ui/waywallen/patches/`.
- **[Open Wallpaper Engine](https://github.com/waywallen/open-wallpaper-engine)** —
  GPL-2.0-only. The waywallen plugin that renders scene and web wallpapers. It runs as
  separate processes started by the waywallen daemon; Rexon does not link to it. Rexon's
  package depends on the `open-wallpaper-engine` package; the bundled-engine build ships
  the official release unmodified, together with its full source code.
- **[waywallen-display](https://github.com/waywallen/waywallen-display)** — the KDE
  Plasma wallpaper plugin, shipped unmodified.
- **[Ruffle](https://github.com/ruffle-rs/ruffle)** (MIT / Apache-2.0) — Flash
  wallpapers; **[QmlMaterial](https://github.com/hypengw/QmlMaterial)** and
  **[QExtra](https://github.com/hypengw/QExtra)** (MIT) — QML plugins of the
  wallpaper page; **[Mozilla Translations](https://github.com/mozilla/translations)**
  models with the `fxtranslate` crate (MPL-2.0) — offline translation of wallpaper
  descriptions; **mpv** — the startup movie player.

The same credits, with the authors' names, are also in the app itself: ☰ menu →
"About Rexon".

The complete list of third-party components, their licenses and what was changed is
in [`NOTICE`](NOTICE).

Rexon is not affiliated with, endorsed by or sponsored by Wallpaper Engine, its
developers, or Valve. "Steam", "Steam Deck" and "SteamOS" are trademarks of Valve
Corporation; all other product names belong to their owners.

## License

Rexon is licensed under the [Apache License 2.0](LICENSE). Copyright 2026
Wehrwolfmann.

Third-party components keep their own licenses (see [`NOTICE`](NOTICE)); the GPL
components listed there are separate programs shipped alongside Rexon and are not
covered by the Apache License.

"Rexon" and the Rexon logo are trademarks of Wehrwolfmann; the license does not grant
permission to use them (Apache License 2.0, section 6).

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) for building, testing and translating, and
[SECURITY.md](SECURITY.md) for reporting vulnerabilities privately.
