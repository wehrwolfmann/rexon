# Changelog

All notable changes to Rexon. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/). Release tags are signed with
`B4505C7C7841ECC12D7A0E9D0083083C32159A72`.

## [Unreleased]

## [0.1.4] — 2026-12-12

Feature release: HD Wallpapers grow up, Windows theme import, PackageKit.

### Added
- HD Wallpapers: "All" takes in Wallhaven (marked on its tiles; outside
  Arch "All" is KDE Store + Wallhaven); Wallhaven comments for a
  signed-in member.
- AUR store: "Show pictures" for wallpaper sets that ship only an archive
  (the download size is asked first), and a 2×2 collage of the set as the
  second frame of the card.
- Desktops install and remove through PackageKit on Fedora, openSUSE,
  Debian and Ubuntu when the service runs; packages other programs still
  need are not removed.
- Smart autostart: shortcuts that pass validation, compositor config
  lines that start a program only once, and a check after login that
  repairs what it can and says the rest.
- `rexon --recover` rolls back the look on every supported desktop, not
  only Plasma.
- The Wallpaper Engine tab runs waywallen installed from Flathub.
- Languages: Brazilian Portuguese and Polish — the window, the distro
  looks, the Wallpaper Engine tab, the guide and the README.
- README and the release page: a table of which file to download for which
  system.

### Changed
- The large view of a store wallpaper fetches the wallpaper file itself
  (4K where the author uploaded it) instead of stretching a preview.
- Wallpaper playlist: every row shows a thumbnail, the work's title and
  "On screen now".
- Windows theme import, checked on real files for every kind: .theme
  files are read as Windows reads them, .msstyles resources and Windows
  icons are decoded by Rexon itself, a damaged file is named plainly; the
  original files of every import are kept in the package.
- The release page carries one file per system (AppImage for x86_64 and
  aarch64, deb, rpm, Arch package), one SHA256SUMS and one archive of
  third-party sources.
- The Extensions tab is tidy when empty: one install button, no "coming
  soon" tiles or browse controls.
- The Wallpaper Engine tab shows no vendor logo or second About; About
  Rexon names the author of every credit and its text scrolls to the end.
- Accessibility: focus frames appear for the keyboard only; every button
  and slider has a spoken name.
- Panel layouts install their missing applets, distro looks build their
  missing AUR parts, instead of only warning.
- Store tiles show a preparing sign while their picture loads; store
  searches wait for a pause in typing.
- Paths under the home folder are shown from ~.
- The main window fits 1366×768 and 1280×800 screens.

### Fixed
- Cinnamon got only its file manager as a default program: the text editor,
  image viewer and document viewer of current Mint/X-Apps packages
  (`org.x.editor`, `org.x.viewer`, `org.x.reader`) and Celluloid for video
  are now set, with the older short names as a fallback.
- Package installs on Debian and other non-pacman systems waited 300 s for
  lock files nobody held.
- Animated Steam profile backgrounds were gone after a Steam change.
- Requests through an HTTP(S) proxy timed out.
- The Wallpaper Engine tab crashed on a daemon transport error; on a fresh
  X11 system the stock output covered the desktop.
- Clicks on empty desktop now reach web wallpapers on X11 under file
  manager icons.
- A Conky widget whose files name its own folder started without them;
  Stop failed instead of waiting for the widget to exit.
- SteamOS: "Switch" logs into Desktop Mode, and "Check / Repair" keeps it.
- Uninstall removes the menu icons and autostart records the install put.
- Leftover home copies of the engine next to its system package are
  removed.
- The mute check box said "lower the volume" in Russian and Ukrainian.
- A start crash of the AppImage on Qt 6.12 (OpenSSL provider).

## [0.1.3] — 2026-12-04

Feature release: ready-made packages and Caja actions.

### Added
- Packages for Debian testing, Ubuntu 26.04, Fedora, openSUSE Tumbleweed
  and Arch, built for every release, and an AppImage. The deb and rpm
  packages carry waywallen and Open Wallpaper Engine inside.
- Appearance: Caja actions for MATE (Nemo actions translated for Caja, with
  install, switching and removal), Panel Applets for MATE, an Application
  menu section, and desktop themes shown as a small desktop screenshot.
- Translation of store descriptions and comments: models downloaded on
  request, through English when there is no direct model, Ukrainian
  reviews for Russian readers.
- Steam: owned Points Shop startup movies first, a card plays its clip on
  hover; the Big Picture screensaver preview follows the logo choice.
- AUR store: real wallpaper pictures from the source repository.
- Login screen: install SDDM and make it the default.
- The Favourite button on every item page; "Recently Updated" sorting for
  every store that has it.

### Changed
- Wallpaper Engine tab: web wallpapers on X11 sessions; buttons inside a
  wallpaper work under the desktop icons; scene, size and parallax labels
  are translated.
- Conky: a widget always starts; Rexon says in words what its files do,
  names the programs it ships, and never runs an install script.
- Settings and the font manager: action buttons stand at the start of
  their line.
- An operation window shows the steps on top and program output under a
  Details fold; a stale package database is recovered instead of blamed on
  the network.
- Themes install everything they need or nothing; a part only in the AUR
  is asked about once.
- The README requires Qt 6.9 (Debian 13 is not supported yet).
- One visible scroll bar for every page; sane widths for form controls on
  wide screens.

### Fixed
- The Wallpaper Engine tab stayed empty on Qt 6.10 (Ubuntu 26.04).
- Large downloads (full-size Wallhaven pictures, themes) broke off on a slow
  connection although data kept coming; the timeout now counts idle time only.
- Cinnamon: Nemo shows its desktop icons over live wallpapers again.
- Concurrent downloads of one file no longer share a side file.
- Extra password prompts on a busy package database.
- JPEG previews with data after the end mark were deleted.
- The package counter lost the transaction total; translations that put
  %2 before %1 counted wrong.

## [0.1.2] — 2026-11-27

Feature release.

### Added
- HD Wallpapers: Wallhaven as a second store, with an orientation filter.
- Appearance: a Screen effects section with a live preview (on MATE, Xfce
  and LXQt through picom).
- Appearance: MATE metathemes and panel layouts; font presets and the
  document font on every desktop.
- Conky: a colour palette, a screen map to drag widgets, export to `.rxn`,
  Conky Studio themes, Wayland through XWayland.
- Razer Axon: library search, sorting, filters and covers; Axon wallpapers
  in Appearance.
- Steam: a Screensaver sub-tab for Big Picture; your own startup movies.
- Desktops: choose an X11 or Wayland session when installing.
- Languages: Simplified Chinese, French, Spanish and Ukrainian;
  right-to-left layout support; a user guide for every tab; the README in
  seven languages.

### Changed
- Wallpapers: the Wallpaper Engine tab follows waywallen 0.6.3 (the
  bundled-engine build ships Open Wallpaper Engine 0.3.4; the regular
  package takes the engine from the AUR). Wallpapers per monitor,
  auto-pause on battery, in game mode and in an inactive session, a shared
  playlist for Rexon's own wallpapers. Live wallpapers on Cinnamon 6.8
  Wayland.
- Global Themes show the desktop's own whole themes first, with real
  previews.
- GNOME extensions: the section is on par with Extension Manager.
- Desktops: panels, shortcuts and applets of every installed desktop are
  backed up before an install or switch; switching the login manager keeps
  autologin; MATE Menu instead of Brisk.
- Links in store descriptions and comments ask before opening a website.
- Code: consistent English naming and comments.

### Fixed
- Lock screens work out of the box on sway, Hyprland, niri, Wayfire, River
  and LXQt.

## [0.1.1] — 2026-11-02

Bug-fix release.

### Fixed
- Links on dark skins are readable: they use the skin's link colour
  instead of plain blue.
- The main window no longer shows up empty or transparent while Rexon
  starts.
- Starting Rexon from the menu while it already runs no longer leaves a
  busy cursor and a "starting" entry in the panel; the window has its icon
  in the taskbar on X11.
- Font weight and slant (for example "Sans Bold") are kept in the font
  picker, in global themes and in the title-bar fonts of Openbox, labwc and
  sway.
- Appearance: the accent and light/dark blocks scroll together with the
  theme grid, so the grid is never squeezed out.
- Paged grids (Steam backgrounds, themes, icons, cursors) always show full
  rows.
- Desktop comparison: the pair window fits its table; ratings use the same
  stars and gamepads everywhere.

## [0.1.0] — 2026-11-01

First public release.

### Added
- Installs, switches and removes desktop environments: KDE Plasma, GNOME,
  Cinnamon, Xfce, MATE, Budgie, Pantheon, COSMIC, LXQt, Deepin (Treeland),
  Hyprland, Sway, niri, River and Wayfire.
- The appearance settings of KDE Plasma's System Settings on every
  supported desktop: global themes, colour schemes, accent colour,
  light/dark on a schedule, application style, window decorations, fonts
  and a font manager.
- Themes, icons and cursors from Pling, Cinnamon Spices and the AUR; SDDM
  and Plymouth themes.
- Live wallpapers (video, web, scenes, Wallpaper Engine wallpapers you
  own), powered by waywallen.

[Unreleased]: https://github.com/wehrwolfmann/rexon/compare/v0.1.4...HEAD
[0.1.4]: https://github.com/wehrwolfmann/rexon/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/wehrwolfmann/rexon/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/wehrwolfmann/rexon/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/wehrwolfmann/rexon/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/wehrwolfmann/rexon/releases/tag/v0.1.0
