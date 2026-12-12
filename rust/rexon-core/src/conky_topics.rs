//! What a part of a Conky widget shows: a label by meaning, not by file name.
//!
//! A widget of several settings files (Future Blue: `conkyrc1` … `conkyrc4` and
//! `conkyexaile`) used to list its parts by file names, which say nothing.
//! Here each part is read for what it shows: the conky variables of its text
//! (`${time}`, `${cpu}`, `${fs_used}`, `${wireless_essid}` …), the commands it
//! runs (`${exec … exaile}`, `skyrim_weather.sh`) and the Lua scripts it loads
//! (`lua_load`: the variables those scripts ask conky for and their settings
//! tables, `name = 'cpu'`). Nothing is run: files are only read.
//!
//! The label names at most three topics, the biggest first ("Time and system",
//! "Disks and Wi-Fi", "Player Exaile"); a part that shows a bit of everything
//! (its three biggest topics make less than three quarters of it) is a
//! "System overview". A part with nothing recognizable gets no label here
//! (the caller falls back to "Part N (file)").
//!
//! The Lua and `${…}` readers are the ones the settings overlay uses
//! ([`crate::conky_overlay`]): one reader of conky files in the core.

use crate::animations::LookIo;
use crate::conky_overlay::{is_net_var, tokenize, var_heads, Tok, TIME_VARS};
use crate::i18n::{fill, trc};

/// A Lua script larger than this is not read (an image packed into Lua, a
/// generated file): it would cost time on every card opening.
const MAX_LUA_BYTES: usize = 512 * 1024;

/// At most this many Lua scripts per part.
const MAX_LUA_FILES: usize = 8;

/// A part of more than three topics is named by its three biggest ones only
/// when they make at least this share (in quarters) of all it shows;
/// otherwise it is a "System overview".
const TOP_THREE_QUARTERS: u32 = 3;

/// What a part shows. The order is the tie-break order of the label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Topic {
    Time,
    System,
    Cpu,
    Memory,
    Disks,
    Network,
    WiFi,
    Battery,
    Sensors,
    Gpu,
    Weather,
    /// A music player; the name, if known (`Exaile`).
    Player(Option<&'static str>),
    Volume,
    Mail,
    Updates,
    News,
}

impl Topic {
    /// The topic's name at the start of a label ("Time").
    pub fn first(self) -> String {
        match self {
            Topic::Time => trc("conky part label", "Time"),
            Topic::System => trc("conky part label", "System"),
            Topic::Cpu => trc("conky part label", "Processor"),
            Topic::Memory => trc("conky part label", "Memory"),
            Topic::Disks => trc("conky part label", "Disks"),
            Topic::Network => trc("conky part label", "Network"),
            Topic::WiFi => trc("conky part label", "Wi-Fi"),
            Topic::Battery => trc("conky part label", "Battery"),
            Topic::Sensors => trc("conky part label", "Sensors"),
            Topic::Gpu => trc("conky part label", "Graphics card"),
            Topic::Weather => trc("conky part label", "Weather"),
            Topic::Player(Some(name)) => {
                // TRANSLATORS: %1 is a music player program ("Exaile").
                fill(&trc("conky part label", "Player %1"), &[&name])
            }
            Topic::Player(None) => trc("conky part label", "Music"),
            Topic::Volume => trc("conky part label", "Volume"),
            Topic::Mail => trc("conky part label", "Mail"),
            Topic::Updates => trc("conky part label", "Updates"),
            Topic::News => trc("conky part label", "News"),
        }
    }

    /// The topic's name further in a label ("Time and *system*"): languages
    /// that write it in lower case there say so in this form.
    pub fn later(self) -> String {
        match self {
            Topic::Time => trc("conky part label, not first", "time"),
            Topic::System => trc("conky part label, not first", "system"),
            Topic::Cpu => trc("conky part label, not first", "processor"),
            Topic::Memory => trc("conky part label, not first", "memory"),
            Topic::Disks => trc("conky part label, not first", "disks"),
            Topic::Network => trc("conky part label, not first", "network"),
            Topic::WiFi => trc("conky part label, not first", "Wi-Fi"),
            Topic::Battery => trc("conky part label, not first", "battery"),
            Topic::Sensors => trc("conky part label, not first", "sensors"),
            Topic::Gpu => trc("conky part label, not first", "graphics card"),
            Topic::Weather => trc("conky part label, not first", "weather"),
            Topic::Player(Some(name)) => {
                // TRANSLATORS: %1 is a music player program ("Exaile").
                fill(&trc("conky part label, not first", "player %1"), &[&name])
            }
            Topic::Player(None) => trc("conky part label, not first", "music"),
            Topic::Volume => trc("conky part label, not first", "volume"),
            Topic::Mail => trc("conky part label, not first", "mail"),
            Topic::Updates => trc("conky part label, not first", "updates"),
            Topic::News => trc("conky part label, not first", "news"),
        }
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  Conky variables → topics
// ════════════════════════════════════════════════════════════════════════════

const SYSTEM_VARS: &[&str] = &[
    "kernel",
    "uptime",
    "uptime_short",
    "nodename",
    "nodename_short",
    "sysname",
    "machine",
    "processes",
    "running_processes",
    "threads",
    "running_threads",
    "loadavg",
    "loadgraph",
    "distribution",
    "conky_version",
    "user_names",
    "user_number",
    "user_terms",
    "user_times",
    "top",
];

const CPU_VARS: &[&str] = &["cpu", "cpubar", "cpugraph", "cpugauge", "freq", "freq_g"];

const MEMORY_VARS: &[&str] = &[
    "mem",
    "memmax",
    "memperc",
    "memfree",
    "memeasyfree",
    "membar",
    "memgauge",
    "memgraph",
    "memwithbuffers",
    "memwithbuffersbar",
    "memwithbuffersgraph",
    "memdirty",
    "buffers",
    "cached",
    "shmem",
    "swap",
    "swapmax",
    "swapperc",
    "swapfree",
    "swapbar",
    "top_mem",
];

const DISK_VARS: &[&str] = &[
    "diskio",
    "diskio_read",
    "diskio_write",
    "diskiograph",
    "diskiograph_read",
    "diskiograph_write",
    "top_io",
    "ioscheduler",
    "disk_protect",
];

const NET_EXTRA_VARS: &[&str] = &[
    "gw_iface",
    "gw_ip",
    "if_gw",
    "nameserver",
    "tcp_portmon",
    "curl",
];

const BATTERY_VARS: &[&str] = &[
    "battery",
    "battery_short",
    "battery_bar",
    "battery_percent",
    "battery_time",
    "battery_status",
    "acpiacadapter",
];

const SENSOR_VARS: &[&str] = &[
    "acpitemp",
    "acpifan",
    "hwmon",
    "platform",
    "i2c",
    "hddtemp",
    "ibm_temps",
    "ibm_fan",
    "sony_fanspeed",
];

const GPU_VARS: &[&str] = &["nvidia", "nvidiabar", "nvidiagauge", "nvidiagraph"];

const VOLUME_VARS: &[&str] = &[
    "mixer",
    "mixerl",
    "mixerr",
    "mixerbar",
    "mixerlbar",
    "mixerrbar",
    "pa_sink_volume",
    "pa_sink_volumebar",
    "pa_sink_muted",
];

const MAIL_VARS: &[&str] = &[
    "imap_unseen",
    "imap_messages",
    "pop3_unseen",
    "pop3_used",
    "new_mails",
    "mails",
    "unseen_mails",
    "flagged_mails",
    "mboxscan",
];

/// Variables that run a command: the command says what they show.
const EXEC_VARS: &[&str] = &[
    "exec",
    "execi",
    "execp",
    "execpi",
    "execbar",
    "execibar",
    "execgraph",
    "execigraph",
    "execgauge",
    "execigauge",
    "texeci",
    "texecpi",
    "if_running",
];

/// Command variables whose first argument is an interval (`${execi 10 cmd}`).
const INTERVAL_VARS: &[&str] = &[
    "execi",
    "execpi",
    "execibar",
    "execigauge",
    "execigraph",
    "texeci",
    "texecpi",
];

/// Music players by the start of their variables (`${mpd_title}`).
const PLAYER_VAR_PREFIXES: &[(&str, &str)] = &[
    ("mpd_", "MPD"),
    ("moc_", "MOC"),
    ("cmus_", "cmus"),
    ("audacious_", "Audacious"),
    ("xmms2_", "XMMS2"),
    ("bmpx_", "BMPx"),
];

/// The topic of a conky variable; `None` — formatting (`${color}`,
/// `${voffset}`), a picture, or something unknown.
pub fn var_topic(name: &str) -> Option<Topic> {
    let name = name.to_ascii_lowercase();
    let n = name.as_str();
    if TIME_VARS.contains(&n) {
        return Some(Topic::Time);
    }
    if n.starts_with("wireless_") {
        return Some(Topic::WiFi);
    }
    if is_net_var(n) || NET_EXTRA_VARS.contains(&n) {
        return Some(Topic::Network);
    }
    if n.starts_with("fs_") || DISK_VARS.contains(&n) {
        return Some(Topic::Disks);
    }
    if n.starts_with("apm_") || n.starts_with("smapi_bat") || BATTERY_VARS.contains(&n) {
        return Some(Topic::Battery);
    }
    if n.starts_with("i8k_") || SENSOR_VARS.contains(&n) {
        return Some(Topic::Sensors);
    }
    if let Some((_, player)) = PLAYER_VAR_PREFIXES.iter().find(|(p, _)| n.starts_with(p)) {
        return Some(Topic::Player(Some(player)));
    }
    let tables: &[(&[&str], Topic)] = &[
        (SYSTEM_VARS, Topic::System),
        (CPU_VARS, Topic::Cpu),
        (MEMORY_VARS, Topic::Memory),
        (GPU_VARS, Topic::Gpu),
        (VOLUME_VARS, Topic::Volume),
        (MAIL_VARS, Topic::Mail),
    ];
    if let Some((_, t)) = tables.iter().find(|(vars, _)| vars.contains(&n)) {
        return Some(*t);
    }
    match n {
        "rss" => Some(Topic::News),
        "weather" | "weather_forecast" => Some(Topic::Weather),
        _ => None,
    }
}

// ════════════════════════════════════════════════════════════════════════════
//  Commands → topics
// ════════════════════════════════════════════════════════════════════════════

/// Music players by a word in the command (`conkyExaile.py`, `playerctl`).
const PLAYERS: &[(&str, &str)] = &[
    ("exaile", "Exaile"),
    ("rhythmbox", "Rhythmbox"),
    ("spotify", "Spotify"),
    ("clementine", "Clementine"),
    ("strawberry", "Strawberry"),
    ("banshee", "Banshee"),
    ("audacious", "Audacious"),
    ("amarok", "Amarok"),
    ("deadbeef", "DeaDBeeF"),
    ("lollypop", "Lollypop"),
    ("quodlibet", "Quod Libet"),
    ("cantata", "Cantata"),
    ("elisa", "Elisa"),
    ("cmus", "cmus"),
    ("mpc", "MPD"),
    ("vlc", "VLC"),
];

/// Words of a command for other topics. A word is matched whole (`net` in
/// `skyrim_net.sh`, not in `internet`), or as a part of a longer word for the
/// long ones (`weather` in `getweather.sh`).
const COMMAND_WORDS: &[(&str, Topic)] = &[
    ("weather", Topic::Weather),
    ("wttr", Topic::Weather),
    ("forecast", Topic::Weather),
    ("openweathermap", Topic::Weather),
    ("accuweather", Topic::Weather),
    ("metar", Topic::Weather),
    ("nvidia", Topic::Gpu),
    ("radeontop", Topic::Gpu),
    ("gpu", Topic::Gpu),
    ("amdgpu", Topic::Gpu),
    ("sensors", Topic::Sensors),
    ("temp", Topic::Sensors),
    ("fan", Topic::Sensors),
    ("battery", Topic::Battery),
    ("upower", Topic::Battery),
    ("acpi", Topic::Battery),
    ("net", Topic::Network),
    ("ping", Topic::Network),
    ("ip", Topic::Network),
    ("iwgetid", Topic::WiFi),
    ("wifi", Topic::WiFi),
    ("nmcli", Topic::WiFi),
    ("df", Topic::Disks),
    ("disk", Topic::Disks),
    ("smartctl", Topic::Disks),
    ("date", Topic::Time),
    ("cal", Topic::Time),
    ("calendar", Topic::Time),
    ("clock", Topic::Time),
    ("amixer", Topic::Volume),
    ("pactl", Topic::Volume),
    ("pamixer", Topic::Volume),
    ("volume", Topic::Volume),
    ("mail", Topic::Mail),
    ("gmail", Topic::Mail),
    ("checkupdates", Topic::Updates),
    ("updates", Topic::Updates),
    ("rss", Topic::News),
    ("news", Topic::News),
    ("uptime", Topic::System),
    ("uname", Topic::System),
    ("free", Topic::Memory),
];

/// The music player a command line is about, by a word in it: its own
/// program name (`exaile` for `conkyExaile.py`, `rhythmbox` for
/// `rhythmbox-client`), which is also the player's program.
pub fn command_player(command: &str) -> Option<&'static str> {
    let lower = command.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    PLAYERS
        .iter()
        .find(|(key, _)| {
            words
                .iter()
                .any(|w| *w == *key || (key.len() >= 5 && w.contains(key)))
        })
        .map(|(key, _)| *key)
}

/// Topics of a command line (`python ~/…/conkyExaile.py --datatype=TI`).
pub fn command_topics(command: &str) -> Vec<Topic> {
    let lower = command.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut out = Vec::new();
    if let Some(name) = command_player(command)
        .and_then(|key| PLAYERS.iter().find(|(k, _)| *k == key))
        .map(|(_, name)| *name)
    {
        out.push(Topic::Player(Some(name)));
    } else if words.iter().any(|w| *w == "playerctl" || *w == "mpris") {
        out.push(Topic::Player(None));
    }
    for (key, topic) in COMMAND_WORDS {
        let hit = words
            .iter()
            .any(|w| w == key || (key.len() >= 6 && w.contains(key)));
        if hit && !out.contains(topic) {
            out.push(*topic);
        }
    }
    out
}

// ════════════════════════════════════════════════════════════════════════════
//  Reading a part
// ════════════════════════════════════════════════════════════════════════════

/// The `$name` variables written without braces (`$mem`, `$nodename`).
fn bare_vars(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'$' {
            if b.get(i + 1) == Some(&b'$') {
                i += 2;
                continue;
            }
            let start = i + 1;
            let mut j = start;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            if j > start && b[start].is_ascii_alphabetic() {
                out.push(text[start..j].to_string());
            }
            i = j.max(i + 1);
            continue;
        }
        i += 1;
    }
    out
}

/// What a part was read to show and run.
#[derive(Debug, Default)]
struct Reading {
    scores: Vec<(Topic, u32)>,
    /// The commands of its `exec` variables and Lua calls, as written,
    /// without the interval (`python ~/…/conkyExaile.py --datatype=TI`).
    commands: Vec<String>,
    /// The programs of its `${if_running …}` checks.
    running: Vec<String>,
}

impl Reading {
    fn topic(&mut self, t: Topic) {
        add(&mut self.scores, t);
    }

    /// A command variable `name` with its arguments `args`.
    fn exec(&mut self, name: &str, args: &str) {
        for t in command_topics(args) {
            self.topic(t);
        }
        let args = args.trim();
        if name == "if_running" {
            if let Some(prog) = args.split_whitespace().next() {
                if !self.running.iter().any(|r| r == prog) {
                    self.running.push(prog.to_string());
                }
            }
            return;
        }
        let command = if INTERVAL_VARS.contains(&name) {
            args.split_once(char::is_whitespace)
                .map_or("", |(_, rest)| rest)
                .trim()
        } else {
            args
        };
        self.command(command);
    }

    /// A command line run by a Lua call.
    fn command(&mut self, command: &str) {
        if !command.is_empty() && !self.commands.iter().any(|c| c == command) {
            self.commands.push(command.to_string());
        }
    }
}

/// What one piece of text (a conky text, a Lua string) shows: its variables
/// with and without braces, the commands of its `exec` variables and the
/// scripts it names.
fn count_text(text: &str, r: &mut Reading) {
    for (name, args) in var_heads(text) {
        if EXEC_VARS.contains(&name.as_str()) {
            r.exec(&name, &args);
        } else if let Some(t) = var_topic(&name) {
            r.topic(t);
        }
    }
    for name in bare_vars(text) {
        if let Some(t) = var_topic(&name) {
            r.topic(t);
        }
    }
    // A script named in the text: `…/scripts/skyrim_weather.sh}` — the end of
    // a Lua expression built from several strings. Only a topic: the script is
    // a file of the widget, not a program to have.
    for word in text.split(|c: char| c.is_whitespace() || matches!(c, '}' | '"' | '\'')) {
        let w = word.to_ascii_lowercase();
        if [".sh", ".py", ".pl", ".rb"].iter().any(|e| w.ends_with(e)) && !text.contains("${") {
            for t in command_topics(word) {
                r.topic(t);
            }
        }
    }
}

fn add(scores: &mut Vec<(Topic, u32)>, t: Topic) {
    match scores.iter_mut().find(|(x, _)| *x == t) {
        Some((_, n)) => *n += 1,
        None => scores.push((t, 1)),
    }
}

/// What the Lua source `text` shows: the conky expressions in its strings
/// (`conky_parse('${cpu cpu0}')`), the variables its settings tables name
/// (`name = 'fs_used_perc'`) and the commands it runs (`io.popen(…)`).
/// Comments are skipped (the ring scripts explain `name="cpu"` in theirs).
fn count_lua(text: &str, r: &mut Reading) {
    let toks = tokenize(text);
    for (i, tok) in toks.iter().enumerate() {
        let Tok::Str(s) = tok else { continue };
        let field = match (
            i.checked_sub(2).map(|k| &toks[k]),
            toks.get(i.wrapping_sub(1)),
        ) {
            (Some(Tok::Name(f)), Some(Tok::Sym(eq))) if eq == "=" && i >= 2 => Some(f.as_str()),
            _ => None,
        };
        let called = match (
            i.checked_sub(2).map(|k| &toks[k]),
            toks.get(i.wrapping_sub(1)),
        ) {
            (Some(Tok::Name(f)), Some(Tok::Sym(open))) if open == "(" && i >= 2 => Some(f.as_str()),
            _ => None,
        };
        if field == Some("name") {
            // A ring/bar settings table: `name` is a conky variable, or `exec …`.
            let s = s.trim();
            let (head, args) = s.split_once(char::is_whitespace).unwrap_or((s, ""));
            if EXEC_VARS.contains(&head) {
                r.exec(head, args);
            } else if let Some(t) = var_topic(head) {
                r.topic(t);
            }
            continue;
        }
        if matches!(called, Some("popen" | "execute")) {
            for t in command_topics(s) {
                r.topic(t);
            }
            r.command(s.trim());
            continue;
        }
        count_text(s, r);
    }
}

/// The text of a conky settings file in the 1.10 form (a 1.9 file is
/// converted in memory, as the overlay does).
fn as_110(text: &str) -> String {
    match crate::conky_overlay::syntax(text) {
        crate::conky_overlay::Syntax::V19 => crate::conky_overlay::convert_19(text),
        crate::conky_overlay::Syntax::V110 => text.to_string(),
    }
}

/// The Lua scripts a settings file names (`lua_load`): every string of the
/// file that ends in `.lua`, as written (`~/.Conky/future_blue/scripts/rings.lua`,
/// `/lua/skyrim_anim.lua`). A 1.9 `lua_load` line may name several.
pub fn lua_names(conf_text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tok in tokenize(&as_110(conf_text)) {
        let Tok::Str(s) = tok else { continue };
        for word in s.split_whitespace() {
            if word.to_ascii_lowercase().ends_with(".lua") && !out.iter().any(|o| o == word) {
                out.push(word.to_string());
            }
        }
    }
    out
}

/// Where the script `name` from a settings file lies. Authors write the path
/// of their own machine (`~/.Conky/future_blue/scripts/rings.lua`, a folder
/// the widget no longer lives in), so first the widget's own folders are
/// tried with the ending of that path (`scripts/rings.lua`, then `rings.lua`)
/// — from the file's folder up to the widget folder `base`; then the path as
/// written (`~` is `home`).
pub fn lua_candidates(name: &str, conf: &str, base: &str, home: &str) -> Vec<String> {
    let comps: Vec<&str> = name
        .split('/')
        .filter(|c| !c.is_empty() && *c != "." && *c != "~")
        .collect();
    let mut dirs: Vec<String> = Vec::new();
    let mut dir = conf.rsplit_once('/').map_or("", |(d, _)| d).to_string();
    loop {
        dirs.push(dir.clone());
        if dir == base || !dir.starts_with(&format!("{base}/")) {
            break;
        }
        match dir.rsplit_once('/') {
            Some((up, _)) => dir = up.to_string(),
            None => break,
        }
    }
    let mut out: Vec<String> = Vec::new();
    for k in (1..=comps.len()).rev() {
        let tail = comps[comps.len() - k..].join("/");
        if tail.split('/').any(|c| c == "..") {
            continue;
        }
        for d in &dirs {
            let p = format!("{d}/{tail}");
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    let written = if let Some(rest) = name.strip_prefix("~/") {
        Some(format!("{home}/{rest}"))
    } else {
        name.starts_with('/').then(|| name.to_string())
    };
    if let Some(p) = written {
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

/// Topics of a part with its Lua scripts already read, by weight: the number
/// of places that show the topic. Heaviest first; a tie keeps [`Topic`] order.
pub fn topics(conf_text: &str, lua_texts: &[String]) -> Vec<(Topic, u32)> {
    let mut scores = read(conf_text, lua_texts).scores;
    scores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    scores
}

/// One reading of a part and its Lua scripts.
fn read(conf_text: &str, lua_texts: &[String]) -> Reading {
    let mut r = Reading::default();
    let text = as_110(conf_text);
    // The whole file, not only `conky.text`: the text may be glued from
    // several strings, and settings hold no conky variables.
    for tok in tokenize(&text) {
        if let Tok::Str(s) = tok {
            count_text(&s, &mut r);
        }
    }
    for lua in lua_texts {
        count_lua(lua, &mut r);
    }
    r
}

/// What a part runs: the command lines of its `exec` variables and Lua calls
/// (without the interval), and the programs its `${if_running …}` checks look
/// for — read the same way as its label ([`topics`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartCommands {
    pub commands: Vec<String>,
    pub running: Vec<String>,
}

pub fn commands(conf_text: &str, lua_texts: &[String]) -> PartCommands {
    let r = read(conf_text, lua_texts);
    PartCommands {
        commands: r.commands,
        running: r.running,
    }
}

/// The label for topics by weight ([`topics`]); `None` — nothing recognizable.
pub fn label(topics: &[(Topic, u32)]) -> Option<String> {
    match topics {
        [] => None,
        [(a, _)] => Some(a.first()),
        [(a, _), (b, _)] => Some(fill(
            // TRANSLATORS: a label of a Conky widget part from two topics:
            // "Disks and Wi-Fi". %1 is a topic in its first form, %2 in the "not first" one.
            &trc("conky part label", "%1 and %2"),
            &[&a.first(), &b.later()],
        )),
        t if t.len() > 3 && {
            let all: u32 = t.iter().map(|(_, n)| n).sum();
            let top: u32 = t.iter().take(3).map(|(_, n)| n).sum();
            top * 4 < all * TOP_THREE_QUARTERS
        } =>
        {
            Some(trc("conky part label", "System overview"))
        }
        [(a, _), (b, _), (c, _), ..] => Some(fill(
            // TRANSLATORS: a label of a Conky widget part from three topics:
            // "Memory, network and processor".
            &trc("conky part label", "%1, %2 and %3"),
            &[&a.first(), &b.later(), &c.later()],
        )),
    }
}

/// The label of the part `conf` of a widget lying in `base`, by reading it and
/// its Lua scripts; `None` — nothing recognizable.
pub fn part_label(io: &dyn LookIo, conf: &str, base: &str, home: &str) -> Option<String> {
    let (text, luas) = part_texts(io, conf, base, home)?;
    label(&topics(&text, &luas))
}

/// What the part `conf` of a widget lying in `base` runs ([`commands`]);
/// empty — an unreadable file.
pub fn part_commands(io: &dyn LookIo, conf: &str, base: &str, home: &str) -> PartCommands {
    part_texts(io, conf, base, home)
        .map(|(text, luas)| commands(&text, &luas))
        .unwrap_or_default()
}

/// The text of the part `conf` and of the Lua scripts it loads.
fn part_texts(
    io: &dyn LookIo,
    conf: &str,
    base: &str,
    home: &str,
) -> Option<(String, Vec<String>)> {
    let text = io.read(conf)?;
    let mut luas: Vec<String> = Vec::new();
    for name in lua_names(&text).into_iter().take(MAX_LUA_FILES) {
        if let Some(lua) = lua_candidates(&name, conf, base, home)
            .iter()
            .find_map(|p| io.read(p))
            .filter(|t| t.len() <= MAX_LUA_BYTES)
        {
            luas.push(lua);
        }
    }
    Some((text, luas))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A command's words: whole for the short ones (`net` in `skyrim_net.sh`
    /// but not in `internet`), inside a word for the long ones and players
    /// (`conkyExaile.py`).
    #[test]
    fn commands_by_their_words() {
        assert_eq!(
            command_topics("python ~/.Conky/future_blue/scripts/conkyExaile.py --datatype=TI"),
            vec![Topic::Player(Some("Exaile"))]
        );
        assert_eq!(
            command_topics("bash ~/w/scripts/skyrim_net.sh"),
            vec![Topic::Network]
        );
        assert_eq!(command_topics("curl -s internet.example"), vec![]);
        assert_eq!(
            command_topics("~/w/scripts/getweather.sh"),
            vec![Topic::Weather]
        );
        assert_eq!(
            command_topics("bash skyrim_gpu_temp.sh"),
            vec![Topic::Gpu, Topic::Sensors]
        );
        assert_eq!(
            command_topics("playerctl metadata title"),
            vec![Topic::Player(None)]
        );
    }

    /// Variables with and without braces; formatting and pictures say nothing.
    #[test]
    fn text_variables() {
        let text =
            "TEXT\n${color}$nodename ${voffset 4}${time %H:%M}\n$mem/$memmax ${image a.png}\n";
        assert_eq!(
            topics(text, &[]),
            vec![(Topic::Memory, 2), (Topic::Time, 1), (Topic::System, 1)]
        );
        // `$$` is a dollar sign, not a variable.
        assert_eq!(topics("conky.text = [[$$mem]]", &[]), vec![]);
        // `${exec …}`: the command decides; `${if_running exaile}` too.
        assert_eq!(
            topics(
                "TEXT\n${if_running exaile}${exec exaile --get-title}$endif\n",
                &[]
            ),
            vec![(Topic::Player(Some("Exaile")), 2)]
        );
    }

    /// The commands a part runs: without the interval, from the text and from
    /// Lua settings tables and `io.popen`; `${if_running …}` apart.
    #[test]
    fn commands_of_a_part() {
        let text = "TEXT\n${if_running exaile}${exec python ~/s/conkyExaile.py --datatype=TI}\n\
                    ${execi 30 cava -p x}${texecpi 5 playerctl status}$endif\n";
        let lua =
            "settings = {{ name = 'execi 10 sensors -j' }}\nlocal p = io.popen('nvidia-smi -q')\n";
        assert_eq!(
            commands(text, &[lua.to_string()]),
            PartCommands {
                commands: vec![
                    "python ~/s/conkyExaile.py --datatype=TI".to_string(),
                    "cava -p x".to_string(),
                    "playerctl status".to_string(),
                    "sensors -j".to_string(),
                    "nvidia-smi -q".to_string(),
                ],
                running: vec!["exaile".to_string()],
            }
        );
        assert_eq!(command_player("python ~/s/conkyExaile.py"), Some("exaile"));
        assert_eq!(
            command_player("rhythmbox-client --print-playing"),
            Some("rhythmbox")
        );
        assert_eq!(command_player("df -h"), None);
    }

    /// One, two and three topics; four that the biggest three cover; many
    /// small ones — an overview.
    #[test]
    fn labels() {
        assert_eq!(label(&[]), None);
        assert_eq!(label(&[(Topic::Disks, 3)]).as_deref(), Some("Disks"));
        assert_eq!(
            label(&[(Topic::Disks, 5), (Topic::WiFi, 2)]).as_deref(),
            Some("Disks and Wi-Fi")
        );
        assert_eq!(
            label(&[(Topic::Memory, 4), (Topic::Network, 4), (Topic::Cpu, 2)]).as_deref(),
            Some("Memory, network and processor")
        );
        let four = [
            (Topic::System, 3),
            (Topic::Battery, 3),
            (Topic::Sensors, 3),
            (Topic::WiFi, 2),
        ];
        assert_eq!(label(&four).as_deref(), Some("System, battery and sensors"));
        let spread = [
            (Topic::System, 3),
            (Topic::Time, 2),
            (Topic::Weather, 2),
            (Topic::Cpu, 1),
            (Topic::Memory, 1),
            (Topic::Disks, 1),
            (Topic::Gpu, 1),
        ];
        assert_eq!(label(&spread).as_deref(), Some("System overview"));
    }

    /// Lua scripts named in a settings file, 1.9 and 1.10, with paths of the
    /// author's machine and expressions.
    #[test]
    fn lua_scripts_named_in_a_file() {
        let v19 = "lua_load ~/.Conky/fb/scripts/rings.lua ~/.Conky/fb/scripts/bars.lua\nlua_draw_hook_pre main_rings\nTEXT\n${time}\n";
        assert_eq!(
            lua_names(v19),
            vec![
                "~/.Conky/fb/scripts/rings.lua".to_string(),
                "~/.Conky/fb/scripts/bars.lua".to_string()
            ]
        );
        let v110 = "conky.config = { lua_load = THEME_DIR .. '/lua/anim.lua' -- 'old.lua'\n}\nconky.text = [[]]";
        assert_eq!(lua_names(v110), vec!["/lua/anim.lua".to_string()]);
    }

    /// The widget's own folders first, from the file's folder up to the
    /// widget; the path as written last.
    #[test]
    fn lua_script_places() {
        assert_eq!(
            lua_candidates(
                "~/.Conky/fb/scripts/rings.lua",
                "/h/.config/conky/fb/config/conkyrc2",
                "/h/.config/conky/fb",
                "/h"
            ),
            vec![
                "/h/.config/conky/fb/config/.Conky/fb/scripts/rings.lua",
                "/h/.config/conky/fb/.Conky/fb/scripts/rings.lua",
                "/h/.config/conky/fb/config/fb/scripts/rings.lua",
                "/h/.config/conky/fb/fb/scripts/rings.lua",
                "/h/.config/conky/fb/config/scripts/rings.lua",
                "/h/.config/conky/fb/scripts/rings.lua",
                "/h/.config/conky/fb/config/rings.lua",
                "/h/.config/conky/fb/rings.lua",
                "/h/.Conky/fb/scripts/rings.lua",
            ]
        );
        // `..` never leads out of the widget.
        assert!(lua_candidates("../../x/a.lua", "/w/c.conf", "/w", "/h")
            .iter()
            .all(|p| !p.contains("..")));
    }
}
