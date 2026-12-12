//! Recovery from a stale package database: the ONE mechanism every pacman
//! install path of Rexon goes through when the packages do not download.
//!
//! WHY. 29.11.2026, CachyOS, installing Deepin: the rebuilt
//! deepin-session-treeland pulled `deepin-control-center-6.1.101-1.1` from
//! `cachyos-extra-znver4`, EVERY mirror answered `404`, and pacman gave up
//! with `failed to retrieve some files`. The network was fine: the local
//! package database was older than the mirrors, which had already replaced
//! the file with a newer build. The cure is `pacman -Syu`, but Rexon said
//! "the rebuilt package couldn't be installed", and elsewhere even "the
//! servers didn't respond, the internet may be down". The person was left
//! with a terminal, which a buyer coming from Windows does not have.
//!
//! What lives here (decisions only; the executor is
//! [`crate::system_de_exec::system_upgrade_live`]):
//!   * the classifier of a failed pacman run ([`classify`]): stale database
//!     (every failed download is a 404), no connection (anything else),
//!     database locked by someone else, a target the local database does not
//!     know;
//!   * the recovery ladder ([`offer`]): first a full system update
//!     (`pacman -Syu`), then, only if the same 404 comes back, the
//!     distribution's own mirror refresh service and the update again;
//!   * the texts of the offer, its buttons and its outcome;
//!   * the marker stages an executor sends through
//!     [`crate::system_de_exec::DeOpSink`] so that the operation window knows
//!     it may offer the button ([`STAGE_STALE_DB`], [`STAGE_TARGET_MISSING`]).
//!
//! ⛔ Never `pacman -Sy` without `-u`: syncing the database and then
//! installing a package from it is a partial upgrade, which Arch does not
//! support (a new package next to old libraries). The update is always the
//! full `-Syu`, and only after the person pressed the button.
//!
//! ⚠️ About the mirror list: `system_plan` explains why Rexon does NOT
//! re-sort mirrors after SURVIVABLE failures (decided 2026-09-01). Here the
//! case is different: the files did not download at all, even after a full
//! update. And we do not rewrite the files ourselves: we start the
//! distribution's own oneshot unit with its own settings
//! ([`MIRROR_REFRESH_UNITS`]), which also keeps a backup of the old list.
//!
//! SteamOS is excluded on purpose: `/usr` is read-only there, desktops are
//! system extension images, and `pacman -Syu` must never run on it.

use crate::i18n::{tr, trf};
use crate::system::PkgFamily;

/// Why a pacman run failed, as far as recovery is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkgFailure {
    /// Every file that failed to download got a `404` from every mirror that
    /// was asked: the mirrors are fine, the local database is older than them.
    StaleDatabase,
    /// `target not found`: the local database does not know a package. That
    /// may be a stale database too (the package is newer than the last sync),
    /// so one system update is offered, but not the mirror refresh.
    TargetMissing,
    /// The files did not download for another reason (timeout, DNS, refused
    /// connection) or the reasons are mixed: the connection, not the database.
    Network,
    /// Another program holds the package database (`db.lck`): wait and retry.
    DatabaseLocked,
}

/// Marker stage: the operation failed because the package database is stale.
/// Sent with an empty message (nothing goes to the log); the window remembers
/// it and offers the update button when the operation fails.
pub const STAGE_STALE_DB: &str = "pkg_stale_db";
/// Marker stage: a package was not found in the local database.
pub const STAGE_TARGET_MISSING: &str = "pkg_target_missing";
/// Progress stage of the system update itself.
pub const STAGE_UPGRADE: &str = "system_upgrade";

/// How many times a run that hit someone else's database lock is repeated
/// (after waiting for the lock each time).
pub const LOCK_RETRIES: usize = 3;

/// The marker stage for a failure, if the window may offer recovery for it.
pub fn marker_stage(failure: PkgFailure) -> Option<&'static str> {
    match failure {
        PkgFailure::StaleDatabase => Some(STAGE_STALE_DB),
        PkgFailure::TargetMissing => Some(STAGE_TARGET_MISSING),
        PkgFailure::Network | PkgFailure::DatabaseLocked => None,
    }
}

/// The failure behind a marker stage (the inverse of [`marker_stage`]).
pub fn failure_of_stage(stage: &str) -> Option<PkgFailure> {
    match stage {
        STAGE_STALE_DB => Some(PkgFailure::StaleDatabase),
        STAGE_TARGET_MISSING => Some(PkgFailure::TargetMissing),
        _ => None,
    }
}

/// `failed retrieving file '<file>' from <mirror> : <reason>` (with or
/// without the `error:` prefix) → `(file, reason)`.
fn retrieve_failure(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let body = match line.get(..6) {
        Some(head) if head.eq_ignore_ascii_case("error:") => line[6..].trim_start(),
        _ => line,
    };
    let rest = body.strip_prefix("failed retrieving file ")?;
    let rest = rest.strip_prefix('\'')?;
    let close = rest.find('\'')?;
    let file = &rest[..close];
    let rest = rest[close + 1..].trim_start().strip_prefix("from ")?;
    // `<mirror> : <reason>`: the mirror name has no spaces.
    let (_, reason) = rest.split_once(" : ")?;
    Some((file, reason.trim()))
}

/// The curl reason for "the mirror has no such file".
fn is_not_found(reason: &str) -> bool {
    reason.contains("returned error: 404")
}

/// Classify the output of a failed pacman run (stdout and stderr together, or
/// the log of the run). Pacman runs under `LC_ALL=C` everywhere in Rexon, so
/// only the English texts are recognized. `None`: none of the cases above,
/// the caller says what it said before.
///
/// The decision for downloads: [`PkgFailure::StaleDatabase`] only when
/// pacman gave up downloading ([`crate::system_plan::download_failed`]) AND
/// every single retrieve failure in the output is a `404`. One timeout or a
/// refused connection among them, and it is [`PkgFailure::Network`]: a full
/// system update would not help a dropped connection, and offering it would
/// send the person the wrong way.
pub fn classify(output: &str) -> Option<PkgFailure> {
    let lower = output.to_ascii_lowercase();
    // pacman and apk ("unable to lock database"), apt/dpkg ("Could not get
    // lock …", "Unable to acquire the dpkg frontend lock"), zypper ("System
    // management is locked"), rpm ("can't create transaction lock").
    if [
        "unable to lock database",
        "could not lock database",
        "could not get lock",
        "unable to acquire the dpkg frontend lock",
        "unable to lock the administration directory",
        "system management is locked",
        "can't create transaction lock",
    ]
    .iter()
    .any(|m| lower.contains(m))
    {
        return Some(PkgFailure::DatabaseLocked);
    }
    if crate::system_plan::download_failed(output) {
        let reasons: Vec<&str> = output
            .lines()
            .filter_map(retrieve_failure)
            .map(|(_, reason)| reason)
            .collect();
        if !reasons.is_empty() && reasons.iter().all(|r| is_not_found(r)) {
            return Some(PkgFailure::StaleDatabase);
        }
        return Some(PkgFailure::Network);
    }
    if output.lines().any(|l| {
        l.trim()
            .to_ascii_lowercase()
            .starts_with("error: target not found:")
    }) {
        return Some(PkgFailure::TargetMissing);
    }
    None
}

/// The files that every mirror answered with 404 (for the log, not the window).
pub fn missing_files(output: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (file, reason) in output.lines().filter_map(retrieve_failure) {
        if is_not_found(reason) && !out.iter().any(|f| f == file) {
            out.push(file.to_string());
        }
    }
    out
}

// ── The recovery ladder ─────────────────────────────────────────────────

/// What the window offers after a stale-database failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// `pacman -Syu`, then the interrupted step again.
    Upgrade,
    /// The distribution's mirror refresh service, `pacman -Syyu`, then the
    /// interrupted step again.
    Mirrors,
}

/// The distribution's own mirror refresh units, in order of preference.
///
/// * `cachyos-rate-mirrors.service` (CachyOS, package cachyos-rate-mirrors):
///   detects the country itself, rates the Arch and CachyOS lists and keeps
///   the previous file as `*-backup`. It is the tool CachyOS itself sets up.
/// * `reflector.service` (Arch, package reflector): only when its timer is
///   enabled ([`REFLECTOR_TIMER_ENABLED`]): then the person already chose
///   reflector to manage the list with their own `reflector.conf`. The
///   shipped default config names two example countries, and running it on a
///   machine that never configured it would replace a working list with
///   mirrors on the other side of the world.
pub const MIRROR_REFRESH_UNITS: &[&str] = &["cachyos-rate-mirrors.service", "reflector.service"];
/// Where the units live.
pub const SYSTEM_UNIT_DIR: &str = "/usr/lib/systemd/system";
/// The link `systemctl enable reflector.timer` makes.
pub const REFLECTOR_TIMER_ENABLED: &str = "/etc/systemd/system/timers.target.wants/reflector.timer";

/// The mirror refresh unit of this machine, or `None` if there is none Rexon
/// may start. `exists` is a file existence probe (the window and the root
/// helper each ask their own).
pub fn mirror_refresh_unit(exists: &dyn Fn(&str) -> bool) -> Option<&'static str> {
    MIRROR_REFRESH_UNITS.iter().copied().find(|unit| {
        exists(&format!("{SYSTEM_UNIT_DIR}/{unit}"))
            && (*unit != "reflector.service" || exists(REFLECTOR_TIMER_ENABLED))
    })
}

/// The next recovery step. `previous`: what was already done in this chain
/// (`None`: nothing yet); `mirrors_available`: [`mirror_refresh_unit`] found
/// a unit. `None`: nothing more Rexon can do, say [`gave_up_message`].
pub fn offer(
    failure: PkgFailure,
    family: PkgFamily,
    steamos: bool,
    previous: Option<Level>,
    mirrors_available: bool,
) -> Option<Level> {
    if family != PkgFamily::Arch || steamos {
        return None;
    }
    match (failure, previous) {
        (PkgFailure::StaleDatabase | PkgFailure::TargetMissing, None) => Some(Level::Upgrade),
        (PkgFailure::StaleDatabase, Some(Level::Upgrade)) if mirrors_available => {
            Some(Level::Mirrors)
        }
        _ => None,
    }
}

/// [`offer`] with the live machine's facts: the family, SteamOS and whether a
/// mirror refresh unit is there. Reads two files, starts nothing.
pub fn offer_live(failure: PkgFailure, previous: Option<Level>) -> Option<Level> {
    let family = crate::system::DistroDetector::detect_live().family_live();
    let mirrors = mirror_refresh_unit(&|p| std::path::Path::new(p).exists()).is_some();
    offer(
        failure,
        family,
        crate::distro_compat::running_on_steamos(),
        previous,
        mirrors,
    )
}

/// The root commands of a level, in order, for the path without the
/// privilege session (each is prefixed with `pkexec` by the caller). The
/// session helper builds the same list itself ([`upgrade_steps`] with its own
/// probe), it does not take it from the window.
pub fn upgrade_steps(level: Level, unit: Option<&str>) -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|a| a.to_string()).collect::<Vec<String>>();
    let mut steps = Vec::new();
    let refresh = match (level, unit) {
        (Level::Mirrors, Some(unit)) => {
            steps.push(s(&["systemctl", "start", unit]));
            true
        }
        _ => false,
    };
    // After the mirror list changed, `-yy` downloads the databases again from
    // the new mirrors even if the old copies look current.
    let sync = if refresh { "-Syyu" } else { "-Syu" };
    steps.push(s(&[
        "pacman",
        sync,
        "--noconfirm",
        "--noprogressbar",
        "--color",
        "never",
    ]));
    steps
}

// ── Texts ───────────────────────────────────────────────────────────────

/// The failure itself: what happened, that nothing broke, what Rexon offers.
pub fn stale_db_message() -> String {
    tr(
        "The packages couldn't be downloaded: the list of packages on this computer is \
         out of date, and the servers already have newer versions of them.\n\
         Nothing was changed. To continue, the system has to be updated first.",
    )
}

/// The same for a package the local database doesn't know.
pub fn target_missing_message() -> String {
    tr(
        "A package wasn't found in the list of packages on this computer. The list may be \
         out of date.\nNothing was changed. Updating the system may bring the package.",
    )
}

/// The offer under the log: what the button will do and that it is a big action.
pub fn offer_text(level: Level) -> String {
    match level {
        Level::Upgrade => tr(
            "Rexon can update the whole system now (all installed programs get their \
             latest versions — this can take a while) and then continue the installation \
             by itself. You'll only need to enter your password.",
        ),
        Level::Mirrors => tr(
            "The servers still don't have the files after the update. Rexon can refresh \
             the list of servers with your distribution's own tool, update the system \
             once more and continue the installation.",
        ),
    }
}

/// The button of the offer.
pub fn offer_button(level: Level) -> String {
    match level {
        // TRANSLATORS: button; updates the system, then retries the installation.
        Level::Upgrade => tr("Update the system and continue"),
        // TRANSLATORS: button; refreshes the mirror list, updates, retries.
        Level::Mirrors => tr("Refresh the servers and continue"),
    }
}

/// The title of the progress window of the update.
pub fn upgrade_title(level: Level) -> String {
    match level {
        Level::Upgrade => tr("Updating the system"),
        Level::Mirrors => tr("Refreshing the servers and updating the system"),
    }
}

/// First line of the update in the log.
pub fn upgrade_start_message(level: Level) -> String {
    match level {
        Level::Upgrade => tr("🔄 Updating the system before continuing…"),
        Level::Mirrors => tr("🌐 Refreshing the list of servers…"),
    }
}

/// The update went through: the interrupted step comes next.
pub fn upgrade_done_message() -> String {
    tr("✅ The system is updated. Continuing the installation…")
}

/// The update was not started: updating now would split a package set the
/// update guard watches ([`crate::update_guard`], Stage::Hold).
pub fn upgrade_held_message(sets: &[String]) -> String {
    trf(
        // TRANSLATORS: %1 lists package set names (Qt, Plasma…).
        "Rexon didn't update the system: the update available right now would install \
         parts of %1 that don't fit together, and the computer might not start \
         properly. Wait a day or two until your distribution publishes the rest, then \
         try again.",
        &[&sets.join(", ")],
    )
}

/// The update itself failed for lack of the password.
pub fn upgrade_password_message() -> String {
    tr(
        "The system wasn't updated: the administrator password wasn't confirmed. \
        Try again and enter the password in the window that opens.",
    )
}

/// The update can't run here (not Arch/CachyOS, or SteamOS).
pub fn upgrade_unsupported_message() -> String {
    tr(
        "Rexon can't update this system by itself. Update it with your distribution's \
        update tool, then try again.",
    )
}

/// Nothing more Rexon can do: the ladder is exhausted or there is no tool.
pub fn gave_up_message() -> String {
    tr(
        "The servers still don't have the files Rexon needs. This usually fixes itself \
         within a few hours, when the servers catch up. Try again later.",
    )
}

/// The update was refused because the mirror refresh unit is missing (the
/// window offered it, the machine changed meanwhile).
pub fn no_mirror_tool_message() -> String {
    tr("There is no tool for refreshing the list of servers on this computer.")
}

/// The database stayed locked by someone else after all retries.
pub fn locked_message() -> String {
    tr(
        "The package database is busy with another installation (perhaps a background \
         update). Wait until it finishes and try again.",
    )
}

/// What a failure means for the person, when it has its own text here.
pub fn failure_message(failure: PkgFailure) -> String {
    match failure {
        PkgFailure::StaleDatabase => stale_db_message(),
        PkgFailure::TargetMissing => target_missing_message(),
        PkgFailure::Network => crate::system_plan::download_failed_message(),
        PkgFailure::DatabaseLocked => locked_message(),
    }
}

/// The same as a short reason that goes after "couldn't install …:" (lower
/// case, no final full stop): for the places without an operation window
/// (themes, widgets, tools), where there is no button to offer the update.
pub fn failure_reason(failure: PkgFailure) -> String {
    match failure {
        PkgFailure::StaleDatabase => tr(
            "the list of packages on this computer is out of date — update the system, \
             then try again",
        ),
        PkgFailure::TargetMissing => tr(
            "the package isn't in the list of packages on this computer — the list may be \
             out of date, update the system and try again",
        ),
        PkgFailure::Network => {
            tr("the package servers didn't respond — check the internet connection and try again")
        }
        PkgFailure::DatabaseLocked => tr("the package database is busy with another installation"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOT_FOUND: &str = "The requested URL returned error: 404";

    fn retrieve(file: &str, mirror: &str, reason: &str) -> String {
        format!("error: failed retrieving file '{file}' from {mirror} : {reason}\n")
    }

    /// The live output of 29.11.2026 (shortened): every mirror says 404.
    fn deepin_case() -> String {
        let file = "deepin-control-center-6.1.101-1.1-x86_64_v4.pkg.tar.zst";
        let mut out = String::from(":: Retrieving packages...\n");
        for m in [
            "mirror.cachyos.org",
            "cdn77.cachyos.org",
            "fastly.cachyos.org",
        ] {
            out.push_str(&retrieve(file, m, NOT_FOUND));
        }
        out.push_str("warning: too many errors from cdn77.cachyos.org, skipping for the remainder of this transaction\n");
        out.push_str("warning: failed to retrieve some files\n");
        out.push_str("error: failed to commit transaction (failed to retrieve some files)\n");
        out.push_str("Errors occurred, no packages were upgraded.\n");
        out
    }

    #[test]
    fn every_404_is_a_stale_database() {
        assert_eq!(classify(&deepin_case()), Some(PkgFailure::StaleDatabase));
        assert_eq!(
            missing_files(&deepin_case()),
            vec!["deepin-control-center-6.1.101-1.1-x86_64_v4.pkg.tar.zst".to_string()]
        );
    }

    #[test]
    fn a_timeout_is_the_network() {
        let mut out = retrieve(
            "a-1-1-x86_64.pkg.tar.zst",
            "mirror.one",
            "Connection timed out after 10001 milliseconds",
        );
        out.push_str(&retrieve(
            "a-1-1-x86_64.pkg.tar.zst",
            "mirror.two",
            "Could not resolve host: mirror.two",
        ));
        out.push_str("warning: failed to retrieve some files\n");
        out.push_str("error: failed to commit transaction (failed to retrieve some files)\n");
        assert_eq!(classify(&out), Some(PkgFailure::Network));
    }

    #[test]
    fn a_mix_of_404_and_timeouts_is_the_network() {
        let mut out = retrieve("a-1-1-x86_64.pkg.tar.zst", "mirror.one", NOT_FOUND);
        out.push_str(&retrieve(
            "a-1-1-x86_64.pkg.tar.zst",
            "mirror.two",
            "Operation too slow. Less than 1 bytes/sec transferred the last 10 seconds",
        ));
        out.push_str("error: failed to commit transaction (failed to retrieve some files)\n");
        assert_eq!(classify(&out), Some(PkgFailure::Network));
    }

    #[test]
    fn survivable_404_without_the_final_failure_is_not_a_failure() {
        // One mirror lacked the file, the next one served it: the transaction went on.
        let out =
            retrieve("a-1-1-x86_64.pkg.tar.zst", "mirror.one", NOT_FOUND) + "(1/1) installing a\n";
        assert_eq!(classify(&out), None);
    }

    #[test]
    fn a_download_failure_without_reasons_is_the_network() {
        let out = "error: failed to commit transaction (failed to retrieve some files)\n";
        assert_eq!(classify(out), Some(PkgFailure::Network));
    }

    #[test]
    fn a_locked_database_is_waited_for() {
        for out in [
            "error: failed to init transaction (unable to lock database)\n\
             error: could not lock database: File exists\n",
            ":: Synchronizing package databases...\n\
             error: failed to synchronize all databases (unable to lock database)\n",
            "E: Could not get lock /var/lib/dpkg/lock-frontend. It is held by process 4242 \
             (apt-get)\nE: Unable to acquire the dpkg frontend lock \
             (/var/lib/dpkg/lock-frontend), is another process using it?\n",
            "System management is locked by the application with pid 4242 (zypper).\n",
            "error: can't create transaction lock on /usr/lib/sysimage/rpm/.rpm.lock \
             (Resource temporarily unavailable)\n",
        ] {
            assert_eq!(classify(out), Some(PkgFailure::DatabaseLocked), "{out}");
        }
    }

    #[test]
    fn an_unknown_target_is_its_own_case() {
        let out = "error: target not found: deepin-new-thing\n";
        assert_eq!(classify(out), Some(PkgFailure::TargetMissing));
        assert_eq!(classify("error: something else\n"), None);
    }

    #[test]
    fn the_ladder_is_upgrade_then_mirrors_then_nothing() {
        let a = PkgFamily::Arch;
        let stale = PkgFailure::StaleDatabase;
        assert_eq!(offer(stale, a, false, None, true), Some(Level::Upgrade));
        assert_eq!(offer(stale, a, false, None, false), Some(Level::Upgrade));
        assert_eq!(
            offer(stale, a, false, Some(Level::Upgrade), true),
            Some(Level::Mirrors)
        );
        assert_eq!(offer(stale, a, false, Some(Level::Upgrade), false), None);
        assert_eq!(offer(stale, a, false, Some(Level::Mirrors), true), None);
        // A missing target: one update, never the mirrors.
        let missing = PkgFailure::TargetMissing;
        assert_eq!(offer(missing, a, false, None, true), Some(Level::Upgrade));
        assert_eq!(offer(missing, a, false, Some(Level::Upgrade), true), None);
        // The network and the lock are not cured by an update.
        assert_eq!(offer(PkgFailure::Network, a, false, None, true), None);
        assert_eq!(
            offer(PkgFailure::DatabaseLocked, a, false, None, true),
            None
        );
        // SteamOS and other families: never.
        assert_eq!(offer(stale, a, true, None, true), None);
        assert_eq!(offer(stale, PkgFamily::Debian, false, None, true), None);
    }

    #[test]
    fn the_update_is_always_full() {
        for level in [Level::Upgrade, Level::Mirrors] {
            for unit in [None, Some("cachyos-rate-mirrors.service")] {
                let steps = upgrade_steps(level, unit);
                let pacman = steps.last().unwrap();
                assert_eq!(pacman[0], "pacman");
                assert!(pacman[1].starts_with("-Sy") && pacman[1].ends_with('u'));
                assert!(pacman.contains(&"--noconfirm".to_string()));
                // Never a bare `-Sy`, nowhere in the steps.
                assert!(steps.iter().flatten().all(|a| a != "-Sy"));
            }
        }
        assert_eq!(
            upgrade_steps(Level::Mirrors, Some("cachyos-rate-mirrors.service"))[0],
            vec!["systemctl", "start", "cachyos-rate-mirrors.service"]
        );
        assert_eq!(upgrade_steps(Level::Upgrade, None).len(), 1);
    }

    #[test]
    fn reflector_only_with_its_timer() {
        let cachy = |p: &str| p == "/usr/lib/systemd/system/cachyos-rate-mirrors.service";
        assert_eq!(
            mirror_refresh_unit(&cachy),
            Some("cachyos-rate-mirrors.service")
        );
        let reflector_only = |p: &str| p == "/usr/lib/systemd/system/reflector.service";
        assert_eq!(mirror_refresh_unit(&reflector_only), None);
        let reflector_timer = |p: &str| {
            p == "/usr/lib/systemd/system/reflector.service" || p == REFLECTOR_TIMER_ENABLED
        };
        assert_eq!(
            mirror_refresh_unit(&reflector_timer),
            Some("reflector.service")
        );
        assert_eq!(mirror_refresh_unit(&|_| false), None);
    }

    #[test]
    fn markers_round_trip() {
        for f in [PkgFailure::StaleDatabase, PkgFailure::TargetMissing] {
            assert_eq!(failure_of_stage(marker_stage(f).unwrap()), Some(f));
        }
        assert_eq!(marker_stage(PkgFailure::Network), None);
        assert_eq!(failure_of_stage("raw"), None);
    }
}
