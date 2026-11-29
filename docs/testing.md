# How to test Rexon

Building, tests, test stands and debugging: what to run and what to look at.

## ⚠️ Rust build: a bare `cargo build --release` does NOT build the tabs

The first thing to know before any UI measurement.

`rust/Cargo.toml` sets `default-members = ["rexon-core"]` — on purpose,
so that a bare `cargo test` of the core does not pull in Qt6 (rexon-gui, rexon-qt-filter on
cxx-qt). The flip side: **a bare `cargo build --release` builds the core alone**, reports "Finished" within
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
cargo test-core          # core tests: no Qt
```

Check with your own eyes, not by the word "Finished":

```bash
ls -la --time-style=+%H:%M rust/target/release/rexon-main-window
```

Why the splash is a separate command. `rexon-splash-overlay` pulls in its own stack
(wayland/EGL). When it ends up in ONE cargo run together with
`rexon-gui`, the feature unification of shared dependencies (libc, rustix, bitflags, log…) changes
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
# Running the application
rexon                         # Single Qt window (default)
rexon --tray                  # straight to the system tray, no window (start at login)
rexon --desktops-qt           # standalone Qt tab "Desktops"
rexon --compare-qt            # "DE comparison"
rexon --appearance-qt         # "Appearance"
rexon --extensions-qt         # "Extensions"
rexon --settings-qt           # "Settings"
rexon --recover-kde           # emergency rollback of the KDE theme

# The main window whose OWNER is Rust (a separate entry point for developers).
# There are no widgets: QGuiApplication + ApplicationWindow in QML.
rust/target/release/rexon-main-window                    # the whole window
rust/target/release/rexon-main-window --section=steam    # straight to the given section
rust/target/release/rexon-main-window --section=appearance/screeneffects  # an "Appearance" section
QT_QPA_PLATFORM=offscreen rust/target/release/rexon-main-window --selftest
#   0 — checks passed, 1 — failure (prints REXON-MAINWINDOW-FAIL lines),
#   2 — the window did not report within 30 s. Bite-check of the stand: the same run with
#   `--section=steam` MUST turn red — that section has no page yet.

# Wallpaper host (standalone; the other types are drawn by the waywallen engine).
# Wallpapers are shown by a binary of the rexon-gui crate.
# One host for video and web: the mode is `--mode video|web` (without the flag — video).
rust/target/release/rexon-wallpaper-host --mode video /path/to/video.mp4 [--windowed]
rust/target/release/rexon-wallpaper-host --mode video /path/to/wallpaper_dir  # WE wallpapers with project.json
rust/target/release/rexon-wallpaper-host --mode video /path/to/video.mp4 --selftest
rust/target/release/rexon-wallpaper-host --mode web /path/to/index.html --selftest  # code 5 — the page did not load

# Forced X11 mode (for debugging the fallback on a Wayland machine)
env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE QT_QPA_PLATFORM=xcb \
    rust/target/release/rexon-wallpaper-host --mode video /path/video.mp4 --windowed -v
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
acts like a person (switches section tabs, types into the search field,
presses Enter and search buttons, chooses in windows, presses keys,
and moves through controls with Tab) and writes down what it could
not find. It has two jobs:

* the **audit** (no `--scenario`): every section tab, the search field, the search button, a Tab walk; the report lists controls without a name, controls that cannot take keyboard focus, and clickable things without a role;
* a **scenario** (`--scenario FILE`): the steps of a live check of a change — "open Appearance → Global Themes, press Apply on Blue-Submarine, answer the window, check that the card says Active" — with a journal and a screenshot of every step. This is how a fix is checked without a person clicking through it.

```bash
cd rust && cargo build-app                     # builds the robot next to the window
R=target/release/rexon-a11y-robot         # in a worktree: target-wt/release/…
$R                                             # audit, all sections, report in ~/.cache/rexon/a11y
$R --sections=appear,steam --language en --out ~/a11y
$R --scenario tools/robot-scenarios/mate-theme-apply.toml \
  --window ../wt-appearance-fix/target-wt/release/rexon-main-window --out ~/robot-mate
#   --window <path>    the window binary (default: rexon-main-window next to the robot)
#   --language <lang>  the interface language of the window (LANGUAGE), e.g. en
#   --keep-size        stand: keep the window at its own size (not spread over the
#                      screen) — checks scrolling, as on a desktop with a small window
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
`tree-NN-failure.txt` — what was on screen when a step failed. Both:
`window.log`, `dbus.log`, `xvfb.log`.

Exit codes: 0 — the audit finished (findings do not fail it) / every scenario step
passed; 1 — the stand could not start or the window never appeared on the
accessibility bus; 2 — bad arguments or a bad scenario; 3 — a scenario step
failed; 4 — the scenario reached a password prompt and stopped.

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
do = "wait"                           # until the element appears
name = "Active"
in = "Blue-Submarine"
timeout = 90

[[step]]
do = "order"                         # this card comes before its siblings (screen position)
first = "Blue-Submarine"
```

Steps (`do`): `open` (`section`, `sub`), `press`, `choose` (an option: radio
button, list item, check box; the robot reports whether it shows as selected),
`type` (`text`, then Enter), `key` (`Escape`, `Return`, `Tab`, `space`, arrows),
`wait` (until the element appears; `gone = true` — until it disappears), `assert`
(on screen now, `state = ["checked", "!selected", …]`), `order` (`first`, optional
`names`), `shot`, `sleep` (`seconds`), `note` (`message` — a line into the report
for what the robot cannot check). Every step may have `label`, `timeout`,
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
A card a grid has not created yet is looked for by moving every vertical
scroll bar from the top down; as soon as the target appears in the tree, the
precise scroll above takes over. The view stays where the search ended. Each
attempt is in the actions list of the report. Checking these paths on the stand:
`REXON_A11Y_SCROLL_FROM=1` (no wheel), `REXON_A11Y_IGNORE_SHOWING=in` (SHOWING
ignored for an element of a card — the live case; `=1` — for every target),
`REXON_A11Y_STAND_WM=marco` (a window manager on the stand's display: frames,
reparenting and focus as on a desktop).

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
(fix/steam-screensaver-previews). A scenario written for a branch runs against THAT
branch's window binary (`--window …/wt-<branch>/target-wt/release/rexon-main-window`)
— and the robot from the same or a newer tree.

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
for the stand keeps installation out of its steps (`only = "live"` for those).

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
  or `"any"`, not `window = "dialog"`.

A bare `MouseArea`/`TapHandler` needs `Accessible.role`, `Accessible.name` and
`Accessible.onPressAction` (as in `DayNightSection.qml`, `ConkyScreenMap.qml`), the
name from a string that is already translated.

Inspecting by hand: Accerciser (GUI tree browser) shows the same tree.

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
- `.qml` → `scripts/qmllint-check <file>`
- `.rs` → `cd rust && cargo build-app` (a bare `cargo build` will not rebuild the tabs — see the section on the trap above)
- `.cpp/.hpp` → diagnostics in the IDE (clang LSP); a full CMake build — by hand
- screenshot-based regression → `scripts/image-diff new.png reference.png`

---
