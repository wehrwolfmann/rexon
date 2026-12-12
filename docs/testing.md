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
rexon --recover             # emergency look rollback on any supported desktop (--recover-kde: old synonym)
                            # ⛔ never on the owner's live session — on a stand only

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

### Accessibility robot: `rexon-a11y-robot` (the Brighella engine)

The robot's engine is **Brighella** (github.com/wehrwolfmann/brighella), a
project of its own shared with other applications. Every ability of
the robot — AT-SPI access, clicks and keys, scrolling, screenshots and picture
comparison, the plain and the desktop stand, the scenario format, the safety
door, reports, `--all` — lives there, and so does its reference:
**Brighella's [`robot.md`](https://github.com/wehrwolfmann/brighella/blob/main/docs/robot.md)** (running it, output and exit codes, the scenario
format, untranslated text and OCR, the progress journal, visual comparison, the
desktop stand, `--all`, safety). Rexon keeps:

* the scenarios, `tools/robot-scenarios/*.toml` (with `golden/`, `media/` and
  `untranslated-allow.txt`);
* `rust/rexon-robot/` — the binary `rexon-a11y-robot`: Brighella with the facts
  about Rexon it asks for (`impl brighella::App`): the window binary, a profile
  without onboarding, `[[stand.store_item]]` as catalog cache pages, the
  waywallen daemon's paths and protocol, the journal vocabulary
  (`rexon-core/src/journal_lint.rs`), `{rexon_version}`.

⛔ A new ability of the robot goes into Brighella, never into `rexon-robot` or
the core; then `rev` in `rust/rexon-robot/Cargo.toml` moves forward. The old
environment variables (`REXON_UPDATE_GOLDEN`, `REXON_A11Y_*`, `REXON_TESSDATA_DIR`)
still work; the new names are `BRIGHELLA_*`.
`cargo test-robot` parses every scenario of the tree with Rexon's facts.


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
#                      picture (also REXON_UPDATE_GOLDEN=1), see Brighella's robot.md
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
`name`; `cargo test-robot` parses every file there). The format and every step
are described in Brighella's [`robot.md`](https://github.com/wehrwolfmann/brighella/blob/main/docs/robot.md). A scenario written for a branch
runs against THAT branch's window binary
(`--window …/wt-<branch>/target-wt/release/rexon-main-window`) — and the robot
from the same or a newer tree. A scenario is written for a change, and it stays:
one scenario per toggling action ("Start → Stop", "Enable → Disable",
"Apply → Active"), so a regression in any of them shows up in the next run of
all of them.

Scenarios on the person's real Steam (`tools/robot-scenarios/brighella/*-live*.toml`):
`[stand] share` shows `~/.local/share/Steam`, `~/.steam` and Rexon's cache of the
account (`$XDG_CACHE_HOME/rexon/steam_profile_inventory_*.json`, the background
pictures, `$XDG_DATA_HOME/rexon/steam-shop-movies`) READ-ONLY, with `offline = true`:
the window reads the account as it is, writes nothing into Steam or the live cache
and sends nothing to Steam (no WebAPI token leaves the machine); `allow = []`, so
nothing is applied or saved. `steam-screensaver-beside-live` (the Rexon settings
stand right of the large card: `position`), `steam-showcase-live-background` (a
bought background in the preview, right of the settings and inside the window:
`position`, `not_blank`), `steam-item-titles-live-en` / `-ru` (no Cyrillic in an
English window: `script`; Steam's Russian titles in a Russian one). On a machine
without a Steam account they fail on "not found".

#### Wallhaven comments: a real member page for the fixtures

The member markup in `rust/rexon-core/tests/data/wallhaven/*_reconstructed.*`
is rebuilt from the site's script — Wallhaven shows comments only to
signed-in members. To replace it with a real page, sign in once in the card
(«Sign in to Wallhaven») of a window started with

```bash
REXON_WALLHAVEN_SAVE_PAGES=~/wallhaven-pages rust/target/release/rexon-main-window
```

and open a picture with comments: the page (`page-<id>.html`) and the replies
answers (`replies-<id>-<n>.json`) are written there with the form token
replaced by `REDACTED` (`wallhaven_comments::redact`). Look through them for
anything personal (the user name in the header) before they go into the tree.


#### All scenarios: `--all`

```bash
R=rust/target/release/rexon-a11y-robot          # in a worktree: target-wt/release/…
$R --all                                        # tools/robot-scenarios of this tree
$R --all=path/to/scenarios --out ~/robot-all --window path/to/rexon-main-window
```

Every `*.toml` of the folder and of its folders one level down (the Steam scenarios
on the person's real account, `brighella/*-live*.toml`) in name order, each by a
child robot on a stand of its own (`--out DIR/<name>/`, the other flags passed on);
there is one robot for all of them, `rexon-a11y-robot` — the plain `brighella`
binary lacks Rexon's facts (profile, catalog cache, `{rexon_version}`); one crashing does not stop the
rest. At the end a summary (`PASS`/`FAIL`/`STOP (password prompt)`/`BAD SCENARIO`/
`STAND FAILED` per scenario, with the path of its `report.txt`), also written to
`DIR/summary.txt`. Exit code: 0 — every scenario passed; otherwise the most telling
failure: 2 (a bad scenario, or none found), 1 (a stand did not start), 4 (a password
prompt), 3 (a step failed); a scenario skipped for lack of its stand (5) does not
fail it — nor one whose `[stand] share` this machine lacks (no Steam account).
`--all` never runs live.

⭐ This is the step before merging ANY branch that changes the interface: build
it (`cargo build-app`), run `--all` against its window, read the FAILs. The core
tests do not see a button whose text was not recomputed (29.11.2026: a Conky
widget's button stayed at "Start" after starting, all core tests green); the robot
does. Time on the stand: about 25 s for `conky-start-stop`, a few minutes for all.


#### What Rexon publishes on the accessibility bus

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
commit as the one in `ui/UPSTREAM_TAG`. Exception: `waywallen_pl.ts` is taken ahead of the tag from upstream
`main` (waywallen#468, merged after 0.6.3); the next tag carries it, and until then
`scripts/rexon-vendor-update` reports it as an extra file — do not let a re-sync of 0.6.3 delete it. We have no label dictionary of our own and do not need one:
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

## The PackageKit way of installing desktops

Who installs desktop packages is the core's decision
(`rust/rexon-core/src/packagekit.rs`, `choose_backend`): Arch outside a Snap —
always pacman; inside a Snap and on Fedora, openSUSE and the Debian family — the
PackageKit service, when it answers on the system bus; otherwise the native
manager under `pkexec`. Levels:

1. **Unit tests** — the choice, resolving, the simulation, progress lines and
   failure texts (`packagekit::tests`), and the executor on a scripted service
   (`system_de_exec::tests::packagekit_way`): Arch never asks the bus, Fedora
   with and without the service, comps groups, Snap, a conflict, a refused
   password, a removal that would take a vital package, a package another
   program still needs (`RequiredBy`). In `cargo test-core`.
2. **A real service** — `tests/packagekit_live_stand.rs`. It installs and
   removes REAL packages, so it runs only with `REXON_PK_STAND=1`, on a
   disposable machine; elsewhere it says «НЕ ПРОВЕРЕНО» and passes. Build the
   binary (`scripts/build-queue test -p rexon-core --test packagekit_live_stand
   --no-run`), copy it into the VM and run it there as root (the whole way) and
   as a user without a password window (`REXON_PK_STAND_EXPECT=fail`: the
   refusal must come back with the password text, not hang). Knobs:
   `REXON_PK_STAND_DE` (default `sway`), `REXON_PK_STAND_OP=install|remove|audit`,
   `REXON_PK_STAND_CURRENT` (the session's desktop removal must leave alone,
   default `gnome`; on LMDE `cinnamon-mint`).
   `audit` changes nothing: it resolves the set of every desktop for the
   machine's family through the service and prints the names its repositories
   lack — a stale name of the core's database breaks the native way as well.

## The snap (strict confinement)

The snap recipe (`snap/snapcraft.yaml`, kept out of the public sources until
the snap is published) packs the released AppImage of the same version. Inside the snap
Rexon knows where it runs (`self_locate::in_snap`: `SNAP` is set AND the binary
lies inside it) and changes three things: privileged commands are refused
with words by the shared launcher (`utils::run_direct`), the host's
distribution is read under `/var/lib/snapd/hostfs` or, where the strict
policy denies that (Ubuntu 24.04 does), taken from PackageKit's `DistroId`,
and "is this package installed" is asked from PackageKit
(`SystemIo::pkg_installed_by_service`).
Desktop install and removal go through PackageKit only; without it the window
says whether the `packagekit-control` plug is not connected (`snapctl
is-connected`) or the service is missing. Unit tests:
`system_de_exec::tests::packagekit_way::snap_*`.

Build and check, never on the developer machine (snapcraft is not packaged
for Arch, and the check installs packages): an Ubuntu 24.04 VM from its cloud
image, the AppImage put into `snap/local/`, then `snapcraft pack
--destructive-mode` inside the VM. For the live check build
`tests/packagekit_live_stand.rs` in an `ubuntu:24.04` container (the glibc of
core24), add it to an unpacked copy of the snap as one more app with the same
plugs, `snap pack` it, and run it as an ordinary user under `pkttyagent`:
first without the plug (the permission text), then after `snap connect
rexon:packagekit-control` (install, a second install = check, removal).

## Pre-flight checks (mandatory after an edit)

After every edit:
- `.py` → `python3 -m py_compile <file>` (+ if installed — `ruff check <file>`)
- `.qml` → `scripts/qmllint-check <file>`
- `.rs` → `cd rust && cargo build-app` (a bare `cargo build` will not rebuild the tabs — see the section on the trap above)
- `.cpp/.hpp` → diagnostics in the IDE (clang LSP); a full CMake build — by hand
- screenshot-based regression → `scripts/image-diff new.png reference.png`
- before a push that touches build scripts, dependencies or `.github/workflows/ci.yml` → `scripts/ci-local --job app` (or `--job all`): the CI jobs from ci.yml in a clean `archlinux:latest` podman container, read-only tree, target in `~/build/ci-local`. A locally green build is not enough: on 27.11.2026 CI failed for lack of qt6-shadertools, which the developer machine had

---
