//! The glossary of description translation: how a NAME or a TERM is written
//! in Russian, decided by one yardstick — **how Russian users write it**.
//!
//! Not «every Latin word stays Latin», and not «translate everything». Each
//! entry answers the question «what would a Russian text about Linux looks,
//! a Russian film or game write here?», and the answer puts it into one of
//! the categories below:
//!
//! 1. **Latin in Russian** ([`LATIN_NAMES`]) — technologies, programs,
//!    brands, fonts, desktop components that Russian texts write in Latin:
//!    Steam, Vulkan, KWin, Wayland, Lua, Cairo, Share Tech Mono, Orbitron.
//!    They go under a placeholder and come back byte for byte; a spelling
//!    with lost inner capitals (`Kwin`) comes back canonical (`KWin`).
//! 2. **An established Russian name** ([`ESTABLISHED_NAMES`]) — characters
//!    and fictional places as Russian dubbing, books and game localizations
//!    call them: «Мистер Фриз», «Готэм», «Харли Квинн», «Женщина-кошка».
//!    The engine translates them (it declines them properly), and the
//!    glossary fixes what it gets wrong: a literal translation («Мистер
//!    Заморозка»), a transcription of its own («Куинн»), a lower-case
//!    letter («пингвин»), or a name left in Latin.
//! 3. **A Cyrillic term** ([`GLOSSARY_TERM_FIXES`]) — loanwords and terms that
//!    live in Russian in Cyrillic: композитор (compositor), разрешение экрана
//!    (resolution), драйвер (driver), расположение (layout). The engine's
//!    wrong word is replaced by the right one in the same grammatical form
//!    (the [`crate::translator::TermFix`] mechanism).
//! 4. **Ready labels** ([`SEGMENT_GLOSSARY`]) — whole short headings and
//!    labels that the engine translates out of context («Requirements» →
//!    «Требования к требованиям», «Moon phases» → «Инопланетные фазы»).
//!    Such a segment does not go to the engine at all.
//!
//! Next to the lists lives the guess for names that cannot be in any list
//! ([`latin_names_in`]): a chain of Capitalized words in the middle of
//! English prose («Threat Level», «Gotham Watch» — labels of the widget the
//! person will see in Latin on the screen) is a name, not prose.
//!
//! Where this lives and why: the decisions about names were already in
//! [`crate::translator`] (the placeholder trick, the term fix mechanism),
//! and this module only holds the DATA by the yardstick above plus the guess.
//! Adding an entry: pick the category by the yardstick, add the entry and a
//! line to `tests/store_description_translation.rs`.

use crate::translator::{TermFix, TermForm};

// i18n-exempt-begin: translation glossary data — target-language words the
// machine translation is checked and fixed against, not interface text.

// ── 1. Latin in Russian ────────────────────────────────────────────────────

/// Names Russian texts write in Latin — beyond the core's lists
/// (`translator::PRODUCT_NAMES`, desktops, distributions), which follow the
/// same rule. The spelling is CANONICAL: it is what comes back for a
/// spelling with lost inner capitals.
///
/// Multi-word entries (fonts mostly) are guarded as a whole chain.
pub const LATIN_NAMES: &[&str] = &[
    // Programming languages, libraries, graphics and sound stacks.
    "Lua",
    "Cairo",
    "Python",
    "Bash",
    "Zsh",
    "Rust",
    "OpenGL",
    "Vulkan",
    "Mesa",
    "Xorg",
    "X11",
    "XWayland",
    "PipeWire",
    "PulseAudio",
    "ALSA",
    "systemd",
    "sysfs",
    "procfs",
    "D-Bus",
    "Flatpak",
    "AppImage",
    // Window managers, compositors, desktop components (KDE, GNOME and others).
    "KWin",
    "Mutter",
    "Muffin",
    "Picom",
    "Compiz",
    "Openbox",
    "Fluxbox",
    "i3",
    "Sway",
    "Hyprland",
    "Conky",
    "Kirigami",
    "KRunner",
    "Breeze",
    "Adwaita",
    "Kvantum",
    "Latte",
    "Polybar",
    "Waybar",
    "Rofi",
    "Neofetch",
    "Fastfetch",
    "Alacritty",
    "Kitty",
    "Plank",
    "Docky",
    "Cairo-Dock",
    // Games Russian localizations keep in Latin.
    "Skyrim",
    "Oblivion",
    "Morrowind",
    "Fallout",
    "Minecraft",
    "Steam Deck",
    // Distribution editions and distributions written in Latin.
    "Workstation",
    "Silverblue",
    "Kinoite",
    "Regata OS",
    "RegataOS",
    "Solaar",
    "Lutris",
    // Developer jargon Russian texts keep in Latin.
    "TODO",
    "TODOs",
    "FIXME",
    // Services and programs.
    "Gmail",
    "Zotero",
    "Calcurse",
    "Thunar",
    "Nemo",
    "Caja",
    "Rhythmbox",
    "Clementine",
    "Strawberry",
    // Brands and hardware.
    "NVIDIA",
    "AMD",
    "Intel",
    "Radeon",
    "GeForce",
    "Ryzen",
    "Raspberry",
    // Fonts.
    "Orbitron",
    "Roboto",
    "Cantarell",
    "Iosevka",
    "Noto",
    "Montserrat",
    "Lato",
    "DejaVu",
    "Share Tech Mono",
    "Share Tech",
    "JetBrains Mono",
    "Fira Code",
    "Fira Sans",
    "Fira Mono",
    "Source Code Pro",
    "Source Sans Pro",
    "Font Awesome",
    "Nerd Fonts",
    "Nerd Font",
    "Noto Sans",
    "Noto Serif",
    "Noto Color Emoji",
    "Ubuntu Mono",
    "DejaVu Sans",
    "DejaVu Sans Mono",
    "Liberation Sans",
    "Liberation Mono",
    "Roboto Mono",
    "Hack Nerd Font",
    "Open Sans",
    // Services written in Latin in Russian texts (the case of the author's
    // spelling does not matter for multi-word entries).
    "Conky Studio",
    "Conky Manager",
    "Buy Me a Coffee",
    "OpenWeatherMap",
    "OpenWeather",
    "Ko-fi",
    "Patreon",
    "PayPal",
    "Liberapay",
    "Launchpad",
];

/// Names that are never an English word, so they are names in ANY case:
/// authors write «a conky widget», «the github repo», «tested on kwin».
/// The live model turned «a conky widget» into «бонрекидный виджет» and
/// «github repo» into «гитуб репо» (OCS 2347645, 28.11). A word that IS
/// English (`Mate`, `Unity`, `Breeze`, `Kitty`, `Rust`) must not be here.
/// The canonical spelling comes back in the translation (`conky` → `Conky`).
pub const LATIN_ANY_CASE: &[&str] = &[
    "Conky",
    "KWin",
    "Picom",
    "Compiz",
    "PipeWire",
    "PulseAudio",
    "systemd",
    "sysfs",
    "Neofetch",
    "Fastfetch",
    "Flatpak",
    "Calcurse",
    "Zotero",
    "playerctl",
    "xmlstarlet",
    "Polybar",
    "Waybar",
    "Hyprland",
    "GitHub",
    "GitLab",
    "Kvantum",
    "Plasmoid",
    "KDE",
    "GNOME",
    "XFCE",
    "Wayland",
    "Xorg",
    "Vulkan",
    "OpenGL",
    "NVIDIA",
    "OpenWeatherMap",
    "OpenWeather",
    "Gmail",
    "Solaar",
    "Lutris",
    "RegataOS",
    // A widget engine: «screenlet» became «скриншот», «скринлет»,
    // «скринрей» in one text (OCS 1006310, 29.11.2026).
    "Screenlets",
    "Screenlet",
];

/// Whether `found` is a one-word [`LATIN_NAMES`] entry: as written, ALL
/// CAPS, or Capitalized (the core's case rule, `name_casing_matches`); an
/// entry of [`LATIN_ANY_CASE`] — in any case.
pub fn is_latin_word(found: &str) -> bool {
    LATIN_ANY_CASE.iter().any(|n| n.eq_ignore_ascii_case(found))
        || LATIN_NAMES.iter().filter(|n| !n.contains(' ')).any(|n| {
            crate::translator::name_casing_matches(n, found)
                || n.eq_ignore_ascii_case(found) && has_inner_capital(n)
        })
}

/// `KWin`, `PipeWire`, `OpenGL` — a capital after the first letter.
fn has_inner_capital(name: &str) -> bool {
    name.chars().skip(1).any(char::is_uppercase)
}

/// The canonical spelling of a [`LATIN_NAMES`] word whose inner capitals
/// were lost (`Kwin` → `KWin`, `Pipewire` → `PipeWire`), or `None`.
pub fn canonical_latin_word(found: &str) -> Option<&'static str> {
    LATIN_ANY_CASE
        .iter()
        .chain(LATIN_NAMES.iter())
        .find(|n| {
            // Only a camel-case spelling is restored (`KWin`, `GitHub`,
            // `PipeWire`): an author's `Gnome`/`kde` stays as written — the
            // acronyms are recognized in any case, and the author's text is
            // returned verbatim.
            !n.contains(' ')
                && has_inner_capital(n)
                && n.chars().any(char::is_lowercase)
                && n.eq_ignore_ascii_case(found)
                && **n != found
        })
        .copied()
}

/// Restore canonical spellings of Latin names in a translation (`Kwin` →
/// `KWin`). Technical text (paths, code) is not touched.
pub fn canonical_spelling(translated: &str) -> String {
    let tech = crate::translator::technical_spans(translated);
    let mut out = String::with_capacity(translated.len());
    let mut copied = 0usize;
    for (s, e) in latin_runs(translated) {
        if tech.iter().any(|(a, b)| s < *b && e > *a) {
            continue;
        }
        // A piece of a compound token (`gnome-session-quit`, `kwin_x11`,
        // `org.kde.kwin`) is a command or an id, not the name.
        let glued = |c: Option<char>| c.is_some_and(|c| "-_./".contains(c));
        // A full stop is glue only inside a token (`org.kde`), not at the end
        // of a sentence («работает с plymouth.»).
        let mut after = translated[e..].chars();
        let glued_after = match after.next() {
            Some('.') => after.next().is_some_and(char::is_alphanumeric),
            c => glued(c),
        };
        if glued(translated[..s].chars().next_back()) || glued_after {
            continue;
        }
        let found = &translated[s..e];
        let proper = || {
            // A lower-case product name kept in Latin by
            // [`LOWER_CASE_NAMES_IN_CONTEXT`] («для plasma») is the proper
            // name in a Russian sentence: «для Plasma».
            LOWER_CASE_NAMES_IN_CONTEXT
                .iter()
                .find(|(n, _)| *n == found)
                .and_then(|(n, _)| {
                    crate::translator::PRODUCT_NAMES
                        .iter()
                        .find(|p| p.eq_ignore_ascii_case(n))
                })
                .copied()
        };
        if let Some(canonical) = canonical_latin_word(found).or_else(proper) {
            out.push_str(&translated[copied..s]);
            out.push_str(canonical);
            copied = e;
        }
    }
    out.push_str(&translated[copied..]);
    out
}

// ── 2. Established Russian names ───────────────────────────────────────────

/// A name with an established Russian form.
#[derive(Debug, Clone, Copy)]
pub struct EstablishedName {
    /// The English spelling, case-sensitive («Penguin», not «penguin» —
    /// the lower-case word is a bird and is translated as a word).
    pub en: &'static str,
    /// The Russian name in the nominative — what replaces a name the engine
    /// left in Latin.
    pub ru: &'static str,
    /// The genitive — for a compound the engine left in Latin
    /// («Batman-themed» → «в стиле Бэтмена»).
    pub genitive: &'static str,
    /// The engine's wrong forms → the right ones (same case and number).
    /// A lower-case spelling of the right form is listed too: a name is
    /// written with a capital.
    pub forms: &'static [TermForm],
}

/// Characters and places by the Russian dubbing of the films and the
/// Russian localization of the games (Batman: Arkham, 1C-SoftClub;
/// Warner Bros. film releases): the forms Russian fans know.
pub const ESTABLISHED_NAMES: &[EstablishedName] = &[
    EstablishedName {
        en: "Batman",
        ru: "Бэтмен",
        genitive: "Бэтмена",
        forms: &[
            TermForm::Word("бэтмен", "Бэтмен"),
            TermForm::Word("бэтмена", "Бэтмена"),
            TermForm::Word("бэтмену", "Бэтмену"),
            TermForm::Word("бэтменом", "Бэтменом"),
            TermForm::Word("бэтмене", "Бэтмене"),
            TermForm::Word("бэтман", "Бэтмен"),
            TermForm::Word("бэтмана", "Бэтмена"),
            TermForm::Word("бэтману", "Бэтмену"),
            TermForm::Word("бэтманом", "Бэтменом"),
            TermForm::Word("бэтмане", "Бэтмене"),
            TermForm::Word("бетмен", "Бэтмен"),
            TermForm::Word("бетмена", "Бэтмена"),
        ],
    },
    EstablishedName {
        en: "Joker",
        ru: "Джокер",
        genitive: "Джокера",
        forms: &[
            TermForm::Word("джокер", "Джокер"),
            TermForm::Word("джокера", "Джокера"),
            TermForm::Word("джокеру", "Джокеру"),
            TermForm::Word("джокером", "Джокером"),
            TermForm::Word("джокере", "Джокере"),
        ],
    },
    EstablishedName {
        en: "Harley Quinn",
        ru: "Харли Квинн",
        genitive: "Харли Квинн",
        forms: &[
            TermForm::Word("куинн", "Квинн"),
            TermForm::Word("квинн", "Квинн"),
            TermForm::Word("куин", "Квинн"),
            TermForm::Word("харли", "Харли"),
        ],
    },
    EstablishedName {
        en: "Bane",
        ru: "Бэйн",
        genitive: "Бэйна",
        forms: &[
            TermForm::Word("бэйн", "Бэйн"),
            TermForm::Word("бэйна", "Бэйна"),
            TermForm::Word("бэйну", "Бэйну"),
            TermForm::Word("бэйном", "Бэйном"),
            TermForm::Word("бейн", "Бэйн"),
            TermForm::Word("бейна", "Бэйна"),
            TermForm::Word("бейну", "Бэйну"),
            TermForm::Word("бейном", "Бэйном"),
        ],
    },
    EstablishedName {
        en: "Mr. Freeze",
        ru: "Мистер Фриз",
        genitive: "Мистера Фриза",
        forms: &[
            TermForm::Phrase("мистер заморозка", "Мистер Фриз"),
            TermForm::Phrase("мистера заморозки", "Мистера Фриза"),
            TermForm::Phrase("мистера заморозка", "Мистера Фриза"),
            TermForm::Phrase("мистер замораживание", "Мистер Фриз"),
            TermForm::Phrase("мистера замораживания", "Мистера Фриза"),
            TermForm::Phrase("мистер мороз", "Мистер Фриз"),
            TermForm::Phrase("мистера мороза", "Мистера Фриза"),
            TermForm::Phrase("мистер фриз", "Мистер Фриз"),
            TermForm::Phrase("мистера фриза", "Мистера Фриза"),
            TermForm::Phrase("г-н заморозка", "Мистер Фриз"),
            TermForm::Phrase("господин заморозка", "Мистер Фриз"),
        ],
    },
    EstablishedName {
        en: "Penguin",
        ru: "Пингвин",
        genitive: "Пингвина",
        forms: &[
            TermForm::Word("пингвин", "Пингвин"),
            TermForm::Word("пингвина", "Пингвина"),
            TermForm::Word("пингвину", "Пингвину"),
            TermForm::Word("пингвином", "Пингвином"),
            TermForm::Word("пингвине", "Пингвине"),
        ],
    },
    EstablishedName {
        en: "Riddler",
        ru: "Загадочник",
        genitive: "Загадочника",
        forms: &[
            TermForm::Word("загадочник", "Загадочник"),
            TermForm::Word("загадочника", "Загадочника"),
            TermForm::Word("загадочнику", "Загадочнику"),
            TermForm::Word("загадочником", "Загадочником"),
            TermForm::Word("риддлер", "Загадочник"),
            TermForm::Word("риддлера", "Загадочника"),
        ],
    },
    EstablishedName {
        en: "Poison Ivy",
        ru: "Ядовитый Плющ",
        genitive: "Ядовитого Плюща",
        forms: &[
            TermForm::Phrase("ядовитый плющ", "Ядовитый Плющ"),
            TermForm::Phrase("ядовитого плюща", "Ядовитого Плюща"),
            TermForm::Phrase("ядовитому плющу", "Ядовитому Плющу"),
            TermForm::Phrase("ядовитым плющом", "Ядовитым Плющом"),
        ],
    },
    EstablishedName {
        en: "Catwoman",
        ru: "Женщина-кошка",
        genitive: "Женщины-кошки",
        forms: &[
            // `-кошка` is a separate letter run; its case is already right.
            TermForm::Word("женщина", "Женщина"),
            TermForm::Word("женщины", "Женщины"),
            TermForm::Word("женщине", "Женщине"),
            TermForm::Word("женщину", "Женщину"),
            TermForm::Word("женщиной", "Женщиной"),
        ],
    },
    EstablishedName {
        en: "Gotham",
        ru: "Готэм",
        genitive: "Готэма",
        forms: &[
            TermForm::Word("готэм", "Готэм"),
            TermForm::Word("готэма", "Готэма"),
            TermForm::Word("готэму", "Готэму"),
            TermForm::Word("готэмом", "Готэмом"),
            TermForm::Word("готэме", "Готэме"),
            TermForm::Word("готам", "Готэм"),
            TermForm::Word("готама", "Готэма"),
            TermForm::Word("готем", "Готэм"),
            TermForm::Word("готема", "Готэма"),
        ],
    },
    EstablishedName {
        en: "Iron Man",
        ru: "Железный человек",
        genitive: "Железного человека",
        forms: &[
            TermForm::Phrase("железный человек", "Железный человек"),
            TermForm::Phrase("железного человека", "Железного человека"),
            TermForm::Phrase("железному человеку", "Железному человеку"),
            TermForm::Phrase("железным человеком", "Железным человеком"),
        ],
    },
    EstablishedName {
        en: "Superman",
        ru: "Супермен",
        genitive: "Супермена",
        forms: &[
            TermForm::Word("супермен", "Супермен"),
            TermForm::Word("супермена", "Супермена"),
            TermForm::Word("супермену", "Супермену"),
            TermForm::Word("суперменом", "Суперменом"),
        ],
    },
    EstablishedName {
        en: "Spider-Man",
        ru: "Человек-паук",
        genitive: "Человека-паука",
        forms: &[
            TermForm::Word("человек", "Человек"),
            TermForm::Word("человека", "Человека"),
            TermForm::Word("человеку", "Человеку"),
            TermForm::Word("человеком", "Человеком"),
        ],
    },
    EstablishedName {
        en: "Two-Face",
        ru: "Двуликий",
        genitive: "Двуликого",
        forms: &[
            TermForm::Word("двуликий", "Двуликий"),
            TermForm::Word("двуликого", "Двуликого"),
            TermForm::Word("двуликому", "Двуликому"),
            TermForm::Word("двуличный", "Двуликий"),
        ],
    },
    EstablishedName {
        en: "Scarecrow",
        ru: "Пугало",
        genitive: "Пугала",
        forms: &[
            TermForm::Word("пугало", "Пугало"),
            TermForm::Word("пугала", "Пугала"),
            TermForm::Word("чучело", "Пугало"),
            TermForm::Word("чучела", "Пугала"),
        ],
    },
    // The Elder Scrolls V: Skyrim, Russian localization (1C-SoftClub).
    EstablishedName {
        en: "Dovahkiin",
        ru: "Довакин",
        genitive: "Довакина",
        forms: &[
            TermForm::Word("довакин", "Довакин"),
            TermForm::Word("довакина", "Довакина"),
            TermForm::Word("довакину", "Довакину"),
            TermForm::Word("довакином", "Довакином"),
            TermForm::Word("довахкин", "Довакин"),
            TermForm::Word("довахкиин", "Довакин"),
        ],
    },
    EstablishedName {
        en: "Arkham",
        ru: "Аркхем",
        genitive: "Аркхема",
        forms: &[
            TermForm::Word("аркхем", "Аркхем"),
            TermForm::Word("аркхема", "Аркхема"),
            TermForm::Word("аркхэм", "Аркхем"),
            TermForm::Word("аркхам", "Аркхем"),
            TermForm::Word("аркхама", "Аркхема"),
        ],
    },
];

/// The established entry for `name` (exact English spelling), if any.
pub fn established_name(name: &str) -> Option<&'static EstablishedName> {
    ESTABLISHED_NAMES.iter().find(|n| n.en == name)
}

/// Whether `word` is one word of an established name («Batman», «Joker»,
/// «Harley»): such a word must not be guarded in Latin, even when it is
/// part of the item name («Batman conky theme»).
pub fn is_established_word(word: &str) -> bool {
    ESTABLISHED_NAMES.iter().any(|n| {
        n.en == word
            || n.en
                .split([' ', '.'])
                .filter(|w| !w.is_empty())
                .any(|w| w == word && w.len() >= 3 && w != "Man")
    })
}

/// Whether the source sentence has `name` as a whole word (case-sensitive),
/// outside technical text (a path `~/.config/conky/Batman/` is not a name).
fn source_has_name(source: &str, name: &str) -> bool {
    !free_occurrences(source, name).is_empty()
}

/// Positions of `name` in `text` as a whole word, outside technical spans.
fn free_occurrences(text: &str, name: &str) -> Vec<usize> {
    let tech = crate::translator::technical_spans(text);
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(rel) = text[from..].find(name) {
        let at = from + rel;
        let end = at + name.len();
        let before = text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after = text[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before && after && !tech.iter().any(|(a, b)| at < *b && end > *a) {
            out.push(at);
        }
        from = at + name.chars().next().map_or(1, char::len_utf8);
    }
    out
}

/// Fix established names in a translation: for every name of
/// [`ESTABLISHED_NAMES`] the source sentence has, the engine's wrong forms
/// become the established ones, and a name left in Latin becomes the
/// Russian nominative.
pub fn apply_established_names(src: &str, tgt: &str, source: &str, translated: &str) -> String {
    if src != "en" || tgt != "ru" {
        return translated.to_string();
    }
    let mut out = translated.to_string();
    for name in ESTABLISHED_NAMES
        .iter()
        .filter(|n| source_has_name(source, n.en))
    {
        let fix = TermFix {
            src: "en",
            tgt: "ru",
            source_words: &[],
            gate: |_| true,
            forms: name.forms,
            collapse_repeats: false,
        };
        out = crate::translator::apply_term_fix(&fix, &out);
        // A name the engine left in Latin. Not inside a longer Latin chain
        // («Gotham Watch» is a widget label guarded as a whole), and a
        // compound («Batman-themed») becomes «в стиле Бэтмена».
        let left = free_occurrences(&out, name.en);
        for at in left.into_iter().rev() {
            let end = at + name.en.len();
            let next_latin = out[end..]
                .strip_prefix(' ')
                .and_then(|r| r.chars().next())
                .is_some_and(|c| c.is_ascii_uppercase());
            let prev_latin = out[..at]
                .strip_suffix(' ')
                .and_then(|r| r.chars().next_back())
                .is_some_and(|c| c.is_ascii_alphabetic());
            if next_latin || prev_latin {
                continue;
            }
            let compound = STYLE_SUFFIXES
                .iter()
                .find(|suf| out[end..].starts_with(*suf));
            match compound {
                Some(suf) => {
                    out.replace_range(at..end + suf.len(), &format!("в стиле {}", name.genitive))
                }
                None => out.replace_range(at..end, name.ru),
            }
        }
    }
    out
}

/// English compound endings «in the style of X».
const STYLE_SUFFIXES: &[&str] = &[
    "-themed",
    "-style",
    "-styled",
    "-inspired",
    "-flavored",
    "-flavoured",
];

// ── 3. Cyrillic terms ──────────────────────────────────────────────────────

/// The sentence names font styles: «bold» or «regular» next to another
/// style word or to «font» — not «regular updates», «a bold design».
fn font_styles_named(source: &str) -> bool {
    let words: Vec<&str> = source
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let has = |w: &str| words.contains(&w);
    let styles = ["regular", "bold", "italic", "oblique", "italics"]
        .iter()
        .filter(|w| has(w))
        .count();
    styles >= 2 || has("font") || has("fonts") || has("typeface")
}

fn compositor_gate(_: &str) -> bool {
    true
}

/// `resolution` is the screen resolution unless the sentence is about
/// solving something.
fn screen_resolution(source: &str) -> bool {
    // Word starts, not substrings: «resolution» itself contains «solution».
    !source.split(|c: char| !c.is_alphanumeric()).any(|w| {
        ["issue", "conflict", "solution", "solve", "dispute", "bug"]
            .iter()
            .any(|p| w.starts_with(p))
    })
}

/// `driver` of a video card or the kernel, not a person driving.
fn device_driver(source: &str) -> bool {
    [
        "gpu", "nvidia", "amd", "intel", "graphic", "video", "kernel", "mesa", "vulkan", "card",
        "install",
    ]
    .iter()
    .any(|w| source.contains(w))
}

fn keyboard_layout(source: &str) -> bool {
    source.contains("layout") && source.contains("keyboard")
}

fn screen_layout(source: &str) -> bool {
    source.contains("layout") && !source.contains("keyboard")
}

/// Cyrillic terms of the «Linux looks» field — the engine's wrong word →
/// the word Russian users write. Applied after the engine together with
/// [`crate::translator::TERM_FIXES`] (one mechanism, one order).
pub const GLOSSARY_TERM_FIXES: &[TermFix] = &[
    // redact — «скрыть» (hide a private detail on a screenshot), not
    // «отредактировать»: «screenshots redacted my location» → «скриншоты
    // отредактировали мое местоположение» (OCS 2366693, 06.12.2026).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["redact"],
        gate: compositor_gate,
        forms: &[
            TermForm::Word("отредактировал", "скрыл"),
            TermForm::Word("отредактировала", "скрыла"),
            TermForm::Word("отредактировало", "скрыло"),
            TermForm::Word("отредактировали", "скрыли"),
            TermForm::Word("отредактирован", "скрыт"),
            TermForm::Word("отредактирована", "скрыта"),
            TermForm::Word("отредактировано", "скрыто"),
            TermForm::Word("отредактированы", "скрыты"),
            TermForm::ParticipleStem("отредактированн", "скрыт"),
        ],
        collapse_repeats: false,
    },
    // Font styles named in prose — «(regular, bold, italic, bold italic)»
    // → «(обычный, смелый, курсивный, смелый курсив)» (OCS 2360555,
    // 06.12.2026). Style VALUES («Bold Italic 12 pt») never get here: they
    // have a ready form ([`crate::translator_terms`]). «Жирный» has the
    // same endings as «смелый», so the engine's form is kept.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["bold"],
        gate: font_styles_named,
        forms: &[
            TermForm::Phrase("смелый курс", "жирный курсив"),
            TermForm::Phrase("смелый курсив", "жирный курсив"),
            TermForm::Phrase("смелый итальянский", "жирный курсив"),
            TermForm::ParticipleStem("смел", "жирн"),
        ],
        collapse_repeats: false,
    },
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["regular"],
        gate: font_styles_named,
        forms: &[TermForm::ParticipleStem("регулярн", "обычн")],
        collapse_repeats: false,
    },
    // applet — «апплет». The engine heard «appetite»: «Conky — это аппетит
    // для мониторинга рабочего стола» (OCS 2349781, 29.11.2026).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["applet"],
        gate: compositor_gate,
        forms: &[
            TermForm::Word("аппетит", "апплет"),
            TermForm::Word("аппетита", "апплета"),
            TermForm::Word("аппетиту", "апплету"),
            TermForm::Word("аппетитом", "апплетом"),
            TermForm::Word("аппетите", "апплете"),
            TermForm::Word("аппетиты", "апплеты"),
            TermForm::Word("аппетитов", "апплетов"),
        ],
        collapse_repeats: false,
    },
    // skin — «тема» (a Conky or player skin). The engine: «кожа». «Тема» is
    // feminine too, so the words agreeing with it stay right («эта кожа» →
    // «эта тема»); «скин» would break them (OCS 2349781, 29.11.2026).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["skin"],
        gate: compositor_gate,
        forms: &[
            TermForm::Word("кожа", "тема"),
            TermForm::Word("кожи", "темы"),
            TermForm::Word("коже", "теме"),
            TermForm::Word("кожу", "тему"),
            TermForm::Word("кожей", "темой"),
            TermForm::Word("кож", "тем"),
            TermForm::Word("кожам", "темам"),
            TermForm::Word("кожами", "темами"),
            TermForm::Word("кожах", "темах"),
        ],
        collapse_repeats: false,
    },
    // compositor — «композитор» (how Russian Linux texts call KWin, picom,
    // compton). The engine writes «составитель», «компоновщик».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["compositor", "compositing"],
        gate: compositor_gate,
        forms: &[
            TermForm::Word("составитель", "композитор"),
            TermForm::Word("составителя", "композитора"),
            TermForm::Word("составителю", "композитору"),
            TermForm::Word("составителем", "композитором"),
            TermForm::Word("составителе", "композиторе"),
            TermForm::Word("составители", "композиторы"),
            TermForm::Word("составителей", "композиторов"),
            TermForm::Word("компоновщик", "композитор"),
            TermForm::Word("компоновщика", "композитора"),
            TermForm::Word("компоновщику", "композитору"),
            TermForm::Word("компоновщиком", "композитором"),
            TermForm::Word("наборщик", "композитор"),
            TermForm::Word("наборщика", "композитора"),
        ],
        collapse_repeats: false,
    },
    // resolution — «разрешение экрана». The engine: «решение».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["resolution"],
        gate: screen_resolution,
        forms: &[
            TermForm::Word("решение", "разрешение экрана"),
            TermForm::Word("решения", "разрешения экрана"),
            TermForm::Word("решению", "разрешению экрана"),
            TermForm::Word("решением", "разрешением экрана"),
            TermForm::Word("решении", "разрешении экрана"),
            TermForm::Word("решений", "разрешений экрана"),
            TermForm::Word("резолюция", "разрешение экрана"),
            TermForm::Word("резолюции", "разрешения экрана"),
        ],
        collapse_repeats: false,
    },
    // driver — «драйвер». The engine: «водитель».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["driver"],
        gate: device_driver,
        forms: &[
            TermForm::Word("водитель", "драйвер"),
            TermForm::Word("водителя", "драйвера"),
            TermForm::Word("водителю", "драйверу"),
            TermForm::Word("водителем", "драйвером"),
            TermForm::Word("водители", "драйверы"),
            TermForm::Word("водителей", "драйверов"),
        ],
        collapse_repeats: false,
    },
    // keyboard layout — «раскладка» (same gender and declension as the
    // engine's «планировка», so agreeing words stay right).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["layout"],
        gate: keyboard_layout,
        forms: &[
            TermForm::Word("планировка", "раскладка"),
            TermForm::Word("планировки", "раскладки"),
            TermForm::Word("планировку", "раскладку"),
            TermForm::Word("планировкой", "раскладкой"),
            TermForm::Word("планировке", "раскладке"),
        ],
        collapse_repeats: false,
    },
    // layout of a widget or a screen — «расположение». The gender differs
    // («планировка» feminine, «расположение» neuter), so only where nothing
    // agrees with the noun: before «по умолчанию» and after a preposition.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["layout"],
        gate: screen_layout,
        forms: &[
            TermForm::Phrase("планировка по умолчанию", "расположение по умолчанию"),
            TermForm::Phrase("планировки по умолчанию", "расположения по умолчанию"),
            TermForm::Phrase("макет по умолчанию", "расположение по умолчанию"),
            TermForm::Phrase("макета по умолчанию", "расположения по умолчанию"),
            TermForm::AfterPreposition("планировки", "расположения"),
            TermForm::AfterPreposition("планировке", "расположении"),
            TermForm::AfterPreposition("планировкой", "расположением"),
            TermForm::AfterPreposition("макета", "расположения"),
            TermForm::AfterPreposition("макете", "расположении"),
        ],
        collapse_repeats: false,
    },
    // Moon phases — «фазы Луны».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["moon"],
        gate: |s| {
            s.contains("moon phase")
                || s.contains("lunar phase")
                || s.contains("phases of the moon")
        },
        forms: &[
            TermForm::Phrase("инопланетные фазы", "фазы Луны"),
            TermForm::Phrase("лунные фазы", "фазы Луны"),
            TermForm::Phrase("фазы луны", "фазы Луны"),
        ],
        collapse_repeats: false,
    },
    // script — «скрипт» (how Russian users call a shell script). The engine:
    // «сценарий». «сценарии» is both plural and prepositional — only after
    // a preposition.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["script"],
        gate: |s| !s.contains("film") && !s.contains("movie"),
        forms: &[
            TermForm::Word("сценарий", "скрипт"),
            TermForm::Word("сценария", "скрипта"),
            TermForm::Word("сценарию", "скрипту"),
            TermForm::Word("сценарием", "скриптом"),
            TermForm::Word("сценариев", "скриптов"),
            TermForm::Word("сценариям", "скриптам"),
            TermForm::Word("сценариями", "скриптами"),
            TermForm::AfterPreposition("сценарии", "скрипте"),
            TermForm::Word("сценарии", "скрипты"),
        ],
        collapse_repeats: false,
    },
    // optional — «необязательный». The engine: «альтернативный».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["optional"],
        gate: |_| true,
        forms: &[
            TermForm::ParticipleStem("альтернативн", "необязательн"),
            TermForm::Word("альтернативно", "необязательно"),
        ],
        collapse_repeats: false,
    },
    // repo — «репозиторий»: «github repo» → «репозиторий на GitHub». The
    // engine leaves the slang «репо» and puts it after the name.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["repo"],
        gate: |_| true,
        forms: &[
            TermForm::Phrase("github репо", "репозиторий на GitHub"),
            TermForm::Phrase("репо github", "репозиторий на GitHub"),
            TermForm::Phrase("gitlab репо", "репозиторий на GitLab"),
            TermForm::Phrase("репо gitlab", "репозиторий на GitLab"),
            TermForm::Word("репо", "репозиторий"),
            TermForm::Word("репозиторий", "репозиторий"),
        ],
        collapse_repeats: false,
    },
    // guide — «инструкция» (a how-to), not «гид» (a person). The genders
    // differ, so after a preposition the oblique form, the rest by case.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["guide"],
        gate: |_| true,
        forms: &[
            TermForm::AfterPreposition("гида", "инструкции"),
            TermForm::AfterPreposition("гиде", "инструкции"),
            TermForm::AfterPreposition("гиду", "инструкции"),
            TermForm::AfterPreposition("гидом", "инструкцией"),
            TermForm::Word("гид", "инструкция"),
            TermForm::Word("гида", "инструкцию"),
            TermForm::Word("гидом", "инструкцией"),
            TermForm::Word("гиды", "инструкции"),
            TermForm::Word("гидов", "инструкций"),
        ],
        collapse_repeats: false,
    },
    // launcher — «кнопка запуска» (of a panel or a widget). The engine:
    // «пусковая установка» (a rocket launcher).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["launcher"],
        gate: |_| true,
        forms: &[
            TermForm::Phrase("пусковые установки", "кнопки запуска"),
            TermForm::Phrase("пусковых установок", "кнопок запуска"),
            TermForm::Phrase("пусковая установка", "кнопка запуска"),
            TermForm::Phrase("пусковой установки", "кнопки запуска"),
            TermForm::Phrase("пусковую установку", "кнопку запуска"),
            TermForm::Phrase("пусковыми установками", "кнопками запуска"),
        ],
        collapse_repeats: false,
    },
    // «Conky built with mouse events» — a program built with support of
    // mouse events, not «построен с мышиными событиями».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["mouse"],
        gate: |s| s.contains("mouse event"),
        forms: &[
            TermForm::Phrase(
                "построен с мышиными событиями",
                "собранный с поддержкой событий мыши",
            ),
            TermForm::Phrase(
                "построенный с мышиными событиями",
                "собранный с поддержкой событий мыши",
            ),
            TermForm::Phrase(
                "собран с мышиными событиями",
                "собранный с поддержкой событий мыши",
            ),
            TermForm::Phrase("с мышиными событиями", "с поддержкой событий мыши"),
            TermForm::Phrase("мышиные события", "события мыши"),
            TermForm::Phrase("мышиных событий", "событий мыши"),
        ],
        collapse_repeats: false,
    },
    // «Gmail support» — «поддержка Gmail», not «служба поддержки Gmail» (a
    // help desk). Only for a short feature line.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["support"],
        gate: |s| {
            s.split_whitespace().count() <= 4
                && !["team", "contact", "customer", "desk"]
                    .iter()
                    .any(|w| s.contains(w))
        },
        forms: &[
            TermForm::Phrase("служба поддержки", "поддержка"),
            TermForm::Phrase("службы поддержки", "поддержки"),
        ],
        collapse_repeats: false,
    },
    // «Use a + for spaces» — the engine copies the article as a Cyrillic
    // «а» and makes «spaces» outer space («для пространств»).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["space"],
        gate: |s| s.contains("for spaces") || s.contains("for space"),
        forms: &[
            TermForm::Phrase("используйте а", "используйте знак"),
            TermForm::Phrase("для пространств", "вместо пробелов"),
            TermForm::Phrase("для пространства", "вместо пробела"),
            TermForm::Phrase("для пробелов", "вместо пробелов"),
        ],
        collapse_repeats: false,
    },
    // «the look of X» — «облик», not «взгляд» (a glance).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["look"],
        gate: |s| s.contains("the look of") || s.contains("look and feel"),
        forms: &[
            TermForm::Word("взгляд", "облик"),
            TermForm::Word("взгляда", "облика"),
            TermForm::Word("взгляду", "облику"),
            TermForm::Word("взглядом", "обликом"),
        ],
        collapse_repeats: false,
    },
    // drop a folder into … — «положите», not «опустите»/«бросьте».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["drop"],
        // Not «drag and drop» — that is «перетащите» (TERM_FIXES).
        gate: |s| {
            !s.contains("drag")
                && ["folder", "into", "directory", "~/"]
                    .iter()
                    .any(|w| s.contains(w))
        },
        forms: &[
            TermForm::Word("опустите", "положите"),
            TermForm::Word("бросьте", "положите"),
            TermForm::Word("опустить", "положить"),
            TermForm::Word("бросить", "положить"),
            TermForm::Word("сбросьте", "положите"),
        ],
        collapse_repeats: false,
    },
    // «… and launch `start.sh`» — an instruction; the engine gives the noun «запуск».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["launch", "run"],
        gate: |s| {
            s.trim_end().ends_with("and launch")
                || s.trim_end().ends_with("and run")
                || s.contains("and launch ")
                || s.contains("and run ")
        },
        forms: &[
            TermForm::Phrase("и запуск", "и запустите"),
            TermForm::Phrase("и запустить", "и запустите"),
        ],
        collapse_repeats: false,
    },
    // «Extract X.tar.gz» — «Выписка из них …» (OCS 2287070): the engine read
    // `extract` as a noun («выписка»). Only for an archive in the sentence.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["extract"],
        gate: |s| {
            [".tar", ".zip", ".7z", ".rar", "archive"]
                .iter()
                .any(|a| s.contains(a))
        },
        forms: &[
            TermForm::Phrase("выписка из них", "распакуйте"),
            TermForm::Phrase("выписка из", "распакуйте"),
            TermForm::Word("выписка", "распакуйте"),
            TermForm::Word("выдержка", "распакуйте"),
        ],
        collapse_repeats: false,
    },
    // «X11/Wayland cursor theme» — the engine left «cursor» in Latin and
    // translated only «theme» (AUR skyrim-cursor-theme).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["cursor"],
        gate: |s| s.contains("cursor theme"),
        forms: &[
            TermForm::Phrase("cursor тема", "тема курсоров"),
            TermForm::Phrase("cursor темы", "темы курсоров"),
            TermForm::Phrase("cursor тему", "тему курсоров"),
        ],
        collapse_repeats: false,
    },
    // «now playing» — the media player's «сейчас играет», not «теперь играть сейчас».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["now"],
        gate: |s| s.contains("now playing"),
        forms: &[
            TermForm::Phrase("теперь играть сейчас", "сейчас играет"),
            TermForm::Phrase("теперь играет", "сейчас играет"),
            TermForm::Phrase("теперь играть", "сейчас играет"),
            TermForm::Phrase("сейчас играть", "сейчас играет"),
            TermForm::Phrase("сейчас играющий", "сейчас играет"),
        ],
        collapse_repeats: false,
    },
    // «bitcoin current price» — «текущий курс биткойна».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["bitcoin"],
        gate: |s| s.contains("price"),
        forms: &[
            TermForm::Phrase("биткойн текущая цена bitcoin", "текущий курс биткойна"),
            TermForm::Phrase("биткойн текущая цена", "текущий курс биткойна"),
            TermForm::Phrase("текущая цена биткойна", "текущий курс биткойна"),
            TermForm::Phrase("текущая цена bitcoin", "текущий курс биткойна"),
            TermForm::Phrase("bitcoin текущая цена", "текущий курс биткойна"),
        ],
        collapse_repeats: false,
    },
    // «storage usage» — «занятость хранилища», not «использование хранения».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["storage"],
        gate: |s| s.contains("storage usage"),
        forms: &[
            TermForm::Phrase("использование хранения", "занятость хранилища"),
            TermForm::Phrase("использования хранения", "занятости хранилища"),
        ],
        collapse_repeats: false,
    },
    // crash — «падать» (a program), not «разбиваться» (a car).
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["crash"],
        gate: |_| true,
        forms: &[
            TermForm::Word("разбивался", "падал"),
            TermForm::Word("разбивалась", "падала"),
            TermForm::Word("разбивается", "падает"),
            TermForm::Word("разбиваются", "падают"),
            TermForm::Word("разбился", "упал"),
            TermForm::Word("разбилась", "упала"),
            TermForm::Word("разбиться", "упасть"),
            TermForm::Word("разбиваться", "падать"),
            TermForm::Word("разбиваясь", "падая"),
            TermForm::Word("аварию", "падение"),
            TermForm::Word("аварии", "падения"),
            TermForm::Word("авария", "падение"),
        ],
        collapse_repeats: false,
    },
    // «Heads up» — «внимание», not «головы».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["heads"],
        gate: |s| s.contains("heads up") || s.contains("heads-up"),
        forms: &[
            TermForm::Phrase("головы для всех", "внимание всем"),
            TermForm::Phrase("головы вверх", "внимание"),
            TermForm::Phrase("головы до", "внимание"),
        ],
        collapse_repeats: false,
    },
    // «Inspired by» — the engine invents «инспрудирован».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["inspired"],
        gate: |_| true,
        forms: &[
            TermForm::Word("инспрудирован", "вдохновлён"),
            TermForm::Word("инспрудирована", "вдохновлена"),
            TermForm::ParticipleStem("инспрудированн", "вдохновлённ"),
            TermForm::Word("инспирирован", "вдохновлён"),
        ],
        collapse_repeats: false,
    },
    // icons — «иконы» (church icons), the nominative plural the engine
    // gives for a lone `icons` («the icons do not change» → «иконы не
    // меняются», uk→en→ru, 29.11.2026). Same gate as the «иконки» rule in
    // `translator::TERM_FIXES`: with a singular `icon` around, «иконы» may
    // be a genitive singular.
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["icons"],
        gate: |s| !s.split(|c: char| !c.is_alphanumeric()).any(|w| w == "icon"),
        forms: &[TermForm::Word("иконы", "значки")],
        collapse_repeats: false,
    },
    // requirements — the engine's echo «требования к требованиям».
    TermFix {
        src: "en",
        tgt: "ru",
        source_words: &["requirement"],
        gate: |_| true,
        forms: &[
            TermForm::Phrase("требования к требованиям", "требования"),
            TermForm::Phrase("требование к требованиям", "требования"),
        ],
        collapse_repeats: false,
    },
];

// ── 4. Ready labels ────────────────────────────────────────────────────────

/// Whole headings and labels (case-insensitive, without the trailing
/// colon) → their Russian form. The engine sees such a word without any
/// context and guesses: «Requirements» → «Требования к требованиям»,
/// «Install» → «Установить» (a heading is a noun: «Установка»).
pub const SEGMENT_GLOSSARY: &[(&str, &str)] = &[
    ("requirements", "Требования"),
    ("requirement", "Требование"),
    ("dependencies", "Зависимости"),
    ("install", "Установка"),
    ("installation", "Установка"),
    ("installing", "Установка"),
    ("how to install", "Как установить"),
    ("uninstall", "Удаление"),
    ("launch", "Запуск"),
    ("usage", "Использование"),
    ("features", "Возможности"),
    ("configuration", "Настройка"),
    ("customization", "Настройка"),
    ("customisation", "Настройка"),
    ("quick customization", "Быстрая настройка"),
    ("screenshots", "Снимки экрана"),
    ("screen size", "Размер экрана"),
    ("changelog", "Список изменений"),
    ("credits", "Благодарности"),
    ("license", "Лицензия"),
    ("notes", "Примечания"),
    ("troubleshooting", "Решение проблем"),
    ("known issues", "Известные проблемы"),
    ("moon phases", "Фазы Луны"),
    ("lunar phases", "Фазы Луны"),
    ("moon phase", "Фаза Луны"),
    ("run", "Запустите"),
    ("what it shows", "Что показывает"),
    ("vitals", "Основные показатели"),
    ("optional", "Необязательно"),
    ("music controls", "Управление музыкой"),
    ("music cover art display", "Показ обложки альбома"),
    ("cover art", "Обложка альбома"),
    ("weather and forecast", "Погода и прогноз"),
    ("calendar", "Календарь"),
    ("requires", "Требуется"),
    ("required", "Требуется"),
    ("note", "Примечание"),
    // Quality pass 29.11.2026: «Font Sources:» → «Источники:» (the engine
    // echoed «источники шрифта Источники»), «DISCLAIMER:» → «ОБ ОТКАЗ ОТ
    // ОТВЕТСТВЕННОСТИ», a lone «or» between two links stayed English.
    ("font source", "Источник шрифтов"),
    ("font sources", "Источники шрифтов"),
    ("fonts source", "Источники шрифтов"),
    ("fonts sources", "Источники шрифтов"),
    ("fonts", "Шрифты"),
    ("font", "Шрифт"),
    ("fonts used", "Используемые шрифты"),
    ("used fonts", "Используемые шрифты"),
    ("disclaimer", "Отказ от ответственности"),
    ("warning", "Предупреждение"),
    ("important", "Важно"),
    ("download", "Скачать"),
    ("included skins", "Темы в комплекте"),
    ("included themes", "Темы в комплекте"),
    ("supported players", "Поддерживаемые плееры"),
    ("known bugs", "Известные ошибки"),
    ("or", "или"),
    ("and", "и"),
];

/// Connectives that stand alone between two inline elements — «<i>a.sh</i>
/// or <i>b.sh</i>», «<b>PayPal</b> or <b>Buy me a coffee</b>» (OCS 1869486,
/// 29.11.2026: the «or» stayed English, it is too short for prose).
pub const LONE_CONNECTIVES: &[&str] = &["or", "and"];

/// Whether a text segment is a lone connective ([`LONE_CONNECTIVES`]).
pub fn is_lone_connective(text: &str) -> bool {
    LONE_CONNECTIVES.contains(&text.trim().to_lowercase().as_str())
}

/// The label a sentence starts with — «DISCLAIMER: this theme was made…»,
/// «Note: run it once» — when the glossary knows it: (the label's ready
/// Russian form with the colon and the space after it, the rest of the
/// sentence). The engine left «DISCLAIMER:» English (Ridge V2,
/// 29.11.2026); the rest goes to the engine without it.
pub fn leading_label<'a>(src: &str, tgt: &str, core: &'a str) -> Option<(String, &'a str)> {
    let colon = core.find(':')?;
    let label = &core[..colon];
    if label.split_whitespace().count() > 3 || label.trim().is_empty() {
        return None;
    }
    let rest = &core[colon + 1..];
    let gap = rest.len() - rest.trim_start().len();
    let body = rest.trim_start();
    if gap == 0 || !body.chars().any(char::is_alphabetic) {
        return None;
    }
    let ready = glossary_segment(src, tgt, &format!("{}:", label.trim_end()))?;
    Some((format!("{ready}{}", &rest[..gap]), body))
}

/// Names of desktop settings sections and their Russian names in MATE,
/// Cinnamon, GNOME and Xfce. The engine translated them by halves:
/// «Create an entry in "Startup aplications"» → «в "Startup приложения"»
/// (OCS 1115388, 29.11.2026). Spellings are lower case; authors' typos
/// that occur in live descriptions are listed as spellings too.
pub const SETTINGS_SECTIONS: &[(&[&str], &str)] = &[
    (
        &[
            "startup applications",
            "startup aplications",
            "startup apps",
            "startup programs",
        ],
        "Автозапуск",
    ),
    (&["session and startup"], "Сеансы и запуск"),
];

/// Settings section names found in `text`, as written (to be guarded as
/// names and replaced by [`settings_sections`] afterwards).
pub fn settings_section_names(text: &str) -> Vec<&str> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    // Lower-casing keeps byte offsets only when it keeps the length.
    if lower.len() != text.len() {
        return out;
    }
    for (spellings, _) in SETTINGS_SECTIONS {
        for sp in spellings.iter() {
            let mut from = 0;
            while let Some(at) = lower[from..].find(sp).map(|i| from + i) {
                let end = at + sp.len();
                let free = lower[..at]
                    .chars()
                    .next_back()
                    .is_none_or(|c| !c.is_alphanumeric())
                    && lower[end..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_alphanumeric());
                if free {
                    out.push(&text[at..end]);
                }
                from = end;
            }
        }
    }
    out
}

/// A settings section name the translation kept in Latin → its Russian
/// name ([`SETTINGS_SECTIONS`]).
pub fn settings_sections(src: &str, tgt: &str, source: &str, translated: &str) -> String {
    if src != "en" || tgt != "ru" {
        return translated.to_string();
    }
    let mut out = translated.to_string();
    for found in settings_section_names(source) {
        let low = found.to_lowercase();
        if let Some((_, ru)) = SETTINGS_SECTIONS
            .iter()
            .find(|(sp, _)| sp.contains(&low.as_str()))
        {
            out = out.replace(found, ru);
        }
    }
    out
}

/// Informal abbreviations the model leaves in Latin: «…и степенью temp»
/// for «temp degree» (OCS 1961175, 29.11.2026). The engine is asked with
/// the full word; the source itself is not changed.
const INFORMAL_ABBREVIATIONS: &[(&str, &str)] = &[
    ("temp", "temperature"),
    ("temps", "temperatures"),
    ("pic", "picture"),
    ("pics", "pictures"),
    ("pls", "please"),
    ("plz", "please"),
    ("thx", "thanks"),
];

/// The text the engine is asked with, for a `src` source: English informal
/// abbreviations written out ([`expand_informal_abbreviations`] — ONLY for
/// English: the French «le temps» went to the engine as «le temperatures»,
/// and «Je n'ai pas le temps» came back «У меня нет температуры», 29.11.2026),
/// then the domain fixes of the source ([`SOURCE_PHRASE_FIXES`]).
pub fn prepare_for_engine(src: &str, text: &str) -> String {
    prepare_for_engine_in(src, text, text)
}

/// [`prepare_for_engine`] for a `text` whose names are under placeholders:
/// the context words of the fixes are looked up in the `original` sentence
/// («this boot was for ⟦plymouth⟧» is still the boot screen).
pub fn prepare_for_engine_in(src: &str, text: &str, original: &str) -> String {
    let text = if src == "en" {
        expand_informal_abbreviations(text)
    } else {
        text.to_string()
    };
    apply_source_phrase_fixes_in(src, &text, original)
}

/// A source phrase the X→en model reads in the wrong sense in reviews and
/// descriptions of widgets, and the phrase it reads right.
#[derive(Debug, Clone, Copy)]
pub struct SourcePhraseFix {
    pub src: &'static str,
    /// Whole words, matched without regard to case.
    pub from: &'static str,
    pub to: &'static str,
    /// Words of which one must stand among the [`NEAR_WORDS`] words before
    /// `from` (empty — always). «a hora e o tempo» is the time and the
    /// weather; «não tenho tempo» is time.
    pub after_one_of: &'static [&'static str],
    /// Words of which one must stand RIGHT before `from` (empty — any): the
    /// weather is listed next to the clock («a hora e o tempo», «a hora, a
    /// data e o tempo»), while «uma hora depois o tempo de resposta» is time.
    pub joined_by: &'static [&'static str],
    /// Beginnings of words of which one must be ANYWHERE in the sentence
    /// (empty — always): «this boot» is the boot screen next to «plymouth»
    /// or «theme», and a shoe next to «leather».
    pub context: &'static [&'static str],
    /// Beginnings of words anywhere in the sentence that rule the fix out.
    pub unless: &'static [&'static str],
    /// Words RIGHT after `from` that rule the fix out: «this boot screen»
    /// is already said right.
    pub not_followed_by: &'static [&'static str],
}

/// How far back [`SourcePhraseFix::after_one_of`] looks: «Mostra a hora, a
/// data e o tempo» has «hora» five words before «tempo».
const NEAR_WORDS: usize = 6;

/// Fixes of the SOURCE before the first leg of X→en→ru. Measured on the
/// review corpus (`tests/translator_engine.rs`, `live_review_corpus`,
/// 29.11.2026): «a hora e o tempo» → «the time and time» → «время и время»
/// (pt, es, it alike); «le temps qu'il fait» → «the time it is». The weather
/// word the model knows («clima», «meteo», «météo») gives «weather».
pub const SOURCE_PHRASE_FIXES: &[SourcePhraseFix] = &[
    // «I'm not a fontsmith» → «Я не фотерсмит» (OCS 2360555, 06.12.2026);
    // «font designer» the en→ru model gives as «дизайнер шрифтов».
    SourcePhraseFix {
        src: "en",
        from: "fontsmith",
        to: "font designer",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "en",
        from: "fontsmiths",
        to: "font designers",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    // «Send files to telegram» (Cinnamon Spices, a Caja action, 06.12.2026):
    // the lower-case messenger is «телеграм» to the en→ru model, the
    // capitalized one stays «Telegram». Next to files, bots, chats and
    // sending it is the messenger, not a cable.
    SourcePhraseFix {
        src: "en",
        from: "telegram",
        to: "Telegram",
        after_one_of: &[],
        joined_by: &[],
        context: &[
            "file", "send", "shar", "upload", "bot", "chat", "channel", "messag", "notif",
        ],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "pt",
        from: "o tempo",
        to: "o clima",
        after_one_of: &["hora", "horas"],
        joined_by: &["e"],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "es",
        from: "el tiempo",
        to: "el clima",
        after_one_of: &["hora", "horas"],
        joined_by: &["y"],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "it",
        from: "il tempo",
        to: "il meteo",
        // «ora» alone is also «now»; the clock hour comes with an article.
        after_one_of: &["l'ora", "l’ora"],
        joined_by: &["e"],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "fr",
        from: "le temps qu'il fait",
        to: "la météo",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "fr",
        from: "le temps",
        to: "la météo",
        after_one_of: &["l'heure", "l’heure", "heure"],
        joined_by: &["et"],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    // ── English: the boot domain (en→ru, and the pivot English of any
    // other source). Measured on the live en→ru model, 29.11.2026: the KDE
    // Store comment «I thought this boot was for plymouth, but it is made
    // for plasma» came back «Я думал, что этот ботинок для плимута…»; «Boot
    // splash for Plymouth» — «Сапог брызг»; «The splash screen does not show
    // up» — «Скриншот брызг»; «Works on boot» — «Работает над ботинком». The
    // model knows «boot screen» («загрузочный экран»), «during boot» («во
    // время загрузки») and «booting» («загрузка»). A boot as a shoe (next to
    // «leather», «rain», «wear»…) or a car boot is left alone.
    SourcePhraseFix {
        src: "en",
        from: "boot splash screen",
        to: "boot screen",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "en",
        from: "boot splash",
        to: "boot screen",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &["of"],
    },
    SourcePhraseFix {
        src: "en",
        from: "splash screen",
        to: "boot screen",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "en",
        from: "splash screens",
        to: "boot screens",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    // A lone «splash» of a theme («The splash for plasma 6» → «Всплеск»),
    // not «a splash of colour» or water.
    SourcePhraseFix {
        src: "en",
        from: "splash",
        to: "boot screen",
        after_one_of: &[],
        joined_by: &[],
        context: SPLASH_CONTEXT,
        unless: &[
            "water", "paint", "wave", "pool", "sea", "rain", "puddle", "colo",
        ],
        not_followed_by: &["of", "screen", "screens"],
    },
    SourcePhraseFix {
        src: "en",
        from: "at boot",
        to: "during boot",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: FOOTWEAR,
        not_followed_by: BOOT_COMPOUND,
    },
    SourcePhraseFix {
        src: "en",
        from: "on boot",
        to: "during boot",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: FOOTWEAR,
        not_followed_by: BOOT_COMPOUND,
    },
    SourcePhraseFix {
        src: "en",
        from: "upon boot",
        to: "during boot",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: FOOTWEAR,
        not_followed_by: BOOT_COMPOUND,
    },
    // «this boot was for plymouth» — the item itself, a boot screen.
    SourcePhraseFix {
        src: "en",
        from: "boot",
        to: "boot screen",
        after_one_of: &[],
        joined_by: &["this", "that", "a", "another"],
        context: BOOT_CONTEXT,
        unless: FOOTWEAR,
        not_followed_by: BOOT_COMPOUND,
    },
    // «The boot takes too long» — the booting.
    SourcePhraseFix {
        src: "en",
        from: "boot",
        to: "booting",
        after_one_of: &[],
        joined_by: &["the", "my", "your", "its", "our", "his", "her", "their"],
        context: BOOT_CONTEXT,
        unless: FOOTWEAR,
        not_followed_by: BOOT_COMPOUND,
    },
    // «The startup animation stutters» → «анимация стартапа».
    SourcePhraseFix {
        src: "en",
        from: "startup animation",
        to: "boot animation",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    // «The bootloader theme for GRUB» → «Загрузчик темы» (the loader of a
    // theme); «a theme for the bootloader» reads right.
    SourcePhraseFix {
        src: "en",
        from: "grub bootloader theme",
        to: "theme for the GRUB bootloader",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "en",
        from: "bootloader theme",
        to: "theme for the bootloader",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    SourcePhraseFix {
        src: "en",
        from: "boot loader theme",
        to: "theme for the bootloader",
        after_one_of: &[],
        joined_by: &[],
        context: &[],
        unless: &[],
        not_followed_by: &[],
    },
    // «A greeter theme for LightDM» → «Добротечия» — the greeter of a
    // display manager is its login screen.
    SourcePhraseFix {
        src: "en",
        from: "greeter",
        to: "login screen",
        after_one_of: &[],
        joined_by: &[],
        context: &[
            "lightdm",
            "sddm",
            "gdm",
            "lxdm",
            "login",
            "theme",
            "lock",
            "display",
            "plasma",
            "gnome",
            "slick",
            "web-greeter",
            "webkit",
            "kde",
            "background",
            "wallpaper",
        ],
        unless: &[],
        not_followed_by: &[],
    },
];

/// Words of the boot domain: a «boot» next to one of them is the start of
/// the computer, not a shoe.
const BOOT_CONTEXT: &[&str] = &[
    "plymouth",
    "grub",
    "splash",
    "startup",
    "screen",
    "loader",
    "bootloader",
    "logo",
    "animat",
    "theme",
    "plasma",
    "kde",
    "gnome",
    "linux",
    "system",
    "kernel",
    "uefi",
    "bios",
    "login",
    "sddm",
    "lightdm",
    "gdm",
    "shutdown",
    "computer",
    "laptop",
    "pc",
    "ksplash",
    "wallpaper",
    "desktop",
    "install",
    "slow",
    "fast",
    "long",
    "second",
    "black",
    "freez",
    "hang",
    "stuck",
    "error",
    "spinner",
    "progress",
    "distro",
    "update",
];

/// Words that make a «splash» a screen of a theme.
const SPLASH_CONTEXT: &[&str] = &[
    "plymouth", "plasma", "kde", "ksplash", "boot", "login", "theme", "logo", "animat", "startup",
    "desktop", "sddm", "grub", "loading", "install",
];

/// Words that make a «boot» a shoe (or a car boot).
const FOOTWEAR: &[&str] = &[
    "shoe", "leather", "wear", "feet", "rain", "mud", "wet", "lace", "heel", "sock", "cowboy",
    "hiking", "rubber", "pair", "kick",
];

/// Words that already make a compound of «boot» («boot screen», «boot
/// time»): the phrase is said right and stays.
const BOOT_COMPOUND: &[&str] = &[
    "screen",
    "screens",
    "loader",
    "loaders",
    "logo",
    "animation",
    "animations",
    "theme",
    "themes",
    "splash",
    "menu",
    "time",
    "times",
    "order",
    "process",
    "partition",
    "sequence",
    "up",
    "option",
    "options",
    "entry",
    "entries",
    "sound",
    "manager",
    "parameter",
    "parameters",
    "image",
    "disk",
    "drive",
    "device",
    "mode",
    "log",
    "message",
    "messages",
];

/// Word spans of a text: letters, digits and the apostrophes inside a word
/// («l'ora» is one word).
fn phrase_words(text: &str) -> Vec<(usize, usize)> {
    runs_by(text, |c| c.is_alphanumeric() || c == '\'' || c == '’')
}

/// Where the whole-word phrase `words` stands in `spans` of `text`
/// (case-insensitive): indices of its first and last span.
fn find_phrase(
    text: &str,
    spans: &[(usize, usize)],
    words: &[&str],
    from: usize,
) -> Option<(usize, usize)> {
    if words.is_empty() || spans.len() < words.len() {
        return None;
    }
    (from..=spans.len() - words.len()).find_map(|i| {
        words
            .iter()
            .enumerate()
            .all(|(k, w)| {
                let (s, e) = spans[i + k];
                text[s..e].to_lowercase() == *w
            })
            .then_some((i, i + words.len() - 1))
    })
}

/// [`SOURCE_PHRASE_FIXES`] of `src` applied to a sentence.
pub fn apply_source_phrase_fixes(src: &str, text: &str) -> String {
    apply_source_phrase_fixes_in(src, text, text)
}

/// [`apply_source_phrase_fixes`] with [`SourcePhraseFix::context`] and
/// [`SourcePhraseFix::unless`] looked up in both `text` and `original`.
fn apply_source_phrase_fixes_in(src: &str, text: &str, original: &str) -> String {
    let mut out = text.to_string();
    let sentence: Vec<String> = phrase_words(text)
        .iter()
        .map(|(s, e)| text[*s..*e].to_lowercase())
        .chain(
            phrase_words(original)
                .iter()
                .map(|(s, e)| original[*s..*e].to_lowercase()),
        )
        .collect();
    let has_start = |starts: &[&str]| {
        sentence
            .iter()
            .any(|w| starts.iter().any(|p| w.starts_with(p)))
    };
    for fix in SOURCE_PHRASE_FIXES.iter().filter(|f| f.src == src) {
        if (!fix.context.is_empty() && !has_start(fix.context)) || has_start(fix.unless) {
            continue;
        }
        let words: Vec<&str> = fix.from.split_whitespace().collect();
        let mut from = 0;
        loop {
            let spans = phrase_words(&out);
            let Some((first, last)) = find_phrase(&out, &spans, &words, from) else {
                break;
            };
            let followed = spans.get(last + 1).is_some_and(|(s, e)| {
                fix.not_followed_by
                    .contains(&out[*s..*e].to_lowercase().as_str())
            });
            if followed {
                from = first + 1;
                continue;
            }
            let near = spans[first.saturating_sub(NEAR_WORDS)..first]
                .iter()
                .any(|(s, e)| {
                    fix.after_one_of
                        .contains(&out[*s..*e].to_lowercase().as_str())
                });
            let joined = first > 0 && {
                let (s, e) = spans[first - 1];
                fix.joined_by.contains(&out[s..e].to_lowercase().as_str())
            };
            if (!fix.after_one_of.is_empty() && !near) || (!fix.joined_by.is_empty() && !joined) {
                from = first + 1;
                continue;
            }
            let (s, e) = (spans[first].0, spans[last].1);
            let upper = out[s..].chars().next().is_some_and(char::is_uppercase);
            let mut to = fix.to.to_string();
            if upper {
                to = to
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().chain(to.chars().skip(1)).collect())
                    .unwrap_or_default();
            }
            out.replace_range(s..e, &to);
            from = first + to.split_whitespace().count();
        }
    }
    out
}

/// A word of the intermediate English (first leg X→en) the model picked in
/// the wrong sense, and the word it means in reviews of widgets and themes.
#[derive(Debug, Clone, Copy)]
pub struct PivotEnglishFix {
    pub src: &'static str,
    /// The beginning of the source word that was misread (any case):
    /// «godzin» is «godzina», «godzinę», «godziny».
    pub source_word: &'static str,
    /// Beginnings of source words of which one must be in the sentence
    /// (empty — always): «a fonte é pequena» is a font, «código fonte» is not.
    pub context: &'static [&'static str],
    /// Beginnings of source words that rule the fix out.
    pub unless: &'static [&'static str],
    /// The English word or phrase (whole words, any case) and its replacement.
    pub english: &'static str,
    pub to: &'static str,
    /// Only at the very start of the sentence.
    pub at_start: bool,
}

/// Fixes of the intermediate English, after the first leg and before the
/// second one sees it — so that the second leg, its names and its term
/// fixes work on what the author meant. Measured on the review corpus
/// (29.11.2026).
pub const PIVOT_ENGLISH_FIXES: &[PivotEnglishFix] = &[
    // «A fonte é muito pequena» → «The source is very small» → «Источник
    // очень маленький».
    PivotEnglishFix {
        src: "pt",
        source_word: "fonte",
        context: &[
            "pequen", "grand", "taman", "legív", "ilegív", "letra", "texto", "negrito",
        ],
        unless: &["código", "codigo"],
        english: "source",
        to: "font",
        at_start: false,
    },
    PivotEnglishFix {
        src: "pt",
        source_word: "fonte",
        context: &[
            "pequen", "grand", "taman", "legív", "ilegív", "letra", "texto", "negrito",
        ],
        unless: &["código", "codigo"],
        english: "sources",
        to: "fonts",
        at_start: false,
    },
    // «pokazuje godzinę i pogodę» → «shows the hour and weather» → «час и
    // погоду»: next to a date, the weather or a clock it is the time.
    PivotEnglishFix {
        src: "pl",
        source_word: "godzin",
        context: &["pogod", "dat", "zegar", "pokazuj", "wyświetl"],
        unless: &[],
        english: "hour",
        to: "time",
        at_start: false,
    },
    // «La police est trop petite» → «the police are too small» → «Полиция
    // слишком мала».
    PivotEnglishFix {
        src: "fr",
        source_word: "police",
        context: &[
            "petit",
            "grand",
            "taille",
            "lisib",
            "illisib",
            "écriture",
            "texte",
            "gras",
        ],
        unless: &[],
        english: "police",
        to: "font",
        at_start: false,
    },
    // «Il carattere è troppo piccolo» → «the character is too small» →
    // «Персонаж слишком мал».
    PivotEnglishFix {
        src: "it",
        source_word: "carattere",
        context: &[
            "piccol",
            "grand",
            "dimension",
            "leggib",
            "illeggib",
            "testo",
            "grassetto",
        ],
        unless: &[],
        english: "character",
        to: "font",
        at_start: false,
    },
    // «…erscheint nicht in der Leiste» → «in the bar» → «в баре».
    PivotEnglishFix {
        src: "de",
        source_word: "leiste",
        context: &[],
        unless: &[],
        english: "bar",
        to: "panel",
        at_start: false,
    },
    // The weather word put in by [`SOURCE_PHRASE_FIXES`] reads «climate»
    // in a list: «a hora, a data e o clima» → «the time, date and climate»
    // → «климат». The original sentence still has the clock word.
    PivotEnglishFix {
        src: "pt",
        source_word: "tempo",
        context: &["hora"],
        unless: &[],
        english: "climate",
        to: "weather",
        at_start: false,
    },
    PivotEnglishFix {
        src: "es",
        source_word: "tiempo",
        context: &["hora"],
        unless: &[],
        english: "climate",
        to: "weather",
        at_start: false,
    },
    // A description that opens «Mostra a hora…» («shows») came back as the
    // imperative «Show the time…» → «Укажите время…».
    PivotEnglishFix {
        src: "pt",
        source_word: "mostra",
        context: &[],
        unless: &[],
        english: "show",
        to: "shows",
        at_start: true,
    },
    PivotEnglishFix {
        src: "es",
        source_word: "muestra",
        context: &[],
        unless: &[],
        english: "show",
        to: "shows",
        at_start: true,
    },
    PivotEnglishFix {
        src: "it",
        source_word: "mostra",
        context: &[],
        unless: &[],
        english: "show",
        to: "shows",
        at_start: true,
    },
    // «Affiche l'heure…» → «Display the time…» → «Покажите время…».
    PivotEnglishFix {
        src: "fr",
        source_word: "affiche",
        context: &[],
        unless: &[],
        english: "display",
        to: "displays",
        at_start: true,
    },
    PivotEnglishFix {
        src: "fr",
        source_word: "affiche",
        context: &[],
        unless: &[],
        english: "show",
        to: "shows",
        at_start: true,
    },
];

/// [`PIVOT_ENGLISH_FIXES`] of `src` applied to the English answer of the
/// first leg; `source` is the sentence that leg was given.
pub fn apply_pivot_english_fixes(src: &str, source: &str, english: &str) -> String {
    let source_spans = phrase_words(source);
    let source_words: Vec<String> = source_spans
        .iter()
        .map(|(s, e)| source[*s..*e].to_lowercase())
        .collect();
    let has_start = |starts: &[&str]| {
        source_words
            .iter()
            .any(|w| starts.iter().any(|p| w.starts_with(p)))
    };
    let mut out = english.to_string();
    for fix in PIVOT_ENGLISH_FIXES.iter().filter(|f| f.src == src) {
        let Some(at) = source_words
            .iter()
            .position(|w| w.starts_with(fix.source_word))
        else {
            continue;
        };
        if fix.at_start && at != 0 {
            continue;
        }
        if (!fix.context.is_empty() && !has_start(fix.context)) || has_start(fix.unless) {
            continue;
        }
        let words: Vec<&str> = fix.english.split_whitespace().collect();
        let mut from = 0;
        loop {
            let spans = runs_by(&out, |c| c.is_alphanumeric());
            let Some((first, last)) = find_phrase(&out, &spans, &words, from) else {
                break;
            };
            if fix.at_start && (first != 0 || !out[..spans[first].0].trim().is_empty()) {
                break;
            }
            let (s, e) = (spans[first].0, spans[last].1);
            let upper = out[s..].chars().next().is_some_and(char::is_uppercase);
            let to: String = if upper {
                let mut c = fix.to.chars();
                c.next()
                    .map(|f| f.to_uppercase().chain(c).collect())
                    .unwrap_or_default()
            } else {
                fix.to.to_string()
            };
            out.replace_range(s..e, &to);
            from = first + to.split_whitespace().count();
        }
    }
    out
}

/// The text the engine is asked with: informal abbreviations
/// ([`INFORMAL_ABBREVIATIONS`]) written out in full. A word glued to `/`,
/// `.`, `_`, `-` or a placeholder is technical text and stays.
pub fn expand_informal_abbreviations(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (s, e) in latin_runs(text) {
        let w = &text[s..e];
        let Some((_, full)) = INFORMAL_ABBREVIATIONS.iter().find(|(a, _)| *a == w) else {
            continue;
        };
        let glued = |c: Option<char>| c.is_some_and(|c| "/._-@".contains(c));
        if glued(text[..s].chars().next_back()) || glued(text[e..].chars().next()) {
            continue;
        }
        out.push_str(&text[copied..s]);
        out.push_str(full);
        copied = e;
    }
    out.push_str(&text[copied..]);
    out
}

/// The imperative an instruction starts with: the engine often answers
/// «Open X and look…» with an infinitive («Открыть X и взгляните»). The
/// English verb → (the engine's infinitives, the imperative).
const IMPERATIVE_OPENERS: &[(&str, &[&str], &str)] = &[
    ("open", &["открыть"], "откройте"),
    (
        "edit",
        &["править", "редактировать", "изменить", "отредактировать"],
        "измените",
    ),
    ("change", &["изменить", "сменить"], "измените"),
    ("use", &["использовать"], "используйте"),
    ("run", &["запустить", "выполнить"], "запустите"),
    ("copy", &["копировать", "скопировать"], "скопируйте"),
    ("install", &["установить"], "установите"),
    ("download", &["скачать", "загрузить"], "скачайте"),
    ("click", &["нажать", "щелкнуть", "щёлкнуть"], "нажмите"),
    ("select", &["выбрать"], "выберите"),
    ("choose", &["выбрать"], "выберите"),
    ("restart", &["перезапустить"], "перезапустите"),
    (
        "bring",
        &["привнести", "принести", "привести"],
        "перенесите",
    ),
    ("set", &["установить", "задать"], "задайте"),
    ("add", &["добавить"], "добавьте"),
    ("remove", &["удалить"], "удалите"),
    ("make", &["сделать"], "сделайте"),
];

/// An instruction sentence (starting with an English imperative) translated with an infinitive → the imperative. A heading
/// («Install») is not an instruction and is not touched.
pub fn imperative_start(source: &str, translated: &str) -> String {
    let words: Vec<&str> = source.split_whitespace().collect();
    let Some(first) = words.first() else {
        return translated.to_string();
    };
    let first = first
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    // A lone verb is a fragment before inline code («Edit `WIDTH` and…»
    // reaches the engine as «Edit») — only for verbs that are never a heading.
    const FRAGMENT_VERBS: &[&str] = &[
        "open", "edit", "change", "copy", "run", "click", "select", "choose", "set",
    ];
    if words.len() < 2 && !FRAGMENT_VERBS.contains(&first.as_str()) {
        return translated.to_string();
    }
    let Some((_, infinitives, imperative)) =
        IMPERATIVE_OPENERS.iter().find(|(en, _, _)| *en == first)
    else {
        return translated.to_string();
    };
    let Some((s, e)) = cyrillic_runs(translated).first().copied() else {
        return translated.to_string();
    };
    if !translated[..s].trim().is_empty() {
        return translated.to_string();
    }
    let found = &translated[s..e];
    let key = found.to_lowercase().replace('ё', "е");
    if !infinitives.iter().any(|i| i.replace('ё', "е") == key) {
        return translated.to_string();
    }
    let upper = found.chars().next().is_some_and(char::is_uppercase);
    let mut rep: String = imperative.to_string();
    if upper {
        let mut c = rep.chars();
        rep = c
            .next()
            .map(|f| f.to_uppercase().chain(c).collect())
            .unwrap_or_default();
    }
    format!("{}{rep}{}", &translated[..s], &translated[e..])
}

/// «и т. Д.) Поступает…» — the engine writes the abbreviation of «etc.»
/// with a capital and starts a new sentence after it. The abbreviation is
/// lowered, and so is the next word when the source continues in lower case.
pub fn fix_abbreviations(source: &str, translated: &str) -> String {
    let mut out = translated
        .replace("т. Д.", "т. д.")
        .replace("т. Е.", "т. е.")
        .replace("т. П.", "т. п.");
    let continues_lower = source
        .find("etc.")
        .map(|at| source[at + 4..].trim_start_matches([')', ',', ' ']))
        .and_then(|r| r.chars().next())
        .is_some_and(char::is_lowercase);
    if continues_lower {
        for marker in ["т. д.) ", "т. д. ", "т. д., "] {
            if let Some(at) = out.find(marker) {
                let from = at + marker.len();
                if let Some(c) = out[from..].chars().next().filter(|c| c.is_uppercase()) {
                    let lower: String = c.to_lowercase().collect();
                    out.replace_range(from..from + c.len_utf8(), &lower);
                }
            }
        }
    }
    out
}

/// A ready translation of a whole short segment, or `None`. The case
/// follows the source: `INSTALL` → `УСТАНОВКА`; the trailing colon stays.
pub fn glossary_segment(src: &str, tgt: &str, core: &str) -> Option<String> {
    if src != "en" || tgt != "ru" {
        return None;
    }
    let trimmed = core.trim();
    let (body, colon) = match trimmed.strip_suffix(':') {
        Some(b) => (b.trim_end(), ":"),
        None => (trimmed, ""),
    };
    let lower = body.to_lowercase();
    let (_, ru) = SEGMENT_GLOSSARY.iter().find(|(en, _)| *en == lower)?;
    let caps = body.chars().any(char::is_alphabetic) && body.chars().all(|c| !c.is_lowercase());
    let ru = if caps {
        ru.to_uppercase()
    } else {
        (*ru).to_string()
    };
    Some(format!("{ru}{colon}"))
}

// ── Echo: the engine repeats the source word ──────────────────────────────

/// «Требования к требованиям» for «Requirements»: the engine answers a short
/// source with the same Russian stem twice. For a source of up to three
/// words without a repeat of its own, the translation is cut after the
/// first word of the echo (the trailing punctuation stays).
pub fn drop_echo(source: &str, translated: &str) -> String {
    let words: Vec<String> = source
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let repeated = words
        .iter()
        .enumerate()
        .any(|(i, w)| words[i + 1..].contains(w));
    if words.is_empty() || words.len() > 3 || repeated {
        return translated.to_string();
    }
    let runs = cyrillic_runs(translated);
    let stem = |r: (usize, usize)| {
        translated[r.0..r.1]
            .to_lowercase()
            .chars()
            .take(6)
            .collect::<String>()
    };
    for (i, a) in runs.iter().enumerate() {
        if translated[a.0..a.1].chars().count() < 6 {
            continue;
        }
        if runs[i + 1..].iter().any(|b| stem(*b) == stem(*a)) {
            let tail: String = translated
                .trim_end()
                .chars()
                .rev()
                .take_while(|c| !c.is_alphanumeric())
                .collect();
            let tail: String = tail.chars().rev().collect();
            return format!("{}{tail}", &translated[..a.1]);
        }
    }
    translated.to_string()
}

fn cyrillic_runs(text: &str) -> Vec<(usize, usize)> {
    runs_by(text, |c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
}

/// Latin word runs: letters, digits, and inner `'`/`-`.
fn latin_runs(text: &str) -> Vec<(usize, usize)> {
    runs_by(text, |c| c.is_ascii_alphanumeric())
}

fn runs_by(text: &str, is_word: impl Fn(char) -> bool) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if is_word(c) {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(s) = start.take() {
            runs.push((s, i));
        }
    }
    if let Some(s) = start {
        runs.push((s, text.len()));
    }
    runs
}

// ── The guess: names that cannot be in any list ──────────────────────────

/// Words that are Capitalized in English prose without being names:
/// function words, sentence openers, months, days, languages.
const NOT_NAMES: &[&str] = &[
    "a",
    "an",
    "the",
    "and",
    "or",
    "but",
    "nor",
    "of",
    "for",
    "to",
    "with",
    "in",
    "on",
    "at",
    "by",
    "from",
    "as",
    "if",
    "so",
    "it",
    "its",
    "this",
    "that",
    "these",
    "those",
    "my",
    "your",
    "our",
    "their",
    "his",
    "her",
    "we",
    "you",
    "they",
    "he",
    "she",
    "all",
    "only",
    "also",
    "just",
    "not",
    "no",
    "yes",
    "then",
    "there",
    "here",
    "when",
    "while",
    "after",
    "before",
    "because",
    "since",
    "please",
    "see",
    "open",
    "edit",
    "run",
    "use",
    "click",
    "go",
    "get",
    "set",
    "make",
    "add",
    "check",
    "select",
    "choose",
    "press",
    "copy",
    "enjoy",
    "thanks",
    "thank",
    "made",
    "built",
    "based",
    "new",
    "old",
    "version",
    "optional",
    "default",
    "always",
    "never",
    "some",
    "any",
    "every",
    "each",
    "one",
    "two",
    "three",
    "is",
    "are",
    "was",
    "be",
    "do",
    "does",
    "can",
    "will",
    "should",
    "must",
    "may",
    "now",
    "how",
    "what",
    "why",
    "where",
    "who",
    "which",
    "january",
    "february",
    "march",
    "april",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
    "english",
    "russian",
    "german",
    "french",
    "spanish",
    "chinese",
    "japanese",
    "ukrainian",
    "polish",
    "italian",
    "portuguese",
    "dutch",
    "turkish",
    "korean",
    "mr",
    "mrs",
    "ms",
    "dr",
];

/// Heading and interface words: a chain with one of them is a label the
/// engine should translate («Quick Customization», «System Settings»).
const LABEL_WORDS: &[&str] = &[
    "features",
    "feature",
    "installation",
    "install",
    "usage",
    "requirements",
    "requirement",
    "dependencies",
    "notes",
    "note",
    "changelog",
    "changes",
    "credits",
    "license",
    "licence",
    "screenshots",
    "screenshot",
    "configuration",
    "config",
    "settings",
    "setting",
    "customization",
    "customisation",
    "options",
    "option",
    "support",
    "about",
    "description",
    "preview",
    "getting",
    "started",
    "known",
    "issues",
    "update",
    "updates",
    "instructions",
    "guide",
    "tips",
    "faq",
    "quick",
    "help",
    "overview",
    "introduction",
    "system",
    "appearance",
    "apply",
    "cancel",
    "desktop",
    "panel",
    "widget",
    "widgets",
    "theme",
    "themes",
    "icons",
    "icon",
    "colors",
    "colours",
    "color",
    "colour",
    "fonts",
    "font",
    "cursor",
    "cursors",
    "window",
    "global",
    "mode",
    "file",
    "files",
    "folder",
    "menu",
    "screen",
    "size",
    "layout",
    "launch",
    "uninstall",
    "troubleshooting",
    "contact",
    "donate",
    "sponsor",
    "links",
    "link",
    "source",
    "code",
    "purpose",
    "warning",
    "important",
    "bug",
    "bugs",
    "manager",
    "dark",
    "light",
    "style",
    "styles",
    "pack",
    "edition",
    "plugin",
    "plugins",
    "extension",
    "extensions",
    // Interface element words: «Category View», «System Properties», «Task
    // Manager» are UI labels the Russian interface translates.
    "view",
    "properties",
    "property",
    "dialog",
    "task",
    "control",
    "center",
    "centre",
    "toolbar",
    "taskbar",
    "tray",
    "button",
    "buttons",
    "tab",
    "tabs",
    "page",
    "dock",
    "switcher",
    "notification",
    "notifications",
    "wallpaper",
    "wallpapers",
    "background",
    "login",
    "lock",
    "power",
    "volume",
    "network",
    "battery",
    "search",
    "start",
    "home",
    "explorer",
    "preferences",
    "nice",
    "great",
    "really",
    "awesome",
    "beautiful",
    "excellent",
];

/// Honorifics glued to the next name through «. » (`Mr. Freeze`).
const HONORIFICS: &[&str] = &["Mr", "Mrs", "Ms", "Dr", "St"];

/// Capitalized: an upper-case first letter and a lower-case letter later
/// (ALL CAPS — `CPU`, `WIDTH` — is an acronym or a variable, not this).
///
/// A compound adjective (`Batman-themed`, `Gotham-flavored`, `Bat-signal`:
/// a lower-case part after a hyphen) is prose, not a name.
fn is_capitalized(word: &str) -> bool {
    let compound = word
        .split('-')
        .skip(1)
        .any(|part| part.chars().next().is_some_and(|c| c.is_ascii_lowercase()));
    !compound
        && !is_acronym_plural(word)
        && word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && word.chars().any(|c| c.is_ascii_lowercase())
}

/// The plural of an acronym: `PNGs`, `DEs`, `CPUs`, `SVGs` — not a
/// Capitalized name. Guarded as a name it came back as «без PNGs», «Для
/// других DEs» (OCS 1869486, 29.11.2026); the engine itself writes «PNG».
pub fn is_acronym_plural(word: &str) -> bool {
    word.strip_suffix('s').is_some_and(|stem| {
        stem.chars().count() >= 2
            && stem
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && stem.chars().next().is_some_and(|c| c.is_ascii_uppercase())
    })
}

/// «…(без PNGs)», «Для других DEs»: an acronym plural the translation kept
/// verbatim loses its English `s` — Russian does not inflect a Latin
/// acronym. Only plurals of the source are touched.
pub fn acronym_plurals(source: &str, translated: &str) -> String {
    let mut out = translated.to_string();
    for (s, e) in latin_runs(source) {
        let w = &source[s..e];
        if !is_acronym_plural(w) {
            continue;
        }
        let stem = &w[..w.len() - 1];
        let mut from = 0;
        while let Some(at) = out[from..].find(w).map(|i| from + i) {
            let end = at + w.len();
            let free_before = out[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric());
            let free_after = out[end..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_alphanumeric());
            if free_before && free_after {
                out.replace_range(at..end, stem);
                from = at + stem.len();
            } else {
                from = end;
            }
        }
    }
    out
}

fn is_not_name(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    NOT_NAMES.contains(&lower.as_str()) || LABEL_WORDS.contains(&lower.as_str())
}

/// English adjective and noun endings: a Capitalized «Clickable» or
/// «Amazing» in the middle of a phrase is emphasis, not a name.
const WORD_ENDINGS: &[&str] = &[
    "able", "ible", "ful", "less", "ive", "ing", "ed", "ly", "tion", "sion", "ness", "ment", "ous",
    "ical",
];

fn has_word_ending(word: &str) -> bool {
    let lower = word.to_ascii_lowercase();
    // The plural counts too: «Visual Elements» of the heading «New Visual
    // Elements» is not a name (OCS 1869486, 29.11.2026: «Новый Visual
    // Elements»).
    let singular = lower.strip_suffix('s').unwrap_or(&lower);
    [lower.as_str(), singular]
        .iter()
        .any(|w| w.len() > 5 && WORD_ENDINGS.iter().any(|e| w.ends_with(e)))
}

/// Verbs an instruction or an offer starts with: a Capitalized first word
/// of a sentence that is not part of the name after it. «Purchase Alterf
/// Pro on Ko-fi Shop» was guarded whole as a name and stayed English
/// (OCS 1961175, 29.11.2026); «Get Conky Studio Here» likewise.
const OPENER_VERBS: &[&str] = &[
    "purchase", "buy", "get", "grab", "download", "install", "check", "try", "use", "visit",
    "support", "donate", "see", "read", "join", "follow", "enjoy", "open", "click", "select",
    "choose", "add", "remove", "make", "run", "copy", "move", "edit", "change", "set", "restart",
    "extract", "unzip", "create", "put", "place", "rename", "replace", "apply", "go",
];

/// Product names that are ALSO ordinary English words, and the words of a
/// sentence that make the lower-case word the product. «I thought this boot
/// was for plymouth, but it is made for plasma» (KDE Store comment, 29.11)
/// came back «для плимута… для плазмы»; «a plasma ball» is a word.
/// «plymouth» lower-case is the boot screen anywhere: the town is written
/// with a capital.
const LOWER_CASE_NAMES_IN_CONTEXT: &[(&str, &[&str])] = &[
    ("plymouth", &[]),
    (
        "plasma",
        &[
            "plymouth",
            "kde",
            "gnome",
            "xfce",
            "cinnamon",
            "kwin",
            "wayland",
            "x11",
            "sddm",
            "desktop",
            "theme",
            "splash",
            "boot",
            "login",
            "widget",
            "panel",
            "wallpaper",
            "applet",
            "lockscreen",
            "look-and-feel",
            "kvantum",
            "breeze",
            "linux",
            "distro",
            "kubuntu",
        ],
    ),
];

/// Words after «plasma» that keep it the physics or the TV.
const PLASMA_AS_WORD_NEXT: &[&str] = &[
    "ball", "balls", "tv", "tvs", "cutter", "lamp", "globe", "cannon", "rifle", "gun", "physics",
    "cell", "cells", "donation", "display", "panel",
];

/// Whether the lower-case product token `w` is the name by its sentence
/// ([`LOWER_CASE_NAMES_IN_CONTEXT`]).
fn lower_case_name_in_context<'a>(
    w: &str,
    words: &[(usize, usize)],
    word: &dyn Fn(usize) -> &'a str,
) -> bool {
    let lower = w.to_ascii_lowercase();
    let Some((_, context)) = LOWER_CASE_NAMES_IN_CONTEXT
        .iter()
        .find(|(n, _)| *n == lower)
    else {
        return false;
    };
    let at: Vec<usize> = (0..words.len())
        .filter(|i| word(*i).eq_ignore_ascii_case(w))
        .collect();
    if at.iter().any(|i| {
        i + 1 < words.len()
            && PLASMA_AS_WORD_NEXT.contains(&word(i + 1).to_ascii_lowercase().as_str())
    }) {
        return false;
    }
    context.is_empty()
        || (0..words.len()).any(|i| {
            let other = word(i).to_ascii_lowercase();
            other != lower && context.iter().any(|c| other.starts_with(c))
        })
}

/// Name-like Latin chains in a piece of English prose, to be guarded in
/// Latin: what Russian users would see in Latin too.
///
/// The rules, in order:
///   * multi-word [`LATIN_NAMES`] entries present in the text (fonts);
///   * a chain of two or more Capitalized words through single spaces
///     («Threat Level», «Gotham Watch», «Conky Studio»), anywhere — unless a
///     word of it is a function or label word ([`NOT_NAMES`],
///     [`LABEL_WORDS`]) or the chain is an established name («Iron Man»,
///     «Harley Quinn» — those get their Russian form instead);
///   * one Capitalized word in the MIDDLE of a sentence («on Kwin», «from
///     Fooland») — not at a sentence start, not a compound adjective
///     («Gotham-flavored», «Batman-themed»), not when the whole piece is in
///     Title Case (a heading), not an established name or a known name of
///     the core's lists (those are handled by them).
///
/// A wrong guess costs one Latin word in the translation, never a broken
/// sentence: guarded names first go to the engine bare, and only a lost
/// one is put under a placeholder (`translator_engine::translate_misses`).
pub fn latin_names_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let push = |name: &str, out: &mut Vec<String>| {
        if !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    };
    // Longest first, and an entry inside an already found one is skipped
    // («Share Tech» of «Share Tech Mono»).
    let mut multi: Vec<&str> = LATIN_NAMES
        .iter()
        .copied()
        .filter(|n| n.contains(' ') || n.contains('-'))
        .collect();
    multi.sort_by_key(|n| std::cmp::Reverse(n.len()));
    for name in multi {
        // Case-insensitive: authors write «Buy me a coffee», «share tech mono».
        let lower = text.to_lowercase();
        if let Some(at) = lower.find(&name.to_lowercase()) {
            let found = &text[at..at + name.len()];
            let free = text[..at]
                .chars()
                .next_back()
                .is_none_or(|c| !c.is_alphanumeric())
                && text[at + name.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_alphanumeric());
            if free && !out.iter().any(|n| n.contains(found)) {
                push(found, &mut out);
            }
        }
    }
    let tech = crate::translator::technical_spans(text);
    let words: Vec<(usize, usize)> = word_tokens(text)
        .into_iter()
        .filter(|(s, e)| !tech.iter().any(|(a, b)| s < b && e > a))
        .collect();
    let gap = |i: usize| -> &str {
        let from = if i == 0 { 0 } else { words[i - 1].1 };
        &text[from..words[i].0]
    };
    let word = |i: usize| &text[words[i].0..words[i].1];
    let starts_sentence = |i: usize| {
        i == 0 || {
            let g = gap(i);
            (g.contains(['.', '!', '?', ':', ';', '\n', '•', '—', '–', '('])
                && !HONORIFICS.contains(&word(i - 1)))
                || g.trim() == "-"
        }
    };
    let title_case_piece = words
        .iter()
        .map(|(s, e)| &text[*s..*e])
        .filter(|w| w.chars().count() >= 3 && !is_not_name(w))
        .all(is_capitalized);

    // A CamelCase word (`CorePulse`, `ArkhamOS`, `ThemeHub`) is a name
    // anywhere, a heading included: English prose has no such words.
    for i in 0..words.len() {
        let w = word(i);
        // `regataOS`, `iPhone` start lower-case and are names all the same.
        let camel = w
            .chars()
            .zip(w.chars().skip(1))
            .any(|(a, b)| a.is_ascii_lowercase() && b.is_ascii_uppercase())
            && !w.contains('-');
        if camel && !is_latin_word(w) && !crate::translator::is_product_name_token(w) {
            push(w, &mut out);
        }
    }
    // One Latin word in quotes in the middle of prose is a name or a term the
    // author marked as such: «breaks "solaar" in Arch» (OCS 2112373 → «ломает
    // «солаар»»).
    for i in 0..words.len() {
        let (s, e) = words[i];
        let quote = |c: Option<char>| c.is_some_and(|c| "\"“”«»".contains(c));
        let w = word(i);
        if quote(text[..s].chars().next_back())
            && quote(text[e..].chars().next())
            && w.len() >= 3
            && !is_not_name(w)
        {
            push(w, &mut out);
        }
    }
    // A product name written in lower case is still the name next to a
    // version or after «kde»: «with kde plasma 6.2.2» (OCS 2112373), while
    // «a plasma ball» stays a word.
    for i in 0..words.len() {
        let w = word(i);
        if w.chars().any(|c| c.is_ascii_uppercase()) || !crate::translator::is_product_name_token(w)
        {
            continue;
        }
        let after = &text[words[i].1..];
        let version_next = after
            .trim_start()
            .split_whitespace()
            .next()
            .is_some_and(|t| {
                t.trim_end_matches(|c: char| !c.is_ascii_digit())
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit())
            });
        let kde_before = i > 0 && word(i - 1).eq_ignore_ascii_case("kde");
        if version_next || kde_before || lower_case_name_in_context(w, &words, &word) {
            push(w, &mut out);
        }
    }
    let mut k = 0usize;
    while k < words.len() {
        let w = word(k);
        if !is_capitalized(w)
            || (starts_sentence(k) && OPENER_VERBS.contains(&w.to_ascii_lowercase().as_str()))
        {
            k += 1;
            continue;
        }
        // A label word opens a label: the whole capitalized run after it is
        // part of it («Desktop Environment's», «System Settings»).
        if is_not_name(w) && !HONORIFICS.contains(&w) {
            k += 1;
            if LABEL_WORDS.contains(&w.to_ascii_lowercase().as_str()) {
                while k < words.len() && gap(k) == " " && is_capitalized(word(k)) {
                    k += 1;
                }
            }
            continue;
        }
        let mut j = k;
        while j + 1 < words.len() {
            let next = word(j + 1);
            let g = gap(j + 1);
            let glued = g == " " || (g == ". " && HONORIFICS.contains(&word(j)));
            // A label word continues the chain (and spoils it): «Villain
            // Case File» is one label, not «Villain Case» + «File».
            if !glued
                || !is_capitalized(next)
                || (is_not_name(next) && !LABEL_WORDS.contains(&next.to_ascii_lowercase().as_str()))
            {
                break;
            }
            j += 1;
        }
        let chain = &text[words[k].0..words[j].1];
        let has_label = (k..=j).any(|i| {
            (is_not_name(word(i)) && !HONORIFICS.contains(&word(i))) || has_word_ending(word(i))
        });
        let known = established_name(chain).is_some()
            || (k..=j).all(|i| {
                is_latin_word(word(i)) || crate::translator::is_product_name_token(word(i))
            });
        // «Full Windows XP…»: a sentence opener before a known name is an
        // ordinary word, not part of the name.
        let known_word =
            |i: usize| is_latin_word(word(i)) || crate::translator::is_product_name_token(word(i));
        let opener_before_known = starts_sentence(k) && (k + 1..=j).all(known_word);
        if j > k {
            if !has_label && !known && !opener_before_known {
                push(chain, &mut out);
            }
        } else if !starts_sentence(k)
            && !title_case_piece
            && !w.contains('-')
            && w.chars().count() >= 3
            && !HONORIFICS.contains(&w)
            && !has_word_ending(w)
            && !is_established_word(w)
            && !known
        {
            push(chain, &mut out);
        }
        k = j + 1;
    }
    // A name the author put in quotes after «named»/«called»: a folder, a file,
    // a setting the person has to find as written («a subfolder named
    // 'dolls'» became «под названием «куклы»», OCS 2349781, 29.11.2026).
    for name in quoted_after_naming(text) {
        push(name, &mut out);
    }
    if let Some(name) = name_after_version_dash(text) {
        push(name, &mut out);
    }
    // A settings section is kept as written by the engine and gets its
    // Russian name afterwards ([`settings_sections`]); the chain guess of
    // the same words gives way to it.
    for name in settings_section_names(text) {
        out.retain(|n| !name.contains(n.as_str()));
        push(name, &mut out);
    }
    out
}

/// The name after a version and a dash: «last tested with v0.3.4.2 -
/// Banshee», «… v0.3.4.2 - Songbird (needs MPRIS Addon)», «… - qmmp (with
/// MPRIS Plugin enabled)» (OCS 1006310, 29.11.2026: «Банши», «Слушать»,
/// «Певчая птица», «Абрака»). One to three Latin words after the last
/// « - », a trailing parenthesis aside, when a version stands before it.
fn name_after_version_dash(text: &str) -> Option<&str> {
    let at = text.rfind(" - ")?;
    let (before, after) = (&text[..at], &text[at + 3..]);
    let versioned = before.split_whitespace().any(|t| {
        crate::translator::is_version_or_resolution_token(t)
            || t.strip_prefix(['v', 'V'])
                .is_some_and(|r| r.chars().next().is_some_and(|c| c.is_ascii_digit()))
    });
    if !versioned {
        return None;
    }
    let body = after.split('(').next().unwrap_or("").trim_end();
    let lead = after.len() - after.trim_start().len();
    let body = body.trim_start();
    let words: Vec<&str> = body.split_whitespace().collect();
    let ok = (1..=3).contains(&words.len())
        && words.iter().all(|w| {
            w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c))
                && !NOT_NAMES.contains(&w.to_ascii_lowercase().as_str())
        })
        && words[0].chars().any(|c| c.is_ascii_alphabetic());
    ok.then(|| &after[lead..lead + body.len()])
}

/// One quoted token right after «named» / «called»: `named 'dolls'`,
/// `called "photos"`, `named “Mulleca”`. Several words in quotes are a title
/// to translate, not a name to type.
fn quoted_after_naming(text: &str) -> Vec<&str> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    for lead in ["named ", "called "] {
        let mut from = 0;
        while let Some(at) = lower[from..].find(lead) {
            let start = from + at + lead.len();
            from = start;
            let Some(open) = text[start..].chars().next() else {
                break;
            };
            let close = match open {
                '\'' => '\'',
                '"' => '"',
                '‘' => '’',
                '“' => '”',
                '«' => '»',
                _ => continue,
            };
            let body_start = start + open.len_utf8();
            let Some(len) = text[body_start..].find(close) else {
                continue;
            };
            let body = &text[body_start..body_start + len];
            if !body.is_empty()
                && body
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
                && body.chars().any(|c| c.is_ascii_alphabetic())
            {
                out.push(body);
            }
        }
    }
    out
}

/// Word tokens: a Latin letter, then letters, digits and inner `-`/`'`;
/// a possessive `'s` is not part of the name.
fn word_tokens(text: &str) -> Vec<(usize, usize)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if !b[i].is_ascii_alphabetic()
            || (i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] >= 0x80))
        {
            i += 1;
            continue;
        }
        let start = i;
        let mut end = i;
        while end < b.len() {
            let c = b[end];
            let inner = (c == b'-' || c == b'\'')
                && end + 1 < b.len()
                && b[end + 1].is_ascii_alphanumeric();
            if c.is_ascii_alphanumeric() || inner {
                end += 1;
            } else {
                break;
            }
        }
        // A Latin piece glued to non-ASCII letters (`Batman-тематическая`) is not a word here.
        if end < b.len()
            && b[end] >= 0x80
            && text[end..].chars().next().is_some_and(char::is_alphabetic)
        {
            i = end;
            continue;
        }
        let mut e = end;
        if text[start..e].ends_with("'s") {
            e -= 2;
        }
        out.push((start, e));
        i = end;
    }
    out
}

// ── Requirement lists: package and program names ─────────────────────────

/// Headings that open a list of packages and programs.
const REQUIREMENT_HEADINGS: &[&str] = &[
    "requires",
    "required",
    "requirements",
    "requirement",
    "dependencies",
    "dependency",
    "depends",
    "depends on",
    "prerequisites",
    "needs",
    "you need",
    "you will need",
    "install",
];

/// Which text segments are package or program names of a requirements
/// list — they do not go to the engine at all.
///
/// ⭐ WHY (OCS 2328802 «Ridge V2», 28.11): «Requires: -jq -xmlstarlet
/// -playerctl -Zotero Flatpak -Spotify flatpak -lua -Calcurse» came out as
/// «-игрока», «-Зотеро Флатпак», «Луа -луа», «Калькурс». An item of such a
/// list that is one to three Latin words without an English function word
/// is a name (`jq`, `Spotify flatpak`); an item with one («An email
/// client», «Conky built with mouse events») is prose and is translated.
pub fn requirement_names(segments: &[crate::translator::Segment]) -> Vec<bool> {
    use crate::translator::Segment;
    let mut out = vec![false; segments.len()];
    let mut in_list = false;
    let mut armed = false;
    for (i, seg) in segments.iter().enumerate() {
        match seg {
            Segment::Text { stripped, .. } => {
                let key = stripped.trim().trim_end_matches(':').trim().to_lowercase();
                if REQUIREMENT_HEADINGS.contains(&key.as_str()) {
                    armed = true;
                    continue;
                }
                if in_list && is_package_item(stripped) {
                    out[i] = true;
                } else if !in_list {
                    armed = false;
                }
            }
            Segment::Literal { text } => {
                let low = text.to_ascii_lowercase();
                if armed && (low.starts_with("<ul") || low.starts_with("<ol")) {
                    in_list = true;
                } else if in_list && (low.starts_with("</ul") || low.starts_with("</ol")) {
                    in_list = false;
                    armed = false;
                }
            }
        }
    }
    out
}

// ── Console output in comments ───────────────────────────────────────────

/// A shell prompt line: `$ cd fut*`, `[user@host dir]$ ls`, `user@host:~$ ls`.
fn is_prompt_line(line: &str) -> bool {
    let t = line.trim_start();
    if t.starts_with("$ ") || t == "$" {
        return true;
    }
    let Some(at) = t.find("$ ") else {
        return false;
    };
    let head = &t[..at];
    !head.contains(char::is_whitespace) && head.contains('@')
        || (head.starts_with('[') && head.ends_with(']') && head.contains('@'))
}

/// The first token of a line when it is a label with a colon (`Conky:`,
/// `./start_conky.sh:`, `timed_thread.c:125:`), without the colon.
fn colon_prefix(line: &str) -> Option<&str> {
    let first = line.split_whitespace().next()?;
    let core = first.strip_suffix(':')?;
    (!core.is_empty()).then_some(core)
}

/// A line a program printed: `Conky: llua_do_call: function … failed`,
/// `conky: timed_thread.c:125: … Assertion … failed.`, `./start_conky.sh:
/// line 5: 13597 Aborted …`. The label is technical text (a path, a file
/// with a line number), a program name in lower case, or it is followed by
/// a second label that is an identifier.
fn is_log_line(line: &str) -> bool {
    let Some(core) = colon_prefix(line) else {
        return false;
    };
    let technical = crate::translator::is_technical_token(core)
        || core
            .split(':')
            .next()
            .is_some_and(|f| f.contains('.') && core.contains(':'));
    let program = core
        .chars()
        .all(|c| c.is_ascii_lowercase() || "-_".contains(c))
        && (is_latin_word(core) || crate::translator::is_product_name_token(core));
    let second_label = line
        .split_whitespace()
        .nth(1)
        .and_then(|t| t.strip_suffix(':'))
        .is_some_and(|t| {
            crate::translator::is_snake_case(t) || crate::translator::is_technical_token(t)
        });
    technical || program || second_label
}

/// Which text segments are console output pasted into a comment — they stay
/// as written, while the prose around them is translated.
///
/// ⭐ WHY (OCS 1115388 «Future Blue Conky» comments, 29.11.2026): a comment
/// of prose and program messages either stayed English whole, or the
/// messages were translated («Conky: настольное окно (1800003) - это
/// подwindow корневого окна», «$ ls конфигурация шрифтов pix scripts»).
/// A console block starts at a prompt line (`$ …`) or a program message
/// ([`is_log_line`]) and lasts to an empty line; inside it every line is
/// console. A line with the same `Label:` as a program message anywhere in
/// the text is a message of the same program (`Conky: drawing to desktop
/// window`).
pub fn console_lines(segments: &[crate::translator::Segment]) -> Vec<bool> {
    use crate::translator::Segment;
    let mut out = vec![false; segments.len()];
    let lines: Vec<(usize, &str)> = segments
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s {
            Segment::Text { stripped, .. } if !stripped.trim().is_empty() => {
                Some((i, stripped.as_str()))
            }
            _ => None,
        })
        .collect();
    let labels: Vec<&str> = lines
        .iter()
        .filter(|(_, l)| is_log_line(l))
        .filter_map(|(_, l)| colon_prefix(l))
        .collect();
    let mut in_block = false;
    let mut breaks = 0usize;
    for (i, seg) in segments.iter().enumerate() {
        match seg {
            Segment::Text { stripped, .. } => {
                let line = stripped.trim();
                if line.is_empty() {
                    continue;
                }
                breaks = 0;
                let same_program = colon_prefix(line).is_some_and(|p| labels.contains(&p));
                if is_prompt_line(line) || is_log_line(line) || same_program {
                    in_block = true;
                    out[i] = true;
                } else if in_block {
                    out[i] = true;
                }
            }
            Segment::Literal { text } => {
                let low = text.to_ascii_lowercase();
                if low.starts_with("<br") {
                    breaks += 1;
                    if breaks >= 2 {
                        in_block = false;
                    }
                } else if [
                    "<p", "</p", "<hr", "<h", "</h", "<ul", "</ul", "<ol", "</ol",
                ]
                .iter()
                .any(|t| low.starts_with(t))
                {
                    in_block = false;
                }
            }
        }
    }
    out
}

// ── Font lists, variant names, item titles ───────────────────────────────

/// Headings that open a list of fonts: every line under them is a font name.
const FONT_HEADINGS: &[&str] = &[
    "font",
    "fonts",
    "font source",
    "font sources",
    "fonts source",
    "fonts sources",
    "fonts used",
    "used fonts",
    "font used",
];

/// Which text segments are font names of a font list: the lines after a
/// «Font Source(s):» / «Fonts:» heading up to an empty line or the end of
/// the block. A line is a name when it is one to four Capitalized Latin
/// words (`Scout`, `Bebas Neue`, `Manjari`).
///
/// ⭐ WHY (OCS 1961175 «Alterf», 1869486 «Mimosa Dark», 29.11.2026): «Font
/// Source :» followed by lines Scout, Manjari, Oswald, Abel, Inter came out
/// as «Скаут», «Манджари», «Освальд», «Абель», «Интер». A font is a name the
/// person has to find as written. Linked names are kept by
/// [`crate::translator::is_name_link`] (font pages); this rule covers a list
/// written without links.
pub fn font_list_names(segments: &[crate::translator::Segment]) -> Vec<bool> {
    use crate::translator::Segment;
    let mut out = vec![false; segments.len()];
    let mut in_list = false;
    let mut breaks = 0usize;
    for (i, seg) in segments.iter().enumerate() {
        match seg {
            Segment::Text { stripped, .. } => {
                let key = stripped.trim().trim_end_matches(':').trim().to_lowercase();
                if key.is_empty() {
                    continue;
                }
                if FONT_HEADINGS.contains(&key.as_str()) {
                    in_list = true;
                    breaks = 0;
                    continue;
                }
                if in_list && is_font_name_line(stripped) {
                    out[i] = true;
                    breaks = 0;
                } else {
                    in_list = false;
                }
            }
            Segment::Literal { text } => {
                let low = text.to_ascii_lowercase();
                if low.starts_with("<br") {
                    breaks += 1;
                    if breaks >= 2 {
                        in_list = false;
                    }
                } else if ["<p", "</p", "<hr", "<h", "</h", "<pre", "</ul", "</ol"]
                    .iter()
                    .any(|t| low.starts_with(t))
                {
                    in_list = false;
                }
            }
        }
    }
    out
}

/// One to four words, each Capitalized or a digit run (`Bebas Neue`, `Font
/// Awesome 6`), Latin letters only, no English function word.
fn is_font_name_line(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    (1..=4).contains(&words.len())
        && words.iter().all(|w| {
            w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c))
                && (w.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                    || w.chars().all(|c| c.is_ascii_digit()))
                && !NOT_NAMES.contains(&w.to_ascii_lowercase().as_str())
        })
}

/// Which text segments are variant names: a bold label right before a dash
/// that starts a line or a list item — «<li><b>Amethyst</b> – featuring
/// elegant purplish tones», «<b>Verdant</b> – a bold mix…» (OCS 1869486,
/// 29.11.2026: «Аметист», «Вердант», while the files are
/// `Mimosa-Amethyst…`). The label is one to three Capitalized Latin words,
/// not a heading the glossary knows and not a function or label word.
pub fn variant_names(segments: &[crate::translator::Segment]) -> Vec<bool> {
    use crate::translator::Segment;
    let mut out = vec![false; segments.len()];
    let tag = |seg: Option<&Segment>, names: &[&str]| -> bool {
        matches!(seg, Some(Segment::Literal { text })
            if names.iter().any(|n| text.to_ascii_lowercase().starts_with(n)))
    };
    for i in 1..segments.len() {
        let Segment::Text { stripped, .. } = &segments[i] else {
            continue;
        };
        if !tag(segments.get(i - 1), &["<b>", "<b ", "<strong"])
            || !tag(segments.get(i + 1), &["</b", "</strong"])
        {
            continue;
        }
        // The line starts with the bold label.
        let line_start = i < 2
            || tag(
                segments.get(i - 2),
                &["<li", "<br", "<p", "</h", "<ul", "<ol"],
            );
        let dash_after = matches!(segments.get(i + 2), Some(Segment::Text { stripped, .. })
            if stripped.trim_start().starts_with(['–', '—', '-']));
        let words: Vec<&str> = stripped.split_whitespace().collect();
        let name_shaped = (1..=3).contains(&words.len())
            && words.iter().all(|w| {
                is_capitalized(w)
                    && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    && !is_not_name(w)
            })
            && glossary_segment("en", "ru", stripped).is_none();
        if line_start && dash_after && name_shaped {
            out[i] = true;
        }
    }
    out
}

/// Words of an item TYPE in a title «Name - Conky themes pack».
const ITEM_TYPE_WORDS: &[&str] = &[
    "theme",
    "themes",
    "pack",
    "icon",
    "icons",
    "cursor",
    "cursors",
    "font",
    "fonts",
    "widget",
    "widgets",
    "applet",
    "applets",
    "desklet",
    "desklets",
    "skin",
    "skins",
    "wallpaper",
    "wallpapers",
    "collection",
    "set",
    "suite",
    "edition",
    "series",
];

/// A title of a store item or a series, written as plain text: «Draco -
/// Conky themes pack», «Leonis - Conky themes pack» (OCS 1869486/1961175,
/// 29.11.2026: «Драко - Conky тематический пакет»). A name of one to four
/// Capitalized words, a dash, and words of an item type with product names.
/// The same titles as links stay as written ([`crate::translator::is_name_link`]),
/// so a plain one does too.
pub fn is_item_title(text: &str) -> bool {
    let t = text.trim();
    let Some((head, tail)) = t
        .split_once(" - ")
        .or_else(|| t.split_once(" – "))
        .or_else(|| t.split_once(" — "))
    else {
        return false;
    };
    let head_words: Vec<&str> = head.split_whitespace().collect();
    let tail_words: Vec<&str> = tail.split_whitespace().collect();
    let type_word = |w: &&str| ITEM_TYPE_WORDS.contains(&w.to_lowercase().as_str());
    (1..=4).contains(&head_words.len())
        && head_words.iter().all(|w| {
            w.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && w.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.()[]".contains(c))
        })
        && (1..=4).contains(&tail_words.len())
        && tail_words.iter().any(type_word)
        && tail_words
            .iter()
            .all(|w| type_word(w) || crate::translator::is_product_name_token(w))
}

/// One to three Latin words (letters, digits, `-_.+`), none of them an
/// English function word.
fn is_package_item(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    (1..=3).contains(&words.len())
        && words.iter().all(|w| {
            w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c))
                && w.chars().any(|c| c.is_ascii_alphabetic())
                && !NOT_NAMES.contains(&w.to_ascii_lowercase().as_str())
        })
}

/// «a Conky виджет…»: the engine left the source's English article at the
/// start of a Russian translation (the name after it was under a
/// placeholder). Russian has no articles — the stray one goes.
pub fn drop_stray_article(src: &str, tgt: &str, translated: &str) -> String {
    if src != "en" || tgt != "ru" {
        return translated.to_string();
    }
    let lead = translated.len() - translated.trim_start().len();
    for art in ["a ", "an ", "the ", "A ", "An ", "The "] {
        if let Some(rest) = translated[lead..].strip_prefix(art) {
            if rest.chars().any(|c| matches!(c, 'а'..='я' | 'А'..='Я')) {
                return format!("{}{rest}", &translated[..lead]);
            }
        }
    }
    translated.to_string()
}

// ── Credits: nicknames after a label ─────────────────────────────────────

/// Which text segments are a person's nickname in a credits line:
/// «Bargraph : <b>wlourf</b>», «Mini Clock : <b>easysid</b>» (OCS 2200954,
/// 28.11: «влёрф», «легкосид»). A segment of ONE token right after a text
/// ending with «:» or «by» (tags between them do not count) is a nickname,
/// and a nickname is never translated.
///
/// In a «Label : nickname» line the label is the NAME of the credited piece
/// («Ringsmeter», «Bargraph», «Mini Clock» — Lua scripts; the engine made
/// «Кольцевой метры», «Та часть бара» of them): a label of one to three
/// Latin words is kept too.
pub fn credit_names(segments: &[crate::translator::Segment]) -> Vec<bool> {
    use crate::translator::Segment;
    let mut out = vec![false; segments.len()];
    let mut prev: Option<(usize, &str)> = None;
    for (i, seg) in segments.iter().enumerate() {
        let Segment::Text { stripped, .. } = seg else {
            continue;
        };
        if let Some((at, p)) = prev {
            let p = p.trim_end();
            let colon = p.ends_with(':');
            let by = p.to_lowercase().ends_with(" by") || p.eq_ignore_ascii_case("by");
            if (colon || by) && is_nickname(stripped) {
                out[i] = true;
                let label = p.trim_end_matches(':').trim();
                // A heading is not a credited piece: «Requires:» before a
                // list of packages stayed English (Ridge V2, 29.11.2026).
                let heading = glossary_segment("en", "ru", label).is_some()
                    || REQUIREMENT_HEADINGS.contains(&label.to_lowercase().as_str());
                if colon && is_package_item(label) && !heading {
                    out[at] = true;
                }
            }
        }
        prev = Some((i, stripped.as_str()));
    }
    out
}

/// One token of Latin letters, digits, `_`, `-`, `.` with at least one
/// letter, written the way logins are: starting lower-case (`wlourf`) or
/// with a digit or `_` inside (`londonali1010`). A Capitalized word after a
/// colon («…the CFG table at the top: | Setting |») is a heading, not a login.
fn is_nickname(text: &str) -> bool {
    let t = text.trim();
    !t.is_empty()
        && !t.contains(char::is_whitespace)
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
        && t.chars().any(|c| c.is_ascii_alphabetic())
        && (t.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            || t.chars().any(|c| c.is_ascii_digit() || c == '_'))
}

/// A nickname at the end of a credits line inside ONE text node
/// («Theme by eliverlara», «Bargraph : wlourf»): the last token after «:»
/// or «by», to be guarded.
pub fn trailing_nickname(text: &str) -> Option<String> {
    let t = text.trim_end();
    let (head, tail) = t.rsplit_once(char::is_whitespace)?;
    let head = head.trim_end();
    let label = head.ends_with(':')
        || head.to_lowercase().ends_with(" by")
        || head.eq_ignore_ascii_case("by");
    (label && is_nickname(tail) && tail.len() >= 3).then(|| tail.to_string())
}

/// Entities of plain punctuation in a text → the characters themselves.
///
/// ⭐ WHY (OCS 2200954 comments, 28.11). The comment path escapes `'` as
/// `&#x27;`, and the segmenter keeps every character reference as its own
/// node: «I&#x27;m using it…» reached the engine as «I», «m using it…»,
/// «doesn» + «t appear» — and came back as «Дон&#x27;не знаю», «Конки», half
/// the sentences in English. Quotes, apostrophes, dashes and the
/// non-breaking space carry no markup, so they are decoded before the
/// translation; `&lt;`, `&gt;` and `&amp;` stay, they do.
pub fn decode_punctuation_entities(text: &str) -> String {
    const PLAIN: &[(&str, &str)] = &[
        ("&#x27;", "'"),
        ("&#39;", "'"),
        ("&#039;", "'"),
        ("&apos;", "'"),
        ("&rsquo;", "’"),
        ("&lsquo;", "‘"),
        ("&#8217;", "’"),
        ("&#x2019;", "’"),
        ("&quot;", "\""),
        ("&#34;", "\""),
        ("&#x22;", "\""),
        ("&ldquo;", "“"),
        ("&rdquo;", "”"),
        ("&laquo;", "«"),
        ("&raquo;", "»"),
        ("&mdash;", "—"),
        ("&ndash;", "–"),
        ("&hellip;", "…"),
        ("&nbsp;", "\u{a0}"),
        ("&times;", "×"),
    ];
    if !text.contains('&') {
        return text.to_string();
    }
    // Only in text between tags: inside a tag (`href="…&quot;…"`) the
    // entity is part of the attribute syntax.
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let tag_at = rest.find('<').unwrap_or(rest.len());
        let mut chunk = rest[..tag_at].to_string();
        for (entity, ch) in PLAIN {
            if chunk.contains(entity) {
                chunk = chunk.replace(entity, ch);
            }
        }
        out.push_str(&chunk);
        rest = &rest[tag_at..];
        if rest.is_empty() {
            break;
        }
        let tag_end = rest.find('>').map_or(rest.len(), |e| e + 1);
        out.push_str(&rest[..tag_end]);
        rest = &rest[tag_end..];
    }
    out
}
// ── The source language of Latin-script text ──────────────────────────────

/// Frequent function words and telltale letters of Latin-script languages.
/// Words shared by several languages count for each of them; the letters
/// (`ã`, `ç`, `ñ`, `ß`…) weigh double.
const LATIN_LANGUAGES: &[(&str, &[&str], &str)] = &[
    (
        "en",
        &[
            "the", "and", "of", "to", "is", "with", "for", "this", "that", "it", "you", "your",
            "are", "be", "from", "by", "will", "can", "if", "not", "on", "in", "my", "have", "has",
            "was", "all",
        ],
        "",
    ),
    (
        "pt",
        &[
            "o", "os", "da", "do", "das", "dos", "para", "com", "em", "no", "na", "um", "uma",
            "que", "não", "seu", "sua", "ao", "por", "mais", "você", "também", "está", "são",
            "simples", "arquivo", "pasta", "alguns", "precisem", "adicione", "copie", "atual",
            "bom", "pra", "vc", "como", "queria", "saber", "muito", "obrigado", "mas", "eu", "tem",
            "ícones", "tema", "isso", "olá", "ola", "obrigada", "valeu", "qual", "comando",
        ],
        "ãõç",
    ),
    (
        "es",
        &[
            "el", "los", "las", "del", "para", "con", "en", "una", "que", "es", "por", "su", "tu",
            "y", "se", "al", "más", "archivo", "carpeta", "este", "esta", "tema", "gracias",
            "hola", "muy", "bonito",
        ],
        "ñ¿¡",
    ),
    (
        "fr",
        &[
            "le", "les", "des", "du", "pour", "avec", "une", "est", "et", "sur", "dans", "pas",
            "vous", "votre", "ce", "cette", "il", "ne", "fichier", "dossier", "merci", "beau",
            "belle", "très", "bonjour", "salut", "je", "mon", "ma",
        ],
        "çèêàù",
    ),
    (
        "de",
        &[
            "der", "die", "das", "und", "ist", "mit", "für", "ein", "eine", "nicht", "auf", "den",
            "dem", "zu", "von", "sie", "ich", "auch", "wird", "datei", "ordner", "danke", "schön",
            "sehr",
        ],
        "äöüß",
    ),
    (
        "it",
        &[
            "il", "lo", "gli", "di", "della", "per", "con", "un", "che", "non", "sono", "questo",
            "questa", "del", "nel", "anche", "cartella", "grazie", "ciao", "bello",
        ],
        "àèìòù",
    ),
    (
        "nl",
        &[
            "het", "een", "en", "van", "voor", "met", "niet", "op", "te", "dat", "ook", "deze",
            "bestand", "map",
        ],
        "",
    ),
    (
        "pl",
        &[
            "i", "w", "z", "na", "nie", "się", "jest", "że", "dla", "jak", "oraz", "plik", "folder",
        ],
        "ąęłńśźż",
    ),
    (
        "tr",
        &[
            "ve", "bir", "bu", "için", "ile", "da", "de", "değil", "olarak", "dosya", "klasör",
        ],
        "ğış",
    ),
    (
        "cs",
        &[
            "je", "se", "na", "pro", "ale", "jak", "není", "soubor", "složka",
        ],
        "ěřů",
    ),
];

/// Words people write in short store comments — thanks, praise, «doesn't
/// work», «how to install». A function-word list alone rarely gets a
/// two-word comment past the threshold: «Muito obrigado», «Grazie mille»,
/// «Vielen Dank!» have no articles at all. These words weigh double.
///
/// Words several languages share (`tema`, `funciona`, `excelente`) are listed
/// for each of them, as in [`LATIN_LANGUAGES`].
const LATIN_COMMENT_WORDS: &[(&str, &[&str])] = &[
    (
        "en",
        &[
            "thanks",
            "thank",
            "thx",
            "great",
            "nice",
            "awesome",
            "love",
            "beautiful",
            "cool",
            "pretty",
            "good",
            "job",
            "works",
            "working",
            "work",
            "doesn",
            "don",
            "didn",
            "can",
            "how",
            "where",
            "what",
            "perfect",
            "amazing",
            "man",
            "dude",
            "wow",
            "very",
            "theme",
            "install",
            "please",
            "help",
            "gorgeous",
            "fantastic",
            "get",
            "i",
            "me",
            "it's",
        ],
    ),
    (
        "pt",
        &[
            "obrigado",
            "obrigada",
            "valeu",
            "muito",
            "lindo",
            "linda",
            "ficou",
            "parabéns",
            "trabalho",
            "funciona",
            "demais",
            "adorei",
            "baixo",
            "baixar",
            "relógio",
            "ótimo",
            "ótima",
            "aparece",
            "onde",
            "instalar",
            "pelo",
            "pela",
            "excelente",
            "amigo",
            "fonte",
        ],
    ),
    (
        "es",
        &[
            "gracias",
            "muchas",
            "muchos",
            "mucho",
            "muy",
            "bonito",
            "bonita",
            "encanta",
            "excelente",
            "trabajo",
            "amigo",
            "funciona",
            "instalo",
            "instalar",
            "cómo",
            "dónde",
            "descargo",
            "descargar",
            "gusta",
            "qué",
            "buen",
            "bueno",
            "buena",
            "reloj",
            "compartir",
            "sistema",
            "mi",
            "me",
            "lo",
            "aparece",
            "fuente",
        ],
    ),
    (
        "fr",
        &[
            "merci",
            "beaucoup",
            "magnifique",
            "superbe",
            "génial",
            "joli",
            "jolie",
            "thème",
            "travail",
            "bonjour",
            "marche",
            "chez",
            "moi",
            "adore",
            "partage",
            "manque",
            "où",
            "trouver",
            "installer",
            "icônes",
        ],
    ),
    (
        "de",
        &[
            "danke",
            "vielen",
            "dank",
            "sehr",
            "schön",
            "schönes",
            "schöne",
            "tolle",
            "toll",
            "arbeit",
            "funktioniert",
            "leider",
            "wie",
            "installiere",
            "gefällt",
            "gut",
            "wo",
            "finde",
            "schrift",
            "geht",
            "mir",
            "bei",
        ],
    ),
    (
        "it",
        &[
            "grazie",
            "mille",
            "bellissimo",
            "bellissima",
            "ottimo",
            "ottima",
            "lavoro",
            "funziona",
            "complimenti",
            "molto",
            "bello",
            "bella",
            "bel",
            "vedo",
            "orologio",
        ],
    ),
    (
        "nl",
        &[
            "bedankt", "mooi", "mooie", "heel", "werkt", "thema", "dank", "bij", "mij", "werk",
            "prima",
        ],
    ),
    (
        "pl",
        &[
            "dzięki",
            "dziękuję",
            "świetny",
            "świetna",
            "motyw",
            "działa",
            "bardzo",
            "ładne",
            "ikony",
            "moim",
            "systemie",
            "robota",
            "gdzie",
            "znajdę",
            "czcionkę",
        ],
    ),
    (
        "tr",
        &[
            "teşekkürler",
            "teşekkür",
            "çok",
            "güzel",
            "harika",
            "iş",
            "çalışmıyor",
            "olmuş",
            "iyi",
        ],
    ),
    (
        "cs",
        &[
            "díky",
            "děkuji",
            "moc",
            "pěkné",
            "pěkný",
            "krásné",
            "nefunguje",
            "skvělá",
            "skvělé",
            "práce",
        ],
    ),
];

/// The language of a Latin-script text: `en` unless another language's
/// words clearly win, or `None` without any words to judge by.
///
/// ⭐ WHY (OCS 2132097 «Karen», 28.11). The core's script heuristic calls
/// any Latin text English, and with no `pt→ru` model the decision fell back
/// to `en`: the Portuguese description went to the English model and came
/// back as «Копия пасты Karen para ~/…» — half Russian, half Portuguese.
/// Now the source language is judged by the text; a language without a
/// model is not translated at all.
///
/// The mistakes are not equal. Another language taken for English goes to
/// the English model and comes back as a mix; English taken for another
/// language with no model just stays English. So the threshold leans
/// towards «another language».
pub fn latin_language(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return None;
    }
    let comment_words = |code: &str| -> &[&str] {
        LATIN_COMMENT_WORDS
            .iter()
            .find(|(c, _)| *c == code)
            .map_or(&[], |(_, list)| *list)
    };
    let score = |code: &str, list: &[&str], letters: &str| -> usize {
        let comment = comment_words(code);
        words
            .iter()
            .map(|w| usize::from(list.contains(w)) + 2 * usize::from(comment.contains(w)))
            .sum::<usize>()
            + 2 * lower.chars().filter(|c| letters.contains(*c)).count()
    };
    let (en_code, en_list, en_letters) = LATIN_LANGUAGES[0];
    let en = score(en_code, en_list, en_letters);
    let best = LATIN_LANGUAGES[1..]
        .iter()
        .map(|(code, list, letters)| (*code, score(code, list, letters)))
        .max_by_key(|(_, s)| *s)?;
    // A long text: at least three signs and half again as many as English
    // has, so a stray «de» or «a» in an English description does not flip it.
    // A short comment (up to six words) has room for only one or two signs:
    // two and more than English are enough. «Merci beaucoup ce beau conky»
    // went to the English model as «Мерси налых се beau conky» (OCS 1115388
    // comments, 29.11.2026).
    // A text without a single English sign needs two signs whatever its
    // length: «el cursor antiguo de roblox para linux».
    let short = words.len() <= 6;
    if (best.1 >= 3 && best.1 * 2 > en * 3)
        || (short && best.1 >= 2 && best.1 > en)
        || (en == 0 && best.1 >= 2)
    {
        Some(best.0)
    } else {
        Some("en")
    }
}

/// Frequent Ukrainian words written without і ї є ґ — none of them is a
/// Russian word.
const UKRAINIAN_WORDS: &[&str] = &[
    "дякую",
    "дуже",
    "гарна",
    "гарний",
    "гарне",
    "чудова",
    "чудово",
    "чудовий",
    "працює",
    "також",
    "що",
    "бачу",
    "годинника",
    "вже",
    "якщо",
];

/// The language of a text by its script alone, for the scripts the core's
/// heuristic does not tell apart: Japanese kana, Korean hangul, Chinese
/// characters, and Ukrainian among Cyrillic texts. `None` — the script
/// says nothing more than [`crate::translator::detect_lang_heuristic`].
///
/// Without this, «ありがとうございます» had no language at all and
/// «Дуже гарна тема, дякую» was taken for Russian and shown untranslated as
/// if the reader could read it.
pub fn script_language(text: &str) -> Option<&'static str> {
    let count = |f: &dyn Fn(char) -> bool| text.chars().filter(|&c| f(c)).count();
    let kana = count(&|c| ('\u{3040}'..='\u{30ff}').contains(&c));
    let hangul = count(&|c| {
        ('\u{ac00}'..='\u{d7af}').contains(&c)
            || ('\u{1100}'..='\u{11ff}').contains(&c)
            || ('\u{3130}'..='\u{318f}').contains(&c)
    });
    let han = count(&|c| ('\u{4e00}'..='\u{9fff}').contains(&c));
    let latin = count(&|c| c.is_ascii_alphabetic());
    let cjk = kana + hangul + han;
    if cjk > 0 && cjk >= latin {
        return Some(if kana > 0 {
            "ja"
        } else if hangul > 0 {
            "ko"
        } else {
            "zh"
        });
    }
    // Ukrainian has і ї є ґ, Russian has ы э ъ ё; a text with the first and
    // none of the second is Ukrainian. A short comment may have neither
    // («Дуже гарна тема, дякую»), so frequent Ukrainian words count too.
    // Only for a text that is mostly Cyrillic: an English description with
    // a Ukrainian paragraph below is still English for the reader.
    let cyrillic = count(&|c| ('\u{0400}'..='\u{04ff}').contains(&c));
    if cyrillic == 0 || cyrillic < latin {
        return None;
    }
    let lower = text.to_lowercase();
    let ru = lower.chars().filter(|c| "ыэъё".contains(*c)).count();
    if ru > 0 {
        return None;
    }
    let uk_letters = lower.chars().filter(|c| "іїєґ".contains(*c)).count();
    let uk_words = lower
        .split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| UKRAINIAN_WORDS.contains(w))
        .count();
    if uk_letters > 0 || uk_words > 0 {
        return Some("uk");
    }
    None
}
// i18n-exempt-end
