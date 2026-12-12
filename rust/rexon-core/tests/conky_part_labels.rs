//! Parts of a Conky widget are named by what they show
//! ([`rexon_core::conky_topics`], [`rexon_core::conky_procs::parts`]), on
//! shortened real widgets from the KDE Store (`tests/data/conky_parts`, sources
//! and licenses in `SOURCES.txt`). Files are only read; conky is never run.

use rexon_core::animations::LookIo;
use rexon_core::conky_procs;
use rexon_core::conky_topics::{self, Topic};
use rexon_core::de_apply::Ctx;

/// The widgets' folder of the fake home `/h`.
const ROOT: &str = "/h/.config/conky";

/// A fake machine whose `~/.config/conky` is the fixture folder; nothing else
/// exists (no processes, no other files).
struct Fixtures;

impl Fixtures {
    fn real(path: &str) -> Option<String> {
        let rest = path.strip_prefix(ROOT)?;
        Some(format!(
            "{}/tests/data/conky_parts{rest}",
            env!("CARGO_MANIFEST_DIR")
        ))
    }
}

impl LookIo for Fixtures {
    fn run(&self, _: &[String]) -> (bool, String) {
        (false, String::new())
    }
    fn have(&self, _: &str) -> bool {
        false
    }
    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(Self::real(path)?).ok()
    }
    fn write(&self, _: &str, _: &str) -> bool {
        false
    }
    fn list_dir(&self, path: &str) -> Vec<String> {
        let Some(real) = Self::real(path) else {
            return Vec::new();
        };
        let mut names: Vec<String> = std::fs::read_dir(real)
            .map(|d| {
                d.filter_map(|e| e.ok()?.file_name().into_string().ok())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        names
    }
}

fn ctx() -> Ctx {
    Ctx {
        home: "/h".into(),
        xdg_config_home: None,
        wayland: false,
        de: String::new(),
    }
}

fn titles(name: &str) -> Vec<(String, String)> {
    conky_procs::parts(&Fixtures, &ctx(), name)
        .into_iter()
        .map(|p| (p.label, p.title))
        .collect()
}

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

/// Future Blue: five parts, all named by their contents — the text's
/// variables and the ring scripts' settings tables, found under `scripts/`
/// although the files name `~/.Conky/future_blue/scripts/…`. The file stays
/// in `label` (the tooltip).
#[test]
fn future_blue_parts_are_named_by_what_they_show() {
    assert_eq!(
        titles("future_blue"),
        pairs(&[
            ("config/conkyrc1", "Time and system"),
            ("config/conkyrc2", "Memory, network and processor"),
            ("config/conkyrc3", "Disks and Wi-Fi"),
            ("config/conkyrc4", "System, battery and sensors"),
            ("config/conkyexaile", "Player Exaile and volume"),
        ])
    );
}

/// Dovahkiin: everything is drawn by a Lua script that shows a bit of
/// everything — a "System overview"; two variants of one widget read the
/// same, so each gets its folder added.
#[test]
fn dovahkiin_variants_are_overviews_told_apart_by_folder() {
    assert_eq!(
        titles("dovahkiin"),
        pairs(&[
            ("Skyrim-Conky/conky.conf", "System overview (Skyrim Conky)"),
            (
                "Skyrim-conky-vanilla/conky.conf",
                "System overview (Skyrim conky vanilla)"
            ),
        ])
    );
}

/// Batman: the script is loaded by an expression (`THEME_DIR ..
/// '/batcomputer.lua'`), and its `conky_parse` calls and `io.popen` count.
#[test]
fn batman_reads_its_lua_script() {
    let conf = format!("{ROOT}/batman/conky.conf");
    let base = format!("{ROOT}/batman");
    assert_eq!(
        conky_topics::part_label(&Fixtures, &conf, &base, "/h").as_deref(),
        Some("System, memory and disks")
    );
    let text = Fixtures.read(&conf).unwrap();
    let lua = Fixtures.read(&format!("{base}/batcomputer.lua")).unwrap();
    assert_eq!(
        conky_topics::topics(&text, &[lua]),
        vec![
            (Topic::System, 4),
            (Topic::Memory, 3),
            (Topic::Disks, 2),
            (Topic::Network, 1),
            (Topic::Battery, 1),
        ]
    );
}

/// The ring scripts explain `name="cpu"` in their comments: that is not a
/// processor ring. Only the settings table counts.
#[test]
fn lua_comments_do_not_count() {
    let lua = Fixtures
        .read(&format!("{ROOT}/future_blue/scripts/clock_rings.lua"))
        .unwrap();
    assert!(lua.contains("name=\"cpu\""));
    assert_eq!(conky_topics::topics("", &[lua]), vec![(Topic::Time, 3)]);
}

/// What a part needs is read the same way as its label: Future Blue's Exaile
/// part runs `conkyExaile.py` under `${if_running exaile}` — it needs
/// Python and Exaile; the other parts call nothing a system lacks (`ls` of
/// Batman's script is always there), and the shell of Dovahkiin's scripts is
/// no need either.
#[test]
fn part_programs_are_read_like_the_labels() {
    let programs = |name: &str, conf: &str| {
        rexon_core::conky_safety::part_programs(
            &Fixtures,
            &ctx(),
            name,
            &format!("{ROOT}/{name}/{conf}"),
        )
    };
    assert_eq!(
        programs("future_blue", "config/conkyexaile"),
        vec!["python".to_string(), "exaile".to_string()]
    );
    for conf in ["conkyrc1", "conkyrc2", "conkyrc3", "conkyrc4"] {
        assert!(
            programs("future_blue", &format!("config/{conf}")).is_empty(),
            "{conf}"
        );
    }
    assert!(programs("batman", "conky.conf").is_empty());
    assert!(programs("dovahkiin", "Skyrim-conky-vanilla/conky.conf").is_empty());
}

/// A machine with Python but without Exaile: the Exaile part says so. On
/// Arch Exaile is only in the AUR — named with a command, no button; on
/// Debian it is a repository package — "Install". Where Rexon may not install
/// (SteamOS) there is no button either.
#[test]
fn exaile_part_says_what_is_missing() {
    use rexon_core::conky_safety::{part_missing, part_needs};
    struct WithPython;
    impl LookIo for WithPython {
        fn run(&self, a: &[String]) -> (bool, String) {
            Fixtures.run(a)
        }
        fn have(&self, prog: &str) -> bool {
            prog == "python"
        }
        fn read(&self, path: &str) -> Option<String> {
            Fixtures.read(path)
        }
        fn write(&self, p: &str, t: &str) -> bool {
            Fixtures.write(p, t)
        }
        fn list_dir(&self, path: &str) -> Vec<String> {
            Fixtures.list_dir(path)
        }
    }
    let conf = format!("{ROOT}/future_blue/config/conkyexaile");
    let arch = part_missing(&WithPython, &ctx(), "future_blue", &conf, "arch");
    assert_eq!(arch.len(), 1);
    assert_eq!(arch[0].program, "exaile");
    assert_eq!(arch[0].package, None);
    assert_eq!(arch[0].aur.as_deref(), Some("exaile"));
    let line = part_needs(&arch, true);
    assert!(line.text.contains("program exaile —"), "{}", line.text);
    assert!(line.text.contains("yay -S exaile"), "{}", line.text);
    assert!(line.install.is_empty());

    let debian = part_missing(&WithPython, &ctx(), "future_blue", &conf, "debian");
    assert_eq!(debian[0].package.as_deref(), Some("exaile"));
    assert!(!part_needs(&debian, true).install.is_empty());
    assert!(part_needs(&debian, false).install.is_empty());

    // A family whose package Rexon doesn't know: said honestly, no button.
    let gentoo = part_missing(&WithPython, &ctx(), "future_blue", &conf, "gentoo");
    let line = part_needs(&gentoo, true);
    assert!(line.text.contains("doesn't know"), "{}", line.text);
    assert!(line.install.is_empty());

    // Every other part has what it needs.
    let rc1 = format!("{ROOT}/future_blue/config/conkyrc1");
    assert!(part_missing(&WithPython, &ctx(), "future_blue", &rc1, "arch").is_empty());
    assert_eq!(part_needs(&[], true).text, "");
}

/// A widget held in memory: `files` under `/h/.config/conky`, nothing
/// installed.
struct Mem(Vec<(&'static str, &'static str)>);

impl LookIo for Mem {
    fn run(&self, _: &[String]) -> (bool, String) {
        (false, String::new())
    }
    fn have(&self, _: &str) -> bool {
        false
    }
    fn read(&self, path: &str) -> Option<String> {
        let rest = path.strip_prefix(ROOT)?.strip_prefix('/')?;
        self.0
            .iter()
            .find(|(p, _)| *p == rest)
            .map(|(_, t)| t.to_string())
    }
    fn write(&self, _: &str, _: &str) -> bool {
        false
    }
    fn list_dir(&self, path: &str) -> Vec<String> {
        let Some(rest) = path.strip_prefix(ROOT) else {
            return Vec::new();
        };
        let prefix = format!("{}/", rest.trim_start_matches('/'));
        let mut names: Vec<String> = self
            .0
            .iter()
            .filter_map(|(p, _)| p.strip_prefix(prefix.as_str()))
            .map(|r| r.split('/').next().unwrap_or(r).to_string())
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

/// No false needs: conky's own variables (`${mpd_title}`), base programs
/// (`date`, `df`, `ps`), an `${if_running}` of something that isn't a player
/// (a status line). A part about several players shows whichever runs: none
/// is needed. A program of a command is needed as is, a player alone too.
#[test]
fn part_programs_without_false_needs() {
    let io = Mem(vec![
        (
            "W/plain.conf",
            "conky.config = {}\nconky.text = [[${mpd_title} ${exec date +%H} ${execi 60 df -h | tail -1} ${exec ps aux | wc -l}\n${if_running dropbox}Dropbox on${else}off${endif}]]",
        ),
        (
            "W/players.conf",
            "conky.config = {}\nconky.text = [[${if_running rhythmbox}${exec rhythmbox-client --print-playing}${else}${if_running audacious}${exec audacious --version}${endif}${endif}]]",
        ),
        (
            "W/cava.conf",
            "conky.config = {}\nconky.text = [[${execi 1 cava -p ~/c} ${if_running rhythmbox}${exec rhythmbox-client --print-playing}${endif}]]",
        ),
    ]);
    let programs = |conf: &str| {
        rexon_core::conky_safety::part_programs(&io, &ctx(), "W", &format!("{ROOT}/W/{conf}"))
    };
    assert!(
        programs("plain.conf").is_empty(),
        "{:?}",
        programs("plain.conf")
    );
    assert!(
        programs("players.conf").is_empty(),
        "{:?}",
        programs("players.conf")
    );
    assert_eq!(
        programs("cava.conf"),
        vec![
            "cava".to_string(),
            "rhythmbox-client".to_string(),
            "rhythmbox".to_string()
        ]
    );
    // Both programs of the Rhythmbox part come from one package: one line,
    // one "Install".
    let missing = rexon_core::conky_safety::part_missing(
        &io,
        &ctx(),
        "W",
        &format!("{ROOT}/W/cava.conf"),
        "arch",
    );
    let line = rexon_core::conky_safety::part_needs(&missing, true);
    assert!(
        line.text
            .contains("programs cava, rhythmbox-client, rhythmbox —"),
        "{}",
        line.text
    );
    assert!(!line.install.is_empty());
}
