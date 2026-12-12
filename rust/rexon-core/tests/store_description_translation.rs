//! Store descriptions: rendering and machine translation of a real item.
//!
//! The fixture is the description of the OCS item 2366693 «Batman conky
//! theme» (Conky section, author bobbycomet) exactly as the store API sends
//! it: the whole text wrapped in one `<h1>`, Markdown headings and a
//! Markdown table inside HTML, code written as escaped `&lt;br&gt;` lines.

use std::sync::Mutex;

use rexon_core::appearance_cache::LiveCache;
use rexon_core::rich_text::{store_description_html, TABLE_OPEN};
use rexon_core::translator::apply_term_fixes;
use rexon_core::translator_engine::{self as te, TranslateEngine};
use rexon_core::translator_glossary as g;

const BATMAN: &str = include_str!("data/store_descriptions/ocs_2366693_batman_conky.html");
/// OCS 2347645 «ShelyakDark_Modified» (Conky, LuDreamst1): lower-case
/// program names («a conky widget», «github repo»), a source theme name.
/// OCS 2328802 «Ridge V2» (Conky, darmstadtium): a tight dash requirements
/// list of package names, a «DISCLAIMER:» paragraph.
const RIDGE: &str = include_str!("data/store_descriptions/ocs_2328802_ridge_v2.html");
/// OCS 2200954 «Ouranos [ II ] - Conky themes pack» (closebox73x): links
/// to other items by title, credits with nicknames, services; comments.
const OURANOS: &str = include_str!("data/store_descriptions/ocs_2200954_ouranos_ii.html");
const OURANOS_COMMENTS: &str =
    include_str!("data/store_descriptions/ocs_2200954_ouranos_ii_comments.json");
/// OCS 2287070 «Dovahkiin Desktop Status» (bobbycomet): a whole description
/// in `<h1>`, `* item` lists turned into emphasis, config values «New+York+NY».
const DOVAHKIIN: &str =
    include_str!("data/store_descriptions/ocs_2287070_dovahkiin_desktop_status.html");
/// AUR `skyrim-cursor-theme` — the package description.
const AUR_SKYRIM: &str = include_str!("data/store_descriptions/aur_skyrim_cursor_theme.txt");
/// OCS 2367501 «Core Pulse» (bobbycomet): a CamelCase title, «Conky Studio».
const CORE_PULSE: &str = include_str!("data/store_descriptions/ocs_2367501_core_pulse.html");
const SHELYAK: &str = include_str!("data/store_descriptions/ocs_2347645_shelyakdark_modified.html");

struct TempHome(String);

impl TempHome {
    fn new(tag: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("rexon-desc-{tag}-{nanos}"));
        std::fs::create_dir_all(&path).expect("temp home");
        TempHome(path.to_string_lossy().into_owned())
    }
}

impl Drop for TempHome {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The live model: prints the whole translated description.
#[test]
#[ignore = "needs the Firefox en→ru model (REXON_TRANSLATE_MODEL_DIR)"]
fn live_batman_description() {
    if std::env::var_os(te::MODEL_DIR_ENV).is_none() {
        std::env::set_var(te::MODEL_DIR_ENV, "/usr/lib/rexon/rexon/translate/enru");
    }
    let engine = te::LiveEngine::new();
    assert!(engine.available("en", "ru"), "no model");
    let home = TempHome::new("live-batman");
    let mut cache = LiveCache::open(&home.0);
    let markup = rexon_core::rich_text::store_description_html(BATMAN);
    println!("MARKUP:\n{markup}\n");
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Batman conky theme", "bobbycomet"],
    );
    println!("TRANSLATED ({}):\n{}", done.was_translated, done.text);
    let markup = rexon_core::rich_text::store_description_html(SHELYAK);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["ShelyakDark_Modified", "LuDreamst1"],
    );
    println!("SHELYAK ({}):\n{}", done.was_translated, done.text);
    let markup = rexon_core::rich_text::store_description_html(RIDGE);
    println!("RIDGE MARKUP:\n{markup}");
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Ridge V2", "darmstadtium"],
    );
    println!("RIDGE ({}):\n{}", done.was_translated, done.text);
    let markup = rexon_core::rich_text::store_description_html(OURANOS);
    let guarded = ["Ouranos [ II ] - Conky themes pack", "closebox73x"];
    let done = te::translate_live_guarded(&markup, "ru_RU.UTF-8", &engine, &mut cache, &guarded);
    println!("OURANOS ({}):\n{}", done.was_translated, done.text);
    for (name, author, text) in [
        ("Dovahkiin Desktop Status", "bobbycomet", DOVAHKIIN),
        ("skyrim-cursor-theme", "ru5tyshark", AUR_SKYRIM),
        ("Core Pulse", "bobbycomet", CORE_PULSE),
        ("Karen", "walberthvieira", KAREN),
        ("The Raven - Conky Theme", "nixsalad", RAVEN),
        ("Mulleca Conky", "aeohipo", MULLECA),
    ] {
        let markup = rexon_core::rich_text::store_description_html(text);
        let done = te::translate_live_guarded(
            &markup,
            "ru_RU.UTF-8",
            &engine,
            &mut cache,
            &[name, author],
        );
        println!("{name} ({}):\n{}", done.was_translated, done.text);
    }
    let comments = ouranos_comments();
    let texts: Vec<&str> = comments.iter().map(String::as_str).collect();
    for c in te::translate_live_batch_guarded(&texts, "ru_RU.UTF-8", &engine, &mut cache, &guarded)
    {
        println!("COMMENT ({}): {}", c.was_translated, c.text);
    }
    let comments = comments_of(INFINITY_COMMENTS);
    let texts: Vec<&str> = comments.iter().map(String::as_str).collect();
    let guarded = ["Infinity Glass Icon Theme", "naruto-uzumaki"];
    for c in te::translate_live_batch_guarded(&texts, "ru_RU.UTF-8", &engine, &mut cache, &guarded)
    {
        println!("INFINITY ({}): {}", c.was_translated, c.text);
    }
}

/// The comment texts of the Ouranos fixture, the way the panel gets them.
fn ouranos_comments() -> Vec<String> {
    comments_of(OURANOS_COMMENTS)
}

/// OCS 2112373 «Infinity Glass Icon Theme» (naruto-uzumaki): comments in
/// English and Portuguese, a long one with code.
const INFINITY_COMMENTS: &str =
    include_str!("data/store_descriptions/ocs_2112373_infinity_glass_comments.json");

/// Comment texts of a store comments response, the way the panel gets them
/// (the API sends fields either as `{"@text": …}` or as plain strings).
fn comments_of(json: &str) -> Vec<String> {
    fn walk(v: &serde_json::Value, out: &mut Vec<String>) {
        let list = v
            .get("comment")
            .and_then(|c| c.as_array())
            .cloned()
            .unwrap_or_default();
        for c in list {
            let text = c
                .pointer("/text/@text")
                .or_else(|| c.get("text"))
                .and_then(|t| t.as_str());
            if let Some(t) = text {
                out.push(rexon_core::appearance_page::clean_comment_text(t));
            }
            if let Some(ch) = c.get("children") {
                walk(ch, out);
            }
        }
    }
    let v: serde_json::Value = serde_json::from_str(json).expect("comments json");
    let mut out = Vec::new();
    walk(&v["data"], &mut out);
    out
}

// ── A fake engine that breaks names the way the live model did ───────────

/// Mangles exactly what the live model mangled on 28.11 (Lua → Луа, Share
/// Tech Mono → Поделиться Tech Mono, Kwin → Квин, «Gotham Watch» → «Готэм
/// Смотреть», «Mr. Freeze» → «Мистер Заморозка», «Requirements» →
/// «Требования к требованиям»), keeps placeholders, and marks every
/// sentence it saw with `«рус»` so the test can tell translated text from
/// the original. Logs every sentence it was given.
struct Mangler {
    seen: Mutex<Vec<String>>,
}

impl Mangler {
    fn new() -> Self {
        Mangler {
            seen: Mutex::new(Vec::new()),
        }
    }
    fn seen(&self) -> Vec<String> {
        self.seen.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

const MANGLES: &[(&str, &str)] = &[
    ("Requirements", "Требования к требованиям"),
    ("Share Tech Mono", "Поделиться Tech Mono"),
    ("Orbitron", "Орбитрон"),
    ("Lua", "Луа"),
    ("Cairo", "Каир"),
    ("Kwin", "Квин"),
    ("Gotham Watch", "Готэм Смотреть"),
    ("Data Stream", "Поток данных"),
    ("Threat Level", "Уровень угрозы"),
    ("Mr. Freeze", "Мистер Заморозка"),
    ("Harley Quinn", "Харли Куинн"),
    ("Penguin", "пингвин"),
    ("Riddler", "загадочник"),
    ("compositor", "Составитель"),
    ("resolution", "решение"),
    ("Default layout", "Планировка по умолчанию"),
];

impl TranslateEngine for Mangler {
    fn available(&self, src: &str, tgt: &str) -> bool {
        src == "en" && tgt == "ru"
    }
    fn translate_block(&self, _src: &str, _tgt: &str, block: &[&str]) -> Vec<String> {
        block
            .iter()
            .map(|s| {
                if let Ok(mut seen) = self.seen.lock() {
                    seen.push(s.to_string());
                }
                let mut out = s.to_string();
                for (en, ru) in MANGLES {
                    out = out.replace(en, ru);
                }
                format!("«рус» {out}")
            })
            .collect()
    }
}

/// `word` stands in `text` as a whole word.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after = text[at + word.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        before && after
    })
}

fn translate_batman(engine: &Mangler) -> String {
    let home = TempHome::new("batman");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(BATMAN);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        engine,
        &mut cache,
        &["Batman conky theme", "bobbycomet"],
    );
    assert!(done.was_translated, "nothing translated");
    done.text
}

/// Names Russian users write in Latin survive a mangling engine; code,
/// paths, file names and variables never reach it.
#[test]
fn latin_names_code_and_paths_survive_translation() {
    let engine = Mangler::new();
    let out = translate_batman(&engine);
    for kept in [
        "Lua",
        "Cairo",
        "KWin",
        "Share Tech Mono",
        "Orbitron",
        "Gotham Watch",
        "Data Stream",
        "Conky Studio",
        "<code>NET_IFACE</code>",
        "<code>COL_PRIMARY</code>",
        "<code>conky.conf</code>",
        "<code>batcomputer.lua</code>",
        "<code>nvidia-smi</code>",
        "<code>conky -c</code>",
        "~/.config/conky/Batman/start.sh",
        "WEATHER_UPDATE_INTERVAL=900",
        "https://github.com/bobbycomet/Conky-Studio",
    ] {
        assert!(out.contains(kept), "«{kept}» did not survive:\n{out}");
    }
    for broken in [
        "Луа",
        "Каир",
        "Квин",
        "Поделиться",
        "Орбитрон",
        "Смотреть",
        "Kwin",
    ] {
        assert!(
            !has_word(&out, broken),
            "«{broken}» in the translation:\n{out}"
        );
    }
    assert!(!out.contains('@'), "a placeholder leaked:\n{out}");
    // Code blocks and inline code never reach the engine.
    for sentence in engine.seen() {
        for code in [
            "mkdir",
            "chmod",
            "NET_IFACE",
            "start.sh",
            "WIDTH",
            "nvidia-smi",
        ] {
            assert!(
                !sentence.contains(code),
                "the engine saw code «{code}»: {sentence}"
            );
        }
    }
}

/// The glossary «as written in Russian»: established names, Cyrillic terms,
/// ready labels, no echoes.
#[test]
fn the_glossary_fixes_names_and_terms() {
    let engine = Mangler::new();
    let out = translate_batman(&engine);
    for right in [
        "Мистер Фриз",
        "Харли Квинн",
        "Пингвин",
        "Загадочник",
        "Композитор",
        "разрешение экрана",
        "Расположение по умолчанию",
        "<h3>Требования</h3>",
        "<h3>Установка</h3>",
        "<h3>Запуск</h3>",
        "Фазы Луны",
    ] {
        assert!(out.contains(right), "«{right}» missing:\n{out}");
    }
    for wrong in [
        "Заморозка",
        "Куинн",
        "Составитель",
        "решение",
        "Планировка",
        "к требованиям",
        "пингвин",
        "загадочник",
    ] {
        assert!(
            !has_word(&out, wrong),
            "«{wrong}» in the translation:\n{out}"
        );
    }
    // «Mr. Freeze» is not cut into two sentences, «etc.» neither.
    let seen = engine.seen();
    assert!(
        seen.iter().any(|s| s.contains("Mr. Freeze, Penguin")),
        "Mr. split the sentence: {seen:?}"
    );
    assert!(
        seen.iter().any(|s| s.contains("etc.) comes from")),
        "etc. split the sentence: {seen:?}"
    );
    // Labels go to the engine never: they are ready.
    assert!(
        !seen
            .iter()
            .any(|s| s.trim() == "Requirements" || s.trim() == "Install"),
        "{seen:?}"
    );
}

/// The Batman description renders with a sane hierarchy and a real table.
#[test]
fn batman_description_renders_headings_table_and_code() {
    let out = store_description_html(BATMAN);
    assert!(
        out.starts_with("<h3>ArkhamOS/Batcomputer Conky HUD</h3>A Batman-themed"),
        "{out}"
    );
    assert!(
        !out.contains("<h1") && !out.contains("<h2") && !out.contains("<h5"),
        "{out}"
    );
    assert!(!out.contains("</h1>"), "{out}");
    for h in [
        "What it shows",
        "Requirements",
        "Install",
        "Launch",
        "Screen size",
        "Quick customization",
    ] {
        assert!(
            out.contains(&format!("<h3>{h}</h3>")),
            "heading «{h}»: {out}"
        );
    }
    assert!(
        out.contains(&format!(
            "{TABLE_OPEN}<tr><th>Setting</th><th>Purpose</th></tr>"
        )),
        "{out}"
    );
    assert!(out.contains("<tr><td><code>NET_IFACE</code></td><td>Network interface (<code>'auto'</code> is fine)</td></tr>"), "{out}");
    assert!(!out.contains("|---") && !out.contains("| Setting"), "{out}");
    assert!(
        out.contains("<pre>~/.config/conky/Batman/start.sh</pre>"),
        "{out}"
    );
    assert!(
        out.contains("<pre>mkdir -p ~/.config/conky\ncp -r Batman"),
        "{out}"
    );
    assert_eq!(
        store_description_html(&out),
        out,
        "rendering is not idempotent"
    );
}

#[test]
fn ready_labels_and_echoes() {
    assert_eq!(
        g::glossary_segment("en", "ru", "Requirements").as_deref(),
        Some("Требования")
    );
    assert_eq!(
        g::glossary_segment("en", "ru", "INSTALL:").as_deref(),
        Some("УСТАНОВКА:")
    );
    assert_eq!(g::glossary_segment("en", "de", "Install"), None);
    assert_eq!(g::glossary_segment("en", "ru", "Install the theme"), None);
    assert_eq!(
        g::drop_echo("Requirements", "Требования к требованиям"),
        "Требования"
    );
    assert_eq!(
        g::drop_echo("Requirements:", "Требования к требованиям:"),
        "Требования:"
    );
    assert_eq!(
        g::drop_echo("very very nice", "очень очень мило"),
        "очень очень мило"
    );
    assert_eq!(
        g::drop_echo(
            "A long sentence about themes here",
            "Требования к требованиям"
        ),
        "Требования к требованиям"
    );
}

#[test]
fn cyrillic_terms_follow_the_source() {
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix(
            "A compositor (for transparency)",
            "Составитель (для прозрачности)"
        ),
        "Композитор (для прозрачности)"
    );
    assert_eq!(
        fix(
            "if your resolution is different",
            "если ваше решение отличается"
        ),
        "если ваше разрешение экрана отличается"
    );
    assert_eq!(
        fix("the resolution of this issue", "решение этой проблемы"),
        "решение этой проблемы"
    );
    assert_eq!(
        fix(
            "Default layout is for 1920x1080",
            "Планировка по умолчанию для 1920x1080"
        ),
        "Расположение по умолчанию для 1920x1080"
    );
    assert_eq!(
        fix(
            "Switch the keyboard layout",
            "Переключите планировку клавиатуры"
        ),
        "Переключите раскладку клавиатуры"
    );
    assert_eq!(
        fix("Install the NVIDIA driver", "Установите водитель NVIDIA"),
        "Установите драйвер NVIDIA"
    );
    assert_eq!(
        fix("Re-running the script", "Перезапуск сценария"),
        "Перезапуск скрипта"
    );
    assert_eq!(fix("Moon phases", "Инопланетные фазы"), "Фазы Луны");
}

#[test]
fn established_names_follow_russian_releases() {
    let fix = |src: &str, tr: &str| g::apply_established_names("en", "ru", src, tr);
    assert_eq!(
        fix(
            "profiles of Mr. Freeze, Penguin and Riddler",
            "профили Мистера Заморозки, пингвина и загадочника"
        ),
        "профили Мистера Фриза, Пингвина и Загадочника"
    );
    assert_eq!(fix("Harley Quinn", "Харли Куинн"), "Харли Квинн");
    // Left in Latin → the Russian name; a compound → «в стиле …».
    assert_eq!(
        fix("Because Batman needs it", "Потому что Batman нужно"),
        "Потому что Бэтмен нужно"
    );
    assert_eq!(
        fix("A Batman-themed panel", "Batman-themed панель"),
        "в стиле Бэтмена панель"
    );
    // A path and a longer Latin label are not names.
    assert_eq!(
        fix(
            "Batman goes to ~/.config/conky/Batman",
            "Batman идёт в ~/.config/conky/Batman"
        ),
        "Бэтмен идёт в ~/.config/conky/Batman"
    );
    assert_eq!(
        fix("Gotham Watch panel", "Gotham Watch панель"),
        "Gotham Watch панель"
    );
    // A lower-case «penguin» is a bird.
    assert_eq!(fix("a penguin icon", "значок пингвин"), "значок пингвин");
    // Other languages are not touched.
    assert_eq!(
        g::apply_established_names("en", "de", "Batman", "Batman"),
        "Batman"
    );
}

#[test]
fn latin_names_are_guessed_from_prose() {
    let names = |t: &str| g::latin_names_in(t);
    assert_eq!(
        names("Fonts: Share Tech Mono and Orbitron"),
        vec!["Share Tech Mono".to_string()]
    );
    assert_eq!(names("Threat Level"), vec!["Threat Level".to_string()]);
    assert!(names("Quick Customization").is_empty());
    assert!(
        names("Villain Case File").is_empty(),
        "{:?}",
        names("Villain Case File")
    );
    assert!(names("Moon phases").is_empty());
    assert!(names("A Batman-themed Conky dashboard with Gotham-flavored panels").is_empty());
    // Established names get their Russian form, not Latin.
    assert!(
        names("profiles of Joker, Harley Quinn, Bane, Mr. Freeze and the Iron Man theme")
            .is_empty(),
        "{:?}",
        names("profiles of Joker, Harley Quinn, Bane, Mr. Freeze and the Iron Man theme")
    );
    assert_eq!(
        names("works great with Fooland and friends"),
        vec!["Fooland".to_string()]
    );
    assert!(names("Works in English and in March").is_empty());
    assert!(names("Open System Settings and pick it").is_empty());
}

#[test]
fn latin_spellings_and_imperatives() {
    assert_eq!(
        g::canonical_spelling("Тестировался на Kwin и Pipewire"),
        "Тестировался на KWin и PipeWire"
    );
    assert_eq!(
        g::canonical_spelling("путь ~/.config/kwin/Kwin"),
        "путь ~/.config/kwin/Kwin"
    );
    assert_eq!(
        g::imperative_start("Open the file and look", "Открыть файл и взгляните"),
        "Откройте файл и взгляните"
    );
    assert_eq!(g::imperative_start("Edit", "Править"), "Измените");
    assert_eq!(g::imperative_start("Install", "Установить"), "Установить");
    assert_eq!(
        g::fix_abbreviations("(CPU, etc.) comes from", "(CPU и т. Д.) Поступает из"),
        "(CPU и т. д.) поступает из"
    );
}

/// A lower-case program name is still a name; the source theme name stays
/// Latin; «github repo» → «репозиторий на GitHub», «guide» → «инструкция».
#[test]
fn shelyak_names_in_any_case_and_terms() {
    assert!(g::is_latin_word("conky") && g::is_latin_word("github") && g::is_latin_word("Kwin"));
    assert!(!g::is_latin_word("rust") && !g::is_latin_word("breeze"));
    assert_eq!(
        g::latin_names_in("a conky widget based on Shelyak."),
        vec!["Shelyak".to_string()]
    );
    assert_eq!(
        g::canonical_spelling("виджет conky для github"),
        "виджет conky для GitHub"
    );
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix("checking the github repo", "проверив github репо"),
        "проверив репозиторий на GitHub"
    );
    assert_eq!(
        fix("You can see a guide", "Можно увидеть гида"),
        "Можно увидеть инструкцию"
    );
    assert_eq!(
        fix("a link to the guide", "ссылка на гида"),
        "ссылка на инструкции"
    );

    // Through the whole path on a mangling engine: what reaches the engine
    // has the names under placeholders once the bare answer lost them.
    struct Garbler;
    impl TranslateEngine for Garbler {
        fn available(&self, _: &str, _: &str) -> bool {
            true
        }
        fn translate_block(&self, _: &str, _: &str, block: &[&str]) -> Vec<String> {
            block
                .iter()
                .map(|s| {
                    s.replace(
                        "a conky widget based on Shelyak.",
                        "бонрекидный виджет, основанный на Шеляке.",
                    )
                    .replace(
                        "a @0@ widget based on @1@.",
                        "виджет @0@, основанный на @1@.",
                    )
                    .replace(
                        "a @0@ widget based on Shelyak.",
                        "виджет @0@, основанный на Шеляке.",
                    )
                    .replace("You can see a guide", "Можно увидеть гида")
                    .replace(" by checking the ", ", проверив ")
                    .replace("github repo", "гитуб репо")
                    .replace(" repo", " репо")
                    .replace("Hope you enjoy it~", "Надеюсь, вам понравится~")
                })
                .collect()
        }
    }
    let home = TempHome::new("shelyak");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(SHELYAK);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &Garbler,
        &mut cache,
        &["ShelyakDark_Modified", "LuDreamst1"],
    );
    let out = done.text;
    assert!(
        out.to_lowercase().contains("conky") && out.contains("Shelyak"),
        "{out}"
    );
    assert!(
        !out.contains("бонрекидный") && !out.contains("Шеляк"),
        "{out}"
    );
    assert!(out.contains("инструкцию"), "{out}");
    assert!(!out.contains("гитуб"), "{out}");
}

/// Probe: what the live engine answers for single sentences (diagnostics).
#[test]
#[ignore = "needs the Firefox en→ru model (REXON_TRANSLATE_MODEL_DIR)"]
fn live_probe_sentences() {
    if std::env::var_os(te::MODEL_DIR_ENV).is_none() {
        std::env::set_var(te::MODEL_DIR_ENV, "/usr/lib/rexon/rexon/translate/enru");
    }
    let engine = te::LiveEngine::new();
    // `REXON_PROBE=<file>`: probe the file's lines (one sentence per line)
    // instead of the built-in ones.
    let from_file: Vec<String> = std::env::var("REXON_PROBE")
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| {
            t.lines()
                .filter(|l| !l.trim().is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let built_in = [
        "DISCLAIMER: this theme was made on Gnome and as such, some functions use Gnome commands (for example, the Home widget launches the Home directory on Nautilus, the power widgets use gnome-session-quit, etc).",
        "And in the future (maybe) will not get any updates, unless there is a change in the syntax of conky. and in general each theme will come with a Celcius variant with playerctl as an application to get media player information.",
        "and in general each theme will come with a Celcius variant with playerctl as an application to get media player information.",
        "Setting",
    ];
    let sentences: Vec<&str> = if from_file.is_empty() {
        built_in.to_vec()
    } else {
        from_file.iter().map(String::as_str).collect()
    };
    let home = TempHome::new("probe");
    let mut cache = LiveCache::open(&home.0);
    for s in sentences {
        let spans: Vec<&str> = rexon_core::translator::technical_spans(s)
            .into_iter()
            .map(|(a, b)| &s[a..b])
            .collect();
        println!(
            "PROSE {} SPANS {spans:?}",
            rexon_core::translator::is_prose_segment(s)
        );
        let full = te::translate_live_guarded(s, "ru_RU.UTF-8", &engine, &mut cache, &[]);
        println!("FULL ({}) {}", full.was_translated, full.text);
        let bare = engine.translate_block("en", "ru", &[s]);
        println!("SRC  {s}\nBARE {bare:?}\nGUESS {:?}", g::latin_names_in(s));
        let masked = rexon_core::translator::mask_names_exact(
            s,
            &[],
            &g::latin_names_in(s)
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        );
        println!(
            "MASK {:?}\nMANS {:?}",
            masked,
            engine.translate_block("en", "ru", &[masked.text.as_str()])
        );
        if let Some(b) = bare.first() {
            println!(
                "INVENTED {:?}",
                rexon_core::translator::invented_latin_word(s, b)
            );
        }
    }
}

/// Ouranos: titles of other store items in links, nicknames in credits and
/// services stay as written; the whole path never translates them.
#[test]
fn ouranos_titles_nicknames_and_services_are_kept() {
    use rexon_core::translator::is_name_link;
    assert!(is_name_link(
        "Mimosa Dark - Conky theme",
        "https://www.pling.com/p/1869486"
    ));
    assert!(is_name_link(
        "Mimosa Dark ( Calendar version ) - Conky theme",
        "https://www.pling.com/p/2073359"
    ));
    assert!(!is_name_link(
        "open an issue",
        "https://github.com/a/b/issues"
    ));
    assert_eq!(
        g::trailing_nickname("Bargraph : wlourf").as_deref(),
        Some("wlourf")
    );
    assert_eq!(
        g::trailing_nickname("Theme by eliverlara").as_deref(),
        Some("eliverlara")
    );
    assert_eq!(g::trailing_nickname("Made with love"), None);
    assert_eq!(g::trailing_nickname("look at the table: Setting"), None);
    assert!(
        g::latin_names_in("Maybe you want to Buy me a coffee to get rid of sleepiness")
            .contains(&"Buy me a coffee".to_string())
    );
    assert!(g::latin_names_in("Fully customizable Clickable launchers").is_empty());
    assert!(g::latin_names_in("change to your Desktop Environment's specific commands").is_empty());
    assert!(
        g::is_latin_word("Openweathermap")
            && g::canonical_latin_word("Openweathermap") == Some("OpenWeatherMap")
    );

    let engine = Mangler::new();
    let home = TempHome::new("ouranos");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(OURANOS);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Ouranos [ II ] - Conky themes pack", "closebox73x"],
    );
    for kept in [
        ">Mimosa Dark - Conky theme<",
        ">Sirius - Conky theme<",
        ">Shelyak - Conky theme<",
        "<b>wlourf</b>",
        "<b>easysid</b>",
        "<b>londonali1010</b>",
    ] {
        assert!(done.text.contains(kept), "«{kept}» changed:\n{}", done.text);
    }
    for sentence in engine.seen() {
        for name in ["Mimosa", "Regulus", "wlourf", "easysid", "londonali1010"] {
            assert!(
                !sentence.contains(name),
                "the engine saw «{name}»: {sentence}"
            );
        }
    }
}

/// A sentence the engine cannot give cleanly spoils its paragraph: the
/// paragraph is translated whole or stays the original whole.
#[test]
fn a_paragraph_is_translated_whole_or_not_at_all() {
    struct Inventor;
    impl TranslateEngine for Inventor {
        fn available(&self, _: &str, _: &str) -> bool {
            true
        }
        fn translate_block(&self, _: &str, _: &str, block: &[&str]) -> Vec<String> {
            block
                .iter()
                .map(|s| {
                    if s.contains("First") {
                        "Первое предложение хорошее.".to_string()
                    } else if s.contains("@0@") {
                        // Even under a placeholder the engine invents a word.
                        "Второе с @0@ и zzqx.".to_string()
                    } else {
                        "Второе с optl.".to_string()
                    }
                })
                .collect()
        }
    }
    let home = TempHome::new("whole");
    let mut cache = LiveCache::open(&home.0);
    let text = "First sentence is fine. Second one uses playerctl here.";
    let done = te::translate_live(text, "ru_RU.UTF-8", &Inventor, &mut cache);
    assert_eq!(done.text, text, "half a paragraph was translated");

    // The retry under placeholders heals the mangled name.
    struct Healer;
    impl TranslateEngine for Healer {
        fn available(&self, _: &str, _: &str) -> bool {
            true
        }
        fn translate_block(&self, _: &str, _: &str, block: &[&str]) -> Vec<String> {
            block
                .iter()
                .map(|s| {
                    if s.contains("First") {
                        "Первое предложение хорошее.".to_string()
                    } else if s.contains("@0@") {
                        "Второе использует @0@ здесь.".to_string()
                    } else {
                        "Второе использует optl здесь.".to_string()
                    }
                })
                .collect()
        }
    }
    let home = TempHome::new("heal");
    let mut cache = LiveCache::open(&home.0);
    let done = te::translate_live(text, "ru_RU.UTF-8", &Healer, &mut cache);
    assert_eq!(
        done.text,
        "Первое предложение хорошее. Второе использует playerctl здесь."
    );
}

#[test]
fn punctuation_entities_are_decoded_only_in_text() {
    assert_eq!(
        g::decode_punctuation_entities("I&#x27;m &quot;here&quot; &amp; &lt;b&gt;"),
        "I'm \"here\" &amp; &lt;b&gt;"
    );
    assert_eq!(
        g::decode_punctuation_entities("<a href=\"x&quot;y\">it&#39;s</a>"),
        "<a href=\"x&quot;y\">it's</a>"
    );
    assert_eq!(
        g::canonical_spelling("используют gnome-session-quit и Gnome"),
        "используют gnome-session-quit и Gnome"
    );
    assert_eq!(g::canonical_spelling("на kde и Kwin"), "на kde и KWin");
}

/// Dovahkiin: one `<h1>` around everything, emphasis instead of list
/// markers, config values that must never be translated.
#[test]
fn dovahkiin_renders_as_a_list_and_keeps_config_values() {
    let out = store_description_html(DOVAHKIIN);
    assert!(
        out.starts_with("<h3>Skyrim Conky &ndash; Vanilla Edition and Vanilla+ Edition</h3>"),
        "{out}"
    );
    assert!(
        out.contains("<li>CPU, RAM, storage, and network usage</li>"),
        "{out}"
    );
    assert!(
        out.contains("<li>Moon phases</li>")
            && out.contains("<li>Copy the theme to the correct location.</li>"),
        "{out}"
    );
    assert!(
        !out.contains("<em>") && !out.contains("</em>") && !out.contains("<h1"),
        "{out}"
    );
    assert!(out.contains("<h3>Installation of Vanilla+</h3>"), "{out}");
    assert_eq!(store_description_html(&out), out);

    let engine = Mangler::new();
    let home = TempHome::new("dova");
    let mut cache = LiveCache::open(&home.0);
    let done = te::translate_live_guarded(
        &out,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Dovahkiin Desktop Status", "bobbycomet"],
    );
    assert!(
        done.text.contains("Cincinnati+OH, New+York+NY"),
        "{}",
        done.text
    );
    assert!(done.text.contains("<li>Фазы Луны</li>"), "{}", done.text);
    for sentence in engine.seen() {
        assert!(
            !sentence.contains("New+York"),
            "the engine saw config values: {sentence}"
        );
        assert!(
            !sentence.contains("install.sh"),
            "the engine saw code: {sentence}"
        );
    }
    assert!(rexon_core::translator::is_technical_token("New+York+NY"));
    assert!(!rexon_core::translator::is_technical_token("Vanilla+"));
    assert!(!rexon_core::translator::is_technical_token("C++"));
}

#[test]
fn camel_case_titles_and_program_names_are_kept() {
    assert_eq!(
        g::latin_names_in("CorePulse"),
        vec!["CorePulse".to_string()]
    );
    assert!(g::latin_names_in("Get Conky Studio Here").contains(&"Conky Studio".to_string()));
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix(
            "drop this whole folder into ~/.config/conky/ and launch",
            "опустите всю эту папку в ~/.config/conky/ и запуск"
        ),
        "положите всю эту папку в ~/.config/conky/ и запустите"
    );
    let out = store_description_html(CORE_PULSE);
    assert!(out.starts_with("<h3>CorePulse</h3>A sci-fi theme"), "{out}");
    assert!(out.contains("<pre>./start.sh</pre>"), "{out}");
}

#[test]
fn examples_names_only_and_cursor_themes() {
    use rexon_core::translator::is_prose_segment;
    assert!(!is_prose_segment("EX: Cincinnati+OH, New+York+NY, London."));
    assert!(!is_prose_segment("e.g. ~/.config/conky/location.conf"));
    assert!(is_prose_segment("Use a + for spaces."));
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix(
            "Skyrim — X11/Wayland cursor theme by ru5tyshark",
            "Skyrim — X11/Wayland cursor Тема от ru5tyshark"
        ),
        "Skyrim — X11/Wayland тема курсоров от ru5tyshark"
    );
    assert_eq!(
        fix(
            "Extract Skyrim-conky-vanilla+.tar.gz.",
            "Выписка из них Skyrim-conky-vanilla+.tar.gz."
        ),
        "Распакуйте Skyrim-conky-vanilla+.tar.gz."
    );

    // A heading of names only never reaches the engine.
    let engine = Mangler::new();
    let home = TempHome::new("names-only");
    let mut cache = LiveCache::open(&home.0);
    let done = te::translate_live_guarded(
        "<h3>CorePulse</h3>A sci-fi theme with a CRT effect.",
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Core Pulse", "bobbycomet"],
    );
    assert!(done.text.starts_with("<h3>CorePulse</h3>"), "{}", done.text);
    assert!(
        !engine.seen().iter().any(|s| s.contains("CorePulse")),
        "{:?}",
        engine.seen()
    );
}

/// OCS 2132097 «Karen» (walberthvieira): a Portuguese description.
const KAREN: &str = include_str!("data/store_descriptions/ocs_2132097_karen.html");

/// A language without a model is not translated at all — never through the
/// English model, never half.
#[test]
fn a_language_without_a_model_stays_the_original() {
    assert_eq!(
        g::latin_language("Painel simples para o conky. Copie a pasta Karen para ~/.config/conky"),
        Some("pt")
    );
    assert_eq!(
        g::latin_language("A Batman-themed Conky dashboard that fills the screen."),
        Some("en")
    );
    assert_eq!(g::latin_language("Nice simple theme bro"), Some("en"));
    assert_eq!(
        g::latin_language("Eine einfache Leiste für Conky und nicht mehr"),
        Some("de")
    );
    assert_eq!(g::latin_language("Calendar"), Some("en"));

    let engine = Mangler::new(); // only en→ru
    let home = TempHome::new("karen");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(KAREN);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["Karen", "walberthvieira"],
    );
    assert!(!done.was_translated, "{}", done.text);
    assert_eq!(done.text, markup);
    assert!(
        engine.seen().is_empty(),
        "the engine got Portuguese: {:?}",
        engine.seen()
    );
    // An English comment of the same page is still translated.
    let out = te::translate_live_batch(
        &[markup.as_str(), "Nice simple theme bro"],
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
    );
    assert!(!out[0].was_translated && out[1].was_translated);
}

/// OCS 2135640 «The Raven - Conky Theme» (nixsalad): lower-case «conky»
/// in prose («a custom conky theme» → «торфяная тема»).
const RAVEN: &str = include_str!("data/store_descriptions/ocs_2135640_the_raven.html");
/// Mulleca Conky (OCS 2349781, aeohipo): «applet» came out as «аппетит»,
/// «skin» as «кожа», the folder name 'dolls' was translated (29.11.2026).
const MULLECA: &str = include_str!("data/store_descriptions/ocs_2349781_mulleca_conky.html");

#[test]
fn conky_in_any_spelling_is_never_translated() {
    for w in ["conky", "Conky", "CONKY"] {
        assert!(g::is_latin_word(w), "{w}");
    }
    let engine = Mangler::new();
    let home = TempHome::new("raven");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(RAVEN);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["The Raven - Conky Theme", "nixsalad"],
    );
    for kept in [
        "the-raven-conky-theme",
        "~/.config/conky/the-raven-conky-theme",
        "nixsalad",
        "picom",
        "conky-mpd",
    ] {
        assert!(done.text.contains(kept), "«{kept}»: {}", done.text);
    }
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix(
            "music \"now playing\" with mpd",
            "музыка \"теперь играть сейчас\" с mpd"
        ),
        "музыка \"сейчас играет\" с mpd"
    );
    assert_eq!(
        fix("bitcoin current price", "биткойн текущая цена bitcoin"),
        "текущий курс биткойна"
    );
    // Neighbouring names keep working.
    assert!(g::latin_names_in("Get Conky Studio and Conky Manager")
        .contains(&"Conky Studio".to_string()));
    assert!(rexon_core::translator::is_technical_token("conky.conf"));
}

/// Infinity Glass comments: Portuguese stays the original; quoted program
/// names, camel-case distributions and lower-case item names are names.
#[test]
fn infinity_comments_names_and_languages() {
    assert_eq!(g::latin_language("Reapareceu! Mandei msg pra vc tempos atrás. Queria saber como está o andamento do ícones."), Some("pt"));
    assert!(
        g::latin_names_in("This icon set breaks \"solaar\" in Arch linux.")
            .contains(&"solaar".to_string())
    );
    assert!(g::is_latin_word("regataOS") && g::is_latin_word("solaar"));
    assert!(g::latin_names_in("with kde plasma 6.2.2").contains(&"plasma".to_string()));
    assert!(g::latin_names_in("a plasma ball").is_empty());
    assert!(g::latin_names_in("Really Nice icon pack").is_empty());
    let masked = rexon_core::translator::mask_names(
        "I enjoy the infinity theme",
        &["Infinity Glass Icon Theme"],
    );
    assert!(masked.names.contains(&"infinity".to_string()), "{masked:?}");
    let masked = rexon_core::translator::mask_names("a \"coffee\" icon theme", &["Coffee"]);
    assert!(masked.names.contains(&"coffee".to_string()), "{masked:?}");
    let masked = rexon_core::translator::mask_names("I need more coffee today", &["Coffee"]);
    assert!(masked.names.is_empty(), "{masked:?}");
    let fix = |src: &str, tr: &str| apply_term_fixes("en", "ru", src, tr);
    assert_eq!(
        fix(
            "Lutris would instantly crash",
            "Lutris мгновенно разбивался"
        ),
        "Lutris мгновенно падал"
    );
}

/// «applet» is not «аппетит», a Conky «skin» is a «тема» (OCS 2349781).
#[test]
fn applet_and_skin_get_their_russian_terms() {
    let fix = |src: &str, ru: &str| apply_term_fixes("en", "ru", src, ru);
    assert_eq!(
        fix(
            "Conky is a monitoring applet for the Linux desktop.",
            "Conky — это аппетит для мониторинга рабочего стола Linux."
        ),
        "Conky — это апплет для мониторинга рабочего стола Linux."
    );
    assert_eq!(
        fix(
            "This is a skin I made for the Conky program.",
            "Это кожа, которую я сделал для программы Conky."
        ),
        "Это тема, которую я сделал для программы Conky."
    );
    assert_eq!(
        fix(
            "To launch the skin, run the script:",
            "Для запуска кожи запустите скрипт:"
        ),
        "Для запуска темы запустите скрипт:"
    );
    assert_eq!(
        fix("Kожа", "Кожа"),
        "Кожа",
        "no «skin» in the source — untouched"
    );
}

/// A folder the person has to find on disk keeps its name: one quoted token
/// after «named»/«called» is guarded; a quoted title of several words is not.
#[test]
fn a_quoted_folder_name_stays_as_written() {
    let names = g::latin_names_in(
        "Inside this folder, there is a subfolder named 'dolls'. Likewise, a subfolder called \"photos\".",
    );
    assert!(names.iter().any(|n| n == "dolls"), "{names:?}");
    assert!(names.iter().any(|n| n == "photos"), "{names:?}");
    let names = g::latin_names_in("A theme named 'Dark and Calm' for the desktop.");
    assert!(!names.iter().any(|n| n.contains("Dark")), "{names:?}");
}

// ── Quality pass 29.11.2026: a wider sample of real store descriptions ───

/// Descriptions from the store cache (29.11.2026), one or more per section:
/// Conky, fonts, icons, cursors, GTK/Kvantum/Plasma themes, Plymouth, SDDM,
/// window decorations, global themes, widgets, KWin scripts, splash screens.
/// Each entry is (title, author, description).
const QUALITY_SAMPLES: &[(&str, &str, &str)] = &[
    ("Mimosa Dark - Conky theme", "closebox73x", MIMOSA),
    ("Alterf - Conky theme", "closebox73x", ALTERF),
    ("Conky-amp-restored2026", "MarkUlrich", CONKY_AMP),
    (
        "Giauzar - Conky theme",
        "closebox73x",
        include_str!("data/store_descriptions/ocs_1832454_giauzar.html"),
    ),
    (
        "conky_grey",
        "hardball",
        include_str!("data/store_descriptions/ocs_1115395_conky_grey.html"),
    ),
    (
        "Conky-grapes",
        "dmz51",
        include_str!("data/store_descriptions/ocs_1296257_conky_grapes.html"),
    ),
    (
        "Revolutionary Clock ( Conky )",
        "abuyahya",
        include_str!("data/store_descriptions/ocs_1006556_revolutionary_clock.html"),
    ),
    (
        "conky_calendar",
        "nhianho",
        include_str!("data/store_descriptions/ocs_1115067_conky_calendar.html"),
    ),
    (
        "Orore Clock rings - for Conky Manage",
        "lxromar",
        include_str!("data/store_descriptions/ocs_1006546_orore_clock_rings.html"),
    ),
    (
        "Automatik Nvidia and AMD Radeon",
        "fabienhenon",
        include_str!("data/store_descriptions/ocs_1170490_automatik_nvidia_amd.html"),
    ),
    (
        "Eras",
        "legacymedia",
        include_str!("data/store_descriptions/ocs_2077562_eras_font.html"),
    ),
    (
        "IRIX System Font",
        "deepspacewhine",
        include_str!("data/store_descriptions/ocs_2360555_irix_system_font.html"),
    ),
    (
        "The Ultimate Oldschool PC Font Pack - int10h.org",
        "Blackcrack",
        include_str!("data/store_descriptions/ocs_1350041_oldschool_pc_font_pack.html"),
    ),
    (
        "Frost - frosted-glass icon theme",
        "thissayantan",
        include_str!("data/store_descriptions/ocs_2372226_frost_icons.html"),
    ),
    (
        "Nuvola icons for plasma 6",
        "nzoomed",
        include_str!("data/store_descriptions/ocs_2379187_nuvola_icons.html"),
    ),
    (
        "Cyberpunk-Neon Cursors",
        "nottyy-tota",
        include_str!("data/store_descriptions/ocs_2372076_cyberpunk_neon_cursors.html"),
    ),
    (
        "Radioactive-nord",
        "alvatip",
        include_str!("data/store_descriptions/ocs_1677966_radioactive_nord_cursors.html"),
    ),
    (
        "Nextwaita",
        "paulxfce",
        include_str!("data/store_descriptions/ocs_1289376_nextwaita.html"),
    ),
    (
        "Malice and Spite Kvantum",
        "doncsugar",
        include_str!("data/store_descriptions/ocs_1473003_malice_and_spite_kvantum.html"),
    ),
    (
        "Plasmorphism",
        "ppnd1364",
        include_str!("data/store_descriptions/ocs_2365676_plasmorphism.html"),
    ),
    (
        "Kreelista",
        "oficsu",
        include_str!("data/store_descriptions/ocs_1653503_kreelista_plymouth.html"),
    ),
    (
        "Elegant Manjaro Linux SDDM Theme",
        "sniper1720",
        include_str!("data/store_descriptions/ocs_2345088_elegant_manjaro_sddm.html"),
    ),
    (
        "Kokoro Aurora - Window Decoration",
        "UniCone-dev",
        include_str!("data/store_descriptions/ocs_2383001_kokoro_aurora_decoration.html"),
    ),
    (
        "Crimson Glass - Plasma 6 Global Theme",
        "SirFork1988",
        include_str!("data/store_descriptions/ocs_2377917_crimson_glass_global.html"),
    ),
    (
        "Tesla Monitor",
        "moseph333",
        include_str!("data/store_descriptions/ocs_2381821_tesla_monitor_widget.html"),
    ),
    (
        "WindTrail - Animated Mouse Cursor Trail for KDE Plasma",
        "wesleyyach",
        include_str!("data/store_descriptions/ocs_2367273_windtrail_kwin.html"),
    ),
    (
        "Game Dim",
        "geodro",
        include_str!("data/store_descriptions/ocs_2368747_game_dim_kwin.html"),
    ),
    (
        "fastfetch splash",
        "herzane-tr",
        include_str!("data/store_descriptions/ocs_2381265_fastfetch_splash.html"),
    ),
    (
        "Bright AppearEd Metacity theme",
        "Markospoko",
        include_str!("data/store_descriptions/ocs_1945677_bright_appeared_metacity.html"),
    ),
    ("Ridge V2", "darmstadtium", RIDGE),
    ("Core Pulse", "bobbycomet", CORE_PULSE),
    ("Mulleca Conky", "aeohipo", MULLECA),
    ("Future Blue Conky (updated)", "mucas", FUTURE_BLUE),
    ("NowPlaying (improved)", "brucelee", NOWPLAYING),
];

/// OCS 1006310 «NowPlaying (improved)» (brucelee): a list of players
/// «last tested with v0.3.4.2 - Banshee», Screenlets, «Included skins:».
const NOWPLAYING: &str = include_str!("data/store_descriptions/ocs_1006310_nowplaying.html");

/// OCS 1115388 «Future Blue Conky (updated)» (mucas): a quoted settings
/// section «Startup aplications» (sic); comments with console output.
const FUTURE_BLUE: &str =
    include_str!("data/store_descriptions/ocs_1115388_future_blue_conky.html");
const FUTURE_BLUE_COMMENTS: &str =
    include_str!("data/store_descriptions/ocs_1115388_future_blue_conky_comments.json");

/// OCS 1869486 «Mimosa Dark - Conky theme» (closebox73x): font names in a
/// «Font Sources:» link list, variant names, a «Ko-fi Shop» link, config
/// values `true`/`false` in prose.
const MIMOSA: &str = include_str!("data/store_descriptions/ocs_1869486_mimosa_dark.html");
/// OCS 1961175 «Alterf - Conky theme» (closebox73x): «Font Source :» links,
/// the «Leonis - Conky themes pack» series name.
const ALTERF: &str = include_str!("data/store_descriptions/ocs_1961175_alterf.html");
/// OCS 2361879 «Conky-amp-restored2026» (MarkUlrich): `--` comment lines,
/// «requires: sudo apt install conky-all».
const CONKY_AMP: &str = include_str!("data/store_descriptions/ocs_2361879_conky_amp.html");
/// Comments of Mimosa Dark: long ones with config paths.
const MIMOSA_COMMENTS: &str =
    include_str!("data/store_descriptions/ocs_1869486_mimosa_dark_comments.json");

/// The live model over the whole quality sample: prints every translation.
/// `REXON_SAMPLE=<part of a title>` narrows the run to matching entries.
#[test]
#[ignore = "needs the Firefox en→ru model (REXON_TRANSLATE_MODEL_DIR)"]
fn live_quality_samples() {
    if std::env::var_os(te::MODEL_DIR_ENV).is_none() {
        std::env::set_var(te::MODEL_DIR_ENV, "/usr/lib/rexon/rexon/translate/enru");
    }
    let engine = te::LiveEngine::new();
    assert!(engine.available("en", "ru"), "no model");
    let only = std::env::var("REXON_SAMPLE").unwrap_or_default();
    let home = TempHome::new("live-quality");
    let mut cache = LiveCache::open(&home.0);
    for (name, author, text) in QUALITY_SAMPLES {
        if !only.is_empty() && !name.contains(only.as_str()) {
            continue;
        }
        let markup = store_description_html(text);
        let done = te::translate_live_guarded(
            &markup,
            "ru_RU.UTF-8",
            &engine,
            &mut cache,
            &[name, author],
        );
        println!("===== {name} ({}):\n{}\n", done.was_translated, done.text);
    }
    if only.is_empty() || "Mimosa comments".contains(only.as_str()) {
        let comments = comments_of(MIMOSA_COMMENTS);
        let texts: Vec<&str> = comments.iter().map(String::as_str).collect();
        let guarded = ["Mimosa Dark - Conky theme", "closebox73x"];
        for c in
            te::translate_live_batch_guarded(&texts, "ru_RU.UTF-8", &engine, &mut cache, &guarded)
        {
            println!("MIMOSA COMMENT ({}): {}", c.was_translated, c.text);
        }
    }
    if only.is_empty() || "Future comments".contains(only.as_str()) {
        let comments = comments_of(FUTURE_BLUE_COMMENTS);
        let texts: Vec<&str> = comments.iter().map(String::as_str).collect();
        let guarded = ["Future Blue Conky (updated)", "mucas"];
        for c in
            te::translate_live_batch_guarded(&texts, "ru_RU.UTF-8", &engine, &mut cache, &guarded)
        {
            println!("FUTURE COMMENT ({}): {}", c.was_translated, c.text);
        }
    }
}

// ── Quality pass 29.11.2026: deterministic rules by kind ────────────────

/// The whole description through the fake engine: (output, sentences the
/// engine saw).
fn mangle(text: &str, name: &str, author: &str) -> (String, Vec<String>) {
    let engine = Mangler::new();
    let home = TempHome::new("quality");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(text);
    let done =
        te::translate_live_guarded(&markup, "ru_RU.UTF-8", &engine, &mut cache, &[name, author]);
    (done.text, engine.seen())
}

/// Kind 1: font names under «Font Source(s):», linked to font sites or not,
/// never reach the engine («Скаут», «Манджари», «Освальд», «Абель»,
/// «Интер»); the heading itself gets its ready form.
#[test]
fn font_names_are_never_translated() {
    use rexon_core::translator::{is_font_page_url, is_name_link, segment_html};
    assert!(is_name_link(
        "Oswald",
        "https://fonts.google.com/specimen/Oswald"
    ));
    assert!(is_name_link(
        "Scout",
        "https://www.dafontfree.io/scout-font-family/"
    ));
    assert!(!is_font_page_url("https://fonts.google.com/"));
    assert!(!is_name_link(
        "download here",
        "https://fonts.google.com/specimen/Oswald"
    ));
    // A list without links: every line after the heading up to an empty line.
    let segs = segment_html("<p>Fonts:<br>Scout<br>Bebas Neue<br><br>Lua script from</p>");
    let names = g::font_list_names(&segs);
    let kept: Vec<String> = segs
        .iter()
        .zip(names)
        .filter_map(|(s, n)| match s {
            rexon_core::translator::Segment::Text { stripped, .. } if n => Some(stripped.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(kept, ["Scout", "Bebas Neue"]);
    for (text, name, fonts) in [
        (
            ALTERF,
            "Alterf - Conky theme",
            &["Scout", "Manjari", "Oswald", "Bebas Neue"][..],
        ),
        (
            MIMOSA,
            "Mimosa Dark - Conky theme",
            &["Abel", "Inter", "Bebas Neue"][..],
        ),
    ] {
        let (out, seen) = mangle(text, name, "closebox73x");
        for font in fonts {
            assert!(out.contains(&format!(">{font}<")), "{font}: {out}");
            assert!(!seen.iter().any(|s| s == font), "{font} went to the engine");
        }
        assert!(out.contains("Источник"), "{out}");
    }
    assert_eq!(
        g::glossary_segment("en", "ru", "Font Sources:").as_deref(),
        Some("Источники шрифтов:")
    );
}

/// Kind 2: series titles, variant labels, services and acronym plurals.
#[test]
fn titles_variants_and_services_keep_their_names() {
    assert!(g::is_item_title("Draco - Conky themes pack"));
    assert!(g::is_item_title("Leonis - Conky themes pack"));
    assert!(g::is_item_title("Shelyak - Conky theme"));
    assert!(!g::is_item_title("Note - this is a dark theme"));
    assert!(!g::is_item_title(
        "Mimosa Pro includes fully Lua-rendered components"
    ));
    let (out, seen) = mangle(MIMOSA, "Mimosa Dark - Conky theme", "closebox73x");
    for name in ["Amethyst", "Verdant", "Draco - Conky themes pack"] {
        assert!(out.contains(name), "{name}: {out}");
        assert!(!seen.iter().any(|s| s == name), "{name} went to the engine");
    }
    // The rest of the variant line is translated.
    assert!(seen
        .iter()
        .any(|s| s.contains("featuring elegant purplish tones")));
    let names = g::latin_names_in("Purchase Alterf Pro on Ko-fi Shop");
    assert!(names.iter().any(|n| n == "Ko-fi"), "{names:?}");
    assert!(names.iter().any(|n| n == "Alterf Pro"), "{names:?}");
    assert!(!names.iter().any(|n| n.contains("Purchase")), "{names:?}");
    assert!(g::latin_names_in("New Visual Elements").is_empty());
    assert!(g::latin_names_in("fully Lua-rendered components (no PNGs)")
        .iter()
        .all(|n| n != "PNGs"));
    assert!(g::is_acronym_plural("PNGs") && g::is_acronym_plural("DEs"));
    assert!(!g::is_acronym_plural("Pins") && !g::is_acronym_plural("Ss"));
    assert_eq!(
        g::acronym_plurals(
            "For other DEs or Linux distros (no PNGs)",
            "Для других DEs или дистрибутивов Linux (без PNGs)"
        ),
        "Для других DE или дистрибутивов Linux (без PNG)"
    );
    // An identifier item name does not guard its parts as words.
    let masked = rexon_core::translator::mask_names(
        "This conky displays calendar and quotes",
        &["conky_calendar"],
    );
    assert!(
        !masked.names.contains(&"calendar".to_string()),
        "{masked:?}"
    );
}

/// Kind 3: a command inside prose is technical text — after a colon or in
/// quotes, with or without a switch; «Note: make sure…» is prose.
#[test]
fn commands_inside_prose_are_kept() {
    use rexon_core::translator::{is_prose_segment, is_technical_token, technical_spans};
    let spans = |s: &'static str| -> Vec<&'static str> {
        technical_spans(s)
            .into_iter()
            .map(|(a, b)| &s[a..b])
            .collect()
    };
    assert_eq!(
        spans("-- requires: sudo apt install conky-all"),
        ["sudo apt install conky-all"]
    );
    assert_eq!(
        spans("type this in terminal \"sudo apt-get install fortune\""),
        ["sudo apt-get install fortune"]
    );
    assert_eq!(spans("Then run: make install."), ["make install"]);
    assert!(spans("Note: make sure the folder exists.").is_empty());
    assert!(is_prose_segment("-- requires: sudo apt install conky-all"));
    assert!(is_technical_token("lm_sensors"));
    assert!(is_technical_token("require('cairo_xlib')"));
    assert!(is_technical_token("main()"));
    assert!(!is_technical_token("file(s)"));
    assert!(is_technical_token("gnome-session-quit") && is_technical_token("conky-all"));
    assert!(!is_technical_token("up-to-date") && !is_technical_token("Gnome-based"));
    assert!(!is_technical_token("well-known"));
    let (out, _) = mangle(CONKY_AMP, "Conky-amp-restored2026", "MarkUlrich");
    assert!(out.contains("sudo apt install conky-all"), "{out}");
}

/// Kind 4: lone connectives, a leading label, informal abbreviations,
/// desktop settings sections, the «Requires:» heading before a list.
#[test]
fn english_leftovers_get_their_russian_form() {
    assert_eq!(
        g::glossary_segment("en", "ru", "or").as_deref(),
        Some("или")
    );
    assert!(g::is_lone_connective(" or "));
    let (out, _) = mangle(MIMOSA, "Mimosa Dark - Conky theme", "closebox73x");
    assert!(out.contains("</i> или <i>"), "{out}");
    assert_eq!(
        g::leading_label("en", "ru", "DISCLAIMER: this theme was made on Gnome"),
        Some((
            "ОТКАЗ ОТ ОТВЕТСТВЕННОСТИ: ".to_string(),
            "this theme was made on Gnome"
        ))
    );
    assert_eq!(g::leading_label("en", "ru", "Purchase: now"), None);
    assert_eq!(g::leading_label("en", "ru", "Note:"), None);
    let (out, seen) = mangle(RIDGE, "Ridge V2", "darmstadtium");
    assert!(out.contains("Требуется:"), "{out}");
    assert!(out.contains("ОТКАЗ ОТ ОТВЕТСТВЕННОСТИ: «рус»"), "{out}");
    assert!(
        !seen.iter().any(|s| s.starts_with("DISCLAIMER")),
        "{seen:?}"
    );
    assert_eq!(
        g::expand_informal_abbreviations("media player status and temp degree"),
        "media player status and temperature degree"
    );
    assert_eq!(
        g::expand_informal_abbreviations("see /tmp/temp.txt and temp-dir"),
        "see /tmp/temp.txt and temp-dir"
    );
    let src = "Create an entry in \"Startup aplications\" pointing to the file.";
    assert!(g::latin_names_in(src)
        .iter()
        .any(|n| n == "Startup aplications"));
    assert_eq!(
        g::settings_sections(
            "en",
            "ru",
            src,
            "Создайте запись в \"Startup aplications\"."
        ),
        "Создайте запись в \"Автозапуск\"."
    );
}

/// Kind 5: a sentence whose placeholder answer had a stub `@` is taken; a
/// mention is prose; console output stays, the prose around it does not;
/// a short French comment is not English.
#[test]
fn code_is_cut_off_and_prose_is_translated() {
    use rexon_core::translator::{is_prose_segment, mentions_survive, unmask_tech_names};
    let names = vec!["Conky".to_string(), "Conky".to_string()];
    assert_eq!(
        unmask_tech_names("если вдруг @0@ не появится, перезапустите @1@ @", &names).as_deref(),
        Some("если вдруг Conky не появится, перезапустите Conky")
    );
    // A stub in place of an eaten placeholder is still refused.
    assert_eq!(unmask_tech_names("@0@ @ тема", &names), None);
    let s =
        "I could fix \"bars\" problem (thank you @closebox73x for your help) but not lua rings...";
    assert!(is_prose_segment(s));
    assert!(!is_prose_segment(
        "Write to me at user@example.org about it"
    ));
    assert!(mentions_survive(s, "спасибо @closebox73x за помощь"));
    assert!(!mentions_survive(s, "спасибо за помощь"));
    let comments = comments_of(FUTURE_BLUE_COMMENTS);
    let console = |c: &str| -> (Vec<String>, Vec<String>) {
        let segs = rexon_core::translator::segment_html(&g::decode_punctuation_entities(c));
        let flags = g::console_lines(&segs);
        let mut kept = Vec::new();
        let mut prose = Vec::new();
        for (s, f) in segs.iter().zip(flags) {
            if let rexon_core::translator::Segment::Text { stripped, .. } = s {
                if stripped.trim().is_empty() {
                    continue;
                }
                if f {
                    kept.push(stripped.trim().to_string());
                } else {
                    prose.push(stripped.trim().to_string());
                }
            }
        }
        (kept, prose)
    };
    let gauges = comments
        .iter()
        .find(|c| c.contains("no gauges"))
        .expect("comment");
    let (kept, prose) = console(gauges);
    assert_eq!(kept.len(), 5, "{kept:?}");
    assert!(
        prose.iter().any(|p| p.starts_with("Any suggestion")),
        "{prose:?}"
    );
    assert!(
        prose.iter().any(|p| p.starts_with("I get no gauges")),
        "{prose:?}"
    );
    let found = comments
        .iter()
        .find(|c| c.contains("what I found"))
        .expect("comment");
    let (kept, prose) = console(found);
    assert!(
        prose.iter().any(|p| p.starts_with("Here's what I found")),
        "{prose:?}"
    );
    assert!(
        prose.iter().any(|p| p.starts_with("Ideas on correcting")),
        "{prose:?}"
    );
    assert!(
        !prose
            .iter()
            .any(|p| p.contains("Conky:") || p.starts_with('$')),
        "{prose:?}"
    );
    assert!(
        kept.iter().any(|k| k.starts_with("config  font")),
        "{kept:?}"
    );
    assert!(
        kept.iter().any(|k| k.starts_with("Conky: desktop window")),
        "{kept:?}"
    );
    assert_eq!(g::latin_language("Merci pour ce beau conky"), Some("fr"));
    assert_eq!(g::latin_language("Thanks for sharing mate"), Some("en"));
    assert_eq!(g::latin_language("Nice simple theme bro"), Some("en"));
}

/// Kind 2: a player after «tested with vX - » is a name; Screenlets is a
/// program; the section headings get their ready forms (OCS 1006310).
#[test]
fn players_after_a_version_are_names() {
    for (line, name) in [
        ("last tested with v0.3.4.2 - Banshee", "Banshee"),
        ("last tested with v0.3.4.2 - Listen", "Listen"),
        (
            "last tested with v0.3.4.2 - Songbird              (needs MPRIS Addon)",
            "Songbird",
        ),
        ("last tested with v0.3.3.9 - Amarok 2", "Amarok 2"),
        (
            "last tested with v0.3.4.2 - qmmp                  (with MPRIS Plugin enabled)",
            "qmmp",
        ),
    ] {
        let names = g::latin_names_in(line);
        assert!(names.iter().any(|n| n == name), "{line}: {names:?}");
    }
    assert!(g::latin_names_in("Tested on XFCE - works fine for me")
        .iter()
        .all(|n| n != "works fine for me"));
    assert!(g::is_latin_word("screenlet") && g::is_latin_word("Screenlets"));
    let (out, seen) = mangle(NOWPLAYING, "NowPlaying (improved)", "brucelee");
    for name in ["Banshee", "Listen", "Songbird", "Abraca"] {
        assert!(out.contains(name), "{name}: {out}");
    }
    assert!(out.contains("Темы в комплекте:"), "{out}");
    assert!(!seen.iter().any(|s| s.contains("sudo apt-get")), "{seen:?}");
}

/// Source phrase fixes of the X→en leg (29.11.2026): «o tempo» is the
/// weather only next to the clock hour; elsewhere it stays time.
#[test]
fn source_phrase_fixes_only_where_tempo_is_the_weather() {
    let cases = [
        (
            "pt",
            "Este widget mostra a hora e o tempo na área de trabalho.",
            "Este widget mostra a hora e o clima na área de trabalho.",
        ),
        (
            "pt",
            "Mostra a hora, a data e o tempo da sua cidade.",
            "Mostra a hora, a data e o clima da sua cidade.",
        ),
        (
            "es",
            "Este widget muestra la hora y el tiempo en el escritorio.",
            "Este widget muestra la hora y el clima en el escritorio.",
        ),
        (
            "it",
            "Questo widget mostra l'ora e il tempo sul desktop.",
            "Questo widget mostra l'ora e il meteo sul desktop.",
        ),
        (
            "fr",
            "Affiche l'heure et le temps qu'il fait dans votre ville.",
            "Affiche l'heure et la météo dans votre ville.",
        ),
        (
            "fr",
            "L'heure et le temps sur le bureau.",
            "L'heure et la météo sur le bureau.",
        ),
        ("fr", "Le temps qu'il fait à Paris.", "La météo à Paris."),
    ];
    for (src, text, want) in cases {
        assert_eq!(
            g::apply_source_phrase_fixes(src, text),
            want,
            "{src}: {text}"
        );
    }
    // No false hits: «tempo» as time, a clock word too far away, the rule of
    // another language, Italian «ora» = «now».
    for (src, text) in [
        ("pt", "Não tenho tempo para configurar tudo, mas ficou lindo."),
        ("pt", "O tempo de carregamento do tema é muito longo."),
        ("pt", "Uma hora depois de instalar tudo, o painel ficou lento e o tempo de resposta piorou muito."),
        ("es", "No tengo tiempo para configurarlo todo."),
        ("it", "Non ho tempo per configurare tutto."),
        ("it", "Ora il tempo di avvio è più breve."),
        ("fr", "Je n'ai pas le temps de tout configurer."),
        ("es", "Este widget mostra a hora e o tempo."),
        ("en", "the time and o tempo hora"),
        // The clock word near, but «tempo» is not listed next to it (live:
        // «Через час погода отреагировала»).
        ("pt", "Uma hora depois o tempo de resposta piorou."),
        ("fr", "Depuis une heure, le temps de chargement est long."),
    ] {
        assert_eq!(g::apply_source_phrase_fixes(src, text), text, "{src}: {text}");
    }
    // English abbreviations are English only: French «le temps» is not
    // «temps» = temperatures.
    assert_eq!(
        g::prepare_for_engine("fr", "Je n'ai pas le temps."),
        "Je n'ai pas le temps."
    );
    assert_eq!(
        g::prepare_for_engine("en", "cpu temps and pics"),
        "cpu temperatures and pictures"
    );
}

/// The boot domain of English (29.11.2026, KDE Store comment «I thought
/// this boot was for plymouth, but it is made for plasma» → «этот ботинок
/// для плимута… для плазмы»): a boot next to the boot words is the boot
/// screen or the booting, a splash of a theme is the boot screen; a shoe
/// stays a shoe.
#[test]
fn english_boot_domain_source_fixes() {
    let cases = [
        (
            "I thought this boot was for plymouth, but it is made for plasma :(",
            "I thought this boot screen was for plymouth, but it is made for plasma :(",
        ),
        (
            "Boot splash for Plymouth with a spinning logo.",
            "Boot screen for Plymouth with a spinning logo.",
        ),
        (
            "The splash screen does not show up.",
            "The boot screen does not show up.",
        ),
        ("A Boot Splash Screen for KDE.", "A Boot screen for KDE."),
        ("The splash for plasma 6.", "The boot screen for plasma 6."),
        (
            "Works on boot but not on shutdown.",
            "Works during boot but not on shutdown.",
        ),
        (
            "Shown at boot, before the login screen.",
            "Shown during boot, before the login screen.",
        ),
        (
            "The boot takes too long with this theme.",
            "The booting takes too long with this theme.",
        ),
        (
            "The startup animation stutters.",
            "The boot animation stutters.",
        ),
        (
            "The bootloader theme for GRUB.",
            "The theme for the bootloader for GRUB.",
        ),
        (
            "A greeter theme for LightDM.",
            "A login screen theme for LightDM.",
        ),
        // The messenger in lower case (Cinnamon Spices «Send to telegram»).
        ("Send files to telegram", "Send files to Telegram"),
    ];
    for (text, want) in cases {
        assert_eq!(g::prepare_for_engine("en", text), want, "{text}");
    }
    // No false hits: shoes, a car-free «boot» without the domain, the
    // compounds already said right, a splash of colour or water, a
    // «greeter» outside a display manager, other source languages.
    for text in [
        "My boots are wet after the rain.",
        "He put on his leather boot and a jacket.",
        "This boot is too tight for my feet.",
        "A pair of boots.",
        "I like this boot.",
        "The boot screen is black after the update.",
        "This boot animation is beautiful.",
        "The boot logo is too small on my 4K screen.",
        "Reboot the computer after installing.",
        "A splash of colour on the panel theme.",
        "Water splash on the desktop wallpaper.",
        "Nice splash!",
        "The greeter at the door smiled.",
        "Change the boot order in the BIOS.",
        "He received a telegram from home.",
    ] {
        assert_eq!(g::prepare_for_engine("en", text), text, "{text}");
    }
    assert_eq!(
        g::prepare_for_engine("de", "Der boot splash ist schön."),
        "Der boot splash ist schön."
    );
    // The second pass hides the names under placeholders: the context is
    // looked up in the original sentence.
    assert_eq!(
        g::prepare_for_engine_in(
            "en",
            "I thought this boot was for __N0__, but it is made for __N1__ :(",
            "I thought this boot was for plymouth, but it is made for plasma :(",
        ),
        "I thought this boot screen was for __N0__, but it is made for __N1__ :("
    );
    assert_eq!(
        g::prepare_for_engine("en", "GRUB bootloader theme."),
        "Theme for the GRUB bootloader."
    );
}

/// Lower-case Plymouth and Plasma are the products in the boot domain
/// («made for plasma» → «для плазмы», 29.11.2026); a plasma ball or a
/// plasma TV is a word.
#[test]
fn lower_case_plymouth_and_plasma_are_names_in_context() {
    let names = |t: &str| g::latin_names_in(t);
    let has = |t: &str, n: &str| names(t).iter().any(|x| x == n);
    let text = "I thought this boot was for plymouth, but it is made for plasma :(";
    assert!(has(text, "plymouth"), "{:?}", names(text));
    assert!(has(text, "plasma"), "{:?}", names(text));
    assert!(has("It only works in plasma, not in gnome.", "plasma"));
    assert!(has("This works with plymouth.", "plymouth"));
    assert!(has("A splash theme for plasma.", "plasma"));
    // Kept in Latin, the lower-case name reads as the name in Russian.
    assert_eq!(
        g::canonical_spelling("Работает только в plasma, а не в gnome."),
        "Работает только в Plasma, а не в gnome."
    );
    assert_eq!(
        g::canonical_spelling("Тема для plymouth: /usr/share/plymouth/themes, plasma-desktop."),
        "Тема для Plymouth: /usr/share/plymouth/themes, plasma-desktop."
    );
    assert_eq!(
        g::canonical_spelling("Это работает с plymouth. Файл plasma.desktop."),
        "Это работает с Plymouth. Файл plasma.desktop."
    );
    for text in [
        "The plasma ball on my desk.",
        "My plasma TV broke, the theme looks fine.",
        "Blood plasma donation.",
        "It is made of plasma.",
    ] {
        assert!(!has(text, "plasma"), "{text}: {:?}", names(text));
    }
}

/// Fixes of the intermediate English (29.11.2026): each one fires only on
/// its source word in its context.
#[test]
fn pivot_english_fixes_need_their_source_word() {
    let cases = [
        (
            "pt",
            "A fonte é muito pequena e o fundo transparente fica ilegível.",
            "The source is very small and the transparent background is unreadable.",
            "The font is very small and the transparent background is unreadable.",
        ),
        (
            "pt",
            "As fontes são grandes demais.",
            "The sources are too big.",
            "The fonts are too big.",
        ),
        (
            "fr",
            "La police est trop petite et le fond transparent est illisible.",
            "the police are too small and the transparent background is unreadable.",
            "the font are too small and the transparent background is unreadable.",
        ),
        (
            "it",
            "Il carattere è troppo piccolo.",
            "the character is too small.",
            "the font is too small.",
        ),
        (
            "de",
            "Funktioniert nicht, die Uhr erscheint nicht in der Leiste.",
            "isn't working, the clock doesn't appear in the bar.",
            "isn't working, the clock doesn't appear in the panel.",
        ),
        (
            "pt",
            "Mostra a hora, a data e o tempo da sua cidade.",
            "Show the time, date and weather of your city.",
            "Shows the time, date and weather of your city.",
        ),
        (
            "es",
            "Muestra la hora y la fecha.",
            "show the time and date.",
            "shows the time and date.",
        ),
        (
            "pt",
            "Mostra a hora, a data e o tempo.",
            "Shows the time, date and climate.",
            "Shows the time, date and weather.",
        ),
        (
            "es",
            "La hora, la fecha y el tiempo.",
            "Time, date and climate.",
            "Time, date and weather.",
        ),
        (
            "fr",
            "Affiche l'heure et la météo.",
            "Display the time and weather.",
            "Displays the time and weather.",
        ),
        (
            "pl",
            "Ten widżet pokazuje godzinę i pogodę.",
            "this widget shows the hour and weather.",
            "this widget shows the time and weather.",
        ),
    ];
    for (src, source, english, want) in cases {
        assert_eq!(
            g::apply_pivot_english_fixes(src, source, english),
            want,
            "{src}: {source}"
        );
    }
    for (src, source, english) in [
        // «código fonte» is source code; a «fonte» without a text context.
        (
            "pt",
            "O código fonte está no GitHub, a letra é pequena.",
            "The source code is on GitHub, the lettering is small.",
        ),
        (
            "pt",
            "Qual é a fonte da imagem?",
            "What is the source of the image?",
        ),
        // The police of a French sentence about the police.
        ("fr", "La police est arrivée.", "The police arrived."),
        (
            "it",
            "Il carattere del personaggio è forte.",
            "The character of the character is strong.",
        ),
        // «Taskleiste» is another word, and «taskbar» is not «bar».
        ("de", "Passt zur Taskleiste.", "Fits the taskbar bar."),
        ("pt", "O widget mostra a hora.", "Show the time widget."),
        ("pt", "Mostra a hora.", "It shows the time."),
        ("fr", "A fonte é pequena.", "The source is small."),
        // «climate» is the weather only for a sentence about the clock.
        (
            "pt",
            "O tempo aqui tem um clima frio.",
            "The weather here has a cold climate.",
        ),
        (
            "fr",
            "Le widget affiche l'heure.",
            "Display the widget time.",
        ),
        ("pl", "Wrócę za godzinę.", "I'll be back in an hour."),
        (
            "de",
            "Die Leistung ist gut.",
            "The performance is good at the bar.",
        ),
    ] {
        assert_eq!(
            g::apply_pivot_english_fixes(src, source, english),
            english,
            "{src}: {source}"
        );
    }
}

/// «icons» → «иконы» (church icons) after the uk→en→ru chain (29.11.2026).
#[test]
fn icons_are_not_church_icons() {
    assert_eq!(
        apply_term_fixes(
            "en",
            "ru",
            "The theme is very beautiful, but the icons do not change.",
            "Тема очень красивая, но иконы не меняются."
        ),
        "Тема очень красивая, но значки не меняются."
    );
    // With a singular «icon» around, «иконы» may be its genitive: left alone.
    let source = "The color of the icon and the icons";
    assert_eq!(
        apply_term_fixes("en", "ru", source, "цвет иконы и иконы"),
        "цвет иконы и иконы"
    );
}

/// An AUR package description is translated like its comments: one card, one
/// behaviour. 29.11.2026 «Time based GNOME macOS Catalina wallpaper with real
/// scheludes» stayed English, without «show original», while the comments
/// under it were translated: the package name
/// `dynamic-wallpaper-catalina-gnome-timed-git` was guarded word by word,
/// «wallpaper» went to the engine as a placeholder, and the live model's
/// answer around it was rejected. A package identifier is guarded whole, as
/// a `snake_case` one is.
#[test]
fn package_name_parts_are_ordinary_words() {
    use rexon_core::translator::{is_package_identifier, mask_names};
    let name = "dynamic-wallpaper-catalina-gnome-timed-git";
    assert!(is_package_identifier(name));
    assert!(is_package_identifier("whitesur-gtk-theme"));
    assert!(is_package_identifier("gtk-engine-murrine2.0+git"));
    assert!(
        !is_package_identifier("Sweet-Mars"),
        "a title, not an identifier"
    );
    assert!(!is_package_identifier("conky"), "no hyphen");
    assert!(!is_package_identifier("Nordic KDE"));
    let masked = mask_names(
        "Time based GNOME macOS Catalina wallpaper with real schedules",
        &[name, "Stunkymonkey"],
    );
    for word in ["wallpaper", "timed", "dynamic"] {
        assert!(
            !masked.names.iter().any(|n| n == word),
            "«{word}» guarded: {masked:?}"
        );
    }
    // The name itself, written in the text, is still one guarded token.
    let masked = mask_names(&format!("Install {name} from the AUR"), &[name]);
    assert!(!masked.text.contains("wallpaper"), "{masked:?}");
}

/// OCS 2360555 «IRIX System Font» (deepspacewhine): font settings lines
/// «Menu: Bold italic 12 pt», «the IRIX terminal font», a Dolphin path with
/// «Custom font», «I'm not a fontsmith».
const IRIX: &str = include_str!("data/store_descriptions/ocs_2360555_irix_system_font.html");

/// A stand-in for the live model on the IRIX description: it answers the
/// carrier phrases the way the real `en→ru` model did (06.12.2026), loses
/// the carrier in one phrase, and logs what it saw.
struct IrixModel {
    seen: Mutex<Vec<String>>,
}

impl TranslateEngine for IrixModel {
    fn available(&self, src: &str, tgt: &str) -> bool {
        src == "en" && tgt == "ru"
    }
    fn translate_block(&self, _src: &str, _tgt: &str, block: &[&str]) -> Vec<String> {
        block
            .iter()
            .map(|s| {
                if let Ok(mut seen) = self.seen.lock() {
                    seen.push(s.to_string());
                }
                let answers: &[(&str, &str)] = &[
                    ("Together with the IRIX font", "Вместе со шрифтом IRIX"),
                    ("the Indigo Reality set", "набор Indigo Reality"),
                    // The carrier lost: the glue must ask the bare phrase again.
                    ("the Indigo Reality theme", "Indigo Reality"),
                    (
                        "the Indigo Reality sound theme",
                        "ундаментальная тема Indigo Reality",
                    ),
                ];
                for (en, ru) in answers {
                    if s.trim_end_matches(['(', ' ']) == *en {
                        return format!("{ru} (");
                    }
                }
                format!("«рус» {s}")
            })
            .collect()
    }
}

/// The IRIX description: style values and font settings lines have ready
/// forms, terms come back declined, the engine never sees the raw terms.
#[test]
fn irix_terms_come_back_as_russian_users_write_them() {
    let engine = IrixModel {
        seen: Mutex::new(Vec::new()),
    };
    let home = TempHome::new("irix");
    let mut cache = LiveCache::open(&home.0);
    let markup = store_description_html(IRIX);
    let done = te::translate_live_guarded(
        &markup,
        "ru_RU.UTF-8",
        &engine,
        &mut cache,
        &["IRIX System Font", "deepspacewhine"],
    );
    let out = done.text;
    for line in [
        "Обычный текст: обычный 12 pt",
        "Маленький: обычный 10 pt",
        "Панель инструментов: жирный 12 pt",
        "Меню: жирный курсив 12 pt",
        "Заголовок окна: жирный курсив 12 pt",
        "Вместе с терминальным шрифтом IRIX (",
        "набор значков Indigo Reality (",
    ] {
        assert!(
            out.contains(line),
            "no «{line}» in:\n{out}\nseen: {:#?}",
            engine.seen.lock().unwrap()
        );
    }
    // The lost carrier: the phrase was asked again as written, no half
    // substitution.
    assert!(
        out.contains("ундаментальная тема Indigo Reality ("),
        "{out}"
    );
    let seen = engine.seen.lock().unwrap().clone();
    for raw in ["terminal font", "Bold italic", "Regular 12", "fontsmith"] {
        assert!(
            !seen.iter().any(|s| s.contains(raw)),
            "the engine saw «{raw}»: {seen:#?}"
        );
    }
    assert!(
        seen.iter().any(|s| s.contains("not a font designer")),
        "{seen:#?}"
    );
}

/// The term fixes of font styles named in prose: «(regular, bold, italic,
/// bold italic)» → «(обычный, смелый, курсивный, смелый курсив)».
#[test]
fn font_styles_named_in_prose_get_their_russian_words() {
    let source =
        "Four of the files make up a whole font family (regular, bold, italic, bold italic).";
    let fixed = apply_term_fixes(
        "en",
        "ru",
        source,
        "Четыре из файлов составляют целое семейство шрифтов (обычный, смелый, курсивный, смелый курсив).",
    );
    assert!(
        fixed.contains("(обычный, жирный, курсивный, жирный курсив)"),
        "{fixed}"
    );
    let fixed = apply_term_fixes("en", "ru", "Menu: Bold italic", "Меню: Смелый курс");
    assert_eq!(fixed, "Меню: Жирный курсив");
    // Not a font: «regular updates», «a bold move».
    let fixed = apply_term_fixes("en", "ru", "Regular updates.", "Регулярные обновления.");
    assert_eq!(fixed, "Регулярные обновления.");
    let fixed = apply_term_fixes("en", "ru", "A bold move.", "Смелый шаг.");
    assert_eq!(fixed, "Смелый шаг.");
    // Batman conky theme (OCS 2366693): «redacted» hides, it does not edit.
    let fixed = apply_term_fixes(
        "en",
        "ru",
        "screenshots redacted my location",
        "скриншоты отредактировали мое местоположение",
    );
    assert_eq!(fixed, "скриншоты скрыли мое местоположение");
}
