//! Real frames of boot splash (Plymouth) themes for the "Appearance" tiles.
//!
//! Many system Plymouth themes have no picture of their own (Details, Text,
//! Script, Solar, Spinfinity…), and a sample drawn from their files is a guess.
//! Plymouth itself ships an X11 renderer (`renderers/x11.so`, meant for
//! debugging themes): with it the daemon draws the splash into an ordinary X
//! window. Rexon runs the real daemon with the real theme on its own invisible
//! Xvfb and takes the frame.
//!
//! ## Why it is safe without root
//!
//! `plymouthd` refuses to start unless its effective uid is 0. It is started in
//! a fresh user namespace (`unshare --map-root-user --net --mount`): inside it
//! the uid is 0, outside it is still the person — no file, device or process
//! that is not theirs becomes reachable. The namespace also isolates the rest:
//!
//! * **network namespace** — the daemon's control socket is an abstract Unix
//!   socket (`/org/freedesktop/plymouthd`), and abstract sockets belong to the
//!   network namespace. The `plymouth` client calls made here reach only this
//!   daemon, never a real `plymouthd` that may be running on the machine, and
//!   a real client cannot reach this one;
//! * **mount namespace** — `/run/plymouth` gets an empty tmpfs (the daemon's
//!   state and, for a theme outside the system directory, a link to it);
//!   `/dev/dri` gets an empty tmpfs and every `/dev/fb*` is covered with
//!   `/dev/null`: should the X11 renderer fail, the daemon falls through to the
//!   DRM and frame buffer renderers, and there must be nothing for them;
//! * **the terminal** is a pseudo terminal opened here (`--tty`), never a
//!   virtual console: VT switching ioctls on a pty simply fail;
//! * **`DISPLAY`** points at the own Xvfb, which makes the daemon skip udev
//!   (`plymouth.ignore-udev` is passed as well) and pick the X11 renderer;
//! * **pid namespace** — the daemon lives in its own pid namespace whose
//!   first process is killed with `unshare` (`--kill-child`): should Rexon
//!   stop in the middle of a frame (the window closed, a robot stand torn
//!   down), nothing of the run outlives it. Before, the shell was killed and
//!   the daemon stayed, adopted by the session manager.
//!
//! ## The end of the boot
//!
//! Many themes draw the boot progress: Bizcom Glow a pie, Tribar a bar,
//! two-step themes with an end animation (cachyos-bootanimation) show their
//! logo only at the end of the boot. On the bench there is no boot, and a
//! frame of the first seconds was a grey screen with a dot or a black one
//! with a small throbber. Status messages do not help: the daemon estimates
//! the progress from them and the times of the previous boot, slowly. But
//! when told to quit, the daemon first takes the splash to its end
//! (`ply_boot_splash_become_idle`: progress 100 %, the end animation played
//! to its last frame) and only then closes it. So in the middle of the frames
//! the bench tells it to quit ([`PlanStep::Finish`]) and keeps taking frames:
//! the start of a boot and its end are both among them, and the frame with
//! the most detail wins as before.
//!
//! The theme for one run is chosen with the fake kernel command line
//! (`--kernel-command-line="… plymouth.splash=<name>"`) — the system setting
//! (`/etc/plymouth/plymouthd.conf`) is neither read for the choice nor written.
//!
//! Text themes (modules `text`, `tribar`, `details`) draw on the terminal, not
//! on the renderer: their frame is what arrives on the pseudo terminal,
//! interpreted by a small terminal model ([`TextScreen`]) and drawn as
//! character cells.
//!
//! Without the X11 renderer, Xvfb, `unshare` or unprivileged user namespaces
//! (some distributions disable them) [`ShotSetup::live`] gives `None` and the
//! tile keeps the previous picture (a sample from the theme's files).

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::local_preview as lp;

/// Where distributions put Plymouth plugins (`renderers/x11.so` inside).
pub const PLUGIN_DIRS: &[&str] = &[
    "/usr/lib/plymouth",
    "/usr/lib64/plymouth",
    "/usr/lib/x86_64-linux-gnu/plymouth",
    "/usr/lib/aarch64-linux-gnu/plymouth",
    "/usr/local/lib/plymouth",
];

/// Directories searched for the daemon and the client besides `PATH`
/// (`plymouthd` lies in `sbin` on Debian, which a person's `PATH` may lack).
pub const EXTRA_BIN_DIRS: &[&str] = &["/usr/sbin", "/sbin", "/usr/bin", "/bin"];

/// The screen the splash is drawn on: the most common laptop and monitor size,
/// so that logos come out at the size a person sees at boot.
pub const SCREEN: (u32, u32) = (1920, 1080);

/// The size of the pseudo terminal for text themes: the classic text console.
pub const TEXT_COLS: u16 = 80;
/// See [`TEXT_COLS`].
pub const TEXT_ROWS: u16 = 25;

/// How long a text theme runs before its screen is taken: progress bars of
/// text themes need a moment to grow.
pub const SETTLE_MS: u64 = 2500;
/// Graphical themes are animated (fade-in logos pulse, two-step throbbers
/// spin, solar flares flicker), and one frame at a fixed moment may catch the
/// logo half faded or the throbber between its frames. Frames are taken every
/// [`FRAME_STEP_MS`] from [`FIRST_FRAME_MS`] to [`LAST_FRAME_MS`] after the
/// splash is shown, and the one with the most visible detail is kept
/// ([`FrameScore`]). The frames up to [`FINISH_AT_MS`] cover a full pulse
/// of the fade-in themes; then the boot ends ([`frame_plan`]) and its end
/// (an end animation, a full progress pie) gets two seconds.
pub const FIRST_FRAME_MS: u64 = 1200;
/// See [`FIRST_FRAME_MS`].
pub const LAST_FRAME_MS: u64 = 5600;
/// See [`FIRST_FRAME_MS`].
pub const FRAME_STEP_MS: u64 = 400;
/// When the bench ends the boot ([`PlanStep::Finish`]): the frames before
/// show the start of a boot, the ones after its end.
pub const FINISH_AT_MS: u64 = 3600;

/// One step of a run after the splash is shown, at `at` ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanStep {
    /// End the boot: the daemon is told to quit and first takes the splash
    /// to 100 % — two-step themes play their end animation, progress pies
    /// and bars fill — and frames go on being taken meanwhile.
    Finish { at: u64 },
    /// Take a frame.
    Frame { at: u64 },
}

/// The steps of a graphical run: frames every [`FRAME_STEP_MS`] from
/// [`FIRST_FRAME_MS`] to [`LAST_FRAME_MS`], the end of the boot right after
/// the frame at [`FINISH_AT_MS`].
pub fn frame_plan() -> Vec<PlanStep> {
    let mut out = Vec::new();
    let mut at = FIRST_FRAME_MS;
    while at <= LAST_FRAME_MS {
        out.push(PlanStep::Frame { at });
        if at == FINISH_AT_MS {
            out.push(PlanStep::Finish { at });
        }
        at += FRAME_STEP_MS;
    }
    out
}

/// The steps of a text theme run: the screen at [`SETTLE_MS`], then the end
/// of the boot and the screen twice more (the fullest screen wins,
/// [`TextScreen::filled`]).
pub fn text_plan() -> Vec<PlanStep> {
    vec![
        PlanStep::Frame { at: SETTLE_MS },
        PlanStep::Finish { at: SETTLE_MS },
        PlanStep::Frame {
            at: SETTLE_MS + 500,
        },
        PlanStep::Frame {
            at: SETTLE_MS + 1000,
        },
    ]
}

/// After the last frame (or [`SETTLE_MS`] for a text theme) a screen with
/// nothing on it is waited for this much longer.
const CONTENT_GRACE_MS: u64 = 2000;
/// The daemon must answer and show the splash within this time.
const READY_TIMEOUT_MS: u64 = 8000;

/// The size of the tile picture made from a frame (twice the tile, the size of
/// the details panel); the full-screen picture is [`BIG_SCALE`] times larger.
pub const PICTURE_SIZE: (i64, i64) = (640, 360);
/// See [`PICTURE_SIZE`]: 640×360 × 3 = the frame's own 1920×1080.
pub const BIG_SCALE: f64 = 3.0;

/// The rendering rules stamp: part of the tile cache key.
pub const SHOT_STYLE: &str = "plymouth-shot-v3";

/// Theme modules that draw on the terminal rather than on the renderer.
pub const TEXT_MODULES: &[&str] = &["text", "tribar", "details"];

/// Whether theme module `module` draws on the terminal.
pub fn is_text_module(module: &str) -> bool {
    TEXT_MODULES.contains(&module)
}

/// Whether the splash is shown with a password prompt. Only `details` draws
/// nothing of its own (it prints boot messages, and there are none here); its
/// prompt is the one thing it shows itself during a real boot of an encrypted
/// system. Every other theme is recognized by its plain splash.
pub fn asks_password(module: &str) -> bool {
    module == "details"
}

/// The theme name passed to the daemon: the directory name, when the directory
/// holds `<name>.plymouth` and the name is safe for the kernel command line
/// (no spaces, quotes or `=`: the line is split by spaces).
pub fn theme_name(dir: &Path) -> Option<String> {
    let name = dir.file_name()?.to_str()?.to_string();
    let safe = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'));
    (safe && dir.join(format!("{name}.plymouth")).is_file()).then_some(name)
}

/// `ModuleName=` of the theme's description (`[Plymouth Theme]`); empty when
/// unreadable.
pub fn theme_module(dir: &Path) -> String {
    let Some(name) = dir.file_name().and_then(|n| n.to_str()) else {
        return String::new();
    };
    let Ok(text) = std::fs::read_to_string(dir.join(format!("{name}.plymouth"))) else {
        return String::new();
    };
    module_of_description(&text)
}

/// `ModuleName=` from the text of a `.plymouth` description.
pub fn module_of_description(text: &str) -> String {
    let mut in_group = false;
    for line in text.lines() {
        let s = line.trim();
        if s.starts_with('[') {
            in_group = s == "[Plymouth Theme]";
            continue;
        }
        if in_group {
            if let Some((k, v)) = s.split_once('=') {
                if k.trim() == "ModuleName" {
                    return v.trim().to_string();
                }
            }
        }
    }
    String::new()
}

/// Whether the daemon finds theme `dir` by name on its own: it looks in its
/// compiled theme directory; any other place needs a link in the private
/// `/run/plymouth/themes`.
pub fn needs_link(dir: &Path) -> bool {
    dir.parent() != Some(Path::new(crate::system_plan::PLYMOUTH_THEMES_DIR))
}

/// The fake kernel command line for one run: a graphical splash, theme `name`,
/// no udev (only the X11 renderer), no serial consoles, no boot log.
pub fn kernel_command_line(name: &str) -> String {
    format!(
        "splash quiet plymouth.splash={name} plymouth.ignore-udev \
         plymouth.ignore-serial-consoles plymouth.nolog"
    )
}

/// The script run inside the namespace (positional arguments, never spliced
/// into the text): `$1` daemon, `$2` client, `$3` theme name, `$4` theme
/// directory, `$5` "1" — link the theme, `$6` the pseudo terminal, `$7` the
/// kernel command line, `$8` "1" — ask for a password.
///
/// It prints `ready <daemon pid>` once the splash is shown (the pid is of the
/// run's own pid namespace) and keeps the daemon until its input closes or
/// gives an empty line; a line `finish` tells the daemon to quit in the
/// background (it takes the splash to its end first, see "The end of the
/// boot"). Exit codes above 9 name the failed step.
pub const SANDBOX_SCRIPT: &str = r#"set -u
if [ -d /run/plymouth ]; then
  mount -t tmpfs -o mode=0755 rexon-plymouth /run/plymouth || exit 10
fi
if [ "$5" = 1 ]; then
  [ -d /run/plymouth ] || exit 11
  mkdir -p /run/plymouth/themes && ln -s "$4" "/run/plymouth/themes/$3" || exit 11
fi
if [ -d /dev/dri ]; then
  mount -t tmpfs -o mode=0755 rexon-plymouth /dev/dri || exit 12
fi
for fb in /dev/fb[0-9]*; do
  if [ -e "$fb" ]; then mount --bind /dev/null "$fb" || exit 13; fi
done
"$1" --no-daemon --no-boot-log --tty="$6" --kernel-command-line="$7" </dev/null >/dev/null 2>&1 &
daemon=$!
i=0
until "$2" --ping 2>/dev/null; do
  i=$((i + 1))
  [ "$i" -ge 50 ] && exit 14
  sleep 0.1
done
"$2" show-splash || exit 15
if [ "$8" = 1 ]; then
  "$2" ask-for-password </dev/null >/dev/null 2>&1 &
fi
echo "ready $daemon"
while read -r cmd; do
  case "$cmd" in
    finish) "$2" quit 2>/dev/null & ;;
    *) break ;;
  esac
done
"$2" quit 2>/dev/null
wait "$daemon"
"#;

/// What is needed to take a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotSetup {
    /// `plymouthd`.
    pub daemon: String,
    /// `plymouth`.
    pub client: String,
    /// `unshare` (util-linux).
    pub unshare: String,
}

impl ShotSetup {
    /// The setup from the facts of a machine: every program found, the X11
    /// renderer present, Xvfb present, user namespaces usable.
    pub fn from_facts(
        find: &dyn Fn(&str) -> Option<String>,
        renderer: bool,
        xvfb: bool,
        userns: bool,
    ) -> Option<Self> {
        if !(renderer && xvfb && userns) {
            return None;
        }
        Some(ShotSetup {
            daemon: find("plymouthd")?,
            client: find("plymouth")?,
            unshare: find("unshare")?,
        })
    }

    /// The setup of this machine (`None` — frames cannot be taken here). The
    /// user namespace probe runs once per process.
    pub fn live() -> Option<Self> {
        let path = std::env::var("PATH").unwrap_or_default();
        let find = |cmd: &str| find_program(cmd, &path);
        let renderer = x11_renderer_present(&|p| Path::new(p).is_file());
        let xvfb = find("Xvfb").is_some();
        let setup = Self::from_facts(&find, renderer, xvfb, true)?;
        userns_usable(&setup.unshare).then_some(setup)
    }

    /// The namespace command for one frame: `unshare` with the script and its
    /// arguments ([`SANDBOX_SCRIPT`]).
    pub fn sandbox_command(
        &self,
        name: &str,
        dir: &str,
        link: bool,
        tty: &str,
        password: bool,
    ) -> Vec<String> {
        let flag = |b: bool| if b { "1" } else { "0" }.to_string();
        vec![
            self.unshare.clone(),
            "--map-root-user".into(),
            "--net".into(),
            "--mount".into(),
            "--pid".into(),
            "--fork".into(),
            "--kill-child".into(),
            "--".into(),
            "/bin/sh".into(),
            "-c".into(),
            SANDBOX_SCRIPT.into(),
            "rexon-plymouth".into(),
            self.daemon.clone(),
            self.client.clone(),
            name.into(),
            dir.into(),
            flag(link),
            tty.into(),
            kernel_command_line(name),
            flag(password),
        ]
    }
}

/// A program on `PATH` or in [`EXTRA_BIN_DIRS`].
fn find_program(cmd: &str, path: &str) -> Option<String> {
    crate::utils::which(cmd, Some(path)).or_else(|| {
        EXTRA_BIN_DIRS
            .iter()
            .find_map(|d| crate::utils::which(&format!("{d}/{cmd}"), None))
    })
}

/// Whether Plymouth's X11 renderer is installed in one of [`PLUGIN_DIRS`].
pub fn x11_renderer_present(exists: &dyn Fn(&str) -> bool) -> bool {
    PLUGIN_DIRS
        .iter()
        .any(|d| exists(&format!("{d}/renderers/x11.so")))
}

/// Whether an unprivileged user namespace with its own network and mounts can be
/// made here (`unshare … true`), probed once per process.
fn userns_usable(unshare: &str) -> bool {
    static PROBE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *PROBE.get_or_init(|| {
        std::process::Command::new(unshare)
            .args([
                "--map-root-user",
                "--net",
                "--mount",
                "--pid",
                "--fork",
                "--kill-child",
                "--",
                "true",
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

// ── the text console model ────────────────────────────────────────────────

/// One character cell: the character and the indices of its colours in the
/// console palette ([`console_color`]); `None` — the default colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<u8>,
    pub bg: Option<u8>,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            ch: ' ',
            fg: None,
            bg: None,
        }
    }
}

/// A screen of character cells fed with what a text theme writes to the
/// terminal. Plymouth's text plugins use a small vocabulary — cursor position
/// (`ESC[r;cf`/`H`), clear screen and line (`J`, `K`), colours (`m`), cursor
/// visibility (`ESC[?25l`) — the rest is skipped.
#[derive(Debug, Clone, PartialEq)]
pub struct TextScreen {
    pub cols: u16,
    pub rows: u16,
    pub cells: Vec<Cell>,
    row: u16,
    col: u16,
    fg: Option<u8>,
    bg: Option<u8>,
    bold: bool,
    /// Bytes of an unfinished escape sequence or UTF-8 character.
    pending: Vec<u8>,
}

impl TextScreen {
    /// An empty screen of `cols`×`rows`.
    pub fn new(cols: u16, rows: u16) -> Self {
        TextScreen {
            cols,
            rows,
            cells: vec![Cell::default(); cols as usize * rows as usize],
            row: 0,
            col: 0,
            fg: None,
            bg: None,
            bold: false,
            pending: Vec::new(),
        }
    }

    /// The cell at row `r`, column `c` (0-based).
    pub fn at(&self, r: u16, c: u16) -> Cell {
        self.cells[r as usize * self.cols as usize + c as usize]
    }

    /// Whether anything is on the screen: a character or a coloured background.
    pub fn has_content(&self) -> bool {
        self.cells
            .iter()
            .any(|c| (c.ch != ' ' && !c.ch.is_control()) || c.bg.is_some_and(|b| b != 0))
    }

    /// How much is on the screen: the cells with a character or a coloured
    /// background (of two screens of a text theme the fuller one is kept).
    pub fn filled(&self) -> usize {
        self.cells
            .iter()
            .filter(|c| (c.ch != ' ' && !c.ch.is_control()) || c.bg.is_some_and(|b| b != 0))
            .count()
    }

    /// Feed bytes written to the terminal.
    pub fn feed(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.pending.push(b);
            self.step();
        }
    }

    fn step(&mut self) {
        let p = &self.pending;
        if p[0] == 0x1b {
            if p.len() == 1 {
                return;
            }
            if p[1] != b'[' {
                // Not a control sequence we know: skip the escape.
                self.pending.clear();
                return;
            }
            let last = *p.last().unwrap_or(&0);
            if p.len() > 2 && (0x40..=0x7e).contains(&last) {
                let seq = std::mem::take(&mut self.pending);
                self.csi(&seq[2..seq.len() - 1], last);
            } else if p.len() > 32 {
                self.pending.clear();
            }
            return;
        }
        let need = match p[0] {
            0x00..=0x7f => 1,
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            _ => {
                self.pending.clear();
                return;
            }
        };
        if p.len() < need {
            return;
        }
        let bytes = std::mem::take(&mut self.pending);
        let Some(ch) = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|s| s.chars().next())
        else {
            return;
        };
        match ch {
            '\r' => self.col = 0,
            '\n' => self.line_feed(),
            '\u{8}' => self.col = self.col.saturating_sub(1),
            c if c.is_control() => {}
            c => self.put(c),
        }
    }

    fn line_feed(&mut self) {
        if self.row + 1 < self.rows {
            self.row += 1;
        } else {
            // Scroll up one line.
            let w = self.cols as usize;
            self.cells.drain(..w);
            self.cells.extend(std::iter::repeat(self.blank()).take(w));
        }
    }

    fn blank(&self) -> Cell {
        Cell {
            ch: ' ',
            fg: None,
            bg: self.bg,
        }
    }

    fn put(&mut self, ch: char) {
        if self.col >= self.cols {
            self.col = 0;
            self.line_feed();
        }
        let fg = match (self.fg, self.bold) {
            (Some(c), true) if c < 8 => Some(c + 8),
            (f, _) => f,
        };
        let i = self.row as usize * self.cols as usize + self.col as usize;
        self.cells[i] = Cell {
            ch,
            fg,
            bg: self.bg,
        };
        self.col += 1;
    }

    fn csi(&mut self, params: &[u8], fin: u8) {
        let text = String::from_utf8_lossy(params);
        if text.starts_with('?') {
            return; // private modes (cursor visibility)
        }
        let nums: Vec<i64> = text
            .split(';')
            .map(|s| s.trim().parse::<i64>().unwrap_or(0))
            .collect();
        let n = |i: usize| nums.get(i).copied().unwrap_or(0);
        match fin {
            b'H' | b'f' => {
                // 1-based; 0 and negatives (an unsized terminal) mean the first.
                self.row = (n(0).max(1) as u16 - 1).min(self.rows - 1);
                self.col = (n(1).max(1) as u16 - 1).min(self.cols - 1);
            }
            b'J' => {
                let blank = self.blank();
                let at = self.row as usize * self.cols as usize + self.col as usize;
                let range = match n(0) {
                    0 => at..self.cells.len(),
                    1 => 0..at + 1,
                    2 | 3 => 0..self.cells.len(),
                    _ => 0..0,
                };
                if n(0) == 3 {
                    return; // the scroll-back buffer: nothing on the screen changes
                }
                for c in &mut self.cells[range] {
                    *c = blank;
                }
            }
            b'K' => {
                let blank = self.blank();
                let start = self.row as usize * self.cols as usize;
                let at = start + self.col as usize;
                let end = start + self.cols as usize;
                let range = match n(0) {
                    0 => at..end,
                    1 => start..at + 1,
                    _ => start..end,
                };
                for c in &mut self.cells[range] {
                    *c = blank;
                }
            }
            b'm' => {
                for &v in if nums.is_empty() { &[0][..] } else { &nums[..] } {
                    match v {
                        0 => {
                            self.fg = None;
                            self.bg = None;
                            self.bold = false;
                        }
                        1 => self.bold = true,
                        22 => self.bold = false,
                        30..=37 => self.fg = Some((v - 30) as u8),
                        39 => self.fg = None,
                        40..=47 => self.bg = Some((v - 40) as u8),
                        49 => self.bg = None,
                        90..=97 => self.fg = Some((v - 90 + 8) as u8),
                        100..=107 => self.bg = Some((v - 100 + 8) as u8),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
}

/// The Linux text console palette (VGA): 0–7 normal, 8–15 bright.
pub fn console_color(index: u8) -> lp::Rgba {
    const PALETTE: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (170, 0, 0),
        (0, 170, 0),
        (170, 85, 0),
        (0, 0, 170),
        (170, 0, 170),
        (0, 170, 170),
        (170, 170, 170),
        (85, 85, 85),
        (255, 85, 85),
        (85, 255, 85),
        (255, 255, 85),
        (85, 85, 255),
        (255, 85, 255),
        (85, 255, 255),
        (255, 255, 255),
    ];
    let (r, g, b) = PALETTE[(index & 15) as usize];
    (r, g, b, 255)
}

/// The default text colour of the console.
pub const DEFAULT_FG: u8 = 7;

/// The tile picture of a text theme's screen: black, coloured cell
/// backgrounds (runs of one colour as one rectangle), each character in its
/// cell. `None` — the screen is empty: nothing better than the sample.
pub fn text_picture(screen: &TextScreen) -> Option<lp::CardPicture> {
    if !screen.has_content() {
        return None;
    }
    let (w, h) = (PICTURE_SIZE.0 as f64, PICTURE_SIZE.1 as f64);
    let cw = w / screen.cols as f64;
    let ch = h / screen.rows as f64;
    let mut ops = vec![lp::DrawOp::Fill {
        rect: (0.0, 0.0, w, h),
        color: (0, 0, 0, 255),
    }];
    for r in 0..screen.rows {
        let mut c = 0;
        while c < screen.cols {
            let bg = screen.at(r, c).bg.filter(|b| *b != 0);
            let start = c;
            while c < screen.cols && screen.at(r, c).bg.filter(|b| *b != 0) == bg {
                c += 1;
            }
            if let Some(b) = bg {
                ops.push(lp::DrawOp::Fill {
                    rect: (
                        start as f64 * cw,
                        r as f64 * ch,
                        (c - start) as f64 * cw,
                        ch,
                    ),
                    color: console_color(b),
                });
            }
        }
    }
    let pixel_size = (ch * 0.8).round().max(1.0) as i64;
    for r in 0..screen.rows {
        for c in 0..screen.cols {
            let cell = screen.at(r, c);
            if cell.ch == ' ' || cell.ch.is_control() {
                continue;
            }
            ops.push(lp::DrawOp::Label {
                rect: (c as f64 * cw, r as f64 * ch, cw, ch),
                text: cell.ch.to_string(),
                pixel_size,
                bold: false,
                color: console_color(cell.fg.unwrap_or(DEFAULT_FG)),
            });
        }
    }
    Some(lp::CardPicture {
        source: lp::PreviewSource::Sample,
        what: "plymouth text screen",
        width: PICTURE_SIZE.0,
        height: PICTURE_SIZE.1,
        base: "#000000",
        ops,
    })
}

/// The tile picture of a frame taken from the screen (`png`, [`SCREEN`]):
/// the frame fitted into [`PICTURE_SIZE`]; drawn [`BIG_SCALE`] times larger
/// it is the frame at its own size.
pub fn screen_picture(png: &str) -> lp::CardPicture {
    let (w, h) = (PICTURE_SIZE.0 as f64, PICTURE_SIZE.1 as f64);
    lp::CardPicture {
        source: lp::PreviewSource::Sample,
        what: "plymouth frame",
        width: PICTURE_SIZE.0,
        height: PICTURE_SIZE.1,
        base: "#000000",
        ops: vec![
            lp::DrawOp::Fill {
                rect: (0.0, 0.0, w, h),
                color: (0, 0, 0, 255),
            },
            lp::DrawOp::Image {
                rect: (0.0, 0.0, w, h),
                path: png.to_string(),
                cover: false,
            },
        ],
    }
}

/// Whether an RGBA frame shows anything: not all pixels are the same.
pub fn frame_has_content(rgba: &[u8]) -> bool {
    crate::conky_preview::has_content(rgba)
}

/// How much a splash frame shows, to choose among the frames of one run
/// ([`best_frame`]); larger is better, compared field by field.
///
/// * `edges` — the drawn detail: sampled pixel pairs ([`SCORE_STEP`] apart,
///   across and down) whose brightness differs by more than [`EDGE_STEP`].
///   A logo, stars, a throbber or a progress bar make edges; a smooth
///   background gradient does not (it changes by a level or two per step).
///   A logo faded to half has weaker borders and fewer pairs over the
///   threshold, so the frame where it is fully shown wins.
/// * `spread` — the standard deviation of brightness (in sixteenths of a
///   level, so that a faint change still counts): between two frames
///   with equal detail the one with more contrast (a pulsing logo at its
///   peak) wins.
/// * `light` — the mean brightness: of two flat frames, the background that
///   has already faded in wins over the black screen before it.
///
/// Neither the count of non-black pixels nor the mean brightness alone would
/// do: a theme with a bright background and a small throbber would win on
/// its background whether the throbber is drawn or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct FrameScore {
    pub edges: u32,
    pub spread: u32,
    pub light: u32,
}

/// The pixel step of [`FrameScore`] sampling: a 1920×1080 frame gives about
/// 130 thousand samples, a few milliseconds per frame.
pub const SCORE_STEP: usize = 4;
/// The brightness difference (0–255) that counts as an edge in [`FrameScore`].
pub const EDGE_STEP: i32 = 24;

/// [`FrameScore`] of an RGBA frame `width`×`height`.
pub fn frame_score(width: u32, height: u32, rgba: &[u8]) -> FrameScore {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return FrameScore::default();
    }
    // Rec. 601 brightness, integer.
    let luma = |x: usize, y: usize| -> i32 {
        let i = (y * w + x) * 4;
        (299 * rgba[i] as i32 + 587 * rgba[i + 1] as i32 + 114 * rgba[i + 2] as i32) / 1000
    };
    let (mut edges, mut n, mut sum, mut sum_sq) = (0u32, 0u64, 0u64, 0u64);
    for y in (0..h).step_by(SCORE_STEP) {
        for x in (0..w).step_by(SCORE_STEP) {
            let l = luma(x, y);
            n += 1;
            sum += l as u64;
            sum_sq += (l * l) as u64;
            if x + SCORE_STEP < w && (luma(x + SCORE_STEP, y) - l).abs() > EDGE_STEP {
                edges += 1;
            }
            if y + SCORE_STEP < h && (luma(x, y + SCORE_STEP) - l).abs() > EDGE_STEP {
                edges += 1;
            }
        }
    }
    let mean = sum as f64 / n as f64;
    let var = (sum_sq as f64 / n as f64 - mean * mean).max(0.0);
    FrameScore {
        edges,
        spread: (var.sqrt() * 16.0).round() as u32,
        light: mean.round() as u32,
    }
}

/// The index of the frame to keep among `scores` (in the order taken): the
/// highest score, the earliest of equal ones. `None` — no frames.
pub fn best_frame(scores: &[FrameScore]) -> Option<usize> {
    scores
        .iter()
        .enumerate()
        .rev()
        .max_by_key(|(_, s)| **s)
        .map(|(i, _)| i)
}

// ── taking a frame ────────────────────────────────────────────────────────

/// A taken frame.
#[derive(Debug)]
pub enum Shot {
    /// A graphical theme: the screen as a PNG file.
    Screen(String),
    /// A text theme: its terminal screen.
    Text(TextScreen),
}

/// The invisible screen frames are taken on: one Xvfb for a batch of themes.
/// Lives in one thread (the tile drawing thread); shuts down when dropped.
pub struct Bench {
    stand: crate::conky_preview::Stand,
    /// Private `XDG_RUNTIME_DIR` of the daemon.
    runtime: String,
}

impl Bench {
    /// Bring up the invisible screen.
    pub fn start() -> Result<Self, String> {
        let screen = crate::conky_preview::Screen {
            width: SCREEN.0,
            height: SCREEN.1,
            dpi: 96,
        };
        let stand = crate::conky_preview::Stand::start(
            screen,
            crate::conky_preview::Backdrop::fill(SCREEN.0, SCREEN.1),
            None,
        )?;
        let runtime = format!(
            "{}/plymouth-{}",
            crate::conky_preview::runtime_dir(),
            std::process::id()
        );
        std::fs::create_dir_all(&runtime).map_err(|e| e.to_string())?;
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700));
        }
        Ok(Bench { stand, runtime })
    }

    /// Take a frame of theme directory `dir`; a graphical frame is written to
    /// `png`.
    pub fn shoot(&self, setup: &ShotSetup, dir: &str, png: &str) -> Result<Shot, String> {
        let path = Path::new(dir);
        let name = theme_name(path).ok_or_else(|| format!("not a Plymouth theme: {dir}"))?;
        let module = theme_module(path);
        let text = is_text_module(&module);
        let pty = Pty::open(TEXT_COLS, TEXT_ROWS)?;
        let argv = setup.sandbox_command(
            &name,
            dir,
            needs_link(path),
            &pty.slave_path,
            asks_password(&module),
        );
        let mut run = Run::spawn(&argv, &self.stand, &self.runtime)?;
        let reader = pty.reader();
        let result = (|| {
            run.wait_ready()?;
            let ready = Instant::now();
            let wait_until = |at: u64| {
                std::thread::sleep(Duration::from_millis(at).saturating_sub(ready.elapsed()));
            };
            if text {
                // The fullest of the screens of the plan; the earliest of equal ones.
                let mut best: Option<TextScreen> = None;
                for step in text_plan() {
                    match step {
                        PlanStep::Finish { at } => {
                            wait_until(at);
                            run.finish();
                        }
                        PlanStep::Frame { at } => {
                            wait_until(at);
                            if run.exited() {
                                break;
                            }
                            let screen = reader.snapshot();
                            if screen.filled() > best.as_ref().map_or(0, TextScreen::filled) {
                                best = Some(screen);
                            }
                        }
                    }
                }
                // A theme slow to show anything gets the grace time.
                let last = SETTLE_MS + 1000 + CONTENT_GRACE_MS;
                while best.is_none() && ready.elapsed() < Duration::from_millis(last) {
                    if run.exited() {
                        return Err(format!("theme {name}: the splash closed early"));
                    }
                    std::thread::sleep(Duration::from_millis(150));
                    let screen = reader.snapshot();
                    if screen.has_content() {
                        best = Some(screen);
                    }
                }
                return match best {
                    Some(screen) => Ok(Shot::Text(screen)),
                    None if run.exited() => Err(format!("theme {name}: the splash closed early")),
                    None => Err(format!("theme {name} showed nothing")),
                };
            }
            // The best frame so far: its score and pixels.
            type Best = Option<(FrameScore, u32, u32, Vec<u8>)>;
            let mut best: Best = None;
            let take = |run: &mut Run, best: &mut Best| -> Result<bool, String> {
                if run.exited() {
                    return Ok(false);
                }
                let (w, h, rgba) = self.stand.grab_screen()?;
                if frame_has_content(&rgba) {
                    let score = frame_score(w, h, &rgba);
                    // Strictly better only: of equal frames the earliest stays.
                    if best.as_ref().is_none_or(|(b, ..)| score > *b) {
                        *best = Some((score, w, h, rgba));
                    }
                }
                Ok(true)
            };
            for step in frame_plan() {
                match step {
                    PlanStep::Finish { at } => {
                        wait_until(at);
                        run.finish();
                    }
                    PlanStep::Frame { at } => {
                        wait_until(at);
                        if !take(&mut run, &mut best)? {
                            break;
                        }
                    }
                }
            }
            // A theme that is slow to show anything gets the grace time, frame by
            // frame, and the first frame with content ends it.
            let mut at = LAST_FRAME_MS;
            while best.is_none() && at < LAST_FRAME_MS + CONTENT_GRACE_MS {
                at += FRAME_STEP_MS;
                wait_until(at);
                if !take(&mut run, &mut best)? {
                    break;
                }
            }
            match best {
                Some((_, w, h, rgba)) => {
                    crate::conky_preview::write_png(png, w, h, &rgba)?;
                    Ok(Shot::Screen(png.to_string()))
                }
                None if run.exited() => Err(format!("theme {name}: the splash closed early")),
                None => Err(format!("theme {name} showed nothing")),
            }
        })();
        run.stop();
        reader.stop();
        drop(pty);
        result
    }
}

/// A pseudo terminal for the daemon's `--tty`.
struct Pty {
    master: std::os::fd::OwnedFd,
    _slave: std::os::fd::OwnedFd,
    slave_path: String,
}

impl Pty {
    fn open(cols: u16, rows: u16) -> Result<Self, String> {
        use std::os::fd::FromRawFd;
        let (mut m, mut s) = (-1, -1);
        let ws = libc::winsize {
            ws_row: rows,
            ws_col: cols,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: plain out-parameters; the descriptors are owned right below.
        let rc =
            unsafe { libc::openpty(&mut m, &mut s, std::ptr::null_mut(), std::ptr::null(), &ws) };
        if rc != 0 {
            return Err("no pseudo terminal".to_string());
        }
        // SAFETY: both descriptors were just opened and belong to nobody else.
        let (master, slave) = unsafe {
            libc::fcntl(m, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(s, libc::F_SETFD, libc::FD_CLOEXEC);
            (
                std::os::fd::OwnedFd::from_raw_fd(m),
                std::os::fd::OwnedFd::from_raw_fd(s),
            )
        };
        let mut buf = [0 as libc::c_char; 128];
        // SAFETY: the buffer and its length are passed together.
        let rc = unsafe { libc::ptsname_r(m, buf.as_mut_ptr(), buf.len()) };
        if rc != 0 {
            return Err("no pseudo terminal name".to_string());
        }
        // SAFETY: ptsname_r wrote a NUL-terminated string into the buffer.
        let slave_path = unsafe { std::ffi::CStr::from_ptr(buf.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        Ok(Pty {
            master,
            _slave: slave,
            slave_path,
        })
    }

    /// Read what is written to the terminal into a [`TextScreen`] in a thread.
    fn reader(&self) -> PtyReader {
        use std::os::fd::AsRawFd;
        let screen =
            std::sync::Arc::new(std::sync::Mutex::new(TextScreen::new(TEXT_COLS, TEXT_ROWS)));
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let fd = self.master.as_raw_fd();
        let (scr, st) = (screen.clone(), stop.clone());
        let thread = std::thread::Builder::new()
            .name("rexon-plymouth-tty".into())
            .spawn(move || {
                let mut buf = [0u8; 4096];
                while !st.load(std::sync::atomic::Ordering::Relaxed) {
                    let mut pfd = libc::pollfd {
                        fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    // SAFETY: one pollfd; the descriptor outlives the thread (joined in stop).
                    let n = unsafe { libc::poll(&mut pfd, 1, 100) };
                    if n <= 0 || pfd.revents & libc::POLLIN == 0 {
                        continue;
                    }
                    // SAFETY: reading into our own buffer.
                    let got = unsafe { libc::read(fd, buf.as_mut_ptr() as *mut _, buf.len()) };
                    if got <= 0 {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    }
                    if let Ok(mut s) = scr.lock() {
                        s.feed(&buf[..got as usize]);
                    }
                }
            })
            .ok();
        PtyReader {
            screen,
            stop,
            thread,
        }
    }
}

struct PtyReader {
    screen: std::sync::Arc<std::sync::Mutex<TextScreen>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl PtyReader {
    fn snapshot(&self) -> TextScreen {
        self.screen
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|p| p.into_inner().clone())
    }

    fn stop(mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// One namespace run: its process group (`unshare` and the first process of
/// the run's pid namespace — killing them ends the whole namespace) and its
/// input (an empty line lets the daemon quit, `finish` ends the boot).
struct Run {
    child: std::process::Child,
    stdin: Option<std::process::ChildStdin>,
    lines: std::sync::mpsc::Receiver<String>,
}

impl Run {
    fn spawn(
        argv: &[String],
        stand: &crate::conky_preview::Stand,
        runtime: &str,
    ) -> Result<Self, String> {
        use std::os::unix::process::CommandExt;
        let mut cmd = std::process::Command::new(&argv[0]);
        cmd.args(&argv[1..])
            .env("DISPLAY", stand.display())
            .env("XAUTHORITY", stand.auth_file())
            .env("XDG_RUNTIME_DIR", runtime)
            .env("GDK_BACKEND", "x11")
            .env("NO_AT_BRIDGE", "1")
            .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
            .env_remove("WAYLAND_DISPLAY")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .process_group(0);
        // SAFETY: in the child after fork — only prctl.
        unsafe {
            cmd.pre_exec(|| {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                Ok(())
            });
        }
        let mut child = cmd.spawn().map_err(|e| format!("unshare: {e}"))?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let (tx, lines) = std::sync::mpsc::channel();
        if let Some(out) = stdout {
            let _ = std::thread::Builder::new()
                .name("rexon-plymouth-out".into())
                .spawn(move || {
                    for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                });
        }
        Ok(Run {
            child,
            stdin,
            lines,
        })
    }

    fn wait_ready(&mut self) -> Result<(), String> {
        let until = Instant::now() + Duration::from_millis(READY_TIMEOUT_MS);
        loop {
            let left = until.saturating_duration_since(Instant::now());
            match self
                .lines
                .recv_timeout(left.min(Duration::from_millis(200)))
            {
                Ok(line) => {
                    if line.starts_with("ready ") {
                        return Ok(());
                    }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    let code = self.child.wait().ok().and_then(|s| s.code());
                    return Err(format!("the splash did not start (step {code:?})"));
                }
            }
            if Instant::now() >= until {
                return Err("the splash did not start in time".to_string());
            }
        }
    }

    fn exited(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(Some(_)))
    }

    /// End the boot: the daemon takes the splash to its end and quits; the
    /// run itself stays until [`Self::stop`].
    fn finish(&mut self) {
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = writeln!(stdin, "finish");
        }
    }

    /// Let the daemon quit, then stop the whole group: `unshare` and the first
    /// process of the pid namespace — with it the kernel ends every process of
    /// the namespace, the daemon included.
    fn stop(mut self) {
        if let Some(mut stdin) = self.stdin.take() {
            let _ = stdin.write_all(b"\n");
        }
        let until = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < until && !self.exited() {
            std::thread::sleep(Duration::from_millis(50));
        }
        crate::conky_preview::kill_group(&mut self.child);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_is_read_from_the_theme_group_only() {
        let text = "[Other]\nModuleName=x\n[Plymouth Theme]\nName=A\n ModuleName = two-step \n";
        assert_eq!(module_of_description(text), "two-step");
        assert_eq!(module_of_description("ModuleName=x"), "");
    }

    #[test]
    fn text_modules_and_password() {
        assert!(is_text_module("details"));
        assert!(is_text_module("tribar"));
        assert!(!is_text_module("two-step"));
        assert!(asks_password("details"));
        assert!(!asks_password("text"));
    }

    #[test]
    fn theme_name_needs_its_description_and_a_safe_name() {
        let root = std::env::temp_dir().join(format!("rexon-ply-name-{}", std::process::id()));
        let good = root.join("fade-in");
        std::fs::create_dir_all(&good).unwrap();
        std::fs::write(good.join("fade-in.plymouth"), "[Plymouth Theme]\n").unwrap();
        assert_eq!(theme_name(&good).as_deref(), Some("fade-in"));
        let bad = root.join("two words");
        std::fs::create_dir_all(&bad).unwrap();
        std::fs::write(bad.join("two words.plymouth"), "").unwrap();
        assert_eq!(theme_name(&bad), None);
        assert_eq!(theme_name(&root.join("missing")), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn system_themes_need_no_link() {
        assert!(!needs_link(Path::new("/usr/share/plymouth/themes/spinner")));
        assert!(needs_link(Path::new(
            "/home/a/.local/share/plymouth/themes/x"
        )));
    }

    #[test]
    fn kernel_command_line_selects_the_theme_and_skips_udev() {
        let line = kernel_command_line("solar");
        let words: Vec<&str> = line.split(' ').collect();
        assert!(words.contains(&"splash"));
        assert!(words.contains(&"plymouth.splash=solar"));
        assert!(words.contains(&"plymouth.ignore-udev"));
        assert!(words.contains(&"plymouth.nolog"));
    }

    #[test]
    fn setup_needs_every_piece() {
        let all = |c: &str| Some(format!("/usr/bin/{c}"));
        let got = ShotSetup::from_facts(&all, true, true, true).unwrap();
        assert_eq!(got.daemon, "/usr/bin/plymouthd");
        assert!(ShotSetup::from_facts(&all, false, true, true).is_none());
        assert!(ShotSetup::from_facts(&all, true, false, true).is_none());
        assert!(ShotSetup::from_facts(&all, true, true, false).is_none());
        let no_unshare = |c: &str| (c != "unshare").then(|| format!("/usr/bin/{c}"));
        assert!(ShotSetup::from_facts(&no_unshare, true, true, true).is_none());
    }

    #[test]
    fn renderer_is_looked_for_in_every_plugin_dir() {
        assert!(x11_renderer_present(
            &|p| p == "/usr/lib/x86_64-linux-gnu/plymouth/renderers/x11.so"
        ));
        assert!(!x11_renderer_present(&|_| false));
    }

    #[test]
    fn sandbox_isolates_network_and_mounts_and_never_touches_the_system_setting() {
        let setup = ShotSetup {
            daemon: "/usr/bin/plymouthd".into(),
            client: "/usr/bin/plymouth".into(),
            unshare: "/usr/bin/unshare".into(),
        };
        let argv = setup.sandbox_command("solar", "/x/solar", false, "/dev/pts/9", false);
        assert_eq!(argv[0], "/usr/bin/unshare");
        // Its own pid namespace too, ended with `unshare`: no daemon outlives
        // the run.
        for flag in [
            "--map-root-user",
            "--net",
            "--mount",
            "--pid",
            "--fork",
            "--kill-child",
        ] {
            assert!(argv.contains(&flag.to_string()), "{flag}");
        }
        // Arguments travel as positional parameters, never inside the script.
        assert_eq!(argv[10], SANDBOX_SCRIPT);
        assert_eq!(
            &argv[12..],
            [
                "/usr/bin/plymouthd",
                "/usr/bin/plymouth",
                "solar",
                "/x/solar",
                "0",
                "/dev/pts/9",
                &kernel_command_line("solar"),
                "0",
            ]
        );
        // Never the real console, never the system setting, never privileges.
        for bad in [
            "plymouth-set-default-theme",
            "plymouthd.conf",
            "/dev/tty1",
            "/dev/tty0",
            "/dev/console",
            "sudo",
            "pkexec",
        ] {
            assert!(!SANDBOX_SCRIPT.contains(bad), "{bad}");
        }
        assert!(SANDBOX_SCRIPT.contains("--tty=\"$6\""));
        assert!(SANDBOX_SCRIPT.contains("--no-daemon"));
        assert!(SANDBOX_SCRIPT.contains("mount -t tmpfs -o mode=0755 rexon-plymouth /dev/dri"));
    }

    #[test]
    fn text_theme_output_lands_in_cells() {
        // What the "text" module writes on an 80×25 terminal (recorded).
        let mut s = TextScreen::new(80, 25);
        s.feed(b"\x1b[2J\x1b[3J\x1b[0;0f\x1b[40m\x1b[2J\x1b[?25l\x1b[40m\x1b[19;48f\x1b[37m\xe2\x96\xaa \x1b[33m\xe2\x96\xaa \x1b[33m\xe2\x96\xaa \x1b[39m\x13\x11");
        assert_eq!(s.at(18, 47).ch, '\u{25aa}');
        assert_eq!(s.at(18, 47).fg, Some(7));
        assert_eq!(s.at(18, 49).fg, Some(3));
        assert_eq!(s.at(18, 49).ch, '\u{25aa}');
        assert!(s.has_content());
    }

    #[test]
    fn tribar_backgrounds_count_as_content() {
        let mut s = TextScreen::new(80, 25);
        s.feed(b"\x1b[29;2f\x1b[47m \x1b[44m \x1b[43m \x1b[40m");
        // Row 29 is beyond the screen: clamped to the last one.
        assert_eq!(s.at(24, 1).bg, Some(7));
        assert_eq!(s.at(24, 2).bg, Some(4));
        assert!(s.has_content());
        let pic = text_picture(&s).unwrap();
        let fills = pic
            .ops
            .iter()
            .filter(|o| matches!(o, lp::DrawOp::Fill { .. }))
            .count();
        assert_eq!(fills, 4, "the black screen and three bars");
    }

    #[test]
    fn an_empty_screen_gives_no_picture() {
        let mut s = TextScreen::new(80, 25);
        s.feed(b"\x1b[40m\x1b[2J\x1b[0;0f\x1b[?25h");
        assert!(!s.has_content());
        assert!(text_picture(&s).is_none());
    }

    #[test]
    fn a_password_prompt_is_text() {
        let mut s = TextScreen::new(80, 25);
        s.feed(b"\r\nPassword:");
        assert_eq!(s.at(1, 0).ch, 'P');
        assert_eq!(s.at(1, 8).ch, ':');
        let pic = text_picture(&s).unwrap();
        let labels = pic
            .ops
            .iter()
            .filter(|o| matches!(o, lp::DrawOp::Label { .. }))
            .count();
        assert_eq!(labels, 9);
    }

    #[test]
    fn split_sequences_and_utf8_are_reassembled() {
        let mut s = TextScreen::new(10, 3);
        for b in b"\x1b[2;3f\x1b[31mA\xe2\x96\xaa" {
            s.feed(&[*b]);
        }
        assert_eq!(
            s.at(1, 2),
            Cell {
                ch: 'A',
                fg: Some(1),
                bg: None
            }
        );
        assert_eq!(s.at(1, 3).ch, '\u{25aa}');
    }

    #[test]
    fn line_feed_at_the_bottom_scrolls() {
        let mut s = TextScreen::new(4, 2);
        s.feed(b"ab\r\ncd\r\nef");
        assert_eq!(s.at(0, 0).ch, 'c');
        assert_eq!(s.at(1, 0).ch, 'e');
    }

    /// An RGBA frame of `w`×`h` filled by `pixel(x, y) -> (r, g, b)`.
    fn frame(w: u32, h: u32, pixel: impl Fn(u32, u32) -> (u8, u8, u8)) -> Vec<u8> {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let (r, g, b) = pixel(x, y);
                out.extend_from_slice(&[r, g, b, 255]);
            }
        }
        out
    }

    /// A vertical background gradient (like Script and Spinfinity) with a
    /// square logo in the middle drawn at `opacity` (0–1) and, if `throbber`,
    /// a small bright mark under it.
    fn splash(opacity: f64, throbber: bool) -> Vec<u8> {
        let (w, h) = (192, 108);
        frame(w, h, |x, y| {
            let bg = (40 + y * 60 / h) as f64;
            let logo = (80..112).contains(&x) && (30..62).contains(&y);
            let mark = throbber && (92..100).contains(&x) && (74..80).contains(&y);
            let v = if mark {
                255.0
            } else if logo {
                bg + (230.0 - bg) * opacity
            } else {
                bg
            };
            (v as u8 / 2, v as u8 / 2, v as u8)
        })
    }

    #[test]
    fn the_frame_with_the_logo_fully_shown_wins() {
        let s = |f: &[u8]| frame_score(192, 108, f);
        let black = frame(192, 108, |_, _| (0, 0, 0));
        let background = splash(0.0, false);
        let faint = splash(0.15, false);
        let half = splash(0.5, false);
        let full = splash(1.0, false);
        // A smooth gradient is no detail; the fading-in background is still
        // better than the black screen before it.
        assert_eq!(s(&background).edges, 0);
        assert!(s(&background) > s(&black));
        assert!(s(&faint) > s(&background));
        assert!(s(&half) > s(&faint));
        assert!(s(&full) > s(&half));
        // A pulsing logo (Fade In): the peak is kept, wherever it falls.
        let scores: Vec<FrameScore> = [&half, &full, &faint, &background]
            .iter()
            .map(|f| s(f))
            .collect();
        assert_eq!(best_frame(&scores), Some(1));
    }

    #[test]
    fn a_spinner_frame_with_its_mark_drawn_wins() {
        // Spinfinity/Glow: the background is the same in every frame, only the
        // throbber comes and goes.
        let without = frame_score(192, 108, &splash(1.0, false));
        let with = frame_score(192, 108, &splash(1.0, true));
        assert!(with > without);
        assert_eq!(best_frame(&[without, with, without]), Some(1));
    }

    #[test]
    fn of_equal_frames_the_earliest_is_kept() {
        let f = frame_score(192, 108, &splash(1.0, true));
        assert_eq!(best_frame(&[f, f, f]), Some(0));
        assert_eq!(best_frame(&[]), None);
    }

    #[test]
    fn a_short_or_empty_buffer_scores_nothing() {
        assert_eq!(frame_score(10, 10, &[0; 8]), FrameScore::default());
        assert_eq!(frame_score(0, 0, &[]), FrameScore::default());
    }

    #[test]
    fn the_frame_plan_moves_the_boot_from_its_start_to_its_end() {
        let plan = frame_plan();
        let frames: Vec<u64> = plan
            .iter()
            .filter_map(|s| match s {
                PlanStep::Frame { at } => Some(*at),
                _ => None,
            })
            .collect();
        // At most twelve frames, all within six seconds.
        assert_eq!(frames.first(), Some(&FIRST_FRAME_MS));
        assert_eq!(frames.last(), Some(&LAST_FRAME_MS));
        assert!(frames.len() <= 12 && LAST_FRAME_MS <= 6000, "{frames:?}");
        // The start of a boot and its end: frames before and after the one
        // finish, in time order.
        let finish: Vec<u64> = plan
            .iter()
            .filter_map(|s| match s {
                PlanStep::Finish { at } => Some(*at),
                _ => None,
            })
            .collect();
        assert_eq!(finish, [FINISH_AT_MS]);
        assert!(frames.iter().filter(|f| **f <= FINISH_AT_MS).count() >= 5);
        assert!(frames.iter().filter(|f| **f > FINISH_AT_MS).count() >= 4);
        for pair in plan.windows(2) {
            let at = |s: &PlanStep| match s {
                PlanStep::Frame { at } | PlanStep::Finish { at } => *at,
            };
            assert!(at(&pair[0]) <= at(&pair[1]), "{pair:?}");
        }
        let text = text_plan();
        assert_eq!(text.first(), Some(&PlanStep::Frame { at: SETTLE_MS }));
        assert!(text.contains(&PlanStep::Finish { at: SETTLE_MS }));
        assert!(matches!(text.last(), Some(PlanStep::Frame { at }) if *at > SETTLE_MS));
        // The script ends the boot in the background and keeps the run.
        assert!(SANDBOX_SCRIPT.contains("finish) \"$2\" quit 2>/dev/null & ;;"));
    }

    #[test]
    fn the_fuller_text_screen_counts_more() {
        let mut a = TextScreen::new(80, 25);
        a.feed(b"\x1b[25;2f\x1b[47m \x1b[40m");
        let mut b = a.clone();
        b.feed(b"\x1b[25;3f\x1b[44m   \x1b[40m");
        assert_eq!(a.filled(), 1);
        assert_eq!(b.filled(), 4);
    }

    #[test]
    fn a_flat_frame_is_not_a_picture() {
        assert!(!frame_has_content(&[0, 0, 0, 255, 0, 0, 0, 255]));
        assert!(frame_has_content(&[0, 0, 0, 255, 9, 0, 0, 255]));
    }

    #[test]
    fn the_screen_picture_is_the_frame_scaled_to_its_own_size() {
        let pic = screen_picture("/x/f.png");
        assert_eq!((pic.width, pic.height), PICTURE_SIZE);
        assert_eq!(
            (pic.width as f64 * BIG_SCALE, pic.height as f64 * BIG_SCALE),
            (SCREEN.0 as f64, SCREEN.1 as f64)
        );
        assert!(matches!(
            pic.ops.last(),
            Some(lp::DrawOp::Image { cover: false, .. })
        ));
    }
}
