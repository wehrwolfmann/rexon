//! A port of `rexon/qt_main/de_progress.py`: showing the progress of desktop
//! environment operations (installing, switching, removing).
//!
//! The dialog itself stays in Qt: the bar, the title, the current package
//! line, the log and the close button. Here lives everything that decides
//! WHAT to put in them: stage names, parsing the completed fraction, where a
//! message goes and with which mark, and what the dialog becomes on
//! completion. Exactly this will also be needed by the widget tab and the
//! future QML, so there is a single decision engine (rule #12).
//!
//! Labels go through the translation catalog (`crate::i18n`): the source
//! language is English, Russian lives in `po/ru.po`.

use crate::i18n::{fill, n_, tr, trc, trf};

/// Stage titles. A stage that is not listed here does NOT change the title —
/// that is how `warning` and any unknown stage behave.
///
/// This is the first line of the progress window and the customer reads it,
/// so it is plain language without jargon ("defaults", "lock", "MIME",
/// "Display manager", "backup"). Technology names (KDE Plasma, AUR) stay in
/// Latin script, as everywhere in the product. The old titles were rewritten
/// on 13.09.2026; the Python path takes them from here too, through the bridge.
///
/// The second column is the catalog `msgid`; it is translated in [`stage_title`].
pub const STAGE_TITLES: &[(&str, &str)] = &[
    ("snapshot", n_("Remembering your default apps…")),
    ("panel_backup", n_("Saving copies of desktop panels…")),
    (
        "config_backup",
        n_("Saving a copy of your desktop settings…"),
    ),
    (
        "wait_lock",
        n_("Waiting for another package installation to finish…"),
    ),
    ("install", n_("Installing packages…")),
    ("done_main", n_("Main packages installed")),
    ("aur", n_("Installing packages from the AUR…")),
    ("aur_done", n_("AUR packages installed")),
    ("aur_warn", n_("Some AUR packages failed to install")),
    ("post_install", n_("Finishing setup…")),
    ("dm_enable", n_("Setting up the login screen…")),
    ("switcher", n_("Setting up default apps…")),
    ("restore", n_("Restoring your default apps…")),
    ("mime", n_("Choosing which apps open your files…")),
    ("remove", n_("Removing packages…")),
    ("done", n_("Finished")),
    ("error", n_("Error")),
];

/// The stage title in the interface language, if the stage has one.
pub fn stage_title(stage: &str) -> Option<String> {
    STAGE_TITLES
        .iter()
        .find(|(k, _)| *k == stage)
        .map(|(_, v)| tr(v))
}

/// The largest bar value: the completed fraction is spread over 0..1000.
pub const BAR_MAX: i32 = 1000;

/// The dialog state before the first message.
pub fn initial_status() -> String {
    tr("Preparing…")
}
/// The close button label while the operation is running.
pub fn close_text_busy() -> String {
    tr("Please wait…")
}
/// The close button label when everything is over.
pub fn close_text_done() -> String {
    tr("Close")
}
/// The title on successful completion.
pub fn status_done() -> String {
    tr("Finished ✅")
}
/// The title on failure.
pub fn status_failed() -> String {
    tr("Failed ❌")
}
/// The summary in the log when there is nothing substantial to say.
pub fn log_done_plain() -> String {
    format!("\n{}", tr("✅ Done"))
}
/// A success message that counts as empty.
pub const MSG_OK: &str = "ok";

/// A result message with a note added after it. [`MSG_OK`] is the executor's
/// "nothing to add", not words for the person: joined blindly it ended a
/// Deepin install with "✅ ok" in the window (29.11.2026).
pub fn join_result_message(message: &str, extra: &str) -> String {
    let message = message.trim();
    let message = if message == MSG_OK { "" } else { message };
    format!("{message}\n\n{}", extra.trim()).trim().to_string()
}

/// The stage whose message goes to the log WITHOUT a mark and without trimming
/// whitespace at the ends: raw package manager output.
pub const STAGE_RAW: &str = "raw";
/// Our own line without a mark (a Rexon note in the interface language), put
/// into the log like [`STAGE_RAW`] but shown with the steps, not only under
/// "Details".
pub const STAGE_NOTE: &str = "note";
/// Stages whose message is the output of another program as it is: it goes to
/// "Details" only. `section` is a "📌 <pacman header>" line, `package` a line of
/// the appearance builder (`aeroshell::REBUILD_LINE_STAGE`).
pub const STAGES_DETAIL: &[&str] = &[STAGE_RAW, "section", "package"];
/// The stage whose message is shown as the current package line.
pub const STAGE_PKG_INSTALL: &str = "pkg_install";
/// Stages whose message also goes to the current package line, but only when
/// it is non-empty.
pub const STAGES_CURRENT_IF_SET: &[&str] = &["download", "check"];
/// The stage whose message is marked as an error in the log.
pub const STAGE_ERROR: &str = "error";
/// The stage whose message is marked as a warning in the log.
pub const STAGE_WARNING: &str = "warning";

/// The mark before an error message in the log.
pub const PREFIX_ERROR: &str = "❌ ";
/// The mark before a warning in the log.
pub const PREFIX_WARNING: &str = "⚠️ ";

/// What to change in the dialog for a single progress message.
///
/// `None` means "leave alone": for the bar it is a fraction that cannot be
/// shown, for the others it means this stage does not concern them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressUpdate {
    /// The new bar value, 0..=[`BAR_MAX`].
    pub bar: Option<i32>,
    /// The new title.
    pub status: Option<String>,
    /// The new current package line; an empty string means "clear".
    pub current: Option<String>,
    /// A line appended to the log as a separate paragraph.
    pub log_line: Option<String>,
    /// The line is one of the operation's steps in the interface language and
    /// is shown in the window; otherwise it is program output or a counted
    /// item and goes to "Details" only (see [`line_is_step`]).
    pub step: bool,
}

/// The bar value for a completed fraction.
///
/// The fraction is truncated toward zero, as the integer conversion in the
/// original does. A value outside 0..=[`BAR_MAX`] does not move the bar — Qt
/// silently discarded it too — so we return `None`.
///
/// Warning — FIXED (rule #16). An infinite fraction crashed the dialog: the
/// original caught only `TypeError`/`ValueError`, while converting infinity
/// to an integer raises `OverflowError`. Had such a value come from a
/// "done/total" computation with a zero denominator, the installation display
/// would have been cut off in the middle of the work. Now infinity and "not a
/// number" behave the same: the bar does not move.
///
/// The finiteness check is kept explicit, even though by itself it does not
/// affect the result: integer conversion in Rust does not overflow but
/// saturates at the type's limit, and such a value does not get into the bar
/// anyway. That is exactly why mutation testing cannot catch this line — it
/// is here as an explanation, not as protection.
pub fn bar_value(fraction: Option<f64>) -> Option<i32> {
    let f = fraction?;
    if !f.is_finite() {
        return None;
    }
    let value = (f * 1000.0) as i32;
    (0..=BAR_MAX).contains(&value).then_some(value)
}

/// A message that already carries a mark goes to the log as is.
fn return_log(message: &str) -> Option<String> {
    Some(message.to_string())
}

/// Parses a progress message.
pub fn on_progress(stage: &str, message: &str, fraction: Option<f64>) -> ProgressUpdate {
    let mut update = ProgressUpdate {
        bar: bar_value(fraction),
        status: stage_title(stage),
        ..Default::default()
    };

    if stage == STAGE_PKG_INSTALL {
        // An empty message here WIPES the current package line — the original set it
        // without checking.
        update.current = Some(message.to_string());
    } else if STAGES_CURRENT_IF_SET.contains(&stage) && !message.is_empty() {
        update.current = Some(message.to_string());
    }

    update.step = line_is_step(stage, message);
    update.log_line = if stage == STAGE_RAW || stage == STAGE_NOTE {
        let text = message.trim();
        (!text.is_empty()).then(|| text.to_string())
    } else if message.is_empty() {
        None
    } else {
        let prefix = match stage {
            STAGE_ERROR => PREFIX_ERROR,
            STAGE_WARNING => PREFIX_WARNING,
            _ => "",
        };
        // Warning: the mark is added ONCE. Parsing the package manager output
        // (`system_plan::parse_pacman_line`) already builds the message with a
        // cross/exclamation mark, and blind concatenation produced
        // "❌ ❌ failed to commit transaction" in the log — a double cross where
        // there is only one problem. Caught by showing the whole log while
        // analyzing the Budgie and LXQt installations.
        if !prefix.is_empty() && message.starts_with(prefix.trim_end()) {
            return_log(message)
        } else {
            Some(format!("{prefix}{message}"))
        }
    };

    update
}

// ── Steps and details ──────────────────────────────────────────────────────
//
// Rexon runs pacman, makepkg and the compilers under LC_ALL=C on purpose: their
// output is parsed (why a step failed, what got installed). So that output is
// English, and on 29.11.2026 a whole Deepin install showed "resolving
// dependencies...", "[42/76] Building CXX object …" and compiler warnings to a
// person whose interface is Russian. The window now shows the steps (our lines)
// and one counter line ("Installing packages: 5 of 86"); the program output
// stays complete under the "Details" fold. The decision which line is which and
// the counting live here, one engine for every window of this kind (rule #12).

/// Whether the message of `stage` is a step of the operation (shown in the
/// window) rather than program output or one counted item (only in "Details").
pub fn line_is_step(stage: &str, message: &str) -> bool {
    use crate::system_plan as plan;
    if STAGES_DETAIL.contains(&stage) {
        return false;
    }
    match stage {
        // One line per package / hook / file: counted, not listed. The table
        // rows and "already installed: x" name every package of the set: the
        // steps say how many are missing ("2 of 29 are missing"), the names are
        // under "Details".
        STAGE_PKG_INSTALL | "hook" | "check" => false,
        plan::LOG_STAGE_PKG_ROW | plan::LOG_STAGE_SKIP => false,
        "download" => plan::pkg_counter_of_message(message).is_none(),
        // The AUR tail: our parsed lines ("✅ already installed: x") are steps,
        // the counted ones are not, and the helper's own headers
        // ("==> Making package: x", ":: Synchronizing…", "-> Found …") are
        // program output.
        "aur" => {
            let t = message.trim();
            !(plan::AUR_PROGRESS_MARKERS
                .iter()
                .any(|m| t.starts_with(m.trim()))
                || plan::pkg_counter_of_message(t).is_some())
        }
        _ => true,
    }
}

/// `[42/76] Building CXX object …` (ninja, meson) → `(42, 76)`.
fn ninja_counter(line: &str) -> Option<(u64, u64)> {
    let rest = line.trim_start().strip_prefix('[')?;
    let (inside, _) = rest.split_once(']')?;
    let (cur, total) = inside.split_once('/')?;
    let cur: u64 = cur.trim().parse().ok()?;
    let total: u64 = total.trim().parse().ok()?;
    (total > 0 && cur <= total).then_some((cur, total))
}

/// `[ 42%] Building CXX object …` (make from CMake) → `42`.
fn percent_counter(line: &str) -> Option<u64> {
    let rest = line.trim_start().strip_prefix('[')?;
    let (inside, _) = rest.split_once("%]")?;
    let value: u64 = inside.trim().parse().ok()?;
    (value <= 100).then_some(value)
}

/// "Installing packages: 5 of 86" / "Installing packages: 5".
fn count_text(label: &str, current: u64, total: Option<u64>) -> String {
    match total {
        // TRANSLATORS: %1 is what is being done ("Installing packages"), %2 how
        // many are done, %3 how many there are.
        Some(total) if total >= current => fill(
            &trc("progress counter", "%1: %2 of %3"),
            &[&label, &current, &total],
        ),
        // TRANSLATORS: %1 is what is being done, %2 how many are done.
        _ => fill(&trc("progress counter", "%1: %2"), &[&label, &current]),
    }
}

/// The subject of a build counter: the last step line ("🔨 Building x…")
/// without its trailing ellipsis.
fn build_subject(step: &str) -> String {
    let t = step.trim();
    let t = t
        .strip_suffix('…')
        .or_else(|| t.strip_suffix("..."))
        .unwrap_or(t)
        .trim_end();
    if t.is_empty() {
        tr("Building")
    } else {
        t.to_string()
    }
}

/// The progress window's memory over one operation: what the counters have
/// counted so far and the last step. Owned by the window's state, made anew
/// for each operation; [`ProgressTracker::on_progress`] is [`on_progress`]
/// plus the counter line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgressTracker {
    /// Packages in the current transaction ("Packages (86)"), if said.
    total: Option<u64>,
    downloads: u64,
    packages: u64,
    /// The last step line: the subject of a build counter.
    last_step: String,
    /// The last title: a new title clears the counter line.
    last_title: Option<String>,
    /// The run of pacman hooks under way: its size and the last hook seen.
    /// One line says the whole run ([`plan::pkg_hooks_message`]).
    hooks: Option<(u64, u64)>,
    /// What the transaction does to its packages (for the hooks after it).
    last_action: Option<crate::system_plan::PkgAction>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse a progress message, counting.
    pub fn on_progress(
        &mut self,
        stage: &str,
        message: &str,
        fraction: Option<f64>,
    ) -> ProgressUpdate {
        use crate::system_plan as plan;
        let mut update = on_progress(stage, message, fraction);

        self.fold_hooks(stage, message, &mut update);
        let counter = self.counter_line(stage, message);
        let title_changed = update.status.is_some() && update.status != self.last_title;
        if update.status.is_some() {
            self.last_title = update.status.clone();
        }
        match counter {
            Some((text, package_ratio)) => {
                update.current = Some(text);
                // pacman without a progress bar prints no "(N/M)", and the bar stood
                // at the start of the install step for the whole of it. The count
                // gives the same fraction a counted line would.
                if update.bar.is_none() && stage == STAGE_PKG_INSTALL {
                    if let Some((cur, total)) = package_ratio {
                        update.bar = bar_value(plan::install_de_fraction(
                            STAGE_PKG_INSTALL,
                            &format!("({cur}/{total})"),
                        ));
                    }
                }
            }
            // A new stage: the counter of the previous one is over.
            None if title_changed && update.current.is_none() => {
                update.current = Some(String::new());
            }
            None => {}
        }
        if update.step {
            if let Some(line) = &update.log_line {
                self.last_step = line.clone();
            }
        }
        update
    }

    /// A pacman hook "🔧 (k/N) Finishing the installation…": the first of a run
    /// becomes one step for the whole run ("🔧 Setting up the system after the
    /// installation (6 steps)"), the rest go nowhere — the counter line still
    /// counts them. Before any package was touched the run is the
    /// pre-transaction one.
    fn fold_hooks(&mut self, stage: &str, message: &str, update: &mut ProgressUpdate) {
        use crate::system_plan as plan;
        if stage != "hook" {
            return;
        }
        let Some(c) =
            plan::pkg_counter_of_message(message).filter(|c| c.kind == plan::PkgCounterKind::Hook)
        else {
            return;
        };
        let (Some(cur), Some(total)) = (c.current, c.total) else {
            return;
        };
        let continues = matches!(self.hooks, Some((t, last)) if t == total && cur > last);
        self.hooks = Some((total, cur));
        if continues {
            update.log_line = None;
            return;
        }
        let phase = match self.last_action {
            None => plan::HookPhase::Before,
            Some(plan::PkgAction::Install) => plan::HookPhase::AfterInstall,
            Some(plan::PkgAction::Upgrade) => plan::HookPhase::AfterUpgrade,
            Some(plan::PkgAction::Remove) => plan::HookPhase::AfterRemoval,
        };
        update.log_line = Some(plan::pkg_hooks_message(phase, total));
        update.step = true;
    }

    /// The counter line for this message, if it counts something, and for a
    /// package the "done of total" pair.
    fn counter_line(&mut self, stage: &str, message: &str) -> Option<(String, Option<(u64, u64)>)> {
        use crate::system_plan as plan;
        let mut build: Option<(u64, u64)> = None;
        let mut percent: Option<u64> = None;
        let counter = if STAGES_DETAIL.contains(&stage) {
            // Program output: pacman's own lines (the rebuild, the rollback, the
            // SteamOS helper pass them on unparsed) or a build tool's.
            match plan::parse_pacman_line(message) {
                Some(p) if p.stage == "summary" && p.count.is_some() => {
                    self.new_transaction(p.count);
                    None
                }
                Some(p) => plan::pkg_counter_of_line(&p),
                None => {
                    build = ninja_counter(message);
                    if build.is_none() {
                        percent = percent_counter(message);
                    }
                    None
                }
            }
        } else if stage == "summary" {
            if let Some(n) = plan::pkg_total_of_message(message) {
                self.new_transaction(Some(n));
            }
            None
        } else if matches!(
            stage,
            STAGE_PKG_INSTALL | "hook" | "check" | "download" | "aur"
        ) {
            plan::pkg_counter_of_message(message)
        } else {
            None
        };

        if let Some((cur, total)) = build {
            return Some((
                count_text(&build_subject(&self.last_step), cur, Some(total)),
                None,
            ));
        }
        if let Some(value) = percent {
            return Some((
                // TRANSLATORS: %1 is what is being built, %2 a percentage.
                fill(
                    &trc("progress counter", "%1: %2%"),
                    &[&build_subject(&self.last_step), &value],
                ),
                None,
            ));
        }
        let c = counter?;
        Some(match c.kind {
            plan::PkgCounterKind::Download => {
                self.downloads = c.current.unwrap_or(self.downloads + 1);
                let total = c.total.or(self.total);
                (
                    count_text(&tr("Downloading packages"), self.downloads, total),
                    None,
                )
            }
            plan::PkgCounterKind::Package(action) => {
                self.last_action = Some(action);
                self.packages = c.current.unwrap_or(self.packages + 1);
                let total = c.total.or(self.total);
                let label = match action {
                    plan::PkgAction::Install => tr("Installing packages"),
                    plan::PkgAction::Upgrade => tr("Updating packages"),
                    plan::PkgAction::Remove => tr("Removing packages"),
                };
                (
                    count_text(&label, self.packages, total),
                    total
                        .filter(|t| *t >= self.packages)
                        .map(|t| (self.packages, t)),
                )
            }
            plan::PkgCounterKind::Hook => (
                count_text(&tr("Finishing the installation"), c.current?, c.total),
                None,
            ),
            plan::PkgCounterKind::Check => (
                count_text(&tr("Checking packages"), c.current?, c.total),
                None,
            ),
        })
    }

    /// "Packages (N)": a new transaction starts, its counters from zero.
    fn new_transaction(&mut self, total: Option<u64>) {
        self.total = total;
        self.downloads = 0;
        self.packages = 0;
        self.hooks = None;
        self.last_action = None;
    }
}

/// The label of the fold with the program output in the progress window.
pub fn details_label() -> String {
    trc("operation window", "Details")
}

/// What the dialog becomes when the operation has finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoneUpdate {
    /// The new bar value; on failure it stays as it was.
    pub bar: Option<i32>,
    pub status: String,
    /// The new current package line; on completion it is always cleared.
    pub current: Option<String>,
    /// A line for the log; on failure nothing is appended — the error text has
    /// already been shown by the `error` stage, which the worker ensures
    /// (see [`worker_error_emit`]).
    pub log_line: Option<String>,
    pub close_text: String,
    pub close_enabled: bool,
}

/// Parses the completion of an operation.
pub fn on_done(ok: bool, msg: &str) -> DoneUpdate {
    if ok {
        let log_line = if !msg.is_empty() && msg != MSG_OK {
            format!("\n✅ {msg}")
        } else {
            log_done_plain()
        };
        DoneUpdate {
            bar: Some(BAR_MAX),
            status: status_done(),
            // The current step line under the summary is cleared on success too:
            // otherwise the last raw package manager line ("looking for conflicting
            // packages...", live River installation 24.10.2026) kept hanging under
            // "Finished ✅". The summary tells the status.
            current: Some(String::new()),
            log_line: Some(log_line),
            close_text: close_text_done(),
            close_enabled: true,
        }
    } else {
        DoneUpdate {
            bar: None,
            status: status_failed(),
            current: Some(String::new()),
            log_line: None,
            close_text: close_text_done(),
            close_enabled: true,
        }
    }
}

/// Whether the executor should announce the error itself when the operation
/// has finished.
///
/// The original's rule: if the operation failed, nobody announced an error
/// along the way, and there is something to say, announce it ourselves so
/// that the text is sure to reach the log through the single path. Returns
/// the message for the [`STAGE_ERROR`] stage.
pub fn worker_error_emit(ok: bool, error_seen: bool, msg: &str) -> Option<String> {
    (!ok && !error_seen && !msg.is_empty()).then(|| msg.to_string())
}

// ── Confirming a desktop environment installation ──────────────────────────
//
// `confirm_de_install` is the ONLY place where the tabs ask "shall we
// install?". The decision "may it be installed" itself lives in
// [`crate::distro_compat`]; what has been ported here is what was done with
// that decision afterwards and lay as a second copy in the Qt shim: which of
// the three dialogs to show and what to write in it.

/// The title of the dialog that refuses the installation.
pub fn confirm_blocked_title() -> String {
    tr("Can't Install")
}
/// The label of the only button in the refusal dialog. Not "OK": the person
/// is being told news, not asked for consent (rule #13).
pub fn confirm_blocked_button() -> String {
    tr("Got It")
}
/// The note added when compatibility could not be checked at all.
///
/// Staying silent is not allowed here: "unknown" is not "allowed". We do not
/// forbid the installation (otherwise Rexon would be useless on an unknown
/// distribution), but we honestly warn that there will be no warnings.
pub fn confirm_unknown_note() -> String {
    tr(
        "Couldn't check whether your distribution is compatible: the Rexon core \
        isn't available. You can still install, but you won't be warned about \
        your distribution's quirks.",
    )
}

/// The check outcome, as returned by `distro_compat.explain_de_install`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallVerdict {
    /// Whether the installation is allowed.
    pub allowed: bool,
    /// `"ok"` / `"warning"` / `"blocked"`.
    pub outcome: String,
    /// The reason title in the person's language.
    pub title: String,
    /// The explanation: what is in the way and what to do about it. Line breaks are `\n`.
    pub explanation: String,
}

/// Which dialog to show before installing a desktop environment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmPlan {
    /// A refusal: a dialog WITHOUT an "install" button. Offering to press a button
    /// that is known to lead to an error is the same as not warning at all.
    Blocked {
        window_title: String,
        /// The dialog's heading text (simple HTML).
        text: String,
        /// The detailed explanation (plain text, `\n` line breaks).
        informative: String,
        button: String,
    },
    /// The question "shall we install?". The warning (if any) is included IN THE
    /// SAME dialog rather than in a second dialog right after it: chains of
    /// dialogs are inconvenient in Big Picture mode (architectural rule #16).
    Ask {
        /// The question body, simple HTML (`<b>`, `<br>`).
        body: String,
    },
}

/// What to show before installation: a port of the `confirm_de_install` branching.
///
/// `verdict` = `None` means "the check failed": the question is asked, but
/// with the note [`confirm_unknown_note`]. `question` is the tab's question
/// text (simple HTML).
pub fn confirm_install_plan(verdict: Option<&InstallVerdict>, question: &str) -> ConfirmPlan {
    match verdict {
        Some(v) if !v.allowed => ConfirmPlan::Blocked {
            window_title: confirm_blocked_title(),
            text: format!("<b>{}</b>", v.title),
            informative: v.explanation.clone(),
            button: confirm_blocked_button(),
        },
        None => ConfirmPlan::Ask {
            body: format!("{}<br><br>{question}", confirm_unknown_note()),
        },
        Some(v) if v.outcome == "warning" => ConfirmPlan::Ask {
            body: format!(
                "<b>{}</b><br><br>{}<br><br>{question}",
                v.title,
                v.explanation.replace('\n', "<br>")
            ),
        },
        Some(_) => ConfirmPlan::Ask {
            body: question.to_string(),
        },
    }
}

// ── AeroShell appearance has fallen behind the updated system ──────────────
//
// Appearance packages are built for the desktop version that was installed
// at build time. When the system is updated, the appearance stops working
// SILENTLY: the taskbar, the menu, button highlighting and transparency
// disappear, and in a severe case the lock screen does not open and the
// person sees a black screen.
//
// The offer to repair is shown by two places — the main window at startup
// and a button in the settings — so the texts and the state parsing live in
// one place (rule #12).

/// The title of the dialog offering to repair the appearance.
pub fn aeroshell_title() -> String {
    tr("Desktop Appearance Stopped Working")
}
/// The main text of the offer (simple HTML).
pub fn aeroshell_text() -> String {
    tr(
        "<b>After a system update, your desktop appearance no longer fits the \
        new version of the desktop.</b>",
    )
}
/// The title of the same dialog when the appearance still works but was built
/// for the previous system version (`aeroshell::Report::at_risk_only`).
pub fn aeroshell_risk_title() -> String {
    tr("Desktop Appearance Needs Rebuilding")
}
/// The main text of the dialog when there is only a risk (simple HTML).
pub fn aeroshell_risk_text() -> String {
    tr(
        "<b>After a system update, your desktop appearance is still built for \
        the previous version of the system. It works for now, but it can fail \
        at any moment.</b>",
    )
}
/// The detailed explanation: what the danger is and what Rexon will do.
pub fn aeroshell_informative() -> String {
    tr(
        "Because of this, the taskbar, the Start menu, button highlights and \
        window transparency may disappear, and the lock screen may stop \
        opening.<br><br>Rexon will rebuild the appearance for the new version. \
        This takes a few minutes; you'll see the progress in a window, and at \
        the end you'll need to log out and log back in.",
    )
}
/// The label of the consent button.
pub fn aeroshell_fix_button() -> String {
    tr("🛠️ Repair")
}
/// The label of the same button when there is only a risk: the dialog says
/// "needs rebuilding", and the button names the same action in the same words.
pub fn aeroshell_rebuild_button() -> String {
    tr("🛠️ Rebuild")
}
/// The label of the decline button. Never start the repair automatically:
/// the build takes minutes and loads the machine, which is unacceptable in
/// the middle of work.
pub fn aeroshell_skip_button() -> String {
    tr("Not Now")
}
/// The title of the repair progress dialog.
pub fn aeroshell_run_title() -> String {
    tr("Repairing Desktop Appearance")
}
/// The title of the success dialog.
pub fn aeroshell_ok_title() -> String {
    tr("Desktop Appearance Repaired")
}
/// The text of the success dialog.
pub fn aeroshell_ok_text() -> String {
    tr(
        "The appearance has been rebuilt for the current system version.\
        <br><br><b>Log out and log back in</b> to get the panel, menu and \
        effects back.",
    )
}
/// The title of the failure dialog.
pub fn aeroshell_fail_title() -> String {
    tr("Couldn't Repair")
}
/// The note added to the builder output on failure: the main thing is that the system is intact.
pub fn aeroshell_fail_note() -> String {
    tr("Your appearance was left as it was — your system is fine. Try again later.")
}

/// The state of a single appearance package in the comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AeroshellPackage {
    pub package: String,
    /// The desktop version the package was built for (empty means not specified).
    pub built_for: String,
    /// The version installed now (empty means it could not be determined).
    pub installed: String,
    /// Whether the package has fallen behind.
    pub stale: bool,
}

/// Comparison details for the dialog's expandable block: a port of
/// `_aeroshell_details`.
///
/// Package names and versions mean nothing to a customer, so they are not in
/// the main text but under "Details".
pub fn aeroshell_details(packages: &[AeroshellPackage]) -> String {
    packages
        .iter()
        .map(|item| {
            if !item.built_for.is_empty() && !item.installed.is_empty() {
                let state = if item.stale {
                    tr("outdated")
                } else {
                    tr("fine")
                };
                trf(
                    // TRANSLATORS: %1 is a package name, %2 and %3 are desktop
                    // versions, %4 is “outdated” or “fine”.
                    "%1: built for %2, installed %3 — %4",
                    &[&item.package, &item.built_for, &item.installed, &state],
                )
            } else {
                trf("%1: build version not specified", &[&item.package])
            }
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// The result of repairing the appearance: the dialog title and text (simple HTML).
///
/// `escaped_output` is the builder output ALREADY escaped by the shim: it is
/// the raw text of a foreign program, and without escaping it breaks the
/// dialog markup.
pub fn aeroshell_result(ok: bool, escaped_output: &str) -> (String, String) {
    if ok {
        (aeroshell_ok_title(), aeroshell_ok_text())
    } else {
        (
            aeroshell_fail_title(),
            format!("{escaped_output}<br><br>{}", aeroshell_fail_note()),
        )
    }
}
