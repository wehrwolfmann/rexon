//! PackageKit: the second way to install and remove desktop packages.
//!
//! WHY. The first way runs the distribution's own package manager (pacman,
//! apt-get, dnf, zypper) as root through `pkexec` and Rexon's own polkit
//! rules. That needs a `pkexec` binary, our helper and our policy on the
//! machine, which a strictly confined Snap does not have: there the only
//! door to the system's packages is the PackageKit service on the system bus
//! (the `packagekit-control` interface). On Fedora, openSUSE, Debian, Ubuntu
//! and LMDE the same service gives one code path for all of them, with the
//! password asked by the service itself (polkit) instead of our rules.
//!
//! WHICH WAY (decision of Wehrwolfmann, 11.12.2026), taken by the core
//! automatically, never asked and never a setting ([`choose_backend`]):
//!   * Arch / CachyOS (pacman) — ALWAYS the native pacman way: the AUR,
//!     package groups, rebuilds, the trial transaction and the
//!     «replace X with Y?» question exist only there;
//!   * inside a Snap (`SNAP` is set) — PackageKit, if the service answers;
//!   * Fedora, openSUSE, Debian/Ubuntu/LMDE — PackageKit, if the service is
//!     on the system bus and answers;
//!   * anything else, or no service (minimal installs ship without it) — the
//!     native way, as before.
//!
//! WHAT PACKAGEKIT CANNOT DO, and where it is handled:
//!   * no AUR — Arch never comes here; a Snap on Arch says the AUR part was
//!     skipped (`system_de_exec`);
//!   * no comps groups (`@kde-desktop-environment` on Fedora): `Resolve` knows
//!     package names only ([`group_names`]); outside a Snap such a set goes the
//!     native way, inside a Snap it is a clear refusal;
//!   * no questions in the middle of a transaction: a conflict or a
//!     replacement fails it. We run the transaction as a simulation first
//!     (no password needed) and refuse BEFORE the password if it would remove
//!     packages ([`plan_from_simulation`]); what still fails is explained by
//!     [`failure_message`] with a technical line the person can copy and send;
//!   * no fine options of the native commands. LOST here, on purpose and
//!     visibly: `apt-get --no-install-recommends` and `zypper
//!     --no-recommends` (PackageKit installs what the distribution's own
//!     configuration says, usually WITH recommended packages, so a desktop
//!     set can be larger than the native way's), `apt-get remove --purge`
//!     (configuration files of removed packages stay in /etc on Debian).
//!     `pacman --needed` is emulated: names already installed are not sent.
//!
//! The numbers below are the D-Bus ABI of PackageKit 1.x (checked against the
//! 1.2.8, 1.3.0 and 1.4.1 releases: identical). The development branch 1.99
//! renumbers them; a daemon whose `VersionMajor` is not 1 is not used.
//!
//! The split is the usual one: everything here except [`LivePackageKit`] is
//! pure and tested with scripted events; the live client is the only code
//! that touches the bus.

use crate::i18n::{ntr, tr, trf};
use crate::system::PkgFamily;

// ============================================================================
// PackageKit 1.x ABI
// ============================================================================

/// Bus name, object path and interfaces of the service.
pub const BUS_NAME: &str = "org.freedesktop.PackageKit";
pub const OBJECT_PATH: &str = "/org/freedesktop/PackageKit";
pub const IFACE: &str = "org.freedesktop.PackageKit";
pub const TX_IFACE: &str = "org.freedesktop.PackageKit.Transaction";

/// `PkFilterEnum` values (a filter argument is a bitfield `1 << value`).
pub mod filter {
    pub const NONE: u32 = 1;
    pub const INSTALLED: u32 = 2;
    pub const NOT_INSTALLED: u32 = 3;
    pub const NEWEST: u32 = 16;
    pub const ARCH: u32 = 18;
}

/// `PkTransactionFlagEnum` values (bitfield `1 << value`).
pub mod tx_flag {
    pub const ONLY_TRUSTED: u32 = 1;
    pub const SIMULATE: u32 = 2;
}

/// `PkInfoEnum` values of the `Package` signal.
pub mod info {
    pub const INSTALLED: u32 = 1;
    pub const AVAILABLE: u32 = 2;
    pub const DOWNLOADING: u32 = 10;
    pub const UPDATING: u32 = 11;
    pub const INSTALLING: u32 = 12;
    pub const REMOVING: u32 = 13;
    pub const OBSOLETING: u32 = 15;
    pub const REINSTALLING: u32 = 19;
    pub const DOWNGRADING: u32 = 20;
    pub const INSTALL: u32 = 27;
    pub const REMOVE: u32 = 28;
    pub const OBSOLETE: u32 = 29;
    pub const DOWNGRADE: u32 = 30;
}

/// `PkStatusEnum` values of the `Status` property.
pub mod status {
    pub const DOWNLOAD: u32 = 8;
    pub const INSTALL: u32 = 9;
    pub const REMOVE: u32 = 6;
    pub const WAITING_FOR_LOCK: u32 = 30;
    pub const WAITING_FOR_AUTH: u32 = 31;
}

/// `PkExitEnum` values of the `Finished` signal.
pub mod exit {
    pub const SUCCESS: u32 = 1;
    pub const FAILED: u32 = 2;
    pub const CANCELLED: u32 = 3;
}

/// `PkRestartEnum` values of the `RequireRestart` signal that need a reboot.
const RESTART_SYSTEM: u32 = 4;
const RESTART_SECURITY_SYSTEM: u32 = 6;

/// `PkErrorEnum` values Rexon explains in words.
pub mod error {
    pub const NO_NETWORK: u32 = 2;
    pub const NOT_SUPPORTED: u32 = 3;
    pub const GPG_FAILURE: u32 = 5;
    pub const PACKAGE_NOT_INSTALLED: u32 = 7;
    pub const PACKAGE_NOT_FOUND: u32 = 8;
    pub const PACKAGE_ALREADY_INSTALLED: u32 = 9;
    pub const PACKAGE_DOWNLOAD_FAILED: u32 = 10;
    pub const DEP_RESOLUTION_FAILED: u32 = 13;
    pub const TRANSACTION_CANCELLED: u32 = 17;
    pub const REPO_NOT_FOUND: u32 = 19;
    pub const CANNOT_REMOVE_SYSTEM_PACKAGE: u32 = 20;
    pub const CANNOT_GET_LOCK: u32 = 26;
    pub const BAD_GPG_SIGNATURE: u32 = 30;
    pub const MISSING_GPG_SIGNATURE: u32 = 31;
    pub const FILE_CONFLICTS: u32 = 35;
    pub const PACKAGE_CONFLICTS: u32 = 36;
    pub const REPO_NOT_AVAILABLE: u32 = 37;
    pub const PACKAGE_INSTALL_BLOCKED: u32 = 39;
    pub const ALL_PACKAGES_ALREADY_INSTALLED: u32 = 41;
    pub const NO_MORE_MIRRORS_TO_TRY: u32 = 43;
    pub const NO_SPACE_ON_DEVICE: u32 = 46;
    pub const NOT_AUTHORIZED: u32 = 48;
    pub const CANNOT_INSTALL_REPO_UNSIGNED: u32 = 50;
    pub const PACKAGE_FAILED_TO_INSTALL: u32 = 58;
    pub const PACKAGE_FAILED_TO_REMOVE: u32 = 59;
    pub const CANNOT_FETCH_SOURCES: u32 = 64;
    pub const LOCK_REQUIRED: u32 = 67;
}

/// The service's own name of an error code (`pk_error_enum_to_string`): goes
/// into the technical line the person copies, so a report reads the same
/// on every language.
pub fn error_code_name(code: u32) -> String {
    let name = match code {
        0 => "unknown",
        1 => "oom",
        error::NO_NETWORK => "no-network",
        3 => "not-supported",
        4 => "internal-error",
        error::GPG_FAILURE => "gpg-failure",
        6 => "package-id-invalid",
        error::PACKAGE_NOT_INSTALLED => "package-not-installed",
        error::PACKAGE_NOT_FOUND => "package-not-found",
        error::PACKAGE_ALREADY_INSTALLED => "package-already-installed",
        error::PACKAGE_DOWNLOAD_FAILED => "package-download-failed",
        error::DEP_RESOLUTION_FAILED => "dep-resolution-failed",
        16 => "transaction-error",
        error::TRANSACTION_CANCELLED => "transaction-cancelled",
        18 => "no-cache",
        error::REPO_NOT_FOUND => "repo-not-found",
        error::CANNOT_REMOVE_SYSTEM_PACKAGE => "cannot-remove-system-package",
        21 => "process-kill",
        22 => "failed-initialization",
        23 => "failed-finalise",
        24 => "failed-config-parsing",
        error::CANNOT_GET_LOCK => "cannot-get-lock",
        error::BAD_GPG_SIGNATURE => "bad-gpg-signature",
        error::MISSING_GPG_SIGNATURE => "missing-gpg-signature",
        33 => "repo-configuration-error",
        error::FILE_CONFLICTS => "file-conflicts",
        error::PACKAGE_CONFLICTS => "package-conflicts",
        error::REPO_NOT_AVAILABLE => "repo-not-available",
        error::PACKAGE_INSTALL_BLOCKED => "package-install-blocked",
        40 => "package-corrupt",
        error::ALL_PACKAGES_ALREADY_INSTALLED => "all-packages-already-installed",
        error::NO_MORE_MIRRORS_TO_TRY => "no-more-mirrors-to-try",
        45 => "incompatible-architecture",
        error::NO_SPACE_ON_DEVICE => "no-space-on-device",
        error::NOT_AUTHORIZED => "not-authorized",
        error::CANNOT_INSTALL_REPO_UNSIGNED => "cannot-install-repo-unsigned",
        56 => "package-failed-to-configure",
        error::PACKAGE_FAILED_TO_INSTALL => "package-failed-to-install",
        error::PACKAGE_FAILED_TO_REMOVE => "package-failed-to-remove",
        61 => "package-database-changed",
        error::CANNOT_FETCH_SOURCES => "cannot-fetch-sources",
        66 => "unfinished-transaction",
        error::LOCK_REQUIRED => "lock-required",
        _ => return format!("error-{code}"),
    };
    name.to_string()
}

/// A bitfield of enum values.
pub fn bits(values: &[u32]) -> u64 {
    values.iter().fold(0u64, |acc, v| acc | (1u64 << v))
}

// ============================================================================
// Which way: the core's decision
// ============================================================================

/// Who installs and removes desktop packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkgBackend {
    /// The distribution's package manager through `pkexec` (as before).
    Native,
    /// The PackageKit service on the system bus.
    PackageKit,
}

/// Whether Rexon runs inside a Snap: snapd sets `SNAP` for every confined app.
pub fn in_snap(snap_env: &str) -> bool {
    !snap_env.trim().is_empty()
}

/// Families where PackageKit is used outside a sandbox: their native
/// managers have a maintained PackageKit backend (dnf5, zypp, apt), and Rexon
/// gives them nothing PackageKit cannot (no AUR, no groups of the pacman kind).
pub fn family_eligible(family: PkgFamily) -> bool {
    matches!(
        family,
        PkgFamily::Fedora | PkgFamily::Suse | PkgFamily::Debian
    )
}

/// The way for this machine. `service_answers` is asked only where the answer
/// matters (never on Arch outside a Snap): asking means connecting to the
/// system bus and, for an activatable service, starting it.
pub fn choose_backend(
    family: PkgFamily,
    snap: bool,
    service_answers: &dyn Fn() -> bool,
) -> PkgBackend {
    // Inside a Snap there is no `pkexec` and no pacman/apt of the host: the
    // service is the only way, on any family, Arch included.
    let eligible = snap || (family != PkgFamily::Arch && family_eligible(family));
    if eligible && service_answers() {
        PkgBackend::PackageKit
    } else {
        PkgBackend::Native
    }
}

/// Names `Resolve` cannot turn into packages: comps groups and environments
/// of Fedora (`@kde-desktop-environment`). PackageKit's dnf5 backend resolves
/// package names only.
pub fn group_names(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|n| n.starts_with('@'))
        .cloned()
        .collect()
}

// ============================================================================
// Transactions: calls and events
// ============================================================================

/// One transaction method.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PkCall {
    /// `RefreshCache(force)`: the repository metadata, as `apt-get update` /
    /// `dnf makecache` of the native way.
    RefreshCache { force: bool },
    /// `Resolve(filter, names)`.
    Resolve { filter: u64, names: Vec<String> },
    /// `InstallPackages(flags, ids)`.
    Install { flags: u64, ids: Vec<String> },
    /// `RequiredBy(filter, ids, recursive)`: the packages that depend on these.
    RequiredBy {
        filter: u64,
        ids: Vec<String>,
        recursive: bool,
    },
    /// `RemovePackages(flags, ids, allow_deps, autoremove)`.
    Remove {
        flags: u64,
        ids: Vec<String>,
        allow_deps: bool,
        autoremove: bool,
    },
    /// `SearchFiles(filter, paths)`: the packages that own these files.
    SearchFiles { filter: u64, paths: Vec<String> },
    /// `GetFiles(ids)`: the file lists of these packages.
    GetFiles { ids: Vec<String> },
}

impl PkCall {
    /// The role name for the technical line.
    pub fn role(&self) -> &'static str {
        match self {
            PkCall::RefreshCache { .. } => "refresh-cache",
            PkCall::Resolve { .. } => "resolve",
            PkCall::RequiredBy { .. } => "required-by",
            PkCall::SearchFiles { .. } => "search-files",
            PkCall::GetFiles { .. } => "get-files",
            PkCall::Install { flags, .. } | PkCall::Remove { flags, .. }
                if flags & bits(&[tx_flag::SIMULATE]) != 0 =>
            {
                match self {
                    PkCall::Install { .. } => "install-packages (simulate)",
                    _ => "remove-packages (simulate)",
                }
            }
            PkCall::Install { .. } => "install-packages",
            PkCall::Remove { .. } => "remove-packages",
        }
    }
}

/// What the transaction says while it runs (signals and property changes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PkEvent {
    /// `Package(info, package_id, summary)`.
    Package { info: u32, id: String },
    /// `ItemProgress(id, status, percentage)`.
    ItemProgress {
        id: String,
        status: u32,
        percent: u32,
    },
    /// The `Percentage` property (101 = unknown).
    Percentage(u32),
    /// The `Status` property.
    Status(u32),
    /// `ErrorCode(code, details)`.
    ErrorCode { code: u32, details: String },
    /// `RequireRestart(type, package_id)`.
    RequireRestart { kind: u32 },
    /// `Files(package_id, file_list)`.
    Files { id: String, files: Vec<String> },
    /// `Finished(exit, runtime)`: the last event.
    Finished { exit: u32 },
    /// The service left the bus before `Finished`.
    ServiceVanished,
}

/// The transport: one transaction from the first event to `Finished`. The
/// live one is [`LivePackageKit`]; tests script the events.
pub trait PkTransport: Send + Sync {
    /// Whether the service is there and answers (`VersionMajor` is 1).
    fn probe(&self) -> bool;
    /// Run one transaction and feed its events to `on_event` in order.
    /// `Err`: the transaction could not be created or started at all (a bus
    /// failure), with the reason.
    fn run(&self, call: &PkCall, on_event: &mut dyn FnMut(&PkEvent)) -> Result<(), String>;
    /// Whether polkit may ask for a password at all. Root is always allowed,
    /// yet the service still passes through "waiting for authentication":
    /// then the window must not promise a password dialog that never comes.
    fn may_ask_password(&self) -> bool {
        true
    }
}

/// A package id `name;version;arch;data` split into its parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageId {
    pub name: String,
    pub version: String,
    pub arch: String,
    pub data: String,
}

impl PackageId {
    pub fn parse(id: &str) -> Option<PackageId> {
        let mut it = id.splitn(4, ';');
        let name = it.next()?.to_string();
        if name.is_empty() {
            return None;
        }
        Some(PackageId {
            name,
            version: it.next().unwrap_or("").to_string(),
            arch: it.next().unwrap_or("").to_string(),
            data: it.next().unwrap_or("").to_string(),
        })
    }
}

/// The package name of an id (the whole string if it does not parse).
pub fn id_name(id: &str) -> String {
    PackageId::parse(id).map_or_else(|| id.to_string(), |p| p.name)
}

/// How a transaction ended.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TxResult {
    /// The role, for the technical line.
    pub role: String,
    /// `Finished` exit code; `None`: no `Finished` came.
    pub exit: Option<u32>,
    /// The last `ErrorCode`.
    pub error: Option<(u32, String)>,
    /// `Package` signals in order: `(info, id)`.
    pub packages: Vec<(u32, String)>,
    /// `Files` signals in order: `(id, files)`.
    pub files: Vec<(String, Vec<String>)>,
    /// A `RequireRestart` asked for a reboot.
    pub reboot: bool,
    /// The service left the bus in the middle.
    pub vanished: bool,
    /// The transport could not run the transaction at all.
    pub bus_error: Option<String>,
}

impl TxResult {
    pub fn ok(&self) -> bool {
        self.exit == Some(exit::SUCCESS) && self.bus_error.is_none() && !self.vanished
    }
    pub fn not_authorized(&self) -> bool {
        self.error
            .as_ref()
            .is_some_and(|(c, _)| *c == error::NOT_AUTHORIZED)
    }
    fn absorb(&mut self, ev: &PkEvent) {
        match ev {
            PkEvent::Package { info, id } => self.packages.push((*info, id.clone())),
            PkEvent::Files { id, files } => self.files.push((id.clone(), files.clone())),
            PkEvent::ErrorCode { code, details } => self.error = Some((*code, details.clone())),
            PkEvent::RequireRestart { kind } => {
                if *kind == RESTART_SYSTEM || *kind == RESTART_SECURITY_SYSTEM {
                    self.reboot = true;
                }
            }
            PkEvent::Finished { exit } => self.exit = Some(*exit),
            PkEvent::ServiceVanished => self.vanished = true,
            _ => {}
        }
    }
}

// ============================================================================
// Progress: events → lines of the same window the native way uses
// ============================================================================

/// What the operation does, for progress lines and the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkOp {
    Install,
    Remove,
}

/// One progress message: `(stage, text, bar fraction)`, the same triple
/// `DeOpSink::progress` takes.
pub type ProgressLine = (String, String, Option<f64>);

/// Turns events into window lines. Lines that would repeat (status changes
/// come many times) are said once; the bar moves only on a new whole percent.
#[derive(Debug, Default)]
pub struct Progress {
    op: Option<PkOp>,
    /// How many packages the transaction has (from the simulation): the
    /// `(k/N)` counter of package lines, as with pacman.
    total: Option<usize>,
    done: usize,
    shown: std::collections::HashSet<String>,
    said_download: bool,
    said_lock: bool,
    said_auth: bool,
    /// The caller is root: the "waiting for the password" line is not said.
    no_password: bool,
    last_percent: Option<u32>,
}

impl Progress {
    pub fn new(op: PkOp, total: Option<usize>) -> Self {
        Progress {
            op: Some(op),
            total,
            ..Default::default()
        }
    }

    /// Whether a password can be asked (`PkTransport::may_ask_password`).
    pub fn with_password(mut self, may_ask: bool) -> Self {
        self.no_password = !may_ask;
        self
    }

    fn op(&self) -> PkOp {
        self.op.unwrap_or(PkOp::Install)
    }

    /// The bar share for the transaction's own percentage: the same band the
    /// native way gives the package manager (install 5..65 %, remove 10..95 %).
    pub fn fraction(op: PkOp, percent: u32) -> Option<f64> {
        if percent > 100 {
            return None;
        }
        let p = percent as f64 / 100.0;
        Some(match op {
            PkOp::Install => 0.05 + 0.60 * p,
            PkOp::Remove => 0.10 + 0.85 * p,
        })
    }

    fn stage_main(&self) -> &'static str {
        match self.op() {
            PkOp::Install => "install",
            PkOp::Remove => "remove",
        }
    }

    fn package_line(&mut self, name: &str, removing: bool) -> Option<ProgressLine> {
        if !self.shown.insert(name.to_string()) {
            return None;
        }
        self.done += 1;
        let label = if removing {
            crate::system_plan::pacman_action_label("removing")
        } else {
            crate::system_plan::pacman_action_label("installing")
        };
        let text = match self.total {
            Some(total) if total >= self.done => {
                format!("📦 ({}/{}) {}: {}", self.done, total, label, name)
            }
            _ => format!("📦 {label}: {name}"),
        };
        Some((
            crate::de_progress::STAGE_PKG_INSTALL.to_string(),
            text,
            None,
        ))
    }

    /// The window line for one event, if any.
    pub fn line(&mut self, ev: &PkEvent) -> Option<ProgressLine> {
        match ev {
            PkEvent::Percentage(p) => {
                // The service restarts its percentage per phase (download,
                // then install): the bar only goes forward.
                if *p > 100 || self.last_percent.is_some_and(|last| *p <= last) {
                    return None;
                }
                self.last_percent = Some(*p);
                Some((
                    self.stage_main().to_string(),
                    String::new(),
                    Self::fraction(self.op(), *p),
                ))
            }
            // A removal downloads nothing the person waits for (the service
            // reports loading its metadata as a download).
            PkEvent::Status(status::DOWNLOAD) if self.op() == PkOp::Remove => None,
            PkEvent::Package {
                info: info::DOWNLOADING,
                ..
            } if self.op() == PkOp::Remove => None,
            PkEvent::Status(s) => match *s {
                status::WAITING_FOR_AUTH if !self.said_auth && !self.no_password => {
                    self.said_auth = true;
                    Some((self.stage_main().to_string(), waiting_auth_message(), None))
                }
                status::WAITING_FOR_LOCK if !self.said_lock => {
                    self.said_lock = true;
                    Some((self.stage_main().to_string(), waiting_lock_message(), None))
                }
                status::DOWNLOAD if !self.said_download => {
                    self.said_download = true;
                    Some((
                        "download".to_string(),
                        crate::system_plan::pkg_download_start_message(),
                        None,
                    ))
                }
                _ => None,
            },
            PkEvent::Package { info: i, id } => {
                let name = id_name(id);
                match *i {
                    info::DOWNLOADING => Some((
                        "download".to_string(),
                        crate::system_plan::pkg_download_message(&name),
                        None,
                    )),
                    info::INSTALLING | info::UPDATING | info::REINSTALLING | info::DOWNGRADING => {
                        self.package_line(&name, false)
                    }
                    info::REMOVING | info::OBSOLETING => self.package_line(&name, true),
                    _ => None,
                }
            }
            PkEvent::ItemProgress { id, status: st, .. } => {
                // dnf5 reports the item being installed only this way.
                let name = id_name(id);
                match *st {
                    status::INSTALL => self.package_line(&name, false),
                    status::REMOVE => self.package_line(&name, true),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// Run one transaction: events go to `progress` (window lines) and fold into
/// the result.
pub fn run_tx(
    t: &dyn PkTransport,
    call: &PkCall,
    progress: Option<&mut Progress>,
    emit: &mut dyn FnMut(ProgressLine),
) -> TxResult {
    let mut result = TxResult {
        role: call.role().to_string(),
        ..Default::default()
    };
    let mut progress = progress;
    let outcome = t.run(call, &mut |ev: &PkEvent| {
        result.absorb(ev);
        if let Some(p) = progress.as_deref_mut() {
            if let Some(line) = p.line(ev) {
                emit(line);
            }
        }
    });
    if let Err(e) = outcome {
        result.bus_error = Some(e);
    }
    if result.exit.is_none() && result.bus_error.is_none() && !result.vanished {
        // The transport returned without `Finished`: the same as vanishing.
        result.vanished = true;
    }
    crate::log_info!(
        "packagekit",
        "{}: exit {:?}, error {:?}, packages {}, vanished {}, bus {:?}",
        result.role,
        result.exit,
        result.error,
        result.packages.len(),
        result.vanished,
        result.bus_error
    );
    result
}

// ============================================================================
// Resolve and simulation → what to send
// ============================================================================

/// The service's `DistroId` (`ubuntu;24.04;x86_64`) as os-release text for
/// [`crate::system::DistroDetector`]: inside a snap the host's os-release may
/// be unreadable (the default policy lets a strict snap read none of
/// `/var/lib/snapd/hostfs`), and the service is the one that knows the host.
/// `None`: no id.
pub fn os_release_from_distro_id(distro_id: &str) -> Option<String> {
    let mut parts = distro_id.trim().split(';');
    let id = parts.next().map(str::trim).filter(|s| !s.is_empty())?;
    let version = parts.next().map(str::trim).unwrap_or("");
    let quote = |v: &str| v.replace(['"', '\n', '\\'], "");
    let mut text = format!("ID={}\n", quote(id));
    if !version.is_empty() {
        text.push_str(&format!("VERSION_ID=\"{}\"\n", quote(version)));
    }
    Some(text)
}

/// Which of the programs `names` the host has installed, by the files the
/// installed packages own (`/usr/bin/<name>`, `/bin/<name>`): one
/// `SearchFiles` for all of them, then one `GetFiles` for the packages found,
/// to tell which program each one brought. `None`: the service gave no
/// answer. Inside a snap the host's `PATH` is out of sight, and this is how
/// "is this desktop installed" is answered there.
pub fn installed_programs(
    t: &dyn PkTransport,
    names: &[&str],
) -> Option<std::collections::HashSet<String>> {
    let mut wanted: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for name in names {
        for dir in ["/usr/bin", "/bin"] {
            wanted.insert(format!("{dir}/{name}"), name.to_string());
        }
    }
    let mut paths: Vec<String> = wanted.keys().cloned().collect();
    paths.sort();
    let found = run_tx(
        t,
        &PkCall::SearchFiles {
            filter: bits(&[filter::INSTALLED]),
            paths,
        },
        None,
        &mut |_| {},
    );
    if !found.ok() {
        return None;
    }
    let mut ids: Vec<String> = found.packages.iter().map(|(_, id)| id.clone()).collect();
    ids.sort();
    ids.dedup();
    if ids.is_empty() {
        return Some(Default::default());
    }
    let listed = run_tx(t, &PkCall::GetFiles { ids }, None, &mut |_| {});
    if !listed.ok() {
        return None;
    }
    Some(
        listed
            .files
            .iter()
            .flat_map(|(_, files)| files.iter())
            .filter_map(|f| wanted.get(f).cloned())
            .collect(),
    )
}

/// The host's os-release as the service tells it (`DistroId`), for
/// [`crate::system::DistroDetector::detect_live`] inside a snap. Kept once
/// known: the host does not change under a running program. A missing answer
/// is not kept, so a permission granted later is seen without a restart.
pub fn host_os_release_live() -> Option<String> {
    static HOST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if let Some(text) = HOST.get() {
        return Some(text.clone());
    }
    let text = os_release_from_distro_id(&LivePackageKit::shared()?.distro_id()?)?;
    Some(HOST.get_or_init(|| text).clone())
}

/// Why desktops can't be installed from this snap right now, for the
/// desktop card in place of "not available on your distribution": without
/// the service the host's distribution is unknown, and that note would name
/// the wrong cause. `None`: not a snap, or the service answers.
pub fn snap_live_reason() -> Option<String> {
    if !crate::self_locate::in_snap() || host_os_release_live().is_some() {
        return None;
    }
    let report = crate::utils::run(
        &crate::utils::RunSpec {
            argv: [
                "snapctl",
                "is-connected",
                crate::self_locate::SNAP_PACKAGEKIT_PLUG,
            ]
            .iter()
            .map(|a| a.to_string())
            .collect(),
            output: crate::utils::RunOutput::Capture,
            timeout_secs: Some(10),
            ..Default::default()
        },
        None,
    );
    Some(snap_unavailable_message(report.returncode))
}

/// The programs of every desktop ([`crate::system::de_installed_binaries`])
/// the host has installed, asked from the service in one go
/// ([`installed_programs`]) and kept for a few seconds: pages ask desktop by
/// desktop, and an install or removal must show up soon after. No service:
/// an empty set (nothing is reported installed).
pub fn host_desktop_programs_live() -> std::collections::HashSet<String> {
    type Cached = Option<(std::time::Instant, std::collections::HashSet<String>)>;
    static CACHE: std::sync::Mutex<Cached> = std::sync::Mutex::new(None);
    const FRESH: std::time::Duration = std::time::Duration::from_secs(3);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, set)) = cache.as_ref() {
        if at.elapsed() < FRESH {
            return set.clone();
        }
    }
    let mut names: Vec<&str> = crate::system::DE_META
        .iter()
        .flat_map(|m| crate::system::de_installed_binaries(m.id).iter().copied())
        .collect();
    names.sort_unstable();
    names.dedup();
    let set = LivePackageKit::shared()
        .and_then(|t| installed_programs(t, &names))
        .unwrap_or_default();
    *cache = Some((std::time::Instant::now(), set.clone()));
    set
}

/// Whether `name` is installed, by `Resolve` with the installed filter.
/// `None`: the service gave no answer. Inside a snap this is the only way to
/// see the host's package database.
pub fn installed_by_service(t: &dyn PkTransport, name: &str) -> Option<bool> {
    let r = run_tx(
        t,
        &PkCall::Resolve {
            filter: bits(&[filter::INSTALLED]),
            names: vec![name.to_string()],
        },
        None,
        &mut |_| {},
    );
    r.ok()
        .then(|| r.packages.iter().any(|(_, id)| id_name(id) == name))
}

/// A split-off part of a package being removed (`sway-config-upstream`,
/// `sway-systemd` of `sway`): it came with that package and goes with it,
/// it is not another program that needs it.
fn is_subpackage(requirer: &str, set: &std::collections::HashSet<&str>) -> bool {
    set.iter().any(|p| {
        requirer
            .strip_prefix(p)
            .is_some_and(|rest| rest.starts_with('-'))
    })
}

/// A package that stays and the outside packages that need it.
pub type HeldPackage = (String, Vec<String>);

/// Which of the installed `(name, id)` pairs can go: a package stays when an
/// installed package outside the set being removed depends on it (the
/// `Required By` check of the native pacman way), and that repeats until
/// nothing changes: what a kept package needs stays as well. A split-off
/// part of a package in the set (`sway-systemd`) does not hold it. `requirers`:
/// the names `RequiredBy` gave for each name. → `(removable, skipped with
/// the outside packages that hold them)`.
pub fn removable_by_requirers(
    installed: &[(String, String)],
    requirers: &dyn Fn(&str) -> Vec<String>,
) -> (Vec<(String, String)>, Vec<HeldPackage>) {
    let req: Vec<Vec<String>> = installed.iter().map(|(n, _)| requirers(n)).collect();
    let mut gone: Vec<bool> = vec![true; installed.len()];
    let mut held_by: Vec<Vec<String>> = vec![Vec::new(); installed.len()];
    loop {
        let set: std::collections::HashSet<&str> = installed
            .iter()
            .zip(&gone)
            .filter(|(_, g)| **g)
            .map(|((n, _), _)| n.as_str())
            .collect();
        let mut changed = false;
        for (i, (name, _)) in installed.iter().enumerate() {
            if !gone[i] {
                continue;
            }
            let outside: Vec<String> = req[i]
                .iter()
                .filter(|r| *r != name && !set.contains(r.as_str()) && !is_subpackage(r, &set))
                .cloned()
                .collect();
            if !outside.is_empty() {
                gone[i] = false;
                held_by[i] = outside;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut removable = Vec::new();
    let mut skipped = Vec::new();
    for (i, pair) in installed.iter().enumerate() {
        if gone[i] {
            removable.push(pair.clone());
        } else {
            skipped.push((pair.0.clone(), std::mem::take(&mut held_by[i])));
        }
    }
    (removable, skipped)
}

/// What `Resolve` said about the requested names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
    /// Ids to install: one per name that is not installed yet.
    pub install_ids: Vec<String>,
    /// Ids of installed packages, one per name (for removal).
    pub installed_ids: Vec<String>,
    /// Names that are already installed.
    pub installed: Vec<String>,
    /// Names the repositories do not have.
    pub missing: Vec<String>,
}

/// Pick ids for `names` from the `Package` signals of `Resolve`. An installed
/// package beats an available one (the `--needed` of the native way); among
/// several available ones the first wins (the call asks for the newest one of
/// the machine's architecture).
pub fn resolve_pick(names: &[String], packages: &[(u32, String)]) -> Resolution {
    let mut r = Resolution::default();
    for name in names {
        let mut installed_id = None;
        let mut available_id = None;
        for (i, id) in packages {
            if id_name(id) != *name {
                continue;
            }
            if *i == info::INSTALLED && installed_id.is_none() {
                installed_id = Some(id.clone());
            } else if *i == info::AVAILABLE && available_id.is_none() {
                available_id = Some(id.clone());
            }
        }
        match (installed_id, available_id) {
            (Some(id), _) => {
                r.installed.push(name.clone());
                r.installed_ids.push(id);
            }
            (None, Some(id)) => r.install_ids.push(id),
            (None, None) => r.missing.push(name.clone()),
        }
    }
    r
}

/// What a simulated transaction would do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Simulation {
    /// Packages it would install or upgrade (dependencies included).
    pub installs: Vec<String>,
    /// Packages it would remove.
    pub removes: Vec<String>,
    /// Packages it would replace by an obsoleting one.
    pub obsoletes: Vec<String>,
}

/// Read a simulation's `Package` signals.
pub fn plan_from_simulation(packages: &[(u32, String)]) -> Simulation {
    let mut s = Simulation::default();
    for (i, id) in packages {
        let name = id_name(id);
        let list = match *i {
            info::INSTALLING
            | info::INSTALL
            | info::UPDATING
            | info::REINSTALLING
            | info::DOWNGRADING
            | info::DOWNGRADE => &mut s.installs,
            info::REMOVING | info::REMOVE => &mut s.removes,
            info::OBSOLETING | info::OBSOLETE => &mut s.obsoletes,
            _ => continue,
        };
        if !list.contains(&name) {
            list.push(name);
        }
    }
    s
}

// ============================================================================
// Texts
// ============================================================================

/// Log line of the choice (Rexon log only, never the window).
pub fn backend_log_line(backend: PkgBackend, family: PkgFamily, snap: bool) -> String {
    format!(
        "package backend: {} (family {}, snap {})",
        match backend {
            PkgBackend::Native => "native",
            PkgBackend::PackageKit => "packagekit",
        },
        family.as_str(),
        snap
    )
}

pub fn waiting_auth_message() -> String {
    tr("🔑 Waiting for the administrator password…")
}

pub fn waiting_lock_message() -> String {
    tr("⏳ Another program is using the package manager — waiting for it to finish…")
}

/// The first line of the PackageKit way, under the install intro.
pub fn install_via_service_message() -> String {
    // TRANSLATORS: PackageKit is the name of a system service; keep it as is.
    tr("Installing through the system service PackageKit.")
}

pub fn remove_via_service_message() -> String {
    // TRANSLATORS: PackageKit is the name of a system service; keep it as is.
    tr("Removing through the system service PackageKit.")
}

/// Refresh of the repository metadata failed: the install goes on with what
/// the machine already knows, as `apt-get update` failing quietly would not.
pub fn refresh_failed_message() -> String {
    tr("The package lists couldn't be updated. Installing with the lists already on this computer.")
}

/// The set has names the repositories do not know.
pub fn missing_packages_message(missing: &[String]) -> String {
    ntr(
        "The package repositories of this system don't have this package: %1",
        "The package repositories of this system don't have these packages: %1",
        missing.len() as u64,
    )
    .replace("%1", &missing.join(", "))
}

/// Fedora comps groups inside a Snap: nothing else could install them.
pub fn groups_unsupported_message(groups: &[String]) -> String {
    trf(
        "This desktop is installed on this system as a package group (%1), and the PackageKit service can't install package groups. Install the desktop with the system's own tools (for example, the software center), then return to Rexon.",
        &[&groups.join(", ")],
    )
}

/// Inside a Snap on Arch the AUR part of a desktop cannot be installed: the
/// service installs from the repositories only.
pub fn aur_unavailable_message(aur: &[String]) -> String {
    trf(
        "These packages come from the AUR, and the PackageKit service can't install them: %1. The desktop will be installed without them.",
        &[&aur.join(", ")],
    )
}

/// Inside a snap the `packagekit-control` plug is not connected: snapd does
/// not connect it by itself, the person allows it once.
pub fn snap_not_connected_message() -> String {
    // TRANSLATORS: keep the command in quotes exactly as is.
    tr("Rexon doesn't have permission to install software yet. Allow it once: run “snap connect rexon:packagekit-control” in a terminal (or turn on this permission for Rexon in your app store), then try again.")
}

/// Inside a snap the plug is connected, but no PackageKit answers on the
/// system bus (minimal installations ship without it).
pub fn snap_no_service_message() -> String {
    // TRANSLATORS: PackageKit is the name of a system service; “packagekit” is a package name. Keep both as is.
    tr("Rexon from the Snap Store installs desktops through the system service PackageKit, and it isn't available on this computer. Install the “packagekit” package with your system's tools, then try again.")
}

/// Which of the two texts above, by the exit code of `snapctl is-connected`:
/// 0 — the plug is connected, so the service is what is missing. Anything
/// else (1 — not connected, or a snapd that cannot answer) gets the
/// permission text: the plug is the likelier cause.
pub fn snap_unavailable_message(is_connected_rc: Option<i32>) -> String {
    if is_connected_rc == Some(0) {
        snap_no_service_message()
    } else {
        snap_not_connected_message()
    }
}

/// The simulation would remove packages: refused BEFORE the password.
pub fn would_remove_message(removed: &[String]) -> String {
    let shown: Vec<&str> = removed.iter().take(10).map(String::as_str).collect();
    let more = removed.len().saturating_sub(shown.len());
    let mut list = shown.join(", ");
    if more > 0 {
        list.push_str(&format!(" (+{more})"));
    }
    trf(
        "Installing this desktop would remove other packages from the system: %1.\n\nThe PackageKit service can't ask whether to replace them, so Rexon didn't start the installation. Nothing was changed.",
        &[&list],
    )
}

/// Removal would also take packages that are not part of the desktop: its
/// dependencies nothing else needs (dnf cleans them up, as the native `dnf
/// remove` does) or packages that depend on it.
pub fn remove_extra_message(extra: &[String]) -> String {
    let shown: Vec<&str> = extra.iter().take(10).map(String::as_str).collect();
    let more = extra.len().saturating_sub(shown.len());
    let mut list = shown.join(", ");
    if more > 0 {
        list.push_str(&format!(" (+{more})"));
    }
    trf(
        "Together with the desktop these packages will be removed as well: %1",
        &[&list],
    )
}

/// Removal would take a package the system cannot live without.
pub fn remove_vital_message(vital: &[String]) -> String {
    trf(
        "Removing this desktop would also remove packages the system needs: %1. Rexon didn't start the removal. Nothing was changed.",
        &[&vital.join(", ")],
    )
}

/// The packages are already gone.
pub fn nothing_to_remove_message() -> String {
    tr("No installed packages to remove")
}

/// The technical line under a failure: what the person copies and sends.
pub fn technical_line(r: &TxResult) -> String {
    let what = if let Some(e) = &r.bus_error {
        format!("bus: {e}")
    } else if r.vanished {
        "service left the bus".to_string()
    } else if let Some((code, details)) = &r.error {
        let details = details.trim().replace('\n', " ");
        format!("{} ({code}): {details}", error_code_name(*code))
    } else {
        format!("exit {}", r.exit.unwrap_or(0))
    };
    format!("PackageKit {}: {what}", r.role)
}

/// What to say when a transaction failed: the reason in words, then the
/// technical line under a heading that says it can be copied and sent.
/// `not-authorized` is NOT handled here: the executor says it with the same
/// words as the native way (it knows whether a password window runs).
pub fn failure_message(op: PkOp, r: &TxResult) -> String {
    let code = r.error.as_ref().map(|(c, _)| *c);
    let human = if r.bus_error.is_some() {
        tr("Rexon couldn't reach the PackageKit service.")
    } else if r.vanished {
        tr("The PackageKit service stopped in the middle of the operation.")
    } else {
        match code {
            Some(
                error::NO_NETWORK
                | error::PACKAGE_DOWNLOAD_FAILED
                | error::NO_MORE_MIRRORS_TO_TRY
                | error::REPO_NOT_AVAILABLE
                | error::CANNOT_FETCH_SOURCES
                | error::REPO_NOT_FOUND,
            ) => tr("The packages couldn't be downloaded. Check the internet connection and try again."),
            Some(error::NO_SPACE_ON_DEVICE) => {
                tr("There isn't enough free disk space. Free up some space and try again.")
            }
            Some(error::DEP_RESOLUTION_FAILED | error::PACKAGE_CONFLICTS | error::FILE_CONFLICTS) => {
                tr("The packages conflict with ones already installed, and the PackageKit service can't resolve such a conflict by itself.")
            }
            Some(error::PACKAGE_NOT_FOUND) => {
                tr("The package repositories of this system don't have some of the packages.")
            }
            Some(error::CANNOT_GET_LOCK | error::LOCK_REQUIRED) => tr(
                "Another program is using the package manager. Wait until it finishes and try again.",
            ),
            Some(
                error::GPG_FAILURE
                | error::BAD_GPG_SIGNATURE
                | error::MISSING_GPG_SIGNATURE
                | error::CANNOT_INSTALL_REPO_UNSIGNED
                | error::PACKAGE_INSTALL_BLOCKED,
            ) => tr("The system refused the packages: their signature couldn't be verified."),
            Some(error::TRANSACTION_CANCELLED) => tr("The operation was cancelled."),
            Some(error::CANNOT_REMOVE_SYSTEM_PACKAGE) => {
                tr("The system doesn't allow removing one of these packages.")
            }
            _ => match op {
                PkOp::Install => tr("The PackageKit service couldn't install the packages."),
                PkOp::Remove => tr("The PackageKit service couldn't remove the packages."),
            },
        }
    };
    format!(
        "{human}\n\n{}\n{}",
        tr("Details for the author (select, copy and send):"),
        technical_line(r)
    )
}

// ============================================================================
// Live client
// ============================================================================

/// How long one transaction may run before Rexon asks the service to cancel
/// it: the same budget as the native package manager command. The service
/// refuses to cancel while it commits, and the wait goes on: aborting a
/// commit is exactly what must not happen.
pub const TX_TIMEOUT_SECS: u64 = crate::utils::DOWNLOAD_TIMEOUT_SECS;

/// The service on the system bus (zbus, synchronous: call from a worker
/// thread, never from the interface thread).
pub struct LivePackageKit {
    conn: zbus::blocking::Connection,
    locale: String,
}

impl LivePackageKit {
    /// Connect to the system bus. `None`: no bus (a container, a sandbox
    /// without the interface).
    pub fn connect() -> Option<LivePackageKit> {
        let conn = zbus::blocking::connection::Builder::system()
            .map(|b| b.method_timeout(std::time::Duration::from_secs(25)))
            .and_then(|b| b.build())
            .map_err(|e| crate::log_info!("packagekit", "system bus unavailable: {e}"))
            .ok()?;
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find(|v| !v.is_empty())
            .unwrap_or_else(|| "C.UTF-8".to_string());
        Some(LivePackageKit { conn, locale })
    }

    /// One connection for the whole process (package checks of the cards
    /// ask it often); `None`: no system bus.
    pub fn shared() -> Option<&'static LivePackageKit> {
        static SHARED: std::sync::OnceLock<Option<LivePackageKit>> = std::sync::OnceLock::new();
        SHARED.get_or_init(LivePackageKit::connect).as_ref()
    }

    /// The `DistroId` property of the service; `None`: no answer.
    pub fn distro_id(&self) -> Option<String> {
        let reply = self
            .conn
            .call_method(
                Some(BUS_NAME),
                OBJECT_PATH,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(IFACE, "DistroId"),
            )
            .map_err(|e| crate::log_info!("packagekit", "DistroId: {e}"))
            .ok()?;
        let value: zbus::zvariant::OwnedValue = reply.body().deserialize().ok()?;
        String::try_from(value).ok()
    }

    fn call_tx(
        &self,
        tid: &str,
        method: &str,
        body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
    ) -> Result<(), String> {
        self.conn
            .call_method(Some(BUS_NAME), tid, Some(TX_IFACE), method, body)
            .map(|_| ())
            .map_err(|e| format!("{method}: {e}"))
    }
}

/// One incoming message → an event of transaction `tid`.
fn live_event(msg: &zbus::Message, tid: &str) -> Option<PkEvent> {
    use zbus::zvariant::OwnedValue;
    let header = msg.header();
    if header.message_type() != zbus::message::Type::Signal {
        return None;
    }
    let member = header.member()?.as_str().to_string();
    let iface = header.interface()?.as_str().to_string();
    if iface == "org.freedesktop.DBus" && member == "NameOwnerChanged" {
        let (name, _old, new): (String, String, String) = msg.body().deserialize().ok()?;
        return (name == BUS_NAME && new.is_empty()).then_some(PkEvent::ServiceVanished);
    }
    if header.path()?.as_str() != tid {
        return None;
    }
    let body = msg.body();
    match (iface.as_str(), member.as_str()) {
        (TX_IFACE, "Package") => {
            let (info, id, _summary): (u32, String, String) = body.deserialize().ok()?;
            Some(PkEvent::Package { info, id })
        }
        (TX_IFACE, "Files") => {
            let (id, files): (String, Vec<String>) = body.deserialize().ok()?;
            Some(PkEvent::Files { id, files })
        }
        (TX_IFACE, "ItemProgress") => {
            let (id, status, percent): (String, u32, u32) = body.deserialize().ok()?;
            Some(PkEvent::ItemProgress {
                id,
                status,
                percent,
            })
        }
        (TX_IFACE, "ErrorCode") => {
            let (code, details): (u32, String) = body.deserialize().ok()?;
            Some(PkEvent::ErrorCode { code, details })
        }
        (TX_IFACE, "RequireRestart") => {
            let (kind, _id): (u32, String) = body.deserialize().ok()?;
            Some(PkEvent::RequireRestart { kind })
        }
        (TX_IFACE, "Finished") => {
            let (exit, _runtime): (u32, u32) = body.deserialize().ok()?;
            Some(PkEvent::Finished { exit })
        }
        ("org.freedesktop.DBus.Properties", "PropertiesChanged") => {
            let (_iface, changed, _inv): (
                String,
                std::collections::HashMap<String, OwnedValue>,
                Vec<String>,
            ) = body.deserialize().ok()?;
            // One message may carry both: the percentage is the more useful one.
            if let Some(v) = changed.get("Percentage") {
                return u32::try_from(v).ok().map(PkEvent::Percentage);
            }
            changed
                .get("Status")
                .and_then(|v| u32::try_from(v).ok())
                .map(PkEvent::Status)
        }
        _ => None,
    }
}

impl PkTransport for LivePackageKit {
    fn may_ask_password(&self) -> bool {
        // SAFETY: geteuid has no preconditions and cannot fail.
        unsafe { libc::geteuid() != 0 }
    }

    fn probe(&self) -> bool {
        let get = || {
            self.conn
                .call_method(
                    Some(BUS_NAME),
                    OBJECT_PATH,
                    Some("org.freedesktop.DBus.Properties"),
                    "Get",
                    &(IFACE, "VersionMajor"),
                )
                .map_err(|e| e.to_string())
                .and_then(|r| {
                    r.body()
                        .deserialize::<zbus::zvariant::OwnedValue>()
                        .map_err(|e| e.to_string())
                })
                .and_then(|v| u32::try_from(&v).map_err(|e| e.to_string()))
        };
        // An activatable service that is not running yet may miss the first
        // call (seen on a freshly booted Fedora 45: the first `Get` failed,
        // the next one four seconds later answered). Start it explicitly
        // and ask once more before deciding there is no service.
        let major = get().or_else(|first| {
            crate::log_info!(
                "packagekit",
                "first probe failed: {first}; starting the service"
            );
            let started = self.conn.call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "StartServiceByName",
                &(BUS_NAME, 0u32),
            );
            if let Err(e) = started {
                crate::log_info!("packagekit", "cannot start the service: {e}");
            }
            get()
        });
        crate::log_info!("packagekit", "service VersionMajor: {major:?}");
        major == Ok(1)
    }

    fn run(&self, call: &PkCall, on_event: &mut dyn FnMut(&PkEvent)) -> Result<(), String> {
        let tid: zbus::zvariant::OwnedObjectPath = self
            .conn
            .call_method(
                Some(BUS_NAME),
                OBJECT_PATH,
                Some(IFACE),
                "CreateTransaction",
                &(),
            )
            .map_err(|e| format!("CreateTransaction: {e}"))?
            .body()
            .deserialize()
            .map_err(|e| format!("CreateTransaction: {e}"))?;
        let tid = tid.as_str().to_string();

        // Subscribe BEFORE the method, so no early signal is lost.
        let dbus = zbus::blocking::fdo::DBusProxy::new(&self.conn).map_err(|e| e.to_string())?;
        let tx_rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .path(tid.as_str())
            .map_err(|e| e.to_string())?
            .build()
            .to_owned();
        let owner_rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .sender("org.freedesktop.DBus")
            .and_then(|b| b.interface("org.freedesktop.DBus"))
            .and_then(|b| b.member("NameOwnerChanged"))
            .and_then(|b| b.arg(0, BUS_NAME))
            .map_err(|e| e.to_string())?
            .build()
            .to_owned();
        let messages = zbus::blocking::MessageIterator::from(&self.conn);
        dbus.add_match_rule(tx_rule.clone())
            .map_err(|e| e.to_string())?;
        let _ = dbus.add_match_rule(owner_rule.clone());
        let cleanup = || {
            let _ = dbus.remove_match_rule(tx_rule.clone());
            let _ = dbus.remove_match_rule(owner_rule.clone());
        };

        let hints = vec![
            format!("locale={}", self.locale),
            "interactive=true".to_string(),
            "background=false".to_string(),
        ];
        let started = self
            .call_tx(&tid, "SetHints", &(hints,))
            .and_then(|_| match call {
                PkCall::RefreshCache { force } => self.call_tx(&tid, "RefreshCache", &(*force,)),
                PkCall::Resolve { filter, names } => {
                    self.call_tx(&tid, "Resolve", &(*filter, names.clone()))
                }
                PkCall::Install { flags, ids } => {
                    self.call_tx(&tid, "InstallPackages", &(*flags, ids.clone()))
                }
                PkCall::SearchFiles { filter, paths } => {
                    self.call_tx(&tid, "SearchFiles", &(*filter, paths.clone()))
                }
                PkCall::GetFiles { ids } => self.call_tx(&tid, "GetFiles", &(ids.clone(),)),
                PkCall::RequiredBy {
                    filter,
                    ids,
                    recursive,
                } => self.call_tx(&tid, "RequiredBy", &(*filter, ids.clone(), *recursive)),
                PkCall::Remove {
                    flags,
                    ids,
                    allow_deps,
                    autoremove,
                } => self.call_tx(
                    &tid,
                    "RemovePackages",
                    &(*flags, ids.clone(), *allow_deps, *autoremove),
                ),
            });
        if let Err(e) = started {
            cleanup();
            return Err(e);
        }

        // Watchdog: past the budget, ask the service to cancel. It refuses
        // while committing, and then we keep waiting for `Finished`.
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let watchdog = {
            let conn = self.conn.clone();
            let tid = tid.clone();
            std::thread::spawn(move || {
                if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
                    done_rx.recv_timeout(std::time::Duration::from_secs(TX_TIMEOUT_SECS))
                {
                    crate::log_warn!("packagekit", "{tid}: no end in time, cancelling");
                    let _ = conn.call_method(
                        Some(BUS_NAME),
                        tid.as_str(),
                        Some(TX_IFACE),
                        "Cancel",
                        &(),
                    );
                }
            })
        };

        for msg in messages {
            let Ok(msg) = msg else { continue };
            if let Some(ev) = live_event(&msg, &tid) {
                let last = matches!(ev, PkEvent::Finished { .. } | PkEvent::ServiceVanished);
                on_event(&ev);
                if last {
                    break;
                }
            }
        }
        let _ = done_tx.send(());
        let _ = watchdog.join();
        cleanup();
        Ok(())
    }
}

// ============================================================================
// Tests (pure part; the executor's use is tested in `system_de_exec`)
// ============================================================================

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::Mutex;

    /// A scripted service: answers each call with the events of the first
    /// script entry whose predicate matches; records the calls.
    pub(crate) struct FakePk {
        pub answers: bool,
        pub calls: Mutex<Vec<PkCall>>,
        #[allow(clippy::type_complexity)]
        pub script: Vec<(Box<dyn Fn(&PkCall) -> bool + Send + Sync>, Vec<PkEvent>)>,
    }

    impl FakePk {
        pub(crate) fn new(answers: bool) -> Self {
            FakePk {
                answers,
                calls: Mutex::new(Vec::new()),
                script: Vec::new(),
            }
        }
        pub(crate) fn on(
            mut self,
            pred: impl Fn(&PkCall) -> bool + Send + Sync + 'static,
            events: Vec<PkEvent>,
        ) -> Self {
            self.script.push((Box::new(pred), events));
            self
        }
        pub(crate) fn calls(&self) -> Vec<PkCall> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl PkTransport for FakePk {
        fn probe(&self) -> bool {
            self.answers
        }
        fn run(&self, call: &PkCall, on_event: &mut dyn FnMut(&PkEvent)) -> Result<(), String> {
            self.calls.lock().unwrap().push(call.clone());
            let events = self
                .script
                .iter()
                .find(|(p, _)| p(call))
                .map(|(_, e)| e.clone())
                .unwrap_or_else(|| {
                    vec![PkEvent::Finished {
                        exit: exit::SUCCESS,
                    }]
                });
            for e in &events {
                on_event(e);
            }
            Ok(())
        }
    }

    pub(crate) fn is_resolve(c: &PkCall) -> bool {
        matches!(c, PkCall::Resolve { .. })
    }
    pub(crate) fn is_sim_install(c: &PkCall) -> bool {
        matches!(c, PkCall::Install { flags, .. } if flags & bits(&[tx_flag::SIMULATE]) != 0)
    }
    pub(crate) fn is_real_install(c: &PkCall) -> bool {
        matches!(c, PkCall::Install { flags, .. } if flags & bits(&[tx_flag::SIMULATE]) == 0)
    }
    pub(crate) fn is_sim_remove(c: &PkCall) -> bool {
        matches!(c, PkCall::Remove { flags, .. } if flags & bits(&[tx_flag::SIMULATE]) != 0)
    }
    pub(crate) fn is_real_remove(c: &PkCall) -> bool {
        matches!(c, PkCall::Remove { flags, .. } if flags & bits(&[tx_flag::SIMULATE]) == 0)
    }
    pub(crate) fn pkg(info: u32, id: &str) -> PkEvent {
        PkEvent::Package {
            info,
            id: id.to_string(),
        }
    }
    pub(crate) fn finished_ok() -> PkEvent {
        PkEvent::Finished {
            exit: exit::SUCCESS,
        }
    }
    pub(crate) fn failed(code: u32, details: &str) -> Vec<PkEvent> {
        vec![
            PkEvent::ErrorCode {
                code,
                details: details.to_string(),
            },
            PkEvent::Finished { exit: exit::FAILED },
        ]
    }

    // ── the choice ──

    #[test]
    fn arch_is_always_native_and_never_asks_the_bus() {
        let asked = std::cell::Cell::new(false);
        let answers = || {
            asked.set(true);
            true
        };
        assert_eq!(
            choose_backend(PkgFamily::Arch, false, &answers),
            PkgBackend::Native
        );
        assert!(!asked.get(), "no system bus trip on Arch");
    }

    #[test]
    fn snap_uses_the_service_on_any_family() {
        for family in [PkgFamily::Arch, PkgFamily::Debian, PkgFamily::Unknown] {
            assert_eq!(
                choose_backend(family, true, &|| true),
                PkgBackend::PackageKit,
                "{family:?}"
            );
        }
        // No service in the sandbox: the native way (it will explain itself).
        assert_eq!(
            choose_backend(PkgFamily::Debian, true, &|| false),
            PkgBackend::Native
        );
    }

    #[test]
    fn fedora_suse_debian_use_the_service_only_when_it_answers() {
        for family in [PkgFamily::Fedora, PkgFamily::Suse, PkgFamily::Debian] {
            assert_eq!(
                choose_backend(family, false, &|| true),
                PkgBackend::PackageKit
            );
            assert_eq!(choose_backend(family, false, &|| false), PkgBackend::Native);
        }
    }

    #[test]
    fn other_families_stay_native_without_asking() {
        for family in [
            PkgFamily::Gentoo,
            PkgFamily::Alpine,
            PkgFamily::Void,
            PkgFamily::Nix,
            PkgFamily::Solus,
            PkgFamily::Clear,
            PkgFamily::Alt,
            PkgFamily::Unknown,
        ] {
            assert_eq!(
                choose_backend(family, false, &|| panic!("asked on {family:?}")),
                PkgBackend::Native
            );
        }
    }

    #[test]
    fn snap_without_service_names_the_cause() {
        assert_eq!(snap_unavailable_message(Some(0)), snap_no_service_message());
        assert_eq!(
            snap_unavailable_message(Some(1)),
            snap_not_connected_message()
        );
        assert_eq!(
            snap_unavailable_message(Some(2)),
            snap_not_connected_message()
        );
        assert_eq!(snap_unavailable_message(None), snap_not_connected_message());
        assert!(snap_not_connected_message().contains("snap connect rexon:packagekit-control"));
    }

    #[test]
    fn installed_programs_maps_files_back_to_programs() {
        let fake = FakePk::new(true)
            .on(
                |c| {
                    matches!(c, PkCall::SearchFiles { paths, .. }
                    if paths.contains(&"/usr/bin/sway".to_string())
                        && paths.contains(&"/bin/nemo".to_string()))
                },
                vec![
                    PkEvent::Package {
                        info: info::INSTALLED,
                        id: "sway;1.9;amd64;installed".into(),
                    },
                    PkEvent::Package {
                        info: info::INSTALLED,
                        id: "nemo;6.0;amd64;installed".into(),
                    },
                    PkEvent::Finished {
                        exit: exit::SUCCESS,
                    },
                ],
            )
            .on(
                |c| matches!(c, PkCall::GetFiles { ids } if ids.len() == 2),
                vec![
                    PkEvent::Files {
                        id: "sway;1.9;amd64;installed".into(),
                        files: vec!["/usr/bin/sway".into(), "/usr/bin/swaymsg".into()],
                    },
                    PkEvent::Files {
                        id: "nemo;6.0;amd64;installed".into(),
                        // A file of the same name elsewhere is not the program.
                        files: vec!["/usr/share/nemo/cinnamon".into(), "/usr/bin/nemo".into()],
                    },
                    PkEvent::Finished {
                        exit: exit::SUCCESS,
                    },
                ],
            );
        let got = installed_programs(&fake, &["sway", "nemo", "cinnamon"]).unwrap();
        let mut got: Vec<_> = got.into_iter().collect();
        got.sort();
        assert_eq!(got, vec!["nemo".to_string(), "sway".to_string()]);
    }

    #[test]
    fn installed_programs_without_matches_or_service() {
        let none_found = FakePk::new(true);
        assert_eq!(
            installed_programs(&none_found, &["sway"]),
            Some(Default::default())
        );
        let failing = FakePk::new(true).on(
            |c| matches!(c, PkCall::SearchFiles { .. }),
            failed(error::NOT_AUTHORIZED, "no"),
        );
        assert_eq!(installed_programs(&failing, &["sway"]), None);
    }

    #[test]
    fn distro_id_becomes_os_release() {
        let text = os_release_from_distro_id("ubuntu;24.04;x86_64").unwrap();
        assert_eq!(text, "ID=ubuntu\nVERSION_ID=\"24.04\"\n");
        let d = crate::system::DistroDetector::from_os_release_files(Some(&text), None);
        assert_eq!(d.family(&|_| false), PkgFamily::Debian);
        assert_eq!(
            os_release_from_distro_id("fedora;43;x86_64").as_deref(),
            Some("ID=fedora\nVERSION_ID=\"43\"\n")
        );
        assert_eq!(
            os_release_from_distro_id("arch;;x86_64").as_deref(),
            Some("ID=arch\n")
        );
        assert_eq!(os_release_from_distro_id(""), None);
        assert_eq!(os_release_from_distro_id(";1;x"), None);
    }

    #[test]
    fn snap_variable() {
        assert!(in_snap("/snap/rexon/12"));
        assert!(!in_snap(""));
        assert!(!in_snap("  "));
    }

    #[test]
    fn groups_are_found() {
        let names: Vec<String> = ["@kde-desktop-environment", "sddm"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(group_names(&names), vec!["@kde-desktop-environment"]);
    }

    // ── resolve and simulation ──

    #[test]
    fn resolve_prefers_installed_and_reports_missing() {
        let names: Vec<String> = ["sway", "foot", "nosuch"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let packages = vec![
            (
                info::AVAILABLE,
                "sway;1.10-1.fc43;x86_64;fedora".to_string(),
            ),
            (
                info::INSTALLED,
                "foot;1.20-1.fc43;x86_64;installed".to_string(),
            ),
            (
                info::AVAILABLE,
                "foot;1.21-1.fc43;x86_64;updates".to_string(),
            ),
        ];
        let r = resolve_pick(&names, &packages);
        assert_eq!(r.install_ids, vec!["sway;1.10-1.fc43;x86_64;fedora"]);
        assert_eq!(r.installed, vec!["foot"]);
        assert_eq!(r.installed_ids, vec!["foot;1.20-1.fc43;x86_64;installed"]);
        assert_eq!(r.missing, vec!["nosuch"]);
    }

    #[test]
    fn simulation_lists_removals_and_replacements() {
        let s = plan_from_simulation(&[
            (info::INSTALLING, "sway;1;x86_64;fedora".into()),
            (info::INSTALLING, "wlroots;1;x86_64;fedora".into()),
            (info::REMOVING, "i3;1;x86_64;installed".into()),
            (info::OBSOLETING, "old-bar;1;x86_64;installed".into()),
            (info::INSTALL, "sway;1;x86_64;fedora".into()),
        ]);
        assert_eq!(s.installs, vec!["sway", "wlroots"]);
        assert_eq!(s.removes, vec!["i3"]);
        assert_eq!(s.obsoletes, vec!["old-bar"]);
    }

    #[test]
    fn a_package_needed_outside_stays_with_what_it_needs() {
        let pair = |n: &str| (n.to_string(), format!("{n};1;amd64;installed"));
        let installed = vec![
            pair("sway"),
            pair("mate-polkit"),
            pair("libfoo"),
            pair("foot"),
        ];
        let req = |n: &str| -> Vec<String> {
            match n {
                // cinnamon (outside) needs mate-polkit, which needs libfoo
                "mate-polkit" => vec!["cinnamon".into()],
                "libfoo" => vec!["mate-polkit".into(), "sway".into()],
                "foot" => vec!["sway".into()],
                // Fedora: parts split off sway itself do not hold it
                "sway" => vec!["sway-config-upstream".into(), "sway-systemd".into()],
                _ => vec![],
            }
        };
        let (gone, kept) = removable_by_requirers(&installed, &req);
        let gone: Vec<&str> = gone.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(gone, vec!["sway", "foot"]);
        assert_eq!(
            kept[0],
            ("mate-polkit".to_string(), vec!["cinnamon".to_string()])
        );
        assert_eq!(kept[1].0, "libfoo");
        assert_eq!(kept[1].1, vec!["mate-polkit".to_string()]);
    }

    #[test]
    fn package_id_parses() {
        let p = PackageId::parse("mate-panel;1.28.4-1;amd64;debian-trixie").unwrap();
        assert_eq!(p.name, "mate-panel");
        assert_eq!(p.arch, "amd64");
        assert_eq!(id_name("bare"), "bare");
    }

    // ── progress ──

    #[test]
    fn root_is_not_promised_a_password_dialog() {
        let mut p = Progress::new(PkOp::Install, None).with_password(false);
        assert_eq!(p.line(&PkEvent::Status(status::WAITING_FOR_AUTH)), None);
        let mut p = Progress::new(PkOp::Install, None).with_password(true);
        let line = p.line(&PkEvent::Status(status::WAITING_FOR_AUTH)).unwrap();
        assert_eq!(line.1, waiting_auth_message());
    }

    #[test]
    fn progress_counts_packages_once_and_moves_the_bar() {
        let mut p = Progress::new(PkOp::Install, Some(2));
        let mut lines = Vec::new();
        for ev in [
            PkEvent::Status(status::WAITING_FOR_AUTH),
            PkEvent::Status(status::WAITING_FOR_AUTH),
            PkEvent::Status(status::DOWNLOAD),
            pkg(info::DOWNLOADING, "sway;1;x86_64;fedora"),
            PkEvent::Percentage(50),
            PkEvent::Percentage(50),
            PkEvent::Percentage(101),
            pkg(info::INSTALLING, "sway;1;x86_64;fedora"),
            PkEvent::ItemProgress {
                id: "sway;1;x86_64;fedora".into(),
                status: status::INSTALL,
                percent: 40,
            },
            PkEvent::ItemProgress {
                id: "foot;1;x86_64;fedora".into(),
                status: status::INSTALL,
                percent: 10,
            },
            PkEvent::ErrorCode {
                code: 1,
                details: String::new(),
            },
        ] {
            if let Some(l) = p.line(&ev) {
                lines.push(l);
            }
        }
        let texts: Vec<&str> = lines.iter().map(|l| l.1.as_str()).collect();
        assert_eq!(
            texts
                .iter()
                .filter(|t| **t == waiting_auth_message())
                .count(),
            1
        );
        let bar: Vec<f64> = lines.iter().filter_map(|l| l.2).collect();
        assert_eq!(bar, vec![0.35]);
        let pkgs: Vec<&ProgressLine> = lines
            .iter()
            .filter(|l| l.0 == crate::de_progress::STAGE_PKG_INSTALL)
            .collect();
        assert_eq!(pkgs.len(), 2, "{lines:#?}");
        assert!(pkgs[0].1.contains("(1/2)") && pkgs[0].1.contains("sway"));
        assert!(pkgs[1].1.contains("(2/2)") && pkgs[1].1.contains("foot"));
    }

    #[test]
    fn a_removal_says_nothing_about_downloads() {
        let mut p = Progress::new(PkOp::Remove, Some(1));
        assert_eq!(p.line(&PkEvent::Status(status::DOWNLOAD)), None);
        assert_eq!(p.line(&pkg(info::DOWNLOADING, "x;1;x86_64;r")), None);
        let line = p.line(&pkg(info::REMOVING, "x;1;x86_64;r")).unwrap();
        assert!(line.1.contains("(1/1)") && line.1.contains('x'), "{line:?}");
    }

    #[test]
    fn remove_band_reaches_the_end() {
        assert_eq!(Progress::fraction(PkOp::Remove, 100), Some(0.95));
        assert_eq!(Progress::fraction(PkOp::Install, 0), Some(0.05));
        assert_eq!(Progress::fraction(PkOp::Install, 101), None);
    }

    // ── run and failures ──

    #[test]
    fn run_tx_folds_error_and_restart() {
        let fake = FakePk::new(true).on(is_real_install, {
            let mut e = vec![PkEvent::RequireRestart {
                kind: RESTART_SYSTEM,
            }];
            e.extend(failed(error::PACKAGE_CONFLICTS, "foo conflicts with bar"));
            e
        });
        let call = PkCall::Install {
            flags: bits(&[tx_flag::ONLY_TRUSTED]),
            ids: vec!["foo;1;x86_64;r".into()],
        };
        let r = run_tx(&fake, &call, None, &mut |_| {});
        assert!(!r.ok());
        assert!(r.reboot);
        assert_eq!(
            r.error,
            Some((error::PACKAGE_CONFLICTS, "foo conflicts with bar".into()))
        );
        let msg = failure_message(PkOp::Install, &r);
        assert!(
            msg.contains(
                "PackageKit install-packages: package-conflicts (36): foo conflicts with bar"
            ),
            "{msg}"
        );
    }

    #[test]
    fn missing_finished_is_a_vanished_service() {
        let fake = FakePk::new(true).on(|_| true, vec![PkEvent::Percentage(10)]);
        let r = run_tx(
            &fake,
            &PkCall::RefreshCache { force: false },
            None,
            &mut |_| {},
        );
        assert!(r.vanished && !r.ok());
        assert!(failure_message(PkOp::Install, &r).contains("service left the bus"));
    }

    #[test]
    fn every_failure_has_words_and_a_copyable_line() {
        for code in [
            error::NO_NETWORK,
            error::NO_SPACE_ON_DEVICE,
            error::DEP_RESOLUTION_FAILED,
            error::PACKAGE_NOT_FOUND,
            error::CANNOT_GET_LOCK,
            error::BAD_GPG_SIGNATURE,
            error::CANNOT_REMOVE_SYSTEM_PACKAGE,
            999,
        ] {
            let r = TxResult {
                role: "install-packages".into(),
                exit: Some(exit::FAILED),
                error: Some((code, "details".into())),
                ..Default::default()
            };
            let msg = failure_message(PkOp::Install, &r);
            let (human, tech) = msg.split_once("\n\n").unwrap();
            assert!(!human.trim().is_empty());
            assert!(tech.contains(&error_code_name(code)), "{msg}");
            assert!(tech.contains("details"));
        }
        assert_eq!(error_code_name(999), "error-999");
    }

    #[test]
    fn bits_shift_values() {
        assert_eq!(bits(&[filter::NEWEST, filter::ARCH]), (1 << 16) | (1 << 18));
        assert_eq!(bits(&[tx_flag::ONLY_TRUSTED, tx_flag::SIMULATE]), 0b110);
    }
}
