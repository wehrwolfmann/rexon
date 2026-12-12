//! "Panel applets" of the "Appearance" tab for MATE: a curated list of
//! mate-panel applets with "Add to panel", "Remove from panel" and, for an
//! applet that is not on the system yet, "Install and add".
//!
//! There is no online catalog of MATE applets (no OCS category, no AppStream
//! metainfo): an applet is a library or a program described by a
//! `*.mate-panel-applet` key file in mate-panel's applet directory and is
//! shipped only as a distribution package. So the list is ours ([`APPLETS`]):
//! the applet id, a human title and description (gettext), an icon, the
//! package per distribution family and whether it works in a Wayland session.
//! What the description file of an installed applet says wins over the table
//! where it knows better: its icon, its platforms, and its translated name when
//! our catalog has no translation for the interface language.
//!
//! How mate-panel keeps applets (mate-panel 1.28, `org.mate.panel` schemas):
//! every object is a dconf branch `/org/mate/panel/objects/<id>/`
//! (`object-type='applet'`, `applet-iid='<Factory>::<Applet>'`,
//! `toplevel-id`, `position`, `panel-right-stick`, `locked`), and the panel
//! loads exactly the ids listed in `/org/mate/panel/general/object-id-list`.
//! The running panel follows that list by itself: an id that appears is
//! loaded, an id that leaves is unloaded — no restart (the same mechanism as
//! the menu swap, `mate_panel::menu_swap`). mate-panel has no command line or
//! D-Bus call for adding an applet, dconf is the only way.
//!
//! Which applets load in a Wayland session (mate-panel's applet manager):
//! the `Platforms=` key of the applet group lists `X11` and/or `Wayland`; no
//! key means both; an out-of-process factory (`InProcess` not `true`) never
//! loads on Wayland, whatever `Platforms` says (it needs GtkPlug).
//!
//! Menus (MATE's own menu buttons, MATE Menu, Mint Menu) are not here: they
//! are chosen in the "Application menu" section (`app_menu`), which swaps the
//! menu in place.
//!
//! Before every change of the panel a copy of it is saved
//! (`backup::panel_save_live`, reason [`BACKUP_REASON`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::animations::{argv, gsettings_get, run_steps, LookCtx, LookIo, LookStep};
use crate::app_menu::{Source, Sources};
use crate::i18n::{n_, tr, trc, trf};
use crate::mate_panel::{gvariant_string_array, gvariant_strings, parse_keyfile, Group};

/// Why the panel copy was made (`backup::PanelSnapshot::reason`).
pub const BACKUP_REASON: &str = "before_applet";

/// The MATE panel dconf branch.
const PANEL_DIR: &str = "/org/mate/panel/";
/// The list of objects the panel loads.
const OBJECT_LIST_KEY: &str = "/org/mate/panel/general/object-id-list";
/// Prefix of the object ids Rexon creates.
const OBJECT_PREFIX: &str = "rexon-applet-";
/// Distance between neighbouring objects, as in mate-panel's own layouts.
const POSITION_STEP: i64 = 10;

// ═══════════════════════════════════════════════════════════════════════════
// The curated list
// ═══════════════════════════════════════════════════════════════════════════

/// The group a card is shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Shelf {
    /// What a panel usually has: clock, open windows, notification area…
    Basics,
    /// Battery, sensors, network, disks.
    System,
    /// Weather, notes, timer and other small tools.
    Tools,
    /// Docks, the global menu, window buttons.
    Windows,
    /// Toys.
    Fun,
}

impl Shelf {
    const ALL: [Shelf; 5] = [
        Shelf::Basics,
        Shelf::System,
        Shelf::Tools,
        Shelf::Windows,
        Shelf::Fun,
    ];

    fn title(self) -> String {
        match self {
            Shelf::Basics => trc("panel applets group", "Panel basics"),
            Shelf::System => trc("panel applets group", "System and hardware"),
            Shelf::Tools => trc("panel applets group", "Handy tools"),
            Shelf::Windows => trc("panel applets group", "Windows and docks"),
            Shelf::Fun => trc("panel applets group", "Just for fun"),
        }
    }
}

/// What an applet is for the panel's working order: the last one of a kind
/// is not removed (rule #13, see [`remove_guard`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Nothing depends on it.
    Plain,
    /// A way back to open and minimized windows.
    Windows,
    /// The notification area: programs running in the background show their
    /// icons there.
    Tray,
}

/// One applet of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppletDef {
    /// Our identifier (stable: the section and the object ids use it).
    pub id: &'static str,
    /// What the panel stores: `<Factory>::<Applet>`.
    pub iid: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// The icon name, when the applet is not installed (an installed one names
    /// its own in `Icon=`).
    pub icon: &'static str,
    pub shelf: Shelf,
    pub role: Role,
    pub sources: Sources,
    /// Works in a Wayland session, when the applet is not installed (an
    /// installed one says it in its description file, [`AppletInfo`]).
    pub wayland: bool,
}

const fn same(p: &'static str) -> Sources {
    Sources {
        arch: Source::Repo(p),
        debian: Source::Repo(p),
        fedora: Source::Repo(p),
        suse: Source::Repo(p),
    }
}

const BUILTIN: Sources = Sources {
    arch: Source::Builtin,
    debian: Source::Builtin,
    fedora: Source::Builtin,
    suse: Source::Builtin,
};

/// mate-applets: one package everywhere (Debian puts the data into
/// `mate-applets-common`, which `mate-applets` pulls in).
const MATE_APPLETS: Sources = same("mate-applets");
const MATE_MEDIA: Sources = same("mate-media");
const POWER_MANAGER: Sources = same("mate-power-manager");
const NOTIFICATION_DAEMON: Sources = same("mate-notification-daemon");
/// The dictionary applet: part of mate-utils in Arch and Debian, its own
/// subpackage in Fedora and openSUSE.
const DICTIONARY: Sources = Sources {
    arch: Source::Repo("mate-utils"),
    debian: Source::Repo("mate-utils"),
    fedora: Source::Repo("mate-dictionary"),
    suse: Source::Repo("mate-dictionary"),
};
const SENSORS: Sources = Sources {
    arch: Source::Repo("mate-sensors-applet"),
    debian: Source::Repo("mate-sensors-applet"),
    fedora: Source::Repo("mate-sensors-applet"),
    suse: Source::Repo("mate-applet-sensors"),
};
const NETBOOK: Sources = Sources {
    arch: Source::Repo("mate-netbook"),
    debian: Source::Repo("mate-netbook"),
    fedora: Source::Missing,
    suse: Source::Repo("mate-netbook"),
};
/// The indicator applets. In Arch only AUR has them, and the package has no
/// maintainer — not offered there (Wehrwolfmann's decision of 29.11.2026: from
/// AUR only living packages with a maintainer).
const INDICATORS: Sources = Sources {
    arch: Source::Missing,
    debian: Source::Repo("mate-indicator-applet"),
    fedora: Source::Missing,
    suse: Source::Repo("mate-applet-indicator"),
};
const XAPP: Sources = Sources {
    arch: Source::Repo("xapp"),
    debian: Source::Repo("mate-xapp-status-applet"),
    fedora: Source::Repo("xapps-mate"),
    suse: Source::Repo("xapp-mate"),
};
const WORKRAVE: Sources = Sources {
    arch: Source::Repo("workrave"),
    debian: Source::Repo("workrave-mate"),
    fedora: Source::Repo("workrave-mate"),
    suse: Source::Missing,
};
const DOCK: Sources = Sources {
    arch: Source::Repo("mate-applet-dock"),
    debian: Source::Repo("mate-dock-applet"),
    fedora: Source::Missing,
    suse: Source::Repo("mate-applet-dock"),
};
const STREAMER: Sources = Sources {
    arch: Source::Repo("mate-applet-streamer"),
    debian: Source::Missing,
    fedora: Source::Missing,
    suse: Source::Missing,
};
/// The global menu (vala-panel-appmenu): AUR in Arch, with a maintainer.
const GLOBAL_MENU: Sources = Sources {
    arch: Source::Aur("vala-panel-appmenu-mate"),
    debian: Source::Repo("mate-applet-appmenu"),
    fedora: Source::Missing,
    suse: Source::Missing,
};

/// mate-window-applets: packaged by Debian and Ubuntu only (the AUR package
/// has no maintainer).
const fn debian_only(p: &'static str) -> Sources {
    Sources {
        arch: Source::Missing,
        debian: Source::Repo(p),
        fedora: Source::Missing,
        suse: Source::Missing,
    }
}

/// The applets. Package names checked on 29.11.2026 against the repositories:
/// archlinux.org (package file lists) and AUR RPC, packages.debian.org trixie
/// and packages.ubuntu.com noble (contents search for `.mate-panel-applet`),
/// Fedora 43 (mdapi file lists), openSUSE Factory (the spec files). Ids and
/// platforms — from the description files themselves. Not taken: menus (the
/// "Application menu" section), Brisk menu, i3, topmenu, gladrags,
/// multiload-ng, genmon and DockbarX (abandoned upstream), Lock Keys (its
/// repository is archived).
pub const APPLETS: &[AppletDef] = &[
    // ── Panel basics ─────────────────────────────────────────────────────
    AppletDef {
        id: "clock",
        iid: "ClockAppletFactory::ClockApplet",
        title: n_("Clock"),
        description: n_("The time and date; a click opens a calendar."),
        icon: "mate-panel-clock",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: BUILTIN,
        wayland: true,
    },
    AppletDef {
        id: "notification-area",
        iid: "NotificationAreaAppletFactory::NotificationArea",
        title: n_("Notification area"),
        description: n_("Icons of programs running in the background — chat, Steam, network, updates."),
        icon: "mate-panel-notification-area",
        shelf: Shelf::Basics,
        role: Role::Tray,
        sources: BUILTIN,
        wayland: true,
    },
    AppletDef {
        id: "window-list",
        iid: "WnckletFactory::WindowListApplet",
        title: n_("Window list"),
        description: n_("A button for every open window, like the Windows taskbar."),
        icon: "mate-panel-window-list",
        shelf: Shelf::Basics,
        role: Role::Windows,
        sources: BUILTIN,
        wayland: true,
    },
    AppletDef {
        id: "workspace-switcher",
        iid: "WnckletFactory::WorkspaceSwitcherApplet",
        title: n_("Workspace switcher"),
        description: n_("Small pictures of your virtual desktops; a click switches between them."),
        icon: "mate-panel-workspace-switcher",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: BUILTIN,
        wayland: false,
    },
    AppletDef {
        id: "show-desktop",
        iid: "WnckletFactory::ShowDesktopApplet",
        title: n_("Show desktop"),
        description: n_("One click hides all windows and shows the desktop; another brings them back."),
        icon: "user-desktop",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: BUILTIN,
        wayland: false,
    },
    AppletDef {
        id: "window-selector",
        iid: "WnckletFactory::WindowMenuApplet",
        title: n_("Window selector"),
        description: n_("All open windows in one small menu — takes less room than the window list."),
        icon: "mate-panel-window-menu",
        shelf: Shelf::Basics,
        role: Role::Windows,
        sources: BUILTIN,
        wayland: false,
    },
    AppletDef {
        id: "volume",
        iid: "GvcAppletFactory::GvcApplet",
        title: n_("Volume"),
        description: n_("The speaker icon: change the volume or mute the sound."),
        icon: "multimedia-volume-control",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: MATE_MEDIA,
        wayland: true,
    },
    AppletDef {
        id: "notification-status",
        iid: "MateNotificationAppletFactory::MateNotificationApplet",
        title: n_("Do not disturb"),
        description: n_("Turns pop-up notifications off and on with one click."),
        icon: "mate-notification-properties",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: NOTIFICATION_DAEMON,
        wayland: true,
    },
    AppletDef {
        id: "xapp-status",
        iid: "MateXAppStatusAppletFactory::MateXAppStatusApplet",
        title: n_("Status icons (XApp)"),
        description: n_("Icons of programs that use the newer status icon method of Linux Mint apps."),
        icon: "xapp-mate-status-applet",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: XAPP,
        wayland: false,
    },
    AppletDef {
        id: "indicators-complete",
        iid: "IndicatorAppletCompleteFactory::IndicatorAppletComplete",
        title: n_("Indicators"),
        description: n_("Sound, network, session and program indicators in one row, as in Ubuntu MATE."),
        icon: "mate-indicator-applet",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: INDICATORS,
        wayland: false,
    },
    AppletDef {
        id: "indicators",
        iid: "IndicatorAppletFactory::IndicatorApplet",
        title: n_("Program indicators"),
        description: n_("Only the indicators of programs, without the system ones."),
        icon: "mate-indicator-applet",
        shelf: Shelf::Basics,
        role: Role::Plain,
        sources: INDICATORS,
        wayland: false,
    },
    // ── System and hardware ──────────────────────────────────────────────
    AppletDef {
        id: "battery",
        iid: "BattstatAppletFactory::BattstatApplet",
        title: n_("Battery"),
        description: n_("How much charge the laptop battery has left and how long it lasts."),
        icon: "battery",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "brightness",
        iid: "BrightnessAppletFactory::BrightnessApplet",
        title: n_("Screen brightness"),
        description: n_("A slider for the brightness of a laptop screen."),
        icon: "mate-brightness-applet",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: POWER_MANAGER,
        wayland: false,
    },
    AppletDef {
        id: "inhibit",
        iid: "InhibitAppletFactory::InhibitApplet",
        title: n_("Keep awake"),
        description: n_("Stops the screen from dimming and the computer from sleeping — for a film or a long download."),
        icon: "mate-inhibit-applet",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: POWER_MANAGER,
        wayland: false,
    },
    AppletDef {
        id: "system-monitor",
        iid: "MultiLoadAppletFactory::MultiLoadApplet",
        title: n_("System monitor"),
        description: n_("Small live graphs of processor, memory, network and disk load."),
        icon: "utilities-system-monitor",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "cpu-frequency",
        iid: "CPUFreqAppletFactory::CPUFreqApplet",
        title: n_("Processor frequency"),
        description: n_("The current processor speed; you can also pick a power mode."),
        icon: "mate-cpu-frequency-applet",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "sensors",
        iid: "SensorsAppletFactory::SensorsApplet",
        title: n_("Temperatures and fans"),
        description: n_("Readings of the hardware sensors: processor and graphics card temperature, fan speed."),
        icon: "mate-sensors-applet",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: SENSORS,
        wayland: true,
    },
    AppletDef {
        id: "network-speed",
        iid: "NetspeedAppletFactory::NetspeedApplet",
        title: n_("Network speed"),
        description: n_("How fast the internet is downloading and uploading right now."),
        icon: "mate-netspeed-applet",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "drive-mount",
        iid: "DriveMountAppletFactory::DriveMountApplet",
        title: n_("Drives"),
        description: n_("USB sticks, disks and discs: open them or remove them safely."),
        icon: "media-floppy",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "accessx",
        iid: "AccessxStatusAppletFactory::AccessxStatusApplet",
        title: n_("Keyboard accessibility"),
        description: n_("Shows which sticky and slow keys are on — for people who type with one hand."),
        icon: "preferences-desktop-accessibility",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: false,
    },
    AppletDef {
        id: "workrave",
        iid: "WorkraveAppletFactory::WorkraveApplet",
        title: n_("Break reminder (Workrave)"),
        description: n_("Reminds you to rest your eyes and hands; the timers stay on the panel."),
        icon: "workrave",
        shelf: Shelf::System,
        role: Role::Plain,
        sources: WORKRAVE,
        wayland: false,
    },
    // ── Handy tools ──────────────────────────────────────────────────────
    AppletDef {
        id: "weather",
        iid: "MateWeatherAppletFactory::MateWeatherApplet",
        title: n_("Weather"),
        description: n_("The weather and a forecast for your city, right on the panel."),
        icon: "weather-storm",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "sticky-notes",
        iid: "StickyNotesAppletFactory::StickyNotesApplet",
        title: n_("Sticky notes"),
        description: n_("Paper-like notes on the desktop; the panel button creates and hides them."),
        icon: "mate-sticky-notes-applet",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "timer",
        iid: "TimerAppletFactory::TimerApplet",
        title: n_("Timer"),
        description: n_("Counts down and tells you when the time is up — tea, an oven, a break."),
        icon: "mate-panel-clock",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "trash",
        iid: "TrashAppletFactory::TrashApplet",
        title: n_("Trash"),
        description: n_("The trash on the panel: drop files on it, empty it with a click."),
        icon: "user-trash-full",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "character-palette",
        iid: "CharpickerAppletFactory::CharpickerApplet",
        title: n_("Special characters"),
        description: n_("Letters with accents, dashes, quotes and symbols to paste anywhere."),
        icon: "accessories-character-map",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "dictionary",
        iid: "DictionaryAppletFactory::DictionaryApplet",
        title: n_("Dictionary"),
        description: n_("Type a word and see what it means (an internet dictionary)."),
        icon: "accessories-dictionary",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: DICTIONARY,
        wayland: true,
    },
    AppletDef {
        id: "command",
        iid: "CommandAppletFactory::CommandApplet",
        title: n_("Command output"),
        description: n_("Shows the result of a command on the panel and refreshes it — for those who like scripts."),
        icon: "utilities-terminal",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: true,
    },
    AppletDef {
        id: "streamer",
        iid: "StreamerAppletFactory::StreamerApplet",
        title: n_("Internet radio"),
        description: n_("Listen to online radio stations from the panel."),
        icon: "applet_streamer",
        shelf: Shelf::Tools,
        role: Role::Plain,
        sources: STREAMER,
        wayland: false,
    },
    // ── Windows and docks ────────────────────────────────────────────────
    AppletDef {
        id: "dock",
        iid: "DockAppletFactory::DockApplet",
        title: n_("Dock"),
        description: n_("Pinned and running programs as icons, like the taskbar of Windows 10 and 11."),
        icon: "desktop",
        shelf: Shelf::Windows,
        role: Role::Windows,
        sources: DOCK,
        wayland: false,
    },
    AppletDef {
        id: "window-picker",
        iid: "MateWindowPickerFactory::MateWindowPicker",
        title: n_("Window picker"),
        description: n_("Open windows as icons and the title of the active one — for small screens."),
        icon: "preferences-system-windows",
        shelf: Shelf::Windows,
        role: Role::Windows,
        sources: NETBOOK,
        wayland: false,
    },
    AppletDef {
        id: "global-menu",
        iid: "AppmenuAppletFactory::AppmenuApplet",
        title: n_("Global menu"),
        description: n_("The menu of the active program on the panel, as on a Mac."),
        icon: "applications-system",
        shelf: Shelf::Windows,
        role: Role::Plain,
        sources: GLOBAL_MENU,
        wayland: true,
    },
    AppletDef {
        id: "indicator-appmenu",
        iid: "IndicatorAppletAppmenuFactory::IndicatorAppletAppmenu",
        title: n_("Program menu (indicators)"),
        description: n_("The menu of the active program on the panel, through the indicators."),
        icon: "application-menu",
        shelf: Shelf::Windows,
        role: Role::Plain,
        sources: INDICATORS,
        wayland: false,
    },
    AppletDef {
        id: "window-buttons",
        iid: "WindowButtonsAppletFactory::WindowButtonsApplet",
        title: n_("Window buttons"),
        description: n_("Close, minimize and maximize the active window from the panel."),
        icon: "window-close",
        shelf: Shelf::Windows,
        role: Role::Plain,
        sources: debian_only("mate-window-buttons-applet"),
        wayland: false,
    },
    AppletDef {
        id: "window-title",
        iid: "WindowTitleAppletFactory::WindowTitleApplet",
        title: n_("Window title"),
        description: n_("The title of the active window on the panel."),
        icon: "user-desktop",
        shelf: Shelf::Windows,
        role: Role::Plain,
        sources: debian_only("mate-window-title-applet"),
        wayland: false,
    },
    AppletDef {
        id: "window-menu",
        iid: "WindowMenuAppletFactory::WindowMenuApplet",
        title: n_("Window menu"),
        description: n_("The menu of the active window (move, always on top, close) on the panel."),
        icon: "menu-editor",
        shelf: Shelf::Windows,
        role: Role::Plain,
        sources: debian_only("mate-window-menu-applet"),
        wayland: false,
    },
    // ── Just for fun ─────────────────────────────────────────────────────
    AppletDef {
        id: "fish",
        iid: "FishAppletFactory::FishApplet",
        title: n_("Wanda the fish"),
        description: n_("A swimming fish that tells fortunes when clicked."),
        icon: "mate-panel-fish",
        shelf: Shelf::Fun,
        role: Role::Plain,
        sources: BUILTIN,
        wayland: true,
    },
    AppletDef {
        id: "eyes",
        iid: "GeyesAppletFactory::GeyesApplet",
        title: n_("Eyes"),
        description: n_("A pair of eyes that follow the mouse pointer."),
        icon: "mate-eyes-applet",
        shelf: Shelf::Fun,
        role: Role::Plain,
        sources: MATE_APPLETS,
        wayland: false,
    },
];

/// More icon names for the cards whose own icon is often missing, tried in
/// order after it: the icon comes with the package (Internet radio, Workrave)
/// and is not there until the package is, or the person's theme lacks it (the
/// default MATE theme has no "desktop" and no "menu-editor"). A
/// card with a name of its own never falls back to the shared placeholder
/// while the theme has one of these.
const ICON_FALLBACKS: &[(&str, &[&str])] = &[
    (
        "streamer",
        &["radio", "multimedia-player", "audio-x-generic"],
    ),
    ("dock", &["plank", "preferences-desktop-display"]),
    ("window-menu", &["window-new", "preferences-system-windows"]),
    (
        "workrave",
        &[
            "chronometer",
            "alarm-clock",
            "appointment-soon",
            "preferences-system-time",
            "time-admin",
        ],
    ),
    (
        "indicator-appmenu",
        &["open-menu", "format-justify-left", "mate-indicator-applet"],
    ),
];

/// Cards whose package names the icon of another card: mate-indicator-applet
/// gives "Program menu (indicators)" the same "i" as "Indicators", so the card
/// keeps its own icon and the package's comes last.
const OWN_ICON_FIRST: &[&str] = &["indicator-appmenu"];

/// The icon names of a card, best first: the installed package's `Icon=`, the
/// table's name, then [`ICON_FALLBACKS`] (the package's last for
/// [`OWN_ICON_FIRST`]).
fn icon_names(a: &AppletDef, info: Option<&AppletInfo>) -> Vec<String> {
    let package = info.map(|i| i.icon.clone()).filter(|i| !i.is_empty());
    let mut ours = vec![a.icon.to_string()];
    if let Some((_, more)) = ICON_FALLBACKS.iter().find(|(id, _)| *id == a.id) {
        ours.extend(more.iter().map(|m| m.to_string()));
    }
    let mut out = Vec::new();
    if OWN_ICON_FIRST.contains(&a.id) {
        out.extend(ours);
        out.extend(package);
    } else {
        out.extend(package);
        out.extend(ours);
    }
    let mut seen = BTreeSet::new();
    out.retain(|n| seen.insert(n.clone()));
    out
}

/// The applet with our identifier `id`.
pub fn find(id: &str) -> Option<&'static AppletDef> {
    APPLETS.iter().find(|a| a.id == id)
}

/// Every package of the list in family `family` (AUR ones included: on
/// CachyOS some of them are in a repository) — the package helper's install
/// allow-list (`privilege::validate::InstallSource::MateApplets`).
pub fn all_packages(family: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for a in APPLETS {
        if let Source::Repo(p) | Source::Aur(p) = a.sources.of(family) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

// ═══════════════════════════════════════════════════════════════════════════
// Description files of installed applets
// ═══════════════════════════════════════════════════════════════════════════

/// One applet as its `*.mate-panel-applet` file describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppletInfo {
    /// `<Factory>::<Applet>`.
    pub iid: String,
    /// `Name=` in the interface language (the untranslated one without a translation).
    pub name: String,
    /// Whether `name` is a translation (`Name[<lang>]=`).
    pub name_translated: bool,
    pub description: String,
    pub icon: String,
    pub x11: bool,
    pub wayland: bool,
}

/// A key of `group` in language `lang` (`Name[ru]`, then `Name[pt]` for
/// `pt_BR`), and whether it was a translation.
fn localized(group: &Group, key: &str, lang: &str) -> (String, bool) {
    let mut tries = Vec::new();
    if !lang.is_empty() {
        tries.push(lang.to_string());
        if let Some((base, _)) = lang.split_once(['_', '-', '@', '.']) {
            tries.push(base.to_string());
        }
    }
    for l in tries {
        if let Some(v) = group.get(&format!("{key}[{l}]")) {
            if !v.is_empty() {
                return (v.to_string(), true);
            }
        }
    }
    (group.get(key).unwrap_or_default().to_string(), false)
}

/// The applets one `*.mate-panel-applet` file describes, with the names in
/// language `lang`. Platforms follow mate-panel's own rule (see the module
/// description): no `Platforms=` — both; an out-of-process factory — never
/// Wayland.
pub fn parse_description(text: &str, lang: &str) -> Vec<AppletInfo> {
    let groups = parse_keyfile(text);
    let Some(factory) = groups.iter().find(|g| g.name == "Applet Factory") else {
        return Vec::new();
    };
    let Some(factory_id) = factory.get("Id").filter(|v| !v.is_empty()) else {
        return Vec::new();
    };
    let in_process = factory
        .get("InProcess")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"));
    groups
        .iter()
        .filter(|g| g.name != "Applet Factory")
        .map(|g| {
            let (x11, wayland) = match g.get("Platforms") {
                None => (true, true),
                Some(list) => {
                    let items: Vec<&str> = list
                        .split(';')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .collect();
                    (items.contains(&"X11"), items.contains(&"Wayland"))
                }
            };
            let (name, name_translated) = localized(g, "Name", lang);
            let (description, _) = localized(g, "Description", lang);
            AppletInfo {
                iid: format!("{factory_id}::{}", g.name),
                name,
                name_translated,
                description,
                icon: g.get("Icon").unwrap_or_default().to_string(),
                x11,
                wayland: wayland && in_process,
            }
        })
        .collect()
}

/// mate-panel's applet directories: `MATE_PANEL_APPLETS_DIR` (`env_dirs`, as
/// the panel itself reads it) or the system one and those under the data
/// directories (builds with another prefix).
pub fn applet_dirs(ctx: &LookCtx, env_dirs: &str) -> Vec<String> {
    let from_env: Vec<String> = env_dirs
        .split(':')
        .filter(|d| !d.is_empty())
        .map(str::to_string)
        .collect();
    if !from_env.is_empty() {
        return from_env;
    }
    let mut out = vec![crate::mate_panel::SYSTEM_APPLETS_DIR.to_string()];
    for d in &ctx.data_dirs {
        let dir = format!("{}/mate-panel/applets", d.trim_end_matches('/'));
        if !out.contains(&dir) {
            out.push(dir);
        }
    }
    out
}

/// Every applet on the system by `applet-iid`: the first file found wins.
pub fn installed(io: &dyn LookIo, dirs: &[String], lang: &str) -> BTreeMap<String, AppletInfo> {
    let mut out = BTreeMap::new();
    for dir in dirs {
        let mut names = io.list_dir(dir);
        names.sort();
        for name in names {
            if !name.ends_with(".mate-panel-applet") {
                continue;
            }
            let Some(text) = io.read(&format!("{}/{name}", dir.trim_end_matches('/'))) else {
                continue;
            };
            for info in parse_description(&text, lang) {
                out.entry(info.iid.clone()).or_insert(info);
            }
        }
    }
    out
}

// ═══════════════════════════════════════════════════════════════════════════
// Icons
// ═══════════════════════════════════════════════════════════════════════════

/// Size directories in the order we like them for a 48 px card icon.
const ICON_SIZES: &[&str] = &[
    "48x48", "48", "64x64", "64", "scalable", "32x32", "32", "96x96", "128x128", "256x256",
    "24x24", "22x22", "16x16",
];

/// The `Inherits=` themes of an icon theme's `index.theme`.
fn inherited_themes(index: &str) -> Vec<String> {
    index
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("Inherits="))
        .map(|v| {
            v.split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Files for icon names `wanted`: the person's icon theme (`theme`), the
/// themes it inherits, hicolor, Adwaita, then `pixmaps`. `roots` — the icon
/// directories (`~/.local/share/icons`, `~/.icons`, `/usr/share/icons`…).
/// One listing per directory, whatever the number of icons.
pub fn icon_files(
    io: &dyn LookIo,
    roots: &[String],
    theme: &str,
    wanted: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    let mut themes: Vec<String> = Vec::new();
    let mut queue: Vec<String> = vec![theme.to_string()];
    while let Some(t) = queue.pop() {
        if t.is_empty() || themes.contains(&t) || themes.len() > 8 {
            continue;
        }
        let inherits = roots
            .iter()
            .find_map(|r| io.read(&format!("{}/{t}/index.theme", r.trim_end_matches('/'))))
            .map(|idx| inherited_themes(&idx))
            .unwrap_or_default();
        themes.push(t);
        for i in inherits.into_iter().rev() {
            queue.push(i);
        }
    }
    for t in ["hicolor", "Adwaita"] {
        if !themes.iter().any(|x| x == t) {
            themes.push(t.to_string());
        }
    }
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let stem = |f: &str| {
        f.strip_suffix(".png")
            .or_else(|| f.strip_suffix(".svg"))
            .map(str::to_string)
    };
    for t in &themes {
        if found.len() == wanted.len() {
            break;
        }
        for root in roots {
            let base = format!("{}/{t}", root.trim_end_matches('/'));
            let top = io.list_dir(&base);
            if top.is_empty() {
                continue;
            }
            // Both layouts: `<size>/<context>/` (hicolor) and `<context>/<size>/`.
            let mut dirs: Vec<(usize, String)> = Vec::new();
            for a in &top {
                for b in io.list_dir(&format!("{base}/{a}")) {
                    let rank = ICON_SIZES
                        .iter()
                        .position(|s| s == a || *s == b)
                        .unwrap_or(ICON_SIZES.len());
                    dirs.push((rank, format!("{base}/{a}/{b}")));
                }
            }
            dirs.sort();
            let mut here: BTreeMap<String, String> = BTreeMap::new();
            for (_, dir) in dirs {
                for f in io.list_dir(&dir) {
                    if let Some(name) = stem(&f) {
                        if wanted.contains(&name) && !found.contains_key(&name) {
                            here.entry(name).or_insert_with(|| format!("{dir}/{f}"));
                        }
                    }
                }
            }
            found.extend(here);
        }
    }
    for name in wanted {
        if found.contains_key(name) {
            continue;
        }
        let pixmaps = io.list_dir("/usr/share/pixmaps");
        for ext in ["png", "svg", "xpm"] {
            let f = format!("{name}.{ext}");
            if pixmaps.contains(&f) {
                found.insert(name.clone(), format!("/usr/share/pixmaps/{f}"));
                break;
            }
        }
    }
    found
}

fn icon_roots(ctx: &LookCtx) -> Vec<String> {
    let mut out = vec![
        format!("{}/icons", ctx.data_home.trim_end_matches('/')),
        format!("{}/.icons", ctx.home.trim_end_matches('/')),
    ];
    for d in &ctx.data_dirs {
        let dir = format!("{}/icons", d.trim_end_matches('/'));
        if !out.contains(&dir) {
            out.push(dir);
        }
    }
    out
}

// ═══════════════════════════════════════════════════════════════════════════
// The panel: what is on it and the change plans
// ═══════════════════════════════════════════════════════════════════════════

/// An applet object the panel loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelApplet {
    pub id: String,
    pub iid: String,
    pub toplevel: String,
    pub position: i64,
    pub right_stick: bool,
}

/// The panel as `dconf dump /org/mate/panel/` shows it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PanelView {
    /// The panels (`toplevel-id-list`) with their orientation.
    pub toplevels: Vec<(String, String)>,
    /// `object-id-list` as it is.
    pub object_ids: Vec<String>,
    /// Every object id that has a branch (taken ids).
    pub branches: BTreeSet<String>,
    /// The applets among the listed objects, in list order.
    pub applets: Vec<PanelApplet>,
}

fn unquote(v: &str) -> String {
    v.trim().trim_matches('\'').to_string()
}

/// Read the panel from its dump; `None` — the lists are not there (the panel
/// has never run, or the dump is not mate-panel's).
pub fn panel_view(dump: &str) -> Option<PanelView> {
    let groups = parse_keyfile(dump);
    let general = groups.iter().find(|g| g.name == "general")?;
    let toplevel_ids = gvariant_strings(general.get("toplevel-id-list")?);
    let object_ids = gvariant_strings(general.get("object-id-list")?);
    let branch =
        |prefix: &str, id: &str| groups.iter().find(|g| g.name == format!("{prefix}/{id}"));
    let toplevels = toplevel_ids
        .iter()
        .map(|id| {
            let o = branch("toplevels", id)
                .and_then(|g| g.get("orientation"))
                .map(unquote)
                .unwrap_or_else(|| "top".to_string());
            (id.clone(), o)
        })
        .collect();
    let branches = groups
        .iter()
        .filter_map(|g| g.name.strip_prefix("objects/"))
        .map(|rest| rest.split('/').next().unwrap_or(rest).to_string())
        .filter(|id| !id.is_empty())
        .collect();
    let applets = object_ids
        .iter()
        .filter_map(|id| {
            let g = branch("objects", id)?;
            if g.get("object-type").map(unquote).as_deref() != Some("applet") {
                return None;
            }
            Some(PanelApplet {
                id: id.clone(),
                iid: g.get("applet-iid").map(unquote)?,
                toplevel: g.get("toplevel-id").map(unquote).unwrap_or_default(),
                position: g
                    .get("position")
                    .and_then(|v| v.trim().parse().ok())
                    .unwrap_or(0),
                right_stick: g
                    .get("panel-right-stick")
                    .is_some_and(|v| v.trim() == "true"),
            })
        })
        .collect();
    Some(PanelView {
        toplevels,
        object_ids,
        branches,
        applets,
    })
}

impl PanelView {
    /// How many times applet `iid` is on the panel.
    pub fn count(&self, iid: &str) -> usize {
        self.applets.iter().filter(|a| a.iid == iid).count()
    }

    /// The panel a new applet goes to: the one with the clock (status applets
    /// live next to it), else the one with the notification area, else the
    /// bottom one, else the first.
    pub fn target_panel(&self) -> Option<String> {
        let exists = |t: &str| self.toplevels.iter().any(|(id, _)| id == t);
        let with = |iid: &str| {
            self.applets
                .iter()
                .find(|a| a.iid == iid && exists(&a.toplevel))
                .map(|a| a.toplevel.clone())
        };
        with("ClockAppletFactory::ClockApplet")
            .or_else(|| with("NotificationAreaAppletFactory::NotificationArea"))
            .or_else(|| {
                self.toplevels
                    .iter()
                    .find(|(_, o)| o == "bottom")
                    .map(|(id, _)| id.clone())
            })
            .or_else(|| self.toplevels.first().map(|(id, _)| id.clone()))
    }
}

/// The plan for putting applet `a` on the panel: a new object at the left
/// end of the right-hand group (next to the clock and the notification area —
/// right-stuck objects count their position from the right edge), then its
/// id at the end of `object-id-list`. `Err` — a sentence why not.
pub fn add_plan(view: &PanelView, a: &AppletDef) -> Result<Vec<Vec<String>>, String> {
    let panel = view
        .target_panel()
        .ok_or_else(|| tr("There is no MATE panel to put the applet on."))?;
    let position = view
        .applets
        .iter()
        .filter(|o| o.toplevel == panel && o.right_stick)
        .map(|o| o.position)
        .max()
        .map_or(0, |p| p + POSITION_STEP);
    let mut new = format!("{OBJECT_PREFIX}{}", a.id);
    let mut n = 2;
    while view.branches.contains(&new) || view.object_ids.contains(&new) {
        new = format!("{OBJECT_PREFIX}{}-{n}", a.id);
        n += 1;
    }
    let key = |k: &str| format!("{PANEL_DIR}objects/{new}/{k}");
    let mut cmds = vec![
        argv(&["dconf", "write", &key("object-type"), "'applet'"]),
        argv(&[
            "dconf",
            "write",
            &key("applet-iid"),
            &format!("'{}'", a.iid),
        ]),
        argv(&["dconf", "write", &key("toplevel-id"), &format!("'{panel}'")]),
        argv(&["dconf", "write", &key("position"), &position.to_string()]),
        argv(&["dconf", "write", &key("panel-right-stick"), "true"]),
        argv(&["dconf", "write", &key("locked"), "false"]),
    ];
    let mut ids = view.object_ids.clone();
    ids.push(new);
    cmds.push(argv(&[
        "dconf",
        "write",
        OBJECT_LIST_KEY,
        &gvariant_string_array(&ids),
    ]));
    Ok(cmds)
}

/// The plan for taking every copy of applet `iid` off the panel: the ids
/// leave `object-id-list` first (the running panel unloads them), then their
/// branches are erased. `None` — it is not on the panel.
pub fn remove_plan(view: &PanelView, iid: &str) -> Option<Vec<Vec<String>>> {
    let gone: Vec<&str> = view
        .applets
        .iter()
        .filter(|a| a.iid == iid)
        .map(|a| a.id.as_str())
        .collect();
    if gone.is_empty() {
        return None;
    }
    let ids: Vec<String> = view
        .object_ids
        .iter()
        .filter(|id| !gone.contains(&id.as_str()))
        .cloned()
        .collect();
    let mut cmds = vec![argv(&[
        "dconf",
        "write",
        OBJECT_LIST_KEY,
        &gvariant_string_array(&ids),
    ])];
    for id in gone {
        cmds.push(argv(&[
            "dconf",
            "reset",
            "-f",
            &format!("{PANEL_DIR}objects/{id}/"),
        ]));
    }
    Some(cmds)
}

/// Protection against a dead end (rule #13): the last way back to open windows
/// and the last notification area are not taken off the panel. A person from
/// Windows who removed the window list loses every minimized window; without
/// the notification area, programs that hide in it (Steam, chats) cannot be
/// reached. Only applets that actually load count (`loads` — installed, and
/// on Wayland able to run there). `Some` — the refusal.
pub fn remove_guard(
    view: &PanelView,
    a: &AppletDef,
    loads: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if a.role == Role::Plain {
        return None;
    }
    let others = view.applets.iter().any(|o| {
        o.iid != a.iid && loads(&o.iid) && find_by_iid(&o.iid).is_some_and(|d| d.role == a.role)
    });
    if others {
        return None;
    }
    Some(match a.role {
        Role::Windows => tr(
            "This is the only way back to your open windows on the panel: without it a minimized window can only be found with Alt+Tab. Add another one first — the window list, the window selector or a dock.",
        ),
        _ => tr(
            "This is the only notification area on the panel: programs that keep running in the background (Steam, chats, updates) show their icons only there.",
        ),
    })
}

fn find_by_iid(iid: &str) -> Option<&'static AppletDef> {
    APPLETS.iter().find(|a| a.iid == iid)
}

// ═══════════════════════════════════════════════════════════════════════════
// Section snapshot
// ═══════════════════════════════════════════════════════════════════════════

/// One applet card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppletCard {
    pub id: String,
    pub title: String,
    pub description: String,
    /// The icon file (empty — none found; the card draws a placeholder).
    pub icon: String,
    pub installed: bool,
    /// How many times it is on the panel.
    pub on_panel: usize,
    /// The button: `add`, `install` (install and add), `remove` or empty.
    pub action: String,
    /// What installing brings, why it can't be added or removed, or that it
    /// does not work in this session (empty — nothing to say).
    pub note: String,
    /// `note` is a warning, not a hint.
    pub warn: bool,
}

/// A group of cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CardShelf {
    pub title: String,
    pub cards: Vec<AppletCard>,
}

/// Snapshot of the "Panel applets" section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppletsState {
    /// MATE is chosen and its panel program is present.
    pub available: bool,
    /// Why there is nothing to show (when not `available`).
    pub reason: String,
    pub intro: String,
    /// The changes wait for the next login (another desktop is running).
    pub next_login: bool,
    pub shelves: Vec<CardShelf>,
    /// How many applets are hidden because they don't work on Wayland.
    pub hidden_on_wayland: usize,
}

/// Where the section looks: the desktop context, mate-panel's applet
/// directories and the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppletsCtx {
    pub look: LookCtx,
    pub applet_dirs: Vec<String>,
    /// The interface language (`i18n::current_language`).
    pub lang: String,
}

impl AppletsCtx {
    /// The section of the "Appearance" tab: the desktop chosen in "Current
    /// desktop".
    pub fn for_look() -> Self {
        let look = LookCtx::for_look();
        let dirs = applet_dirs(
            &look,
            &std::env::var("MATE_PANEL_APPLETS_DIR").unwrap_or_default(),
        );
        AppletsCtx {
            look,
            applet_dirs: dirs,
            lang: crate::i18n::current_language(),
        }
    }

    fn is_mate(&self) -> bool {
        crate::de_customization::de_from_id(&self.look.de)
            == Some(crate::de_customization::De::Mate)
    }
}

/// Whether the MATE being changed is the one on the screen.
fn is_live(io: &dyn LookIo, ctx: &AppletsCtx) -> bool {
    io.session_desktop()
        .as_deref()
        .and_then(crate::de_customization::de_from_id)
        == Some(crate::de_customization::De::Mate)
        && ctx.is_mate()
}

/// Only applets that load in a Wayland session are offered there.
fn wayland_session(io: &dyn LookIo, ctx: &AppletsCtx) -> bool {
    ctx.look.wayland && is_live(io, ctx)
}

fn read_view(io: &dyn LookIo) -> Option<PanelView> {
    let (ok, dump) = io.run(&argv(&["dconf", "dump", PANEL_DIR]));
    ok.then(|| panel_view(&dump)).flatten()
}

/// What installing applet `a` brings in family `family`; `None` — nowhere to
/// get it from.
fn install_note(a: &AppletDef, family: &str) -> Option<String> {
    match a.sources.of(family) {
        Source::Repo(p) => Some(trf(
            "Will be installed from your distribution's repositories: %1.",
            &[&p],
        )),
        Source::Aur(p) => Some(trf(
            "Will be built from AUR: %1 — this takes a few minutes.",
            &[&p],
        )),
        _ => None,
    }
}

/// The title of applet `a`: our translation, or — when our catalog has none
/// for the interface language — the applet's own translated name.
fn title_of(a: &AppletDef, info: Option<&AppletInfo>, lang: &str) -> String {
    let ours = tr(a.title);
    let english = lang.is_empty() || lang == "C" || lang.starts_with("en");
    match info {
        Some(i) if ours == a.title && !english && i.name_translated => i.name.clone(),
        _ => ours,
    }
}

/// The section snapshot; `family` — the distribution family
/// (`system::PkgFamily::as_str`, empty — Rexon installs no packages here).
pub fn read_state(io: &dyn LookIo, ctx: &AppletsCtx, family: &str) -> AppletsState {
    let mut st = AppletsState {
        available: false,
        reason: String::new(),
        intro: String::new(),
        next_login: false,
        shelves: Vec::new(),
        hidden_on_wayland: 0,
    };
    if !ctx.is_mate() {
        st.reason = tr("Panel applets are a part of MATE: choose MATE in “Current desktop”.");
        return st;
    }
    if !io.have("mate-panel") {
        st.reason = tr("The MATE panel is not installed on this computer.");
        return st;
    }
    st.available = true;
    st.next_login = !is_live(io, ctx);
    st.intro = tr(
        // TRANSLATORS: arrows ← → point the way they should in your language: in right-to-left languages swap them.
        "Small programs that live on the MATE panel: clock, weather, volume, system load and more. “Add to panel” puts one next to the clock; you can move it later with a right click → Move. The menu button is chosen in the “Application Menu” section.",
    );
    let wayland = wayland_session(io, ctx);
    let installed = installed(io, &ctx.applet_dirs, &ctx.lang);
    let view = read_view(io);
    let loads = |iid: &str| {
        installed
            .get(iid)
            .is_some_and(|i| if wayland { i.wayland } else { i.x11 })
    };
    let wanted: BTreeSet<String> = APPLETS
        .iter()
        .flat_map(|a| icon_names(a, installed.get(a.iid)))
        .collect();
    let theme = gsettings_get(io, "org.mate.interface", "icon-theme")
        .map(|v| unquote(&v))
        .unwrap_or_default();
    let icons = icon_files(io, &icon_roots(&ctx.look), &theme, &wanted);
    for shelf in Shelf::ALL {
        let mut cards = Vec::new();
        for a in APPLETS.iter().filter(|a| a.shelf == shelf) {
            let info = installed.get(a.iid);
            let on_panel = view.as_ref().map_or(0, |v| v.count(a.iid));
            let works_here = match info {
                Some(i) => {
                    if wayland {
                        i.wayland
                    } else {
                        i.x11
                    }
                }
                None => !wayland || a.wayland,
            };
            if !works_here && on_panel == 0 {
                if wayland {
                    st.hidden_on_wayland += 1;
                }
                continue;
            }
            let source = install_note(a, family);
            // Not on the system and nowhere to get it from: nothing to offer.
            if info.is_none() && on_panel == 0 && source.is_none() {
                continue;
            }
            let (action, note, warn) = if on_panel > 0 {
                let guard = view.as_ref().and_then(|v| remove_guard(v, a, &loads));
                match guard {
                    Some(why) => (String::new(), why, false),
                    None if !works_here => (
                        "remove".to_string(),
                        tr("Doesn't work in a Wayland session: the panel can't show it here."),
                        true,
                    ),
                    None => ("remove".to_string(), String::new(), false),
                }
            } else if info.is_some() {
                ("add".to_string(), String::new(), false)
            } else {
                ("install".to_string(), source.unwrap_or_default(), false)
            };
            let icon = icon_names(a, info)
                .iter()
                .find_map(|n| icons.get(n).cloned())
                .unwrap_or_default();
            cards.push(AppletCard {
                id: a.id.to_string(),
                title: title_of(a, info, &ctx.lang),
                description: tr(a.description),
                icon,
                installed: info.is_some(),
                on_panel,
                action,
                note,
                warn,
            });
        }
        if !cards.is_empty() {
            st.shelves.push(CardShelf {
                title: shelf.title(),
                cards,
            });
        }
    }
    st
}

/// The question before an action, `(title, text)`; `None` — none is needed:
/// adding is undone with one click, and repository packages are installed
/// right away (the password window is the protection). Asked: before
/// removing (the applet's own settings go with it) and before an AUR build.
pub fn question(
    io: &dyn LookIo,
    ctx: &AppletsCtx,
    id: &str,
    action: &str,
    family: &str,
) -> Option<(String, String)> {
    let a = find(id)?;
    let info = installed(io, &ctx.applet_dirs, &ctx.lang);
    let title = title_of(a, info.get(a.iid), &ctx.lang);
    match action {
        "remove" => Some((
            tr("Remove the applet from the panel?"),
            trf(
                "“%1” will disappear from the panel, together with its own settings (a city for the weather, the text of notes and the like). You can add it again here at any time.",
                &[&title],
            ),
        )),
        "install" => match a.sources.of(family) {
            Source::Aur(p) => Some((
                tr("Build the applet from AUR?"),
                trf(
                    "“%1” is not in your distribution's repositories: Rexon will build package %2 from AUR (a few minutes) and then put the applet on the panel.",
                    &[&title, &p],
                ),
            )),
            _ => None,
        },
        _ => None,
    }
}

/// What has to be installed before applet `a` can be added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Install {
    Repo(String),
    Aur(String),
}

/// The result of an action, for the section.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Applied {
    pub ok: bool,
    pub text: String,
}

fn fail(text: String) -> Applied {
    Applied {
        ok: false,
        text: format!("⚠️ {text}"),
    }
}

/// Do `action` (`add`, `install`, `remove`) for applet `id`: install it if
/// needed (`install`), save a copy of the panel (`snapshot`), change the
/// panel. Nothing is changed when the install or the copy failed.
pub fn act(
    io: &dyn LookIo,
    ctx: &AppletsCtx,
    id: &str,
    action: &str,
    family: &str,
    install: &mut dyn FnMut(&Install) -> Result<(), String>,
    snapshot: &mut dyn FnMut() -> Result<(), String>,
) -> Applied {
    if !ctx.is_mate() || !io.have("mate-panel") {
        return fail(tr("The MATE panel is not available."));
    }
    let Some(a) = find(id) else {
        return fail(tr("This applet is not in Rexon's list."));
    };
    let mut info = installed(io, &ctx.applet_dirs, &ctx.lang);
    let title = title_of(a, info.get(a.iid), &ctx.lang);
    if action == "install" && !info.contains_key(a.iid) {
        let need = match a.sources.of(family) {
            Source::Repo(p) => Install::Repo(p.to_string()),
            Source::Aur(p) => Install::Aur(p.to_string()),
            _ => {
                return fail(trf(
                    "“%1” is not available for your distribution: Rexon doesn't know where to install it from.",
                    &[&title],
                ))
            }
        };
        if let Err(why) = install(&need) {
            return fail(trf(
                "Couldn't install “%1”: %2",
                &[&title, &why.trim_end_matches('.')],
            ));
        }
        info = installed(io, &ctx.applet_dirs, &ctx.lang);
        if !info.contains_key(a.iid) {
            return fail(trf(
                "The package was installed, but the panel doesn't see “%1”: its description file is missing.",
                &[&title],
            ));
        }
    }
    let Some(view) = read_view(io) else {
        return fail(tr(
            "Couldn't read the MATE panel settings, so nothing was changed.",
        ));
    };
    let wayland = wayland_session(io, ctx);
    let steps = match action {
        "add" | "install" => {
            if !info.contains_key(a.iid) {
                return fail(trf("“%1” is not installed.", &[&title]));
            }
            if view.count(a.iid) > 0 {
                return Applied {
                    ok: true,
                    text: trf("✅ “%1” is already on the panel.", &[&title]),
                };
            }
            match add_plan(&view, a) {
                Ok(s) => s,
                Err(why) => return fail(why),
            }
        }
        "remove" => {
            let loads = |iid: &str| {
                info.get(iid)
                    .is_some_and(|i| if wayland { i.wayland } else { i.x11 })
            };
            if let Some(why) = remove_guard(&view, a, &loads) {
                return fail(why);
            }
            match remove_plan(&view, a.iid) {
                Some(s) => s,
                None => {
                    return Applied {
                        ok: true,
                        text: trf("✅ “%1” is not on the panel.", &[&title]),
                    }
                }
            }
        }
        _ => return fail(tr("Unknown action.")),
    };
    if let Err(why) = snapshot() {
        return fail(trf(
            "Couldn't save a copy of the panel, so nothing was changed: %1",
            &[&why],
        ));
    }
    let steps: Vec<LookStep> = steps.into_iter().map(LookStep::Cmd).collect();
    if let Err(why) = run_steps(io, &ctx.look, &steps) {
        return fail(trf("Couldn't change the MATE panel: %1", &[&why]));
    }
    crate::log_info!("mate_applets", "{action} {} ({})", a.id, a.iid);
    let mut text = if action == "remove" {
        trf("✅ “%1” is no longer on the panel.", &[&title])
    } else {
        trf("✅ “%1” is on the panel now.", &[&title])
    };
    if !is_live(io, ctx) {
        text.push(' ');
        text.push_str(&tr("You'll see it the next time you log in to MATE."));
    }
    Applied { ok: true, text }
}

// ═══════════════════════════════════════════════════════════════════════════
// The live machine
// ═══════════════════════════════════════════════════════════════════════════

/// Install a repository package on the live machine (the password window);
/// AUR builds go through the window's shared build queue.
pub fn live_install(need: &Install) -> Result<(), String> {
    match need {
        Install::Repo(p) => crate::appearance_installer::live_install_repo_packages(
            std::slice::from_ref(p),
            crate::privilege::op::PkgSource::MateApplets,
        ),
        Install::Aur(p) => Err(trf("%1 has to be built from AUR", &[p])),
    }
}

/// The panel copy before a change, on the live machine.
pub fn live_snapshot() -> Result<(), String> {
    crate::backup::panel_save_live("mate", BACKUP_REASON).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    const CLOCK_FILE: &str = "[Applet Factory]\nId=ClockAppletFactory\nInProcess=true\nName=Clock Applet Factory\n\n[ClockApplet]\nName=Clock\nName[de]=Uhr\nName[pt_BR]=Relógio\nDescription=Get the current time and date\nIcon=mate-panel-clock\nPlatforms=X11;Wayland;\n";
    const WNCK_FILE: &str = "[Applet Factory]\nId=WnckletFactory\nInProcess=true\n\n[WindowListApplet]\nName=Window List\nIcon=mate-panel-window-list\n\n[ShowDesktopApplet]\nName=Show Desktop\nIcon=user-desktop\nPlatforms=X11;\n\n[WindowMenuApplet]\nName=Window Selector\nPlatforms=X11;\n";
    const TRAY_FILE: &str = "[Applet Factory]\nId=NotificationAreaAppletFactory\nInProcess=true\n\n[NotificationArea]\nName=Notification Area\nIcon=mate-panel-notification-area\nPlatforms=X11;Wayland;\n";
    const WEATHER_FILE: &str = "[Applet Factory]\nId=MateWeatherAppletFactory\nInProcess=true\n\n[MateWeatherApplet]\nName=Weather Report\nIcon=weather-storm\nPlatforms=X11;Wayland;\n";
    const INHIBIT_FILE: &str = "[Applet Factory]\nId=InhibitAppletFactory\nName=Inhibit Applet Factory\n\n[InhibitApplet]\nName=Inhibit Applet\nIcon=mate-inhibit-applet\nPlatforms=X11;Wayland;\n";

    /// A panel as mate-panel writes it: one bottom panel with a menu, the
    /// window list and, on the right, the notification area and the clock.
    const DUMP: &str = "[general]\ntoplevel-id-list=['bottom']\nobject-id-list=['menu', 'window-list', 'notification-area', 'clock']\n\n[toplevels/bottom]\norientation='bottom'\nsize=28\n\n[objects/menu]\nobject-type='menu'\ntoplevel-id='bottom'\nposition=0\n\n[objects/window-list]\nobject-type='applet'\napplet-iid='WnckletFactory::WindowListApplet'\ntoplevel-id='bottom'\nposition=40\n\n[objects/notification-area]\nobject-type='applet'\napplet-iid='NotificationAreaAppletFactory::NotificationArea'\ntoplevel-id='bottom'\nposition=10\npanel-right-stick=true\n\n[objects/clock]\nobject-type='applet'\napplet-iid='ClockAppletFactory::ClockApplet'\ntoplevel-id='bottom'\nposition=0\npanel-right-stick=true\n\n[objects/clock/prefs]\nformat='24-hour'\n";

    #[derive(Default)]
    struct Fake {
        files: RefCell<HashMap<String, String>>,
        answers: RefCell<HashMap<String, (bool, String)>>,
        tools: Vec<&'static str>,
        session: Option<String>,
        ran: RefCell<Vec<String>>,
    }

    impl Fake {
        fn mate(session: Option<&str>) -> Self {
            let f = Fake {
                tools: vec!["mate-panel", "dconf", "gsettings"],
                session: session.map(str::to_string),
                ..Default::default()
            };
            for (name, text) in [
                ("org.mate.panel.ClockApplet", CLOCK_FILE),
                ("org.mate.panel.Wncklet", WNCK_FILE),
                ("org.mate.panel.NotificationAreaApplet", TRAY_FILE),
                ("org.mate.applets.MateWeatherApplet", WEATHER_FILE),
                ("org.mate.InhibitApplet", INHIBIT_FILE),
            ] {
                f.put(
                    &format!("/usr/share/mate-panel/applets/{name}.mate-panel-applet"),
                    text,
                );
            }
            f.answer("dconf dump /org/mate/panel/", DUMP);
            f
        }
        fn put(&self, path: &str, text: &str) {
            self.files
                .borrow_mut()
                .insert(path.to_string(), text.to_string());
        }
        fn answer(&self, cmd: &str, out: &str) {
            self.answers
                .borrow_mut()
                .insert(cmd.to_string(), (true, out.to_string()));
        }
    }

    impl LookIo for Fake {
        fn run(&self, a: &[String]) -> (bool, String) {
            let line = a.join(" ");
            self.ran.borrow_mut().push(line.clone());
            self.answers
                .borrow()
                .get(&line)
                .cloned()
                .unwrap_or((true, String::new()))
        }
        fn have(&self, tool: &str) -> bool {
            self.tools.contains(&tool)
        }
        fn read(&self, path: &str) -> Option<String> {
            self.files.borrow().get(path).cloned()
        }
        fn write(&self, path: &str, text: &str) -> bool {
            self.put(path, text);
            true
        }
        fn list_dir(&self, path: &str) -> Vec<String> {
            let prefix = format!("{}/", path.trim_end_matches('/'));
            let mut out: Vec<String> = self
                .files
                .borrow()
                .keys()
                .filter_map(|k| {
                    k.strip_prefix(&prefix)
                        .map(|r| r.split('/').next().unwrap_or(r).to_string())
                })
                .collect();
            out.sort();
            out.dedup();
            out
        }
        fn session_desktop(&self) -> Option<String> {
            self.session.clone()
        }
    }

    fn ctx(wayland: bool) -> AppletsCtx {
        let mut look = LookCtx::new("mate", "/home/u", None);
        look.data_dirs = vec!["/usr/share".to_string()];
        look.wayland = wayland;
        AppletsCtx {
            applet_dirs: applet_dirs(&look, ""),
            look,
            lang: "en".to_string(),
        }
    }

    fn card<'a>(st: &'a AppletsState, id: &str) -> Option<&'a AppletCard> {
        st.shelves
            .iter()
            .flat_map(|s| s.cards.iter())
            .find(|c| c.id == id)
    }

    #[test]
    fn description_file_is_read_as_mate_panel_reads_it() {
        let clock = &parse_description(CLOCK_FILE, "de_AT")[0];
        assert_eq!(clock.iid, "ClockAppletFactory::ClockApplet");
        assert_eq!(clock.name, "Uhr");
        assert!(clock.name_translated);
        assert_eq!(clock.icon, "mate-panel-clock");
        assert!(clock.x11 && clock.wayland);
        // pt_BR falls back to its own key, then to the language.
        assert_eq!(parse_description(CLOCK_FILE, "pt_BR")[0].name, "Relógio");
        let fr = &parse_description(CLOCK_FILE, "fr")[0];
        assert_eq!(fr.name, "Clock");
        assert!(!fr.name_translated);

        let wnck = parse_description(WNCK_FILE, "en");
        let ids: Vec<&str> = wnck.iter().map(|i| i.iid.as_str()).collect();
        assert_eq!(
            ids,
            [
                "WnckletFactory::WindowListApplet",
                "WnckletFactory::ShowDesktopApplet",
                "WnckletFactory::WindowMenuApplet"
            ]
        );
        // No Platforms key: both.
        assert!(wnck[0].x11 && wnck[0].wayland);
        // X11 only.
        assert!(wnck[1].x11 && !wnck[1].wayland);
        // Out of process: never Wayland, whatever Platforms says.
        let inhibit = &parse_description(INHIBIT_FILE, "en")[0];
        assert!(inhibit.x11 && !inhibit.wayland);
        // Not a description file.
        assert!(parse_description("[Desktop Entry]\nName=x\n", "en").is_empty());
    }

    #[test]
    fn the_table_is_consistent() {
        let mut ids = BTreeSet::new();
        let mut iids = BTreeSet::new();
        for a in APPLETS {
            assert!(ids.insert(a.id), "duplicate id {}", a.id);
            assert!(iids.insert(a.iid), "duplicate iid {}", a.iid);
            assert!(a.iid.contains("Factory::"), "{}", a.iid);
            assert!(!a.title.is_empty() && !a.description.is_empty());
            // Menus belong to the "Application menu" section.
            assert!(
                !crate::mate_panel::MENU_APPLET_IIDS.contains(&a.iid),
                "{}",
                a.iid
            );
        }
        // The dead and the archived are not offered (29.11.2026).
        for dead in [
            "brisk",
            "i3",
            "topmenu",
            "gladrags",
            "lockkeys",
            "multiload-ng",
        ] {
            assert!(all_packages("arch").iter().all(|p| !p.contains(dead)));
        }
        // From AUR only packages with a maintainer.
        assert!(!all_packages("arch").contains(&"mate-indicator-applet"));
        assert!(!all_packages("arch").contains(&"mate-window-buttons-applet"));
        assert!(all_packages("arch").contains(&"vala-panel-appmenu-mate"));
        assert!(all_packages("fedora").contains(&"mate-dictionary"));
        assert!(all_packages("suse").contains(&"mate-applet-sensors"));
        assert!(all_packages("").is_empty());
        assert!(APPLETS.len() >= 35);
    }

    #[test]
    fn the_panel_is_read_from_its_dump() {
        let v = panel_view(DUMP).unwrap();
        assert_eq!(v.toplevels, [("bottom".to_string(), "bottom".to_string())]);
        assert_eq!(v.applets.len(), 3);
        assert_eq!(v.count("ClockAppletFactory::ClockApplet"), 1);
        assert!(v.branches.contains("clock") && v.branches.contains("menu"));
        assert_eq!(v.target_panel().as_deref(), Some("bottom"));
        assert!(panel_view("").is_none());
        // An object outside object-id-list is not on the panel.
        let stray = DUMP.replace("'menu', ", "").replace(", 'clock'", "");
        assert_eq!(
            panel_view(&stray)
                .unwrap()
                .count("ClockAppletFactory::ClockApplet"),
            0
        );
    }

    #[test]
    fn adding_puts_a_new_object_left_of_the_right_group() {
        let v = panel_view(DUMP).unwrap();
        let weather = find("weather").unwrap();
        let plan = add_plan(&v, weather).unwrap();
        let lines: Vec<String> = plan.iter().map(|c| c.join(" ")).collect();
        let base = "dconf write /org/mate/panel/objects/rexon-applet-weather/";
        assert_eq!(
            lines,
            [
                format!("{base}object-type 'applet'"),
                format!("{base}applet-iid 'MateWeatherAppletFactory::MateWeatherApplet'"),
                format!("{base}toplevel-id 'bottom'"),
                format!("{base}position 20"),
                format!("{base}panel-right-stick true"),
                format!("{base}locked false"),
                "dconf write /org/mate/panel/general/object-id-list ['menu', 'window-list', 'notification-area', 'clock', 'rexon-applet-weather']".to_string(),
            ]
        );
        // A taken id gets a number.
        let taken = format!("{DUMP}\n[objects/rexon-applet-weather]\nobject-type='launcher'\n");
        let plan = add_plan(&panel_view(&taken).unwrap(), weather).unwrap();
        assert!(plan[0]
            .join(" ")
            .contains("rexon-applet-weather-2/object-type"));
        // Two panels: the one with the clock, even when it is not the first.
        let two = DUMP
            .replace(
                "toplevel-id-list=['bottom']",
                "toplevel-id-list=['top', 'bottom']",
            )
            .replace(
                "[toplevels/bottom]",
                "[toplevels/top]\norientation='top'\n\n[toplevels/bottom]",
            );
        assert_eq!(
            panel_view(&two).unwrap().target_panel().as_deref(),
            Some("bottom")
        );
        // No panel at all: a refusal, not a dangling object.
        let none = "[general]\ntoplevel-id-list=@as []\nobject-id-list=@as []\n";
        assert!(add_plan(&panel_view(none).unwrap(), weather).is_err());
    }

    #[test]
    fn removing_takes_every_copy_off_and_erases_it() {
        let two_clocks = DUMP
            .replace(", 'clock']", ", 'clock', 'clock2']")
            .replace("[objects/clock/prefs]", "[objects/clock2]\nobject-type='applet'\napplet-iid='ClockAppletFactory::ClockApplet'\ntoplevel-id='bottom'\n\n[objects/clock/prefs]");
        let v = panel_view(&two_clocks).unwrap();
        let plan = remove_plan(&v, "ClockAppletFactory::ClockApplet").unwrap();
        let lines: Vec<String> = plan.iter().map(|c| c.join(" ")).collect();
        assert_eq!(
            lines,
            [
                "dconf write /org/mate/panel/general/object-id-list ['menu', 'window-list', 'notification-area']",
                "dconf reset -f /org/mate/panel/objects/clock/",
                "dconf reset -f /org/mate/panel/objects/clock2/",
            ]
        );
        assert!(remove_plan(&v, "MateWeatherAppletFactory::MateWeatherApplet").is_none());
    }

    #[test]
    fn the_last_window_list_and_tray_stay() {
        let v = panel_view(DUMP).unwrap();
        let all = |_: &str| true;
        assert!(remove_guard(&v, find("window-list").unwrap(), &all).is_some());
        assert!(remove_guard(&v, find("notification-area").unwrap(), &all).is_some());
        assert!(remove_guard(&v, find("clock").unwrap(), &all).is_none());
        // With a dock on the panel the window list may go…
        let docked = DUMP
            .replace(", 'clock']", ", 'clock', 'dock']")
            .replace("[objects/clock/prefs]", "[objects/dock]\nobject-type='applet'\napplet-iid='DockAppletFactory::DockApplet'\ntoplevel-id='bottom'\n\n[objects/clock/prefs]");
        let v = panel_view(&docked).unwrap();
        assert!(remove_guard(&v, find("window-list").unwrap(), &all).is_none());
        // …but not when the dock does not load (not installed, or X11 only on Wayland).
        let no_dock = |iid: &str| iid != "DockAppletFactory::DockApplet";
        assert!(remove_guard(&v, find("window-list").unwrap(), &no_dock).is_some());
    }

    #[test]
    fn the_section_shows_what_is_installed_and_on_the_panel() {
        let io = Fake::mate(Some("mate"));
        let st = read_state(&io, &ctx(false), "arch");
        assert!(st.available && !st.next_login);
        let clock = card(&st, "clock").unwrap();
        assert_eq!((clock.on_panel, clock.action.as_str()), (1, "remove"));
        let weather = card(&st, "weather").unwrap();
        assert_eq!((weather.installed, weather.action.as_str()), (true, "add"));
        // The only window list: no button, the reason instead.
        let list = card(&st, "window-list").unwrap();
        assert!(list.action.is_empty() && !list.note.is_empty());
        // Not installed, from the repositories: install and add.
        let volume = card(&st, "volume").unwrap();
        assert_eq!(volume.action, "install");
        assert!(volume.note.contains("mate-media"));
        // Nowhere to get it from in Arch (orphaned AUR package): not shown.
        assert!(card(&st, "indicators-complete").is_none());
        assert!(card(&st, "window-buttons").is_none());
        // …but Debian has it.
        let st = read_state(&io, &ctx(false), "debian");
        assert_eq!(card(&st, "window-buttons").unwrap().action, "install");
        // No package manager (SteamOS, immutable): only what is installed.
        let st = read_state(&io, &ctx(false), "");
        assert!(card(&st, "volume").is_none() && card(&st, "weather").is_some());
    }

    #[test]
    fn wayland_shows_only_what_loads_there() {
        let io = Fake::mate(Some("mate"));
        let st = read_state(&io, &ctx(true), "arch");
        // X11-only by its file: hidden.
        assert!(card(&st, "show-desktop").is_none());
        // Out of process: hidden, whatever its Platforms says.
        assert!(card(&st, "inhibit").is_none());
        // X11-only by the table, not installed: hidden.
        assert!(card(&st, "eyes").is_none());
        assert!(card(&st, "weather").is_some() && card(&st, "clock").is_some());
        assert!(st.hidden_on_wayland >= 3);
        // An X11-only applet already on the panel stays visible, to be removed.
        let dump = DUMP
            .replace(", 'clock']", ", 'clock', 'sd']")
            .replace("[objects/clock/prefs]", "[objects/sd]\nobject-type='applet'\napplet-iid='WnckletFactory::ShowDesktopApplet'\ntoplevel-id='bottom'\n\n[objects/clock/prefs]");
        io.answer("dconf dump /org/mate/panel/", &dump);
        let st = read_state(&io, &ctx(true), "arch");
        let sd = card(&st, "show-desktop").unwrap();
        assert_eq!(sd.action, "remove");
        assert!(sd.warn);
        // The same machine in an X11 session shows everything.
        let st = read_state(&io, &ctx(false), "arch");
        assert!(card(&st, "inhibit").is_some());
        assert_eq!(st.hidden_on_wayland, 0);
        // Wayland of another desktop running: MATE is prepared for the next
        // login, the session kind of the running one says nothing.
        let other = Fake::mate(Some("kde"));
        let st = read_state(&other, &ctx(true), "arch");
        assert!(st.next_login && card(&st, "show-desktop").is_some());
    }

    #[test]
    fn not_mate_or_no_panel_is_said() {
        let io = Fake::mate(Some("mate"));
        let mut c = ctx(false);
        c.look.de = "kde".into();
        let st = read_state(&io, &c, "arch");
        assert!(!st.available && !st.reason.is_empty());
        let mut bare = Fake::mate(Some("mate"));
        bare.tools = vec!["dconf"];
        assert!(!read_state(&bare, &ctx(false), "arch").available);
    }

    #[test]
    fn adding_copies_the_panel_first_and_installs_when_needed() {
        let io = Fake::mate(Some("mate"));
        let mut installs = Vec::new();
        let mut copies = 0;
        let r = act(
            &io,
            &ctx(false),
            "weather",
            "add",
            "arch",
            &mut |n| {
                installs.push(n.clone());
                Ok(())
            },
            &mut || {
                copies += 1;
                Ok(())
            },
        );
        assert!(r.ok, "{}", r.text);
        assert!(installs.is_empty());
        assert_eq!(copies, 1);
        assert!(io
            .ran
            .borrow()
            .iter()
            .any(|l| l.ends_with("'clock', 'rexon-applet-weather']")));

        // Install and add: the package first; it brings the description file.
        let io = Fake::mate(Some("mate"));
        let r = act(
            &io,
            &ctx(false),
            "volume",
            "install",
            "arch",
            &mut |n| {
                assert_eq!(*n, Install::Repo("mate-media".into()));
                io.put(
                    "/usr/share/mate-panel/applets/org.mate.applets.GvcApplet.mate-panel-applet",
                    "[Applet Factory]\nId=GvcAppletFactory\nInProcess=true\n\n[GvcApplet]\nName=Volume Control\n",
                );
                Ok(())
            },
            &mut || Ok(()),
        );
        assert!(r.ok, "{}", r.text);
        assert!(io
            .ran
            .borrow()
            .iter()
            .any(|l| l.contains("rexon-applet-volume/applet-iid 'GvcAppletFactory::GvcApplet'")));

        // The password window closed: nothing is written.
        let io = Fake::mate(Some("mate"));
        let r = act(
            &io,
            &ctx(false),
            "volume",
            "install",
            "arch",
            &mut |_| Err("the password was not entered".into()),
            &mut || Ok(()),
        );
        assert!(!r.ok);
        assert!(!io.ran.borrow().iter().any(|l| l.starts_with("dconf write")));

        // No copy of the panel — no change.
        let io = Fake::mate(Some("mate"));
        let r = act(
            &io,
            &ctx(false),
            "weather",
            "add",
            "arch",
            &mut |_| Ok(()),
            &mut || Err("disk full".into()),
        );
        assert!(!r.ok && r.text.contains("disk full"));
        assert!(!io.ran.borrow().iter().any(|l| l.starts_with("dconf write")));
    }

    #[test]
    fn removing_is_refused_for_the_last_window_list() {
        let io = Fake::mate(Some("mate"));
        let r = act(
            &io,
            &ctx(false),
            "window-list",
            "remove",
            "arch",
            &mut |_| Ok(()),
            &mut || Ok(()),
        );
        assert!(!r.ok);
        assert!(!io.ran.borrow().iter().any(|l| l.starts_with("dconf write")));
        let r = act(
            &io,
            &ctx(false),
            "clock",
            "remove",
            "arch",
            &mut |_| Ok(()),
            &mut || Ok(()),
        );
        assert!(r.ok, "{}", r.text);
        assert!(io
            .ran
            .borrow()
            .iter()
            .any(|l| l == "dconf reset -f /org/mate/panel/objects/clock/"));
    }

    #[test]
    fn questions_only_before_removing_and_aur_builds() {
        let io = Fake::mate(Some("mate"));
        let c = ctx(false);
        assert!(question(&io, &c, "clock", "remove", "arch").is_some());
        assert!(question(&io, &c, "weather", "add", "arch").is_none());
        assert!(question(&io, &c, "volume", "install", "arch").is_none());
        let (_, text) = question(&io, &c, "global-menu", "install", "arch").unwrap();
        assert!(text.contains("vala-panel-appmenu-mate"));
        assert!(question(&io, &c, "global-menu", "install", "debian").is_none());
    }

    #[test]
    fn a_card_without_its_package_icon_takes_a_named_one_not_the_placeholder() {
        // Internet radio and Workrave bring their icons with the package: not
        // installed, the theme's radio and timer stand in (owner's screenshot
        // of 06.12.2026: both showed the shared placeholder).
        let io = Fake::mate(Some("mate"));
        io.put(
            "/usr/share/icons/hicolor/48x48/apps/multimedia-player.png",
            "",
        );
        io.put(
            "/usr/share/icons/hicolor/48x48/apps/appointment-soon.png",
            "",
        );
        let st = read_state(&io, &ctx(false), "arch");
        let radio = card(&st, "streamer").unwrap();
        assert_eq!(radio.action, "install");
        assert_eq!(
            radio.icon,
            "/usr/share/icons/hicolor/48x48/apps/multimedia-player.png"
        );
        let workrave = card(&st, "workrave").unwrap();
        assert_eq!(
            workrave.icon,
            "/usr/share/icons/hicolor/48x48/apps/appointment-soon.png"
        );
        // Their own icon still comes first once it is there.
        io.put("/usr/share/icons/hicolor/48x48/apps/workrave.png", "");
        let st = read_state(&io, &ctx(false), "arch");
        assert_eq!(
            card(&st, "workrave").unwrap().icon,
            "/usr/share/icons/hicolor/48x48/apps/workrave.png"
        );
    }

    #[test]
    fn the_program_menu_keeps_an_icon_of_its_own() {
        // mate-indicator-applet names the same "i" for "Indicators" and
        // "Program menu (indicators)": the menu card puts its own names first.
        let menu = find("indicator-appmenu").unwrap();
        let info = AppletInfo {
            iid: String::new(),
            name: String::new(),
            name_translated: false,
            description: String::new(),
            icon: "mate-indicator-applet".to_string(),
            x11: true,
            wayland: true,
        };
        let names = icon_names(menu, Some(&info));
        assert_eq!(names.first().map(String::as_str), Some("application-menu"));
        assert_eq!(
            names.last().map(String::as_str),
            Some("mate-indicator-applet")
        );
        assert!(!names.iter().any(|n| n == find("global-menu").unwrap().icon));
        // Any other card: the package's icon first, then ours.
        let weather = find("weather").unwrap();
        let info = AppletInfo {
            iid: String::new(),
            name: String::new(),
            name_translated: false,
            description: String::new(),
            icon: "mate-weather".to_string(),
            x11: true,
            wayland: true,
        };
        assert_eq!(
            icon_names(weather, Some(&info)),
            ["mate-weather", "weather-storm"]
        );
        assert_eq!(icon_names(weather, None), ["weather-storm"]);
    }

    #[test]
    fn icons_are_found_in_the_theme_then_hicolor() {
        let io = Fake::default();
        io.put(
            "/usr/share/icons/Menta/index.theme",
            "[Icon Theme]\nInherits=mate,hicolor\n",
        );
        io.put("/usr/share/icons/Menta/48x48/apps/weather-storm.png", "");
        io.put(
            "/usr/share/icons/mate/scalable/apps/mate-panel-clock.svg",
            "",
        );
        io.put("/usr/share/icons/mate/16x16/apps/mate-panel-clock.png", "");
        io.put(
            "/usr/share/icons/hicolor/48x48/apps/mate-panel-clock.png",
            "",
        );
        io.put("/usr/share/icons/hicolor/48x48/apps/workrave.png", "");
        io.put("/usr/share/pixmaps/applet_streamer.png", "");
        let wanted: BTreeSet<String> = [
            "weather-storm",
            "mate-panel-clock",
            "workrave",
            "applet_streamer",
            "nothing",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let found = icon_files(&io, &["/usr/share/icons".to_string()], "Menta", &wanted);
        assert_eq!(
            found["weather-storm"],
            "/usr/share/icons/Menta/48x48/apps/weather-storm.png"
        );
        // The inherited theme before hicolor; the preferred size first.
        assert_eq!(
            found["mate-panel-clock"],
            "/usr/share/icons/mate/scalable/apps/mate-panel-clock.svg"
        );
        assert_eq!(
            found["workrave"],
            "/usr/share/icons/hicolor/48x48/apps/workrave.png"
        );
        assert_eq!(
            found["applet_streamer"],
            "/usr/share/pixmaps/applet_streamer.png"
        );
        assert!(!found.contains_key("nothing"));
    }
}
