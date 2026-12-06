# How to test Rexon

Building, tests, test stands and debugging: what to run and what to look at.

## ⚠️ Rust build: a bare `cargo build --release` does NOT build the tabs

The first thing to know before any UI measurement.

`rust/Cargo.toml` sets `default-members = ["rexon-core"]` — on purpose,
so that a bare `cargo test` of the core does not pull in Qt6 (rexon-gui, rexon-qt-filter on
cxx-qt) and the Python interpreter (rexon-py). The flip side: **a bare
`cargo build --release` builds the core alone**, reports "Finished" within
seconds and leaves the `rexon-main-window` window with its QML tabs stale.
You end up measuring the day before yesterday while being sure you built today's code. This bit us on 2026-08-29: the build "succeeded",
and the .so was two days old.

Measurement after editing a tab's source: `cargo build --release` — "Finished
in 0.05s", the tab build untouched; `cargo build-app` — 1 min 45 s, fresh.

Build with the aliases from `rust/.cargo/config.toml` (`cargo --list`
prints them together with their expansion):

```bash
cd rust
cargo build-app          # core + rexon-main-window + librexon_qt_filter.so — THIS is "build the project"
cargo build-app-debug    # the same in debug (the release build stays stale!)
cargo build-splash       # the login splash binary, as a separate command (why — see below)
cargo test-core          # core tests: no Qt and no Python
cd rexon-py && maturin build --release   # the Python bridge: maturin builds it, not cargo
```

Check with your own eyes, not by the word "Finished":

```bash
ls -la --time-style=+%H:%M rust/target/release/rexon-main-window
```

⚠️ The bridge wheel: `maturin failed … libssl-566862b9.so.3 could not be located`.
The hash in the library name is the mark of a file ALREADY repaired by the wheel tooling: maturin
reuses `rust/target/maturin/librexon_py.so` left over from the previous
build and repairs what was already repaired. The cure is deleting the intermediate directory, not
digging into openssl:

```bash
rm -rf rust/target/maturin && (cd rust/rexon-py && maturin build --release)
```

Installing the built wheel (PEP 668 refuses otherwise):

```bash
pip install --user --force-reinstall --no-deps --break-system-packages \
    rust/target/wheels/rexon_py-*-manylinux*.whl
```

Why the splash is a separate command. `rexon-splash-overlay` pulls in its own stack
(wayland/EGL). When it ends up in ONE cargo run together with `rexon-gui`,
the feature unification of shared dependencies (libc, rustix, bitflags, log…) changes
and `rexon-gui` is rebuilt from scratch: alternating "everything in one run" and
`build-app` burned 1 min 40 s for nothing. In separate runs — 0.1 s.

⚠️ The aliases are read from the current directory, not from `--manifest-path`:
they work from `rust/` or from inside a crate. From the repository root
(`cargo build --manifest-path rust/Cargo.toml`) cargo does not see that file
— there the package set is written out by hand with `-p`.

Full installation of the tabs on the machine (the QML module `waywallen.control` +
both .so files where the application looks for them) — `tools/build_qml_control.sh`;
it calls cargo for `rexon-gui` and `rexon-qt-filter` itself.

## Testing

```bash
# Syntax check of all modules
find rexon -name "*.py" | xargs -I{} python3 -m py_compile {}

# Running the application
rexon                       # Single Qt window (default)
rexon --tray                # straight to the system tray, no window (start at login)
rexon --desktops-qt         # standalone Qt tab "Desktops"
rexon --compare-qt          # "DE comparison"
rexon --appearance-qt       # "Appearance"
rexon --extensions-qt       # "Extensions"
rexon --settings-qt         # "Settings"
rexon --recover-kde         # emergency rollback of the KDE theme

# The main window whose OWNER is Rust (a separate entry point for developers).
# There are no widgets and no Python in the process: QGuiApplication + ApplicationWindow in
# QML. ⚠️ The product is still started as `rexon`, and it does not know this binary.
rust/target/release/rexon-main-window                    # the whole window
rust/target/release/rexon-main-window --section=steam    # straight to the given section
rust/target/release/rexon-main-window --section=appearance/screeneffects  # an "Appearance" section
QT_QPA_PLATFORM=offscreen rust/target/release/rexon-main-window --selftest
#   0 — checks passed, 1 — failure (prints REXON-MAINWINDOW-FAIL lines),
#   2 — the window did not report within 30 s. Bite-check of the stand: the same run with
#   `--section=steam` MUST turn red — that section has no page yet.

# Wallpaper host (standalone; the other types are drawn by the waywallen engine).
# The Python host is gone: wallpapers are shown by a binary of the rexon-gui crate.
# One host for video and web: the mode is `--mode video|web` (without the flag — video).
rust/target/release/rexon-wallpaper-host --mode video /path/to/video.mp4 [--windowed]
rust/target/release/rexon-wallpaper-host --mode video /path/to/wallpaper_dir  # WE wallpapers with project.json
rust/target/release/rexon-wallpaper-host --mode video /path/to/video.mp4 --selftest
rust/target/release/rexon-wallpaper-host --mode web /path/to/index.html --selftest  # code 5 — the page did not load

# Forced X11 mode (for debugging the fallback on a Wayland machine)
env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE QT_QPA_PLATFORM=xcb \
    rust/target/release/rexon-wallpaper-host --mode video /path/video.mp4 --windowed -v

# Import checks
python3 -c "from rexon.extensions import Extension, ExtensionManager, VALID_TYPES; print('OK')"
python3 -c "from rexon.qt_main.window import RexonMainWindow; print('Qt OK')"
python3 -c "import rexon_py; print('helpers OK', rexon_py.wpm_is_wayland_session('wayland',''))"

# System installation (will ask for the pkexec password)
python3 -c "from rexon.installer import RexonInstaller; ok,m=RexonInstaller().install_to_system(); print(ok,m)"

# Dump all threads on a hang
kill -USR1 $(pgrep -f "python3 /usr/local/bin/rexon")

# Line count
find rexon -name "*.py" | xargs wc -l | tail -1
```

### Window tour: `--tour`

The window walks through its sections and stores by itself, INVISIBLY (`QT_QPA_PLATFORM=offscreen`
is set by the mode itself — no window appears on the live desktop), takes a screenshot of every screen and writes
a report on anything suspicious:

```bash
rust/target/release/rexon-main-window --tour=appearance/wallpapers --tour-out ~/tour
rust/target/release/rexon-main-window --tour                 # the whole window
#   --tour-query <word>    the search word (default: girl)
#   --tour-timeout <s>     overall limit (default: 1200 s)
#   --tour-size <W>x<H>    window size (default: 1366x860; layout checks: 1920x1080, 1024x768)
#   without --tour-out — ~/.cache/rexon/tour
```

Section names are the same as for `--section` (only `appearance` has
subsections). In every "Appearance" section: every store of the switcher
(KDE Store, AUR, All, Wallhaven, Razer Axon…) → a screenshot; then the search word in
the first store and again every store — checking that the word stayed in
the field. Screenshots are `NN-<section>-<store>-<step>.png` (`browse`/`search`), next to them
`report.txt` and `journal.log` (the process error stream: Qt/QML messages and
the Rexon log). The report lists: tiles without a preview (k of n), empty results,
loading longer than 5 s or never finished (20 s), lost search text, a different
header between stores of the same section (whether there is a search field and where), a status
line with an error, network errors and QML warnings from the log — attached to the
screenshot during which they appeared.

Codes: 0 — clean, 1 — something suspicious, 2 — invalid flags, 3 — overall
timeout (the report is written then too — what got done and where it stopped).

⛔ The tour installs and applies nothing: only navigation, search and
browsing. The order, the waiting, the analysis and the ban on calls live in the core
(`rexon-core/src/main_window_tour.rs`, tests right there); the window calls a page
through a single door, `tourInvoke`, and only the methods allowed by
`main_window_tour::call_allowed`. Like
`--selftest`, the tour does not take the lock, the tray or the profile log. The other window sections (not "Appearance") get
one screenshot per section for now.

### Accessibility robot: `rexon-a11y-robot`

The second path next to `--tour`. The tour walks the window from inside; the robot
drives it from OUTSIDE, through the accessibility tree (AT-SPI2 over D-Bus) — the
same tree a screen reader (Orca) sees. It finds elements only by role and name,
acts like a person (switches section tabs, presses buttons, chooses in windows,
types, presses keys) and writes down what it could not find. It has two jobs:

* the **audit** (no `--scenario`): every section tab, the search field, the
  search button, a Tab walk; the report lists controls without a name, controls
  that cannot take keyboard focus, clickable things without a role;
* a **scenario** (`--scenario FILE`): the steps of a live check of a change —
  "open Appearance → Global Themes, press Apply on Blue-Submarine, answer the
  window, check that the card says Active" — with a journal and a screenshot
  of every step. This is how a fix is checked without a person clicking
  through it.

```bash
cd rust && cargo build-app                     # builds the robot next to the window
R=rust/target/release/rexon-a11y-robot         # in a worktree: target-wt/release/…
$R                                             # audit, all sections, report in ~/.cache/rexon/a11y
$R --sections=appear,steam --language en --out ~/a11y
$R --scenario tools/robot-scenarios/mate-theme-apply.toml \
   --window ../wt-appearance-fix/target-wt/release/rexon-main-window --out ~/robot-mate
#   --window <path>    the window binary (default: rexon-main-window next to the robot)
#   --language <lang>  the interface language of the window (LANGUAGE), e.g. en
#   --keep-size        stand: keep the window at its own size (not spread over the
#                      screen) — checks scrolling, as on a desktop with a small window
#   --update-golden    scenario: `compare` steps write what they see as the golden
#                      picture (also REXON_UPDATE_GOLDEN=1), see "Visual comparison"
#   --query <word>     audit: the search word (default: girl)
#   --settle <s>       audit: wait after every action (default: 2.5)
#   --tabs <n>         audit: Tab presses for the keyboard walk (default: 30, 0 = off)
```

`--sections` matches substrings of the TAB LABELS as the window shows them (in the
interface language), not section ids: the robot knows only what is on screen.

Output folder. Audit: `report.txt` (summary at the end), `tree-NN.txt` — the whole
tree of every section (`[role] «name» (description) {actions} ✎=editable <S
showing, v visible, s sensitive, F focusable, * focused, c checked, x selected>`),
`tree-NN-search.txt` — after the search. Scenario: `journal.txt` (every step as it
runs, with times — written line by line, so a killed run leaves it too),
`report.txt` (steps OK/FAIL/skip/STOP, the scenario's notes, the blocked commands,
every action performed), `NN-<step>.png` — a screenshot after every step,
`tree-NN-failure.txt` — what was on screen when a step failed, `NN-<step>-actual.png`
and `NN-<step>-diff.png` — a failed `compare`. Both:
`window.log`, `dbus.log`, `xvfb.log`.

Exit codes: 0 — the audit finished (findings do not fail it) / every scenario step
passed; 1 — the stand could not start or the window never appeared on the
accessibility bus; 2 — bad arguments or a bad scenario; 3 — a scenario step
failed; 4 — the scenario reached a password prompt and stopped; 5 — the scenario was
skipped: this machine lacks what its stand needs (a desktop stand's programs).

#### Scenarios

A scenario is a TOML file in `tools/robot-scenarios/` (the file name is the
`name`; every file there is parsed by `cargo test-core`). The format, the checks
and every decision live in the core, `rexon-core/src/a11y_scenario.rs` (tests
there); the binary only talks to the bus.

```toml
name = "mate-theme-apply"
description = "Blue-Submarine applied with «Keep mine» becomes Active"
branch = "fix/mate-theme-apply"      # what it is written for (shown in the report)
language = "en"                      # names below are in this interface language
allow = ["Apply", "Keep mine"]       # the "dangerous" controls this scenario presses
settle = 1.5                         # pause after every action, s (default 1.5)
shots = true                         # a screenshot after every step (default)

[stand]                              # ignored in a live run
env = { XDG_CURRENT_DESKTOP = "MATE" }   # the window's environment on the stand
share = ["~/.local/share/Steam"]     # live paths shown READ-ONLY in the stand HOME
offline = true                       # the window gets no network (bwrap --unshare-net)
expect_blocked = true                # the window will call pkexec (a stub): go on, do not stop

[[stand.file]]                       # a file written into the stand profile first
path = "~/.config/conky/W/conky.conf"   # ~/ or $XDG_{CONFIG,DATA,CACHE,STATE}_HOME/
text = "conky.text = [[W]]"          # {home} {config} {data} {cache} {state} → real paths
exec = false                         # true: mode 0755 — a stub of an outside program

[[stand.store_item]]                 # a store card in the stand's catalog cache
section = "conky"                    # Appearance section key
id = "9000001"                       # store number (pair it with an install log
name = "Robot Store Clock"           # entry in $XDG_CONFIG_HOME/rexon/ocs_installed.json
author = "rexon-robot"               # to make it "installed from the store")

[[step]]
do = "open"                          # a section tab, then a subsection (sidebar row, sub-tab)
section = "Appearance"
sub = "Global Themes"

[[step]]
do = "press"                         # press a button (or click an element with no action)
name = "Apply"
role = "push button"
in = "Blue-Submarine"                # the Apply of THAT card

[[step]]
do = "press"
name = "Keep mine"
window = "dialog"                    # main | dialog | child | any (default)
timeout = 30                         # every finding step waits up to this (default 20 s)

[[step]]
do = "wait"
name = "Active"
in = "Blue-Submarine"
timeout = 90

[[step]]
do = "order"                         # this card comes before its siblings (screen position)
first = "Blue-Submarine"

[[step]]
do = "align"                         # every button at the start of its line, none pushed to the edge
role = "push button"
window = "main"
except = ["Restore"]                 # row actions of a list line up at the row end
```

Steps (`do`): `open` (`section`, `sub`), `press`, `choose` (an option: radio
button, list item, check box; the robot reports whether it shows as selected),
`type` (`text`, then Enter), `key` (`Escape`, `Return`, `Tab`, `space`, arrows),
`wait` (until the element appears; `gone = true` — until it disappears), `assert`
(on screen now, `state = ["checked", "!selected", …]`; `min_width`/`max_width`/
`min_height`/`max_height` — limits of its rectangle in pixels, measured over
AT-SPI: a combo box that must not run across a wide window), `order` (`first`, optional
`names`), `align` (every element of the main window that matches — usually
`role = "push button"` — stands at the start of its line: flush with the text
above it or right after the control before it; the empty gap may not exceed
`max_gap` pixels, default 24; `except` — names not judged, such as the row
actions of a list; an entry ending in `*` is a prefix: `"Disable ·*"` spares the
style rows' «Disable · Bold» but still judges the family's «Disable»), `shot`, `compare` (the picture of an element against a golden one —
see "Visual comparison" below), `sleep` (`seconds`), `note` (`message` — a line into the report
for what the robot cannot check), `journal` (the text areas of the window read as a person
reads them — see "Progress journal" below); on the stand also `click_at`, `remember`,
`changed`/`unchanged` and `log` — see "Desktop stand" below. Every step may have `label`, `timeout`,
`settle` (the pause after its action; `0` when the next step must catch a
short-lived message), `shot = false`, `optional = true` (a failure is reported but does not stop the run)
and `only = "stand" | "live"`.

Finding an element: `name` — the whole name, any of a list, compared without case,
outer spaces, a trailing "…" and the icons around the words ("🎨 Appearance" is
`"Appearance"`, "✅ Active" is `"Active"`); `contains` — a part of the name or
description; `role` — AT-SPI role names (`push button`, `list item`, `check box`,
`radio button`, `page tab`, `label`, `frame`); `in` — the element belongs to the
card/row named so (the smallest container around that name that has a match, and
never across another card's title; `"Title (description)"` picks one of two cards
with the same title — a Steam card's description is its source badge); `window` — `dialog` is any Rexon window but the
main one, `child` — a window of a process Rexon started (the full-screen show).
Only what is on screen counts: an element the toolkit marks SHOWING and VISIBLE
comes first, then one that is VISIBLE inside a shown container (Qt marks the items
inside a grid card "offscreen"); an element with neither — a hidden delegate that
stays in the tree — is never pressed (its states are read again right before the
action). An element that exists but lies below or above the visible part of a
scrolled area is scrolled to. "In view" is decided by the element's RECTANGLE, not
by the toolkit's SHOWING alone: its middle inside the window and the whole of it
inside the visible span of the area that holds it (the vertical scroll bar whose
container in the tree has the element inside). SHOWING is not reliable for the
items of a Qt Quick grid: a live session never marked a card's button SHOWING while
it scrolled into view, and Qt marks cards clipped ABOVE the area SHOWING. A place
is taken only when it held still between two looks (a grid being filled shows
delegates at places they leave a moment later). The scroll itself: the direction
from where the target is now, at every step; a first small step (the mouse wheel
over the area — inside a Rexon window, live with the window activated — or, without
it, the bar's action) measures how far the content moves per unit of the bar's
value; then the value is set over AT-SPI (`CurrentValue`) so the target stands in
the middle of the visible span. One step of the bar's own action is ~10 % of the
list and jumped right over a button (the live failure of 28.11); a target that left
the tree brings a small step back. Each step writes the bar's value, the target's
states and rectangle into the report; a failure dump (`tree-NN-failure.txt`) has
the rectangle of every named element.
An area WITHOUT a scroll bar (a list or a flickable: the Appearance side panel) is
scrolled with the mouse wheel in the target's own column, over the nearest ancestor
that clips the target (or the window when the tree names none); the first notches
measure how far the target moves per notch, the next ones bring it to the middle.
The same wheel takes over when a bar does not move the target in two steps: Qt
Quick flattens the tree, and the bar of the page content passes for the bar of the
side panel next to it.
A card a grid has not created yet is looked for by moving every vertical
scroll bar from the top down; as soon as the target appears in the tree, the
precise scroll above takes over. The view stays where the search ended. Each
attempt is in the actions list of the report. Checking these paths on the stand:
`REXON_A11Y_SCROLL_FROM=1` (no wheel), `REXON_A11Y_IGNORE_SHOWING=in` (SHOWING
ignored for an element of a card — the live case; `=1` — for every target),
`REXON_A11Y_STAND_WM=marco` (a window manager on the stand's display: frames,
reparenting and focus as on a desktop).
Without a window manager nothing keeps a desktop window under the others: the
stand's wallpaper engine maps "waywallen screen" (`_NET_WM_WINDOW_TYPE_DESKTOP`)
over the whole screen after Rexon, and every screenshot came out black. The robot
lowers such windows on the stand's display before each step, each screenshot and
while it waits (the first time goes into the actions list).
The waywallen pages are built from QmlMaterial controls — plain items, not Qt Quick
Controls — which publish no role, name or action to AT-SPI: a vendor button is
missing from the tree or shows as a nameless `filler`. The controls declared in our
own shell (`qml_ui/PageHost.qml`: Plugins, Settings, About; `AboutWaywallenPage.qml`)
set `Accessible.*` themselves; the ones inside the vendor pages wait for QmlMaterial
upstream.
A page of Appearance holds as many cards as the window shows: in a small window a
theme may be on another page — search for it first (`do = "type"` into the search
field), as a person would.

Names are those of the interface language. `language = "en"` (or `--language`)
runs the stand window with `LANGUAGE=en`: English names do not change with
translation work, so scenarios are written in English. In a live run the window
keeps its language; give alternatives (`name = ["Special Delivery", "Специальная
доставка"]`) for what comes from outside (Steam titles).

The first scenarios: `mate-theme-apply` (fix/mate-theme-apply), `steam-owned-movies`
(fix/owned-startup-movies), `steam-screensaver-previews`
(fix/steam-screensaver-previews), `conky-start-stop` (the Start/Stop button of a
Conky widget on the installed tile, the store tile and the store item's details;
it also checks that a conky of the live desktop does not show on the stand),
`conky-store-remove` (the card's Remove of a widget installed from the store
restates the card and the store tile to Install), `aur-wallpaper-previews`
(HD Wallpapers → AUR: system76-wallpapers shows a real wallpaper from its
repository on the tile and in the card; needs the network — the AUR RPC, one
GitHub tree request, raw files), `wallhaven-details` (network;
a Wallhaven card in Russian: our «Метки»/«Страница на Wallhaven» rows, no
translation offer, the picture at least 560 px wide in the card and half the
screen in the large view), `aur-description-translated` (network; an AUR
package description is translated like its comments, with «показать оригинал»).
A scenario written for a branch runs against THAT
branch's window binary (`--window …/wt-<branch>/target-wt/release/rexon-main-window`)
— and the robot from the same or a newer tree.

Staging without the network. `[[stand.file]]` and `[[stand.store_item]]` prepare the
stand profile before the window starts: `conky-start-stop` puts two widgets into
`~/.config/conky`, an install log entry that ties one of them to store item 9000001,
and that item's card into the catalog cache (`ocs_cache.db`, the first page of every
sort order with an empty search, plus fresh details), so Conky Widgets shows the
store tile of a widget "installed from the store" with `offline = true`. conky itself
runs on the stand's Xvfb (the screenshots show the widget's window). The window
counts running widgets by `/proc`, but only those of its own session: the same HOME
and the same `DISPLAY`/`WAYLAND_DISPLAY` (`conky_procs::same_session`), so a conky
of the live desktop is neither shown nor stopped on the stand (`conky-start-stop`
checks the empty strip). Still, "Stop all" is not pressed in scenarios: a stand
widget is stopped by its own button.

A scenario is written for a change, and it stays: one scenario per toggling action
("Start → Stop", "Enable → Disable", "Apply → Active"), so a regression in any of
them shows up in the next run of all of them.

#### Untranslated text and OCR: `untranslated`, `ocr = true`, `scroll`

`do = "untranslated"` fails when the window, in a language other than
English, shows English nobody translated. It walks the tree on screen (names
and descriptions; typed text in fields is skipped) and flags a string by the
rule in `a11y_scenario::looks_untranslated` (tests there): Latin letters only;
URLs, files, numbers, units, acronyms ("FPS", "MSAA") and identifiers are
dropped; what is left is flagged when it is one English INTERFACE word
("Presets", "Apply"), a phrase with lower-case words and an interface word
("Enable audio", "Mouse parallax"), or nothing but interface and function
words ("Frame Rate"). Title Case made of other words ("Deep Space") is a name
and passes. Strings that may stay English: `allow_english = [...]` on the step
and the shared `tools/robot-scenarios/untranslated-allow.txt` (brands; `*` at
an end matches any prefix/suffix). The step looks again every second until the
page is clean or its `timeout` runs out (plugin labels arrive a moment after
the page); the failure lists each string with its role and path in the tree
(`NN-…-untranslated.txt`). An English window passes at once. The audit (no
`--scenario`) runs the same check on every section when the language is not
English and prints "untranslated English" per section and in the summary.

`ocr = true` (on `press`, `wait`, `assert`, `scroll`, `untranslated`; stand
only) reads the SCREEN with tesseract instead of the tree — for the waywallen
pages, which publish nothing to AT-SPI. `name`/`contains` then match a line of
text (`name` — whole words of the line); `press` clicks the middle of the line
(through the same safety door); `untranslated` judges the lines read with at
least 60 % confidence. Two reads are merged: inverted grey with raised contrast
(text on the plain background) and a hard threshold (captions over wallpaper
previews). Needs `import`/`magick` (ImageMagick) and `tesseract`; for the
Russian model put `rus.traineddata` with `eng.traineddata` into
`~/.cache/rexon/tessdata` (or point `REXON_TESSDATA_DIR` at a folder) — the
system package ships only English here, and without the window's language a
Russian label cannot be found by name.

`do = "scroll"` turns the mouse wheel over the target, `notches` down
(negative: up) — for a list without a published scroll bar (the waywallen
details panel: `name = "Отражение"`, `ocr = true`, `notches = 15`).

The first such scenario: `we-tab-translations` (needs the person's Steam
library: `share = ["~/.local/share/Steam"]`; the cards it opens are this
machine's).

#### Progress journal: `journal`, `[[stand.command]]`, `[[stand.privileged]]`

`do = "journal"` (optional `window`, default `main`) reads every non-editable
text area on screen (`text`/`paragraph` over AT-SPI; Qt separates paragraphs
with U+2029, the robot turns them into lines) until it holds still, writes each
into `NN-<step>-journal-K.txt` and judges it by `rexon-core/src/journal_lint.rs`
(tests there) — for ANY progress journal, not one desktop:

* **raw output** — a line made for a machine: `repo/package  1:1.12.0-1.1
  51.96 MiB  15.06 MiB`, or only names, versions and sizes with no words for a
  person; a block of such lines is one finding;
* **counter run** — two or more lines in a row that differ only by a `(k/N)`
  counter (or not at all): "🔧 (1/6) Finishing…" … "🔧 (6/6) Finishing…";
* **count mismatch** — "Installing N packages" ≠ "Total packages: M", and
  "Checking: N packages" ≠ the lines "already installed" + M;
* **plural** — a number and a noun of the dictionary that do not agree
  ("4 пакетов"); Russian for now (`plural_dictionary`), after a preposition
  ("из 21 пакета") the number is not judged.

The counting lines are recognised by the product's OWN messages in the window's
language (`JournalVocab::current`: `check_intro`, `pkg_install_start_message`,
`pkg_total_message`, "already installed"), so a changed wording changes the
check with it.

To get such a journal without installing anything, the stand fakes both ends of
the package manager:

```toml
[stand]
expect_blocked = true                # required by [[stand.privileged]]

[[stand.command]]                    # first in the window's PATH, mode 0755
name = "pacman"                      # not a blocked command, not rexon*
text = '''#!/bin/sh
…answers -Q/-Qq/-Qi/-Sg/-Sp/-Si/-T from its own lists…'''

[[stand.privileged]]                 # what a blocked call answers instead of failing
contains = "rexon_install_"          # … when its arguments contain this
exit = 0
output = '''warning: cosmic-session-1:1.12.0-1.1 is up to date -- skipping
…the log of a real pacman run…'''
```

* the stub of `pkexec` & co. still RUNS NOTHING: it prints `output` and appends
  it to every existing `*.log` file its arguments name (a whole argument, or a
  word of a script passed as one — `pkexec bash -c '… > /tmp/x.log'`), each
  once; any other call stays blocked (126). With an answer the privilege session
  helper is shown owned by the person (a bwrap bind), so the window takes its
  old path — one `pkexec` with the log file in the arguments (rule Z5);
* ⛔ a `[[stand.command]]` must NEVER call the real program — by name it reaches
  itself, and by `/usr/bin/<name>` too under bubblewrap: on 06.12.2026 a fake
  pacman that did so made 12 411 processes and froze the session. Now the fake
  is only first in `PATH` (never bound over `/usr/bin`), sits behind a guard
  (`stand_command_guard`: a nested call of itself exits 125), is tried once with
  `-V` before the window starts (more than 16 processes in its group or 5 s — the
  stand refuses), and the window runs with `RLIMIT_NPROC` = the person's tasks
  + 2048, so a runaway gets fork failures instead of the machine. Keep the fake
  self-contained: a made-up database in the script.

`desktop-repair-journal-cosmic` (COSMIC, 2 of 29 packages missing — the journal
of 06.12.2026) and `desktop-repair-journal-xfce` (XFCE, 8 members of the
xfce4-goodies group missing) run «Проверить / Восстановить» in Russian and FAIL
on 0.1.3: raw table rows, "(k/N) Завершение установки…" runs, "Установка 29
пакетов" for 2, "Проверка: 4 пакета" for 44 + 21, "4 пакетов". They turn green
when the journal is fixed (plan 0.1.4).

#### Visual comparison: `compare`

`assert` measures a rectangle; `compare` looks at the pixels: the picture of an
element (or of the whole main window) against a golden PNG kept in the tree,
within a tolerance. It catches what names and states do not show — a grid that
lost a column, a preview drawn black, a card that shifted by 30 px.

```toml
[[step]]
do = "compare"
label = "Global Themes grid looks as before"
golden = "tools/robot-scenarios/golden/release-0.1.3-mate/global-themes.png"
region = { name = "Menta", role = "list item" }  # or name/role/in on the step itself;
                                                  # neither — the whole main window
tolerance = 0.02         # share of differing pixels allowed (default 0.002 = 0.2 %)
pixel_threshold = 24     # a pixel differs when a channel moves by more (default 24)
mask = [ { x = 0, y = 0, w = 200, h = 40 } ]      # ignored, in the region's pixels
```

The rule lives in `rexon-core/src/visual_compare.rs` (tests there) and knows
nothing about AT-SPI — two RGBA buffers in, a verdict and a diff out:

* a pixel differs when one of R, G, B, A moves by more than `pixel_threshold`
  (antialiasing noise stays under 24, a changed colour or a moved edge does not);
* masked rectangles leave both the count and the total;
* the step fails when differing / compared > `tolerance`;
* a different SIZE fails whatever the tolerance, without scaling: the stand's
  screen and fonts are fixed, so a card that is 12 px wider IS the regression,
  and scaling would blur it into "a few pixels differ".

How the picture is taken (stand only — `compare` defaults to `only = "stand"` and
refuses `"live"`: a live desktop has its own theme, fonts and wallpaper): the
element is found as for `press`, its rectangle is read over AT-SPI, the stand's
screen is captured and the rectangle cut out of it; this repeats every 0.5 s
until two looks in a row are identical (at most 10 s; the report says "steady
after N looks" or "NOT steady"). The report line of the step has the share of
differing pixels, the tolerance, the pixel threshold, the largest difference and
the box around the differences. On a failure the output folder gets
`NN-<step>-actual.png` (what the robot saw) and `NN-<step>-diff.png` (the golden
picture greyed out; red — differs, blue — masked, magenta — only one of the two
pictures has this area).

Golden pictures: `golden` is a relative `.png` path from the root of the tree
that holds the scenario (the folder above `tools/robot-scenarios`), by custom
`tools/robot-scenarios/golden/<scenario>/<what>.png`. They are rewritten only on
purpose:

```bash
$R --scenario tools/robot-scenarios/release-0.1.3-mate.toml --window … --update-golden
REXON_UPDATE_GOLDEN=1 $R --all --window …      # every scenario (the flag works with --all too)
```

With the flag a `compare` step writes what it sees and passes with "golden
created" / "golden updated"; look at the new PNG before committing it. Without
the flag a missing golden file is a FAIL with `NN-<step>-actual.png` and the hint
— a new step never passes against itself. Take golden pictures with the window
binary of the branch they are for, and run the same scenario again without the
flag: it must pass.

What to mask or avoid. The stand draws the same picture twice in a row when
nothing moves (measured: see the numbers below), so the masks are for what
moves by itself:
* a clock or a "N minutes ago" label — mask its rectangle;
* animations: a busy indicator, a pulsing highlight, a GIF or video preview,
  a spinner while a catalog loads — wait until it is gone (`wait … gone = true`,
  `sleep`) or mask it; the steady-look loop waits for a picture that holds
  still, but a looping animation never does;
* the mouse pointer: `import` on Xvfb does not capture it, nothing to mask;
* text antialiasing: by default Qt Quick drew some labels with subpixel
  (coloured) edges and others grey, a different mix on every run — the same
  Settings window differed by 0.03…1.35 % (largest channel difference 90) with
  nothing changed. The stand therefore runs the window with
  `QSG_DISTANCEFIELD_ANTIALIASING=gray` (a scenario's `[stand] env` may override
  it; golden pictures taken with another value will not match);
* hover and focus: the robot's own clicks leave a hovered or focused control —
  compare before pressing, or compare an element away from the last click;
* content from the network (store cards, their order and pictures) changes
  without us — compare local things (installed themes, the Settings page), or
  stage the store with `[[stand.store_item]]` and `offline = true`;
* text in the interface language: golden pictures are taken with the scenario's
  `language`; a changed translation changes the picture (that is a real change).

Measured on the stand (`release-0.1.3-mate`, two runs in a row, 30.11.2026):
with grey text antialiasing, the Menta card (324x285) had 0 differing pixels in
every run against the golden picture of the first, the largest channel
difference 0–3 of 255 (the default `pixel_threshold` of 24 leaves a wide
margin). The whole Settings window (1920x1200) too, except that one run in two
showed a keyboard focus ring on the Desktops tab (0.061 %, difference 174) — the
scenario masks the tab strip. Before the antialiasing fix the same window
failed one run in three.

Games and other windows without buttons. The comparison takes buffers, not
AT-SPI elements, so a frame of a game port is compared the same way:
`visual_compare::compare(&frame, &golden, &params)` with frames captured from
the window (by name or PID) after a sequence of key presses.

#### Desktop stand: clicks on the wallpaper under the icons

`[stand] desktop = "mate"` raises a DESKTOP on the stand instead of the Rexon window
(`rexon-core/src/desktop_stand.rs` decides, the robot runs it): Marco with
compositing (`marco --composite`), Caja's desktop (`caja -n --force-desktop`) and the
waywallen daemon (`/usr/bin/waywallen --no-ui --no-tray --plugin /usr/lib/rexon/engine`)
showing `wallpaper` — a source id of a package the scenario writes with
`[[stand.file]]` under `~/.steam/steam/steamapps/workshop/content/431960/` (the
robot asks the daemon over its control plane to auto-detect the library, rescan
and apply it). Caja runs with its own HOME, dconf, session bus and
`GDK_CORE_DEVICE_EVENTS=1` (under Xvfb GTK takes XTest clicks only from the core
device). The stand's dconf gets `org.mate.background picture-filename=''` (the
packaged default is an unexpanded `${prefix}/…/Stripes.png`: on a fresh profile
Caja retries it without end, one core busy and ~25 MB/s of memory — measured
04.12.2026; the desktop also runs under a 2 GiB data limit),
`draw-background=false`,
`show-desktop-icons=true`, `org.mate.Marco.general compositing-manager=true`:
only with compositing is Caja's icon window 32-bit with transparent empty places,
as on a real MATE desktop.

Which display client the daemon starts is a manifest the stand writes into its
own `$XDG_DATA_HOME/waywallen/displays/x11.toml`: `[stand] display_client`, or
`--display-client PATH` on the command line (it wins; `--all` passes it on);
default — `waywallen-x11` of the daemon's own installation.

```toml
[stand]
desktop = "mate"
wallpaper = "3999999001"

[[step]]
do = "remember"                      # the picture of an area and where every log ends
mark = "a"
area = { x = 560, y = 400, w = 800, h = 400 }

[[step]]
do = "click_at"                      # XTest click: x/y, point = "empty", or an element
point = "empty"                      # an empty spot of the desktop (transparent icon window)
near = [960, 450]                    # … nearest to this point
button = "left"                      # left (default) | middle | right; double = true

[[step]]
do = "changed"                       # the area of "a" differs (within timeout); "unchanged":
mark = "a"                           # it holds still for `seconds` (default 3)
tolerance = 0.05                     # pixel_threshold, mask: as in compare

[[step]]
do = "log"                           # a log of the stand has a line with `contains`
log = "daemon"                       # daemon (with the display client's lines) | desktop | wm |
contains = "pointer button"          # window | xvfb | dbus
mark = "a"                           # only what was written after that remember
gone = true                          # … has NO such line
```

`click_at` with `name`/`role`/`contains` clicks the middle of an element found over
AT-SPI (a desktop icon: Caja is the application the steps look into). `assert …
state = "selected"` also asks the element's container (`Selection.IsChildSelected`):
a GTK icon view — Caja's desktop — keeps the selection there and never marks the
icon itself SELECTED. The point
`"empty"` is read from the icon window's alpha: the nearest spot (on a 4-pixel grid)
with 12 transparent pixels every way. `click_at`, `remember`, `changed`/`unchanged`
and `log` run on the stand only (`only = "live"` is refused): a live run never clicks
at a point of the person's screen. A failed `changed`/`unchanged` leaves
`NN-<step>-after.png` and `NN-<step>-diff.png`; `remember` leaves `NN-<step>-area.png`.

A machine without Marco, Caja, waywallen or the display client SKIPS the scenario:
exit code 5, `SKIPPED (not here)` in the `--all` summary, which does not fail the run.
Time: about a minute (the web renderer starts).

`tools/robot-scenarios/desktop-wallpaper-clicks.toml`: (a) a click on an empty spot
changes the web wallpaper and the client logs a forwarded button; (b) a click on a
Caja icon leaves the wallpaper as it was, logs nothing, and the icon is selected; (c)
a right click on an empty spot opens Caja's desktop menu. The released
`waywallen-x11` 0.4.8 fails (a); the build with the click-through fix passes:

```bash
$R --scenario tools/robot-scenarios/desktop-wallpaper-clicks.toml --out ~/robot-desk
$R --scenario tools/robot-scenarios/desktop-wallpaper-clicks.toml --out ~/robot-desk-fix \
   --display-client ~/build/waywallen-x11-clickthrough/waywallen-x11
```

##### As a person has it: `display_client = "packaged"`, the Rexon window on the desktop

`display_client = "packaged"` (or `--display-client packaged`, which turns any
desktop scenario into this mode) runs only what the installed packages give: the
stand writes no display manifest, `PATH` loses the folders of the live HOME
(`~/.local/bin` with a waywallen AppImage, `~/.cargo/bin`), and a missing client is
not a reason to skip. Before the stand starts the robot decides
(`desktop_stand::packaged_client`): `/usr/bin/waywallen-x11` if a package installed
it; else, with `window = true`, Rexon's own output (`rexon-wallpaper-host --mode
waywallen`, which Rexon registers with the daemon on «Apply»); else the run FAILS
(exit code 3) with "no X11 display client: waywallen-x11 is not installed … —
Wallpaper Engine wallpapers cannot reach the desktop". The decision is in the journal.

`[stand] window = true` puts the Rexon window (`--window`, maximized) over the
desktop, as a person opens it: Rexon starts the daemon itself (its output file
is linked as `daemon.log`, a copy stays after the run), and the wallpaper is picked
in the Wallpaper Engine tab — the stand applies nothing, so no `wallpaper`. The
steps still look into Caja over AT-SPI; the Rexon window is driven with
`ocr = true` (the waywallen pages publish nothing to AT-SPI). Two more steps:

```toml
[[step]]
do = "minimize"                      # the Rexon window, to look at the desktop;
                                     # do = "restore" brings it back
[[step]]
do = "color"                         # >= share of the area is that colour
area = { x = 40, y = 98, w = 100, h = 22 }
color = "#20c040"
pixel_threshold = 48                 # per channel (default 40)
share = 0.8                          # default 0.9; polled until the timeout
```

`[[stand.file]] from = "tools/robot-scenarios/media/robot-green.mp4"` copies a file of
the tree (a path from the tree root, as `golden`) instead of `text`.

The waywallen «Apply» is a QmlMaterial button: not in the tree, and tesseract does
not read its dark label on the light button. The scenarios click it at its place
(`click_at x = 1766, y = 1159`: the bottom of the details panel of the maximized
window on the 1920×1200 stand), after an OCR wait for the panel ("Layout
override"), and check the effect (a display registered, the colour on the desktop).

`desktop-we-wallpapers` (the self-built client) and `desktop-we-wallpapers-packaged`:
Wallpaper Engine → Auto detect libraries → the card of a Workshop video
(`Robot Green Video`, green with a moving white square) → Apply → minimize: the
green is between the Caja icons and on the open desktop, the frames change; then
restore → the picture card (`Robot Magenta`, the waywallen image source,
`~/Pictures/Wallpapers`) → Apply: magenta, holding still.
`desktop-wallpaper-clicks-packaged`: the web wallpaper of `desktop-wallpaper-clicks`
applied from Rexon with packages only, the web page's colour checked on the desktop
before the clicks (a)–(c). Time: about a minute each.

#### All scenarios: `--all`

```bash
R=rust/target/release/rexon-a11y-robot          # in a worktree: target-wt/release/…
$R --all                                        # tools/robot-scenarios of this tree
$R --all=path/to/scenarios --out ~/robot-all --window path/to/rexon-main-window
```

Every `*.toml` of the folder in name order, each by a child robot on a stand of its
own (`--out DIR/<name>/`, the other flags passed on); one crashing does not stop the
rest. At the end a summary (`PASS`/`FAIL`/`STOP (password prompt)`/`BAD SCENARIO`/
`STAND FAILED` per scenario, with the path of its `report.txt`), also written to
`DIR/summary.txt`. Exit code: 0 — every scenario passed; otherwise the most telling
failure: 2 (a bad scenario, or none found), 1 (a stand did not start), 4 (a password
prompt), 3 (a step failed); a scenario skipped for lack of its stand (5) does not
fail it. `--all` never runs live.

⭐ This is the step before merging ANY branch that changes the interface: build
it (`cargo build-app`), run `--all` against its window, read the FAILs. The core
tests do not see a button whose text was not recomputed (29.11.2026: a Conky
widget's button stayed at "Start" after starting, all core tests green); the robot
does. Time on the stand: about 25 s for `conky-start-stop`, a few minutes for all.

#### Safety

⛔ Every action goes through one door, `a11y_scenario::action_allowed` (tests:
`cargo test-core`):

* without a scenario — section tabs; focus; text only into a field whose name says
  "search"/"поиск"; Press only on a button whose name says "search"/"найти";
* with a scenario — also ordinary buttons and fields; a control whose name has
  install/remove/apply/reset/… (`DENY_WORDS`) only when the scenario lists it in
  `allow` (the same name; `"Apply without*"` — a prefix). In a window whose title
  has such a word, every button but Cancel/Close/No/Back must be listed;
* never: a `password text` field, a window that looks like a password prompt
  (polkit, "Authentication", "пароль"…), an element of another program. `allow`
  cannot list a password prompt;
* a key that activates something (Return, KP_Enter, Space — `ACTIVATING_KEYSYMS`,
  of a `key` step, the Enter after `type`, the Space on a tab) is a press of what it
  lands on: the focused element (a text field — as typing into it) and, for
  Return, every default button of the window must pass the same door
  (`key_allowed`); with no focused element seen the key is refused. Escape, Tab and
  the arrows pass.

The robot never types a password and never answers a polkit window. When a step
reaches one, the run stops with code 4 and says where. On the stand that is the
moment the window runs `pkexec`/`sudo`/`paru`/`yay`/… — they are stubs there (see
below), so a step that would install a package stops at that point; a scenario
for the stand keeps installation out of its steps (`only = "live"` for those). A scenario that checks how the window handles the failed
privileged step (the desktop operation window, `desktop-install-details`)
declares `[stand] expect_blocked = true`: the stub call is written into the
actions list and the run goes on (`a11y_scenario::blocked_call_stops`; a live
run stops anyway, and a password WINDOW stops every run).

The stand (default) — nothing on the live desktop is touched:

* its own X server: `Xvfb` on a free display number (`:140` and up), the window is
  invisible, synthetic key presses and clicks (XTest through the AT-SPI registry)
  go only there; screenshots are of that screen;
* its own session bus (`dbus-daemon --session`) and its own accessibility bus (a
  second `dbus-daemon` with the at-spi2 configuration at a fixed address, the
  registry exec-activated on it — the `org.a11y.Bus` launcher is not used: built
  with dbus-broker it activates the registry through the systemd user manager, which
  a private bus does not have); no system bus (`DBUS_SYSTEM_BUS_ADDRESS` points to
  nothing), so nothing reaches polkit;
* its own profile: `HOME`, `XDG_{CONFIG,DATA,CACHE,STATE}_HOME`, `XDG_RUNTIME_DIR` in
  `$TMPDIR/rexon-a11y-<pid>`, removed at the end; the first-run wizard
  (`REXON_FIRST_RUN=never`) and the tutorial (`onboarding_enabled=false`) are off.
  Applying a theme there writes only into that profile (dconf of the private bus);
* bubblewrap (`bwrap`): the window sees the whole system as it is, but the live HOME
  READ-ONLY; `[stand] share` paths are bound read-only into the stand HOME;
  `pkexec`, `sudo`, `su`, `run0`, `doas`, `paru`, `yay`, `pikaur`, `trizen`, `pamac`
  are replaced by a stub (also in `PATH`) that writes the call into the report and
  fails. Without `bwrap` the stand still runs (only the `PATH` stubs), and says so;
* Qt: `QT_QPA_PLATFORM=xcb`, `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1` (the offscreen
  platform has no accessibility bridge), the accessibility bus address is exported
  as `AT_SPI_BUS_ADDRESS`.

Live (`--live`) — the robot drives the window on the person's own desktop:

```bash
$R --live --i-understand-this-changes-the-desktop \
   --scenario tools/robot-scenarios/mate-theme-apply.toml \
   --window path/to/another-worktree/target/release/rexon-main-window
```

* only with a scenario and only with both flags (`a11y_scenario::live_gate`);
  `[stand]` and `only = "stand"` steps are skipped;
* the accessibility bus of the session; if accessibility is off
  (`org.a11y.Status.IsEnabled`), it is switched on for the run and put back after —
  on every way out, a failed connection right after the switch included
  (`a11y_scenario::switch_on_for_run`);
* the robot attaches to a running Rexon window (with `--window`: the process of
  that binary) or, when none runs, starts `--window` with
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1` (and `LANGUAGE` of the scenario) and leaves it
  running. A Rexon started earlier WITHOUT accessibility takes a new start over
  (one instance): close it first, or start it yourself with
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON=1`;
* it acts only on elements of Rexon's own windows; keys and clicks (clicks only for
  elements without an action, and only at a point inside a Rexon window) are sent
  only while a window of Rexon or of a process it started (the full-screen show)
  is the active one — on X11 by `_NET_ACTIVE_WINDOW` and the process tree. When
  another program is in front, the robot first activates a Rexon window itself
  (`xdotool windowactivate`, only Rexon's own windows: the window of a child
  process first, then a dialog, then the main one); outside X11 the step fails
  instead of typing into another program;
* screenshots are of Rexon's windows only (`import -window <id>` for the windows of
  Rexon and of its child processes, found by `xdotool search --pid`) — never the
  screen; on Wayland there are none;
* a polkit window (on the bus, by title, or an X window of class `polkit`) or a
  password field stops the run: code 4, the prompt is left to the person.

What AT-SPI shows of the window. Qt Quick Controls (`Button`, `TabButton`,
`TextField`, `CheckBox`, `ItemDelegate`…) publish role and name by themselves (name
= `text`). A plain `Text`, `Rectangle`, `MouseArea`/`TapHandler` publish NOTHING.
Closed in the shared components, so every section gets them:

* `RexonText` — static text named by its words (markup removed): card titles,
  status lines and toasts ("Startup movies available: 9") are readable;
* `RexonTextField` — Qt publishes the placeholder only as the description; the
  placeholder is now also the accessible name;
* `RexonButton`, `RexonDangerButton` — a label made only of symbols ("🔍", "✕",
  "🗑️") takes the (already translated) tooltip as its accessible name: its own,
  or that of the wrapper item (a disabled button does not catch hover, so the
  tooltip often hangs on the wrapper);
* `RexonZoomArea` (the magnifier) — a button named by its tooltip ("Open large
  view") with the Press action, also while the badge is hidden;
* pictures — the Appearance card's picture and the large view (`RexonImageViewer`)
  publish an element of role `graphic` (older AT-SPI: `image`) whose rectangle is
  the picture AS DRAWN, not its frame: the card's is named by the card
  ("5120 × 2880"), the large view's "Large view: <card>". An `assert` with
  `min_width`/`min_height` on it checks that a picture fills its place — a
  300 px thumbnail in the middle of a 600 px frame or of the screen fails it;
* the cards — an Appearance tile and `SteamMediaCard` are list items named by the
  theme / clip, selected when current, Press opens/chooses; the card's buttons and
  badges are inside it (`in = "<card>"` finds them); the star and delete marks of a
  Steam card are buttons named by their tooltips;
* the Appearance sidebar rows — `ItemDelegate`s with a drawn label: named by it;
* the section tabs (`MainWindow.qml`) — a `TabButton` has only the focus action;
  `Accessible.onPressAction` adds the standard "Press";
* the windows of the C++ shim (`cpp/rexon_ext_dialogs.cpp`, e.g. the yes/no window
  `rexon_ext_confirm`) — top-level windows of the Rexon process with their title
  as the name; the drawn buttons are buttons (named by their labels, Press
  answers), the text is static text. A drawn choice window does the same: options
  are radio buttons, a box a check box. While such a window is open, the click
  that opened it gets no D-Bus reply (the window runs its own event loop inside the
  handler): the robot takes a 5 s silence after Press as "a modal window opened"
  and goes on;
* QML windows opened by a page (`Popup`/`Dialog` inside the main window) are part
  of the main window's tree, not separate windows: find them with `window = "main"`
  or `"any"`, not `"dialog"`.

A bare `MouseArea`/`TapHandler` needs `Accessible.role`, `Accessible.name` and
`Accessible.onPressAction` (as in `DayNightSection.qml`, `ConkyScreenMap.qml`), the
name from a string that is already translated.

Inspecting by hand: Accerciser (GUI tree browser) shows the same tree; KDE's
selenium-webdriver-at-spi drives the same AT-SPI interfaces from Python tests.

---


## References: one entry point for everything

There are more than two hundred references in the tree, and they used to be updated in four different
ways. Now there is one entry point — `scripts/rexon-golden-update`:

```
scripts/rexon-golden-update --check   # writes nothing, says what diverged (code ≠ 0)
scripts/rexon-golden-update           # updates everything and prints the delta for each file
scripts/rexon-golden-update --list    # the table "reference → what updates it"
```

The run honestly splits references into three kinds: captured from the code, requiring a LIVE
waywallen daemon (or `lrelease`), and not recapturable at all. The second kind
without its prerequisites must say "NOT CHECKED" and name the reason — there is no silent
skip here. The full map with reasons is `docs/golden_reference_map.md`.

## Updating the vendored waywallen QML — one command

The directory `rexon/qt_wallpaper_engine/qml_ui/waywallen/ui` is not edited by hand:
`scripts/sync-waywallen-qml.py` rebuilds it as a whole.

```
scripts/sync-waywallen-qml.py --ref v0.3.9   # take a new upstream release
scripts/sync-waywallen-qml.py --check        # 0 — the tree matches, 3 — it diverged
scripts/sync-waywallen-qml.py --git https://github.com/hypengw/waywallen --ref v0.3.9
```

In one run it: puts `ui/qml`, `ui/i18n` and the vendored `ui/assets`
byte for byte from the tag; GENERATES `ui/qmldir` from their `ui/build.lua` (there are no handwritten
lines there); applies our series
`waywallen/patches/NNNN-*.patch`; writes out `ui/QML_MATERIAL_PIN` —
the `Qcm.Material` revision from `lito.lock` of the same release, which
`tools/build_qml_material.sh` picks up; prints the names of `W.*` types that the
vendored QML calls but our module does not register (exit code 4).

A patch that does not apply is a real conflict; the tree stays as it was, code 1.
To add your own change: edit the file in `ui/`, take a `git diff` of it
and put it into `patches/` under the next number.

⚠️ After a sync, rebuild `Qcm.Material` — the pin may have moved:
`tools/build_qml_material.sh`.

## After updating the vendored waywallen QML

The labels of the vendored pages are translated by the VENDORED catalogs
`data/qt_wallpaper_engine/qml_ui/waywallen/ui/i18n/waywallen_<language>.ts`
(waywallen 0.6.1: ru, de, zh_CN, fr, es, uk; the whole catalog is taken) — they are vendored together with `ui/qml`, from the same
commit as the one in `ui/UPSTREAM_TAG`. We have no label dictionary of our own and do not need one:
a translation of someone else's program is fixed IN THAT PROGRAM (otherwise nobody but us
gets it, and it drifts away from the original).

After updating the vendor, update **both** directories, `ui/qml` and `ui/i18n`, and rebuild
the catalog:

```
scripts/rexon-golden-update waywallen_qm   # each .ts → its own waywallen_<language>.qm
cargo test -p rexon-core --test remote_l10n_parity
```

The test turns red if the catalog and `ui/qml` diverged, and says in which direction:
vendored strings without a translation (the customer will see English) or catalog
entries that are no longer in `ui/qml`. If a vendor string is new and untranslated,
the translation is submitted to waywallen so that everyone gets it.

## Test stand for the privilege session helper ("one password per launch")

The privileged part (`rust/rexon-core/src/privilege/`, the binary
`rexon-priv-helper`) is tested without root, without `pkexec`, without a real
`pacman` and without a GUI — on three levels:

1. **Unit tests** of the `privilege/*` modules — in the regular `cargo test-core`.
2. **The helper as an ordinary process** — `tests/priv_stand.rs` + the binary
   `rexon-priv-stand`. The window is a real `privilege::client::Client`; the test's "pkexec
   shim" starts the helper with the socket on fd 0/1 and `PKEXEC_UID`, like
   pkexec after the password. The helper is the same `helper::run_session`, but with a "dry"
   `RootIo`: programs are not started, their argv is written to the stand log, files
   land under the root prefix `<stand>/root`. logind, the clock and the sleep counter are
   stand files (`session`, `clock_ms`, `slept_ms`), read by the real
   `LogindWatch` and `Revoker`. Scenarios: several operations with one password;
   closing the window (EOF) — exit; EOF and revocation in the middle of an operation — it is
   carried through; lock, 15 minutes of idle, sleep, an inactive session — new
   commands do not go through on the old right (a new password is needed); refusal for the permanent ones
   (`linux-cachyos`, `mesa`, `glibc`, `systemd`) and for the packages of the current desktop;
   a foreign build before the password and in the handshake (`BuildMismatch`, sticky); a foreign
   logind session; a foreign peer on the socket and the socket being inherited by the window's children.
3. **User namespace** — `tests/priv_userns.rs`: the REAL
   `rexon-priv-helper` (live `LiveRootIo`) as uid 0 in `unshare -r --mount`.
   `packaging/test/priv-ns-enter.sh` bind-mounts substitute `/usr/bin`
   (the scripts `pacman`, `loginctl`, `systemctl`), `/etc`, `/usr/share`,
   `/var/tmp` — only the helper sees them, nothing changes on the host.
   Real files are checked: SDDM theme permissions (0644/0755), a symlink in place of
   the destination is replaced rather than written through, archives with a symlink, `..` and
   an absolute path are rejected (`openat2`), work directories are cleaned up;
   the environment and descriptors of the helper's programs (clean, without the window socket); EOF
   in the middle of a transaction; `PR_SET_PDEATHSIG` (the window thread died, the socket is open).
   No `unshare`, or the kernel does not allow the namespace — the test writes
   "ПРОПУЩЕНО (стенд уровня 3): <причина>" ("SKIPPED (level 3 stand): <reason>") and does not fail.

```
scripts/priv-stand                  # levels 2 and 3 (via build-queue)
scripts/priv-stand --release-check  # + the release rexon-priv-helper contains no stand strings
scripts/priv-stand -- screen_lock   # only tests with this word in the name
# the same by hand:
BUILD_QUEUE_SLOTS=1 scripts/build-queue test -p rexon-core --features stand --test priv_stand --test priv_userns
```

⛔ The `stand` feature is for the stand only: the `rexon-priv-stand` binary and the
`priv_stand` test do not build without it (`required-features`), the package and
`cargo build-app` do not enable it. The stand code lives ONLY in
`src/bin/rexon-priv-stand.rs`: the library and the real helper do not
change with the feature. The guard is `priv_userns::stand_code_stays_out_of_release` (it also runs in
the regular `cargo test-core`).

4. **VM** (real pkexec, polkitd, logind, PLM) and the final acceptance with the package —
   per the plan, outside this stand.

## Pre-flight checks (mandatory after an edit)

After every edit:
- `.py` → `python3 -m py_compile <file>` (+ if installed — `ruff check <file>`)
- `.qml` → `scripts/qmllint-check <file>`
- `.rs` → `cd rust && cargo build-app` (a bare `cargo build` will not rebuild the tabs — see the section on the trap above)
- `.cpp/.hpp` → diagnostics in the IDE (clang LSP); a full CMake build — by hand
- screenshot-based regression → `scripts/image-diff new.png reference.png`
- before a push that touches build scripts, dependencies or `.github/workflows/ci.yml` → `scripts/ci-local --job app` (or `--job all`): the CI jobs from ci.yml in a clean `archlinux:latest` podman container, read-only tree, target in `~/build/ci-local`. A locally green build is not enough: on 27.11.2026 CI failed for lack of qt6-shadertools, which the developer machine had

---
