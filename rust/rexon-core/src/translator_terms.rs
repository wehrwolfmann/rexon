//! Appearance terms in description translation: font styles, «terminal
//! font», «icon theme», «color scheme», «window decoration», «dock» — the
//! words of the very sections Rexon shows the descriptions in.
//!
//! ⭐ WHY. The live Firefox `en→ru` model has no domain: on the KDE Store
//! description of «IRIX System Font» (OCS 2360555, 06.12.2026) it gave
//! «Bold Italic 12 pt» → «Смелый курс 12 pt», «Custom font» → «Том женный
//! шрифт на заказ», «IRIX terminal font» → «клеммным шрифтом IRIX»,
//! «General: Regular 12 pt» → «Обыкновенный: Регулярный 12 pt», «sound
//! theme» → «ундаментальная тема». The wrong words differ from run to run
//! («клеммным» in the paragraph, «оконечным» alone), so a fix of the wrong
//! word after the engine ([`crate::translator::TermFix`]) can only chase
//! them.
//!
//! ⚠️ WHY NOT A BARE `@0@` PLACEHOLDER IN PROSE. Measured on the same model
//! (06.12.2026): in prose a placeholder in place of a NOUN PHRASE loses
//! the grammar around it and breaks its neighbours — «Please download the
//! @0@ from the link below» → «загрузите @0@ ссылку ниже», «The colors of
//! the @0@ match the wallpaper» → «цвета @0@ цвета в паре», four
//! placeholders in one list come back doubled («(@0@, @1@, @1@, @2@, @2@,
//! @3@)»), and «вместе с IRIX, @0@ набором…» moves it. Nothing in such an
//! answer says which case the term must take.
//!
//! So there are two tools, each where the measurement says it holds:
//!
//!   1. **A carrier** ([`Carrier`]) for a noun-phrase term in prose. The
//!      term goes to the engine as its plain head word («the IRIX terminal
//!      font» → «the IRIX font»), which the model knows well and declines
//!      by itself: «вместе с шрифтом IRIX, набором Indigo Reality, темой
//!      Irixium». After the engine the carrier's form is swapped for the
//!      SAME form of the term: «шрифтом» → «терминальным шрифтом» (both
//!      instrumental singular — the table of forms, not a guess of the
//!      case). The carrier is a placeholder the model declines.
//!   2. **A placeholder `@N@`** ([`crate::translator::name_placeholder`])
//!      for a font style VALUE — a run of style words before a size («Bold
//!      italic 12 pt»). There it holds («меню: @0@ 12 pt» comes back
//!      intact), and a value needs no case: it gets the neutral nominative
//!      form, «жирный курсив». A whole line of the font settings («General:
//!      Regular 12 pt») does not go to the engine at all
//!      ([`font_setting_line`]): the labels are KDE's own (`kcm_fonts`).
//!
//! When the answer does not let us put the term back (the carrier's forms
//! are not found exactly as many times as they were given, a placeholder
//! is lost), the glue asks the engine for that sentence once more without
//! any substitution — the old behaviour, never a mess.
//!
//! Languages: the table is per TARGET language. Rexon translates
//! descriptions into Russian only — the delivery ships `en→ru`, and the
//! downloadable models are X→en for the X→en→ru chain
//! (`data/translate-models.json`), so the en→ru leg is where every
//! description passes. A target without a table gets no substitution.
//!
//! The Russian words follow the yardstick of the glossary — how Russian
//! users meet them: Rexon's own section names in `po/ru.po` («Декорации
//! окон», «Тема звуков», «Док», «Цветовые схемы», «Глобальные темы») and
//! KDE ru (`kcm_fonts`: «Обычный текст:», «Моноширинный:», «Маленький:»).

use crate::translator::{name_placeholder, NAME_PLACEHOLDER_MARK};

// i18n-exempt-begin: translation glossary data — Russian forms of appearance
// terms the machine translation is fixed with, not interface text.

// ── Nouns: forms by case and number ───────────────────────────────────────

/// Twelve forms: singular nominative, genitive, dative, accusative,
/// instrumental, prepositional, then the same six in the plural.
pub type Paradigm = [&'static str; 12];

/// Grammatical gender of a noun: what the adjective of a term agrees with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Masculine,
    Feminine,
}

/// A Russian noun with its forms.
#[derive(Debug)]
pub struct Noun {
    pub forms: Paradigm,
    pub gender: Gender,
}

pub const FONT: Noun = Noun {
    forms: [
        "шрифт",
        "шрифта",
        "шрифту",
        "шрифт",
        "шрифтом",
        "шрифте",
        "шрифты",
        "шрифтов",
        "шрифтам",
        "шрифты",
        "шрифтами",
        "шрифтах",
    ],
    gender: Gender::Masculine,
};

pub const SET: Noun = Noun {
    forms: [
        "набор",
        "набора",
        "набору",
        "набор",
        "набором",
        "наборе",
        "наборы",
        "наборов",
        "наборам",
        "наборы",
        "наборами",
        "наборах",
    ],
    gender: Gender::Masculine,
};

pub const WIDGET: Noun = Noun {
    forms: [
        "виджет",
        "виджета",
        "виджету",
        "виджет",
        "виджетом",
        "виджете",
        "виджеты",
        "виджетов",
        "виджетам",
        "виджеты",
        "виджетами",
        "виджетах",
    ],
    gender: Gender::Masculine,
};

pub const DOCK: Noun = Noun {
    forms: [
        "док",
        "дока",
        "доку",
        "док",
        "доком",
        "доке",
        "доки",
        "доков",
        "докам",
        "доки",
        "доками",
        "доках",
    ],
    gender: Gender::Masculine,
};

pub const THEME: Noun = Noun {
    forms: [
        "тема",
        "темы",
        "теме",
        "тему",
        "темой",
        "теме",
        "темы",
        "тем",
        "темам",
        "темы",
        "темами",
        "темах",
    ],
    gender: Gender::Feminine,
};

pub const SCHEME: Noun = Noun {
    forms: [
        "схема",
        "схемы",
        "схеме",
        "схему",
        "схемой",
        "схеме",
        "схемы",
        "схем",
        "схемам",
        "схемы",
        "схемами",
        "схемах",
    ],
    gender: Gender::Feminine,
};

pub const PANEL: Noun = Noun {
    forms: [
        "панель",
        "панели",
        "панели",
        "панель",
        "панелью",
        "панели",
        "панели",
        "панелей",
        "панелям",
        "панели",
        "панелями",
        "панелях",
    ],
    gender: Gender::Feminine,
};

pub const DECORATION: Noun = Noun {
    forms: [
        "декорация",
        "декорации",
        "декорации",
        "декорацию",
        "декорацией",
        "декорации",
        "декорации",
        "декораций",
        "декорациям",
        "декорации",
        "декорациями",
        "декорациях",
    ],
    gender: Gender::Feminine,
};

// ── Carriers ───────────────────────────────────────────────────────────────

/// An English word the engine translates into ONE known Russian noun and
/// declines by itself; it stands in for a term on the way to the engine.
#[derive(Debug)]
pub struct Carrier {
    pub en: &'static str,
    pub en_plural: &'static str,
    pub noun: &'static Noun,
}

/// Measured on the live model (06.12.2026): «font» → «шрифт», «set» →
/// «набор», «widget» → «виджет», «theme» → «тема», «scheme» → «схема»,
/// «panel» → «панель» in every phrase tried, all cases.
pub const CARRIER_FONT: Carrier = Carrier {
    en: "font",
    en_plural: "fonts",
    noun: &FONT,
};
pub const CARRIER_SET: Carrier = Carrier {
    en: "set",
    en_plural: "sets",
    noun: &SET,
};
pub const CARRIER_WIDGET: Carrier = Carrier {
    en: "widget",
    en_plural: "widgets",
    noun: &WIDGET,
};
pub const CARRIER_THEME: Carrier = Carrier {
    en: "theme",
    en_plural: "themes",
    noun: &THEME,
};
pub const CARRIER_SCHEME: Carrier = Carrier {
    en: "scheme",
    en_plural: "schemes",
    noun: &SCHEME,
};
pub const CARRIER_PANEL: Carrier = Carrier {
    en: "panel",
    en_plural: "panels",
    noun: &PANEL,
};

const MASCULINE_CARRIERS: &[&Carrier] = &[&CARRIER_FONT, &CARRIER_SET, &CARRIER_WIDGET];
const FEMININE_CARRIERS: &[&Carrier] = &[&CARRIER_THEME, &CARRIER_SCHEME];

// ── Terms ──────────────────────────────────────────────────────────────────

/// The adjective in front of a term's head noun.
#[derive(Debug, Clone, Copy)]
pub enum Adjective {
    None,
    /// A hard-stem adjective: `терминальн` → терминальный, терминальная, …
    Hard(&'static str),
    /// «свой» — its own declension.
    Own,
}

/// An appearance term: its English spellings and its Russian phrase.
#[derive(Debug)]
pub struct AppearanceTerm {
    /// Target language of the Russian phrase.
    pub tgt: &'static str,
    /// Singular spellings, lower case; words are separated by one space
    /// (a hyphen in the text matches too: «fixed-width font»).
    pub en: &'static [&'static str],
    pub en_plural: &'static [&'static str],
    pub adjective: Adjective,
    pub head: &'static Noun,
    /// Words after the head, the same in every form: «значков», «окон».
    pub tail: &'static str,
    /// Carriers in order of preference; their nouns share the head's gender.
    pub carriers: &'static [&'static Carrier],
    /// The term is an ordinary English word as well («dock a window»): it
    /// counts only after a determiner or a name («the dock», «Plank dock»).
    pub after_determiner: bool,
}

const fn term(
    en: &'static [&'static str],
    en_plural: &'static [&'static str],
    adjective: Adjective,
    head: &'static Noun,
    tail: &'static str,
    carriers: &'static [&'static Carrier],
) -> AppearanceTerm {
    AppearanceTerm {
        tgt: "ru",
        en,
        en_plural,
        adjective,
        head,
        tail,
        carriers,
        after_determiner: false,
    }
}

/// The dictionary of appearance terms.
///
/// Adding a term: the Russian phrase by the yardstick (Rexon's po/ru.po,
/// KDE ru), a head from the nouns above, carriers of the head's gender, a
/// line in the unit tests. The check `carrier_forms_map_to_one_term_form`
/// refuses a carrier whose forms cannot be told apart for this term.
pub const APPEARANCE_TERMS: &[AppearanceTerm] = &[
    // Fonts.
    term(
        &["terminal font", "console font"],
        &["terminal fonts", "console fonts"],
        Adjective::Hard("терминальн"),
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    term(
        &[
            "monospace font",
            "monospaced font",
            "mono font",
            "fixed width font",
            "fixed-width font",
        ],
        &[
            "monospace fonts",
            "monospaced fonts",
            "mono fonts",
            "fixed width fonts",
            "fixed-width fonts",
        ],
        Adjective::Hard("моноширинн"),
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    term(
        &["custom font"],
        &["custom fonts"],
        Adjective::Own,
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    term(
        &["system font"],
        &["system fonts"],
        Adjective::Hard("системн"),
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    term(
        &["bitmap font"],
        &["bitmap fonts"],
        Adjective::Hard("растров"),
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    term(
        &["pixel font"],
        &["pixel fonts"],
        Adjective::Hard("пиксельн"),
        &FONT,
        "",
        MASCULINE_CARRIERS,
    ),
    // Sets.
    term(
        &["icon set", "icon pack", "icons set", "icons pack"],
        &["icon sets", "icon packs"],
        Adjective::None,
        &SET,
        "значков",
        &[&CARRIER_SET, &CARRIER_FONT, &CARRIER_WIDGET],
    ),
    term(
        &["cursor set", "cursor pack", "cursors pack"],
        &["cursor sets", "cursor packs"],
        Adjective::None,
        &SET,
        "курсоров",
        &[&CARRIER_SET, &CARRIER_FONT, &CARRIER_WIDGET],
    ),
    term(
        &["wallpaper pack", "wallpaper set", "wallpapers pack"],
        &["wallpaper packs", "wallpaper sets"],
        Adjective::None,
        &SET,
        "обоев",
        &[&CARRIER_SET, &CARRIER_FONT, &CARRIER_WIDGET],
    ),
    // Themes (po/ru.po: «Тема звуков», «Глобальные темы», «Тема Plasma»).
    term(
        &["icon theme", "icons theme"],
        &["icon themes"],
        Adjective::None,
        &THEME,
        "значков",
        FEMININE_CARRIERS,
    ),
    term(
        &["cursor theme", "cursors theme", "mouse cursor theme"],
        &["cursor themes"],
        Adjective::None,
        &THEME,
        "курсоров",
        FEMININE_CARRIERS,
    ),
    term(
        &["global theme", "look and feel theme"],
        &["global themes"],
        Adjective::Hard("глобальн"),
        &THEME,
        "",
        FEMININE_CARRIERS,
    ),
    term(
        &["global plasma theme", "plasma global theme"],
        &["global plasma themes", "plasma global themes"],
        Adjective::Hard("глобальн"),
        &THEME,
        "Plasma",
        FEMININE_CARRIERS,
    ),
    term(
        &["sound theme", "sounds theme", "system sound theme"],
        &["sound themes"],
        Adjective::None,
        &THEME,
        "звуков",
        FEMININE_CARRIERS,
    ),
    term(
        &["plasma theme", "plasma desktop theme"],
        &["plasma themes"],
        Adjective::None,
        &THEME,
        "Plasma",
        FEMININE_CARRIERS,
    ),
    term(
        &["gtk theme"],
        &["gtk themes"],
        Adjective::None,
        &THEME,
        "GTK",
        FEMININE_CARRIERS,
    ),
    // Color schemes.
    term(
        &["terminal color scheme", "terminal colour scheme"],
        &["terminal color schemes", "terminal colour schemes"],
        Adjective::Hard("цветов"),
        &SCHEME,
        "терминала",
        &[&CARRIER_SCHEME, &CARRIER_THEME],
    ),
    term(
        &["color scheme", "colour scheme", "colorscheme"],
        &["color schemes", "colour schemes", "colorschemes"],
        Adjective::Hard("цветов"),
        &SCHEME,
        "",
        &[&CARRIER_SCHEME, &CARRIER_THEME],
    ),
    // Window decorations (po/ru.po: «Декорации окон»).
    term(
        &["window decoration", "windows decoration"],
        &["window decorations", "windows decorations"],
        Adjective::None,
        &DECORATION,
        "окон",
        FEMININE_CARRIERS,
    ),
    // Panels and widgets of Plasma — not the TV and not «плазменный».
    term(
        &["plasma panel"],
        &["plasma panels"],
        Adjective::None,
        &PANEL,
        "Plasma",
        &[&CARRIER_PANEL],
    ),
    term(
        &["plasma widget", "plasma applet"],
        &["plasma widgets", "plasma applets"],
        Adjective::None,
        &WIDGET,
        "Plasma",
        &[&CARRIER_WIDGET, &CARRIER_SET, &CARRIER_FONT],
    ),
    term(
        &["desktop widget"],
        &["desktop widgets"],
        Adjective::None,
        &WIDGET,
        "рабочего стола",
        &[&CARRIER_WIDGET, &CARRIER_SET, &CARRIER_FONT],
    ),
    // The dock: «Put it in the dock» → «положите его на скамью подсудимых».
    AppearanceTerm {
        tgt: "ru",
        en: &["dock"],
        en_plural: &["docks"],
        adjective: Adjective::None,
        head: &DOCK,
        tail: "",
        carriers: &[&CARRIER_WIDGET, &CARRIER_SET, &CARRIER_FONT],
        after_determiner: true,
    },
];

/// Words after which «dock» is the noun.
const DETERMINERS: &[&str] = &[
    "the", "a", "an", "your", "my", "our", "their", "his", "her", "its", "this", "that", "any",
    "each", "every", "same", "new", "own", "custom",
];

const HARD_ENDINGS_MASCULINE: [&str; 6] = ["ый", "ого", "ому", "ый", "ым", "ом"];
const HARD_ENDINGS_FEMININE: [&str; 6] = ["ая", "ой", "ой", "ую", "ой", "ой"];
const HARD_ENDINGS_PLURAL: [&str; 6] = ["ые", "ых", "ым", "ые", "ыми", "ых"];
const OWN_MASCULINE: [&str; 6] = ["свой", "своего", "своему", "свой", "своим", "своём"];
const OWN_FEMININE: [&str; 6] = ["своя", "своей", "своей", "свою", "своей", "своей"];
const OWN_PLURAL: [&str; 6] = ["свои", "своих", "своим", "свои", "своими", "своих"];

impl AppearanceTerm {
    /// The Russian phrase in form `index` of [`Paradigm`].
    pub fn form(&self, index: usize) -> String {
        let (case, plural) = (index % 6, index >= 6);
        let adjective = match self.adjective {
            Adjective::None => String::new(),
            Adjective::Hard(stem) => {
                let endings = match (plural, self.head.gender) {
                    (true, _) => HARD_ENDINGS_PLURAL,
                    (false, Gender::Masculine) => HARD_ENDINGS_MASCULINE,
                    (false, Gender::Feminine) => HARD_ENDINGS_FEMININE,
                };
                format!("{stem}{} ", endings[case])
            }
            Adjective::Own => {
                let forms = match (plural, self.head.gender) {
                    (true, _) => OWN_PLURAL,
                    (false, Gender::Masculine) => OWN_MASCULINE,
                    (false, Gender::Feminine) => OWN_FEMININE,
                };
                format!("{} ", forms[case])
            }
        };
        let tail = if self.tail.is_empty() {
            String::new()
        } else {
            format!(" {}", self.tail)
        };
        format!("{adjective}{}{tail}", self.head.forms[index])
    }
}

// ── Font styles ────────────────────────────────────────────────────────────

/// What a style word adds to the Russian value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StyleKind {
    /// «Regular»: the value is «обычный» only when nothing else is said.
    Regular,
    /// «Italic»: the noun «курсив» closing the value.
    Italic,
    /// Any other: an adjective in the masculine nominative.
    Adjective(&'static str),
}

/// A font style word: (English spellings, lower case and without spaces;
/// kind; whether it is a style even alone — «Light» alone is a theme
/// variant, «Bold» alone is a style).
const FONT_STYLES: &[(&[&str], StyleKind, bool)] = &[
    (&["regular", "roman"], StyleKind::Regular, true),
    (&["normal", "book"], StyleKind::Regular, false),
    (&["italic", "italics"], StyleKind::Italic, true),
    (&["bold"], StyleKind::Adjective("жирный"), true),
    (&["oblique"], StyleKind::Adjective("наклонный"), true),
    (
        &["semibold", "demibold", "semi-bold", "demi-bold"],
        StyleKind::Adjective("полужирный"),
        true,
    ),
    (
        &[
            "extrabold",
            "ultrabold",
            "extra-bold",
            "ultra-bold",
            "heavy",
            "black",
        ],
        StyleKind::Adjective("очень жирный"),
        false,
    ),
    (
        &["extralight", "ultralight", "extra-light", "ultra-light"],
        StyleKind::Adjective("очень светлый"),
        true,
    ),
    (&["light"], StyleKind::Adjective("светлый"), false),
    (&["thin", "hairline"], StyleKind::Adjective("тонкий"), false),
    (&["medium"], StyleKind::Adjective("средний"), false),
    (
        &["condensed", "narrow"],
        StyleKind::Adjective("сжатый"),
        true,
    ),
    (
        &["expanded", "extended"],
        StyleKind::Adjective("растянутый"),
        false,
    ),
];

/// Labels of the font settings (KDE ru, `kcm_fonts`).
const FONT_ROLES: &[(&str, &str)] = &[
    ("general", "Обычный текст"),
    ("fixed width", "Моноширинный"),
    ("monospace", "Моноширинный"),
    ("small", "Маленький"),
    ("toolbar", "Панель инструментов"),
    ("menu", "Меню"),
    ("window title", "Заголовок окна"),
];

/// Size units after a style value: «12 pt», «12pt», «10 px».
const SIZE_UNITS: &[&str] = &["pt", "pts", "px", "points", "point"];

fn style_of(word: &str) -> Option<(StyleKind, bool)> {
    let low = word.to_lowercase();
    FONT_STYLES
        .iter()
        .find(|(spellings, ..)| spellings.contains(&low.as_str()))
        .map(|(_, kind, alone)| (*kind, *alone))
}

/// The Russian value of a run of style words: «Bold Italic» → «жирный
/// курсив», «Regular» → «обычный». Lower case, the neutral nominative.
fn style_value(words: &[&str]) -> String {
    let kinds: Vec<StyleKind> = words
        .iter()
        .filter_map(|w| style_of(w))
        .map(|s| s.0)
        .collect();
    let mut parts: Vec<&str> = kinds
        .iter()
        .filter_map(|k| match k {
            StyleKind::Adjective(ru) => Some(*ru),
            _ => None,
        })
        .collect();
    if kinds.contains(&StyleKind::Italic) {
        parts.push("курсив");
    }
    if parts.is_empty() {
        parts.push("обычный");
    }
    parts.join(" ")
}

/// Split a style token glued in CamelCase: «BoldItalic» → «Bold», «Italic».
fn camel_parts(token: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (i, c) in token.char_indices().skip(1) {
        if c.is_uppercase() {
            parts.push(&token[start..i]);
            start = i;
        }
    }
    parts.push(&token[start..]);
    parts
}

/// Style words of a token — itself, or its CamelCase parts if every part is
/// a style word.
fn token_styles(token: &str) -> Option<Vec<&str>> {
    if style_of(token).is_some() {
        return Some(vec![token]);
    }
    let parts = camel_parts(token);
    (parts.len() > 1 && parts.iter().all(|p| style_of(p).is_some())).then_some(parts)
}

/// Whether `tokens` are a size: «12 pt», «12pt», «10.5 px».
fn size_len(tokens: &[&str]) -> Option<usize> {
    let first = *tokens.first()?;
    let digits = first.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let unit = &first[digits.len()..];
    let is_number = !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.chars().next().is_some_and(|c| c.is_ascii_digit());
    if !is_number {
        return None;
    }
    if !unit.is_empty() {
        return SIZE_UNITS
            .contains(&unit.to_lowercase().as_str())
            .then_some(1);
    }
    let next = tokens.get(1)?;
    SIZE_UNITS
        .contains(&next.to_lowercase().as_str())
        .then_some(2)
}

/// A whole line of font settings, or a whole style value, translated
/// without the engine.
///
/// «General: Regular 12 pt» → «Обычный текст: обычный 12 pt», «Menu: Bold
/// italic 12 pt» → «Меню: жирный курсив 12 pt», «Bold Italic» → «Жирный
/// курсив». The engine gave «Обыкновенный: Регулярный 12 pt», «Меню:
/// Смелый курс 12 pt» (OCS 2360555). The size stays as the author wrote
/// it. A label the table does not know is not guessed — `None`, and the
/// value is guarded inside the sentence instead ([`guard_terms`]).
pub fn font_setting_line(src: &str, tgt: &str, core: &str) -> Option<String> {
    if src != "en" || tgt != "ru" {
        return None;
    }
    let trimmed = core.trim();
    let (role, value) = match trimmed.split_once(':') {
        Some((label, rest)) => {
            let key = label.trim().to_lowercase();
            let (_, ru) = FONT_ROLES.iter().find(|(en, _)| *en == key)?;
            (Some(*ru), rest.trim())
        }
        None => (None, trimmed),
    };
    let tokens: Vec<&str> = value.split_whitespace().collect();
    let mut styles: Vec<&str> = Vec::new();
    let mut k = 0;
    while k < tokens.len() {
        match token_styles(tokens[k]) {
            Some(parts) => styles.extend(parts),
            None => break,
        }
        k += 1;
    }
    if styles.is_empty() {
        return None;
    }
    let size = &tokens[k..];
    let size_ok = size.is_empty() || size_len(size) == Some(size.len());
    if !size_ok {
        return None;
    }
    // Without a size and a label, the words must be a style on their own:
    // «Light» or «Black» alone is a variant name, not a font style.
    if size.is_empty() && role.is_none() {
        let any_alone = styles
            .iter()
            .any(|w| style_of(w).is_some_and(|(_, alone)| alone));
        if !any_alone {
            return None;
        }
    }
    let mut value = style_value(&styles);
    if !size.is_empty() {
        value = format!("{value} {}", size.join(" "));
    }
    Some(match role {
        Some(ru) => format!("{ru}: {value}"),
        None => upper_first(&value),
    })
}

// ── Guarding a sentence for the engine ─────────────────────────────────────

/// One substitution made before the engine.
#[derive(Debug, Clone)]
pub enum Slot {
    /// A term under a carrier word.
    Term {
        term: &'static AppearanceTerm,
        carrier: &'static Carrier,
        plural: bool,
        /// The term as the author wrote it: a Latin tail («Plasma») comes
        /// back in his spelling, the way the name checks expect it.
        original: String,
    },
    /// A style value under a placeholder.
    Style { placeholder: String, value: String },
}

/// A sentence with its terms substituted, and what to put back.
#[derive(Debug, Clone)]
pub struct GuardedTerms {
    pub text: String,
    pub slots: Vec<Slot>,
}

/// Word spans of a text: consecutive letters and digits.
fn words(text: &str) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if c.is_alphanumeric() {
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

/// A term found in the text: word range, the term, the plural flag.
struct Found {
    first: usize,
    last: usize,
    term: &'static AppearanceTerm,
    plural: bool,
}

/// Whether the spelling matches the words starting at `k`; gaps are a
/// single space or a hyphen.
fn spelling_at(text: &str, spans: &[(usize, usize)], k: usize, spelling: &str) -> Option<usize> {
    let parts: Vec<&str> = spelling.split([' ', '-']).collect();
    if k + parts.len() > spans.len() {
        return None;
    }
    for (j, part) in parts.iter().enumerate() {
        let (s, e) = spans[k + j];
        if !text[s..e].eq_ignore_ascii_case(part) {
            return None;
        }
        if j > 0 {
            let gap = &text[spans[k + j - 1].1..s];
            if gap != " " && gap != "-" {
                return None;
            }
        }
    }
    Some(k + parts.len() - 1)
}

fn find_terms(tgt: &str, text: &str, spans: &[(usize, usize)], protect: &[&str]) -> Vec<Found> {
    // Byte ranges of protected names (the item name, names the core guessed):
    // a term inside a name is part of the name.
    let lower = text.to_lowercase();
    let mut shielded: Vec<(usize, usize, String)> = Vec::new();
    for name in protect.iter().filter(|n| !n.trim().is_empty()) {
        let needle = name.to_lowercase();
        if needle.len() != name.len() {
            continue;
        }
        let mut from = 0;
        while let Some(at) = lower[from..].find(&needle) {
            shielded.push((from + at, from + at + needle.len(), needle.clone()));
            from += at + needle.len().max(1);
        }
    }
    let mut found = Vec::new();
    let mut k = 0;
    'words: while k < spans.len() {
        let mut best: Option<Found> = None;
        for term in APPEARANCE_TERMS.iter().filter(|t| t.tgt == tgt) {
            let spellings = term
                .en
                .iter()
                .map(|s| (s, false))
                .chain(term.en_plural.iter().map(|s| (s, true)));
            for (spelling, plural) in spellings {
                let Some(last) = spelling_at(text, spans, k, spelling) else {
                    continue;
                };
                if best.as_ref().is_some_and(|b| b.last >= last) {
                    continue;
                }
                if term.after_determiner && !after_determiner(text, spans, k) {
                    continue;
                }
                best = Some(Found {
                    first: k,
                    last,
                    term,
                    plural,
                });
            }
        }
        if let Some(b) = best {
            let (s, e) = (spans[b.first].0, spans[b.last].1);
            // A name that lies inside the term and that the term's Russian
            // form keeps («plasma» in «global plasma theme» → «глобальная
            // тема Plasma») does not stop it.
            let inside = shielded.iter().any(|(ps, pe, name)| {
                let kept = s <= *ps && *pe <= e && b.term.tail.eq_ignore_ascii_case(name);
                s < *pe && *ps < e && !kept
            });
            k = b.last + 1;
            if !inside {
                found.push(b);
            }
            continue 'words;
        }
        k += 1;
    }
    found
}

fn after_determiner(text: &str, spans: &[(usize, usize)], k: usize) -> bool {
    if k == 0 {
        return false;
    }
    let (s, e) = spans[k - 1];
    if text[e..spans[k].0].trim() != "" {
        return false;
    }
    let prev = &text[s..e];
    DETERMINERS.contains(&prev.to_lowercase().as_str())
        || prev.chars().next().is_some_and(char::is_uppercase)
}

/// The next free placeholder number: after every `@N@` already in the text.
fn next_placeholder(text: &str) -> usize {
    let mut next = 0;
    for (i, part) in text.split(NAME_PLACEHOLDER_MARK).enumerate() {
        if i % 2 == 1 {
            if let Ok(n) = part.parse::<usize>() {
                next = next.max(n + 1);
            }
        }
    }
    next
}

/// Whether every `@` of the text belongs to a well-formed placeholder.
fn only_placeholders(text: &str) -> bool {
    let parts: Vec<&str> = text.split(NAME_PLACEHOLDER_MARK).collect();
    parts.len() % 2 == 1
        && parts
            .iter()
            .enumerate()
            .all(|(i, p)| i % 2 == 0 || (!p.is_empty() && p.chars().all(|c| c.is_ascii_digit())))
}

/// Substitute the appearance terms of a sentence before the engine:
/// noun-phrase terms by their carriers, style values by placeholders.
/// `None` — nothing to substitute (or no table for `tgt`), the sentence
/// goes as it is.
///
/// `protect` — names guarded by the caller: a term inside them is part of
/// the name and is not touched («IRIX Terminal Font» as an item name).
pub fn guard_terms(src: &str, tgt: &str, text: &str, protect: &[&str]) -> Option<GuardedTerms> {
    if src != "en" || !APPEARANCE_TERMS.iter().any(|t| t.tgt == tgt) {
        return None;
    }
    let spans = words(text);
    let terms = find_terms(tgt, text, &spans, protect);

    // Style values: a run of style words right before a size.
    let mut styles: Vec<(usize, usize)> = Vec::new();
    if only_placeholders(text) {
        let tokens: Vec<&str> = spans.iter().map(|(s, e)| &text[*s..*e]).collect();
        let mut k = 0;
        while k < tokens.len() {
            let mut j = k;
            while j < tokens.len() && token_styles(tokens[j]).is_some() {
                if j > k && text[spans[j - 1].1..spans[j].0].trim() != "" {
                    break;
                }
                j += 1;
            }
            if j > k && j < tokens.len() && size_len(&tokens[j..]).is_some() {
                styles.push((k, j - 1));
                k = j;
            } else {
                k = j.max(k + 1);
            }
        }
    }
    if terms.is_empty() && styles.is_empty() {
        return None;
    }

    // Carriers: one per distinct term, a word the sentence does not have
    // already (otherwise the answer's «шрифт» could be the author's own).
    let taken: Vec<(usize, usize)> = terms.iter().map(|f| (f.first, f.last)).collect();
    let present: Vec<String> = spans
        .iter()
        .enumerate()
        .filter(|(i, _)| !taken.iter().any(|(a, b)| a <= i && i <= b))
        .map(|(_, (s, e))| text[*s..*e].to_lowercase())
        .collect();
    let free = |c: &Carrier| !present.iter().any(|w| w == c.en || w == c.en_plural);
    let mut chosen: Vec<(&'static AppearanceTerm, &'static Carrier)> = Vec::new();
    for f in &terms {
        if chosen.iter().any(|(t, _)| std::ptr::eq(*t, f.term)) {
            continue;
        }
        let unused = f
            .term
            .carriers
            .iter()
            .copied()
            .find(|c| free(c) && !chosen.iter().any(|(_, other)| std::ptr::eq(*other, *c)));
        if let Some(c) = unused.or_else(|| f.term.carriers.iter().copied().find(|c| free(c))) {
            chosen.push((f.term, c));
        }
    }

    // Rebuild the text left to right.
    let mut out = String::with_capacity(text.len());
    let mut slots = Vec::new();
    let mut copied = 0;
    let mut next = next_placeholder(text);
    let mut events: Vec<(usize, usize, bool)> = terms
        .iter()
        .enumerate()
        .map(|(i, f)| (f.first, i, true))
        .chain(styles.iter().enumerate().map(|(i, s)| (s.0, i, false)))
        .collect();
    events.sort();
    for (_, i, is_term) in events {
        if is_term {
            let f = &terms[i];
            let Some((_, carrier)) = chosen.iter().find(|(t, _)| std::ptr::eq(*t, f.term)) else {
                continue;
            };
            let (s, e) = (spans[f.first].0, spans[f.last].1);
            if s < copied {
                continue;
            }
            let original = &text[s..e];
            let word = if f.plural {
                carrier.en_plural
            } else {
                carrier.en
            };
            out.push_str(&text[copied..s]);
            out.push_str(&with_case_like(original, word));
            copied = e;
            slots.push(Slot::Term {
                term: f.term,
                carrier,
                plural: f.plural,
                original: original.to_string(),
            });
        } else {
            let (a, b) = styles[i];
            let (s, e) = (spans[a].0, spans[b].1);
            if s < copied {
                continue;
            }
            let words: Vec<&str> = (a..=b)
                .flat_map(|k| token_styles(&text[spans[k].0..spans[k].1]).unwrap_or_default())
                .collect();
            let placeholder = name_placeholder(next);
            next += 1;
            out.push_str(&text[copied..s]);
            out.push_str(&placeholder);
            copied = e;
            slots.push(Slot::Style {
                placeholder,
                value: style_value(&words),
            });
        }
    }
    out.push_str(&text[copied..]);
    if slots.is_empty() {
        return None;
    }
    Some(GuardedTerms { text: out, slots })
}

/// `word` with the case of `like`: all caps, capitalized or as is.
fn with_case_like(like: &str, word: &str) -> String {
    let letters: Vec<char> = like.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() > 1 && letters.iter().all(|c| c.is_uppercase()) {
        return word.to_uppercase();
    }
    if like.chars().next().is_some_and(char::is_uppercase) {
        return upper_first(word);
    }
    word.to_string()
}

fn upper_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn key(word: &str) -> String {
    word.to_lowercase().replace('ё', "е")
}

/// The form of a preposition with a vowel variant («с»/«со», «в»/«во»,
/// «о»/«об») that `phrase` needs after it; `None` — not such a preposition.
fn preposition_for(prep: &str, phrase: &str) -> Option<&'static str> {
    let low: Vec<char> = phrase.to_lowercase().chars().take(2).collect();
    let first = *low.first()?;
    let second_consonant = low
        .get(1)
        .is_some_and(|c| c.is_alphabetic() && !"аеёиоуыэюя".contains(*c));
    let vowel = "аоуэиы".contains(first);
    match prep {
        "с" | "со" => Some(if "сзшжщ".contains(first) && second_consonant {
            "со"
        } else {
            "с"
        }),
        "в" | "во" => Some(if "вф".contains(first) && second_consonant {
            "во"
        } else {
            "в"
        }),
        "о" | "об" => Some(if vowel { "об" } else { "о" }),
        _ => None,
    }
}

/// Put the terms back into the engine's answer, or `None` — the answer
/// does not let us do it surely, and the sentence must be asked again
/// without substitution.
///
/// Carriers: every carrier's forms must stand in the answer EXACTLY as
/// many times as it was given; the k-th one is the k-th term of that
/// carrier. A found form is looked up in the paradigm (the number the
/// source had first), and the term takes the form with the same index:
/// «шрифтом» (instrumental singular) → «терминальным шрифтом». The
/// preposition before it follows the new first word («со шрифтом» → «с
/// терминальным шрифтом», «с схемой» → «со схемой» is left as the model
/// wrote only where the word did not change).
///
/// Placeholders: each exactly once, then the value.
pub fn restore_terms(guarded: &GuardedTerms, answer: &str) -> Option<String> {
    let mut out = answer.to_string();
    for slot in &guarded.slots {
        if let Slot::Style { placeholder, value } = slot {
            if out.matches(placeholder.as_str()).count() != 1 {
                return None;
            }
            out = out.replace(placeholder.as_str(), value);
        }
    }
    // An `@` left over that was not in the given text — corruption.
    let given_marks = guarded.text.matches(NAME_PLACEHOLDER_MARK).count();
    let style_marks = guarded
        .slots
        .iter()
        .filter(|s| matches!(s, Slot::Style { .. }))
        .count()
        * 2;
    if out.matches(NAME_PLACEHOLDER_MARK).count() > given_marks - style_marks {
        return None;
    }

    // Carriers, grouped in order of the slots.
    let mut carriers: Vec<&'static Carrier> = Vec::new();
    for slot in &guarded.slots {
        if let Slot::Term { carrier, .. } = slot {
            if !carriers.iter().any(|c| std::ptr::eq(*c, *carrier)) {
                carriers.push(carrier);
            }
        }
    }
    let mut replacements: Vec<(usize, usize, String)> = Vec::new();
    let runs = letter_runs(&out);
    for carrier in carriers {
        let mine: Vec<(&'static AppearanceTerm, bool, &str)> = guarded
            .slots
            .iter()
            .filter_map(|s| match s {
                Slot::Term {
                    term,
                    carrier: c,
                    plural,
                    original,
                } if std::ptr::eq(*c, carrier) => Some((*term, *plural, original.as_str())),
                _ => None,
            })
            .collect();
        let forms: Vec<String> = carrier.noun.forms.iter().map(|f| key(f)).collect();
        let hits: Vec<(usize, usize)> = runs
            .iter()
            .copied()
            .filter(|(s, e)| forms.contains(&key(&out[*s..*e])))
            .collect();
        if hits.len() != mine.len() {
            return None;
        }
        for ((s, e), (term, plural, original)) in hits.into_iter().zip(mine) {
            let found = key(&out[s..e]);
            let (first, second) = if plural { (6..12, 0..6) } else { (0..6, 6..12) };
            let index = first
                .chain(second)
                .find(|i| forms[*i] == found)
                .unwrap_or(0);
            let mut phrase = term.form(index);
            if let Some(tail) = author_tail(term, original) {
                phrase = format!("{}{tail}", &phrase[..phrase.len() - term.tail.len()]);
            }
            if out[s..e].chars().next().is_some_and(char::is_uppercase) {
                phrase = upper_first(&phrase);
            }
            replacements.push((s, e, phrase));
        }
    }
    replacements.sort_by_key(|r| r.0);
    let mut result = String::with_capacity(out.len() + 32);
    let mut copied = 0;
    for (s, e, phrase) in replacements {
        let before = &out[copied..s];
        result.push_str(&fix_preposition(before, &phrase));
        result.push_str(&phrase);
        copied = e;
    }
    result.push_str(&out[copied..]);
    Some(result)
}

/// The author's spelling of a term's Latin tail, if he wrote it otherwise
/// («global plasma theme» → `plasma`).
fn author_tail<'a>(term: &AppearanceTerm, original: &'a str) -> Option<&'a str> {
    if term.tail.is_empty() || !term.tail.is_ascii() {
        return None;
    }
    original
        .split(|c: char| !c.is_alphanumeric())
        .find(|w| w.eq_ignore_ascii_case(term.tail) && *w != term.tail)
}

/// The text before a replaced word, with its last word — a preposition with
/// a vowel variant — agreed with the new phrase.
fn fix_preposition(before: &str, phrase: &str) -> String {
    let trimmed = before.trim_end_matches([' ', '\u{a0}']);
    if trimmed.len() == before.len() {
        return before.to_string();
    }
    let start = trimmed
        .char_indices()
        .rev()
        .find(|(_, c)| !c.is_alphabetic())
        .map_or(0, |(i, c)| i + c.len_utf8());
    let prep = &trimmed[start..];
    let Some(right) = preposition_for(&prep.to_lowercase(), phrase) else {
        return before.to_string();
    };
    let right = with_case_like(prep, right);
    format!("{}{right}{}", &trimmed[..start], &before[trimmed.len()..])
}

/// Words of a line: consecutive letters.
fn letter_runs(text: &str) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if c.is_alphabetic() {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn guard(text: &str) -> GuardedTerms {
        guard_terms("en", "ru", text, &[]).expect("terms found")
    }

    /// Every carrier form maps to ONE form of the term within a number:
    /// otherwise the carrier cannot tell the term's case.
    #[test]
    fn carrier_forms_map_to_one_term_form() {
        for term in APPEARANCE_TERMS {
            for carrier in term.carriers {
                assert_eq!(
                    carrier.noun.gender, term.head.gender,
                    "{:?}: carrier {} of another gender",
                    term.en, carrier.en
                );
                for range in [0..6, 6..12] {
                    for i in range.clone() {
                        for j in range.clone() {
                            if carrier.noun.forms[i] == carrier.noun.forms[j] {
                                assert_eq!(
                                    term.form(i),
                                    term.form(j),
                                    "{:?} via {}: form {i} vs {j}",
                                    term.en,
                                    carrier.en
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn term_forms_decline() {
        let terminal = &APPEARANCE_TERMS[0];
        assert_eq!(terminal.form(0), "терминальный шрифт");
        assert_eq!(terminal.form(4), "терминальным шрифтом");
        assert_eq!(terminal.form(7), "терминальных шрифтов");
        let custom = APPEARANCE_TERMS
            .iter()
            .find(|t| t.en.contains(&"custom font"))
            .unwrap();
        assert_eq!(custom.form(0), "свой шрифт");
        assert_eq!(custom.form(5), "своём шрифте");
        let global = APPEARANCE_TERMS
            .iter()
            .find(|t| t.en.contains(&"global theme"))
            .unwrap();
        assert_eq!(global.form(3), "глобальную тему");
        let icons = APPEARANCE_TERMS
            .iter()
            .find(|t| t.en.contains(&"icon theme"))
            .unwrap();
        assert_eq!(icons.form(4), "темой значков");
    }

    #[test]
    fn terms_go_under_carriers_and_come_back_declined() {
        let g = guard("Together with the IRIX terminal font, you can believe it.");
        assert_eq!(g.text, "Together with the IRIX font, you can believe it.");
        let back = restore_terms(&g, "вместе со шрифтом IRIX вы можете в это поверить.").unwrap();
        assert_eq!(
            back,
            "вместе с терминальным шрифтом IRIX вы можете в это поверить."
        );
    }

    /// Different terms of one sentence get different carriers, so the order
    /// of the answer does not matter.
    #[test]
    fn distinct_terms_get_distinct_carriers() {
        let g = guard("The Indigo Reality icon set, the Indigo Reality sound theme and the Irixium global plasma theme.");
        assert_eq!(
            g.text,
            "The Indigo Reality set, the Indigo Reality theme and the Irixium scheme."
        );
        let back = restore_terms(
            &g,
            "набор Indigo Reality, тема Indigo Reality и схема Irixium.",
        )
        .unwrap();
        assert_eq!(
            back,
            "набор значков Indigo Reality, тема звуков Indigo Reality и глобальная тема plasma Irixium."
        );
    }

    /// A carrier word the author used himself is not taken: the answer's
    /// «шрифт» could be his.
    #[test]
    fn a_carrier_the_sentence_already_has_is_skipped() {
        let g = guard("Label font->Custom font->That oblique font");
        assert_eq!(g.text, "Label font->Set->That oblique font");
        let back = restore_terms(&g, "Label font->Набор->Этот наклонный шрифт").unwrap();
        assert_eq!(back, "Label font->Свой шрифт->Этот наклонный шрифт");
    }

    #[test]
    fn a_lost_or_doubled_carrier_refuses() {
        let g = guard("Install the icon theme and enjoy.");
        assert!(restore_terms(&g, "установите значки и наслаждайтесь.").is_none());
        assert!(restore_terms(&g, "установите тему и тему.").is_none());
        assert_eq!(
            restore_terms(&g, "установите тему и наслаждайтесь.").unwrap(),
            "установите тему значков и наслаждайтесь."
        );
    }

    #[test]
    fn plural_terms_keep_their_number() {
        let g = guard("Works with all color schemes.");
        assert_eq!(g.text, "Works with all schemes.");
        assert_eq!(
            restore_terms(&g, "работает со всеми схемами.").unwrap(),
            "работает со всеми цветовыми схемами."
        );
    }

    #[test]
    fn style_values_go_under_placeholders() {
        let g = guard("Headings: Bold Italic 14 pt");
        assert_eq!(g.text, "Headings: @0@ 14 pt");
        assert_eq!(
            restore_terms(&g, "заголовки: @0@ 14 pt").unwrap(),
            "заголовки: жирный курсив 14 pt"
        );
        assert!(restore_terms(&g, "заголовки: 14 pt").is_none());
        assert!(restore_terms(&g, "заголовки: @0@ @1@ 14 pt").is_none());
        // Names already under placeholders keep their numbers.
        let g = guard_terms("en", "ru", "In @0@ use BoldItalic 12pt", &[]).unwrap();
        assert_eq!(g.text, "In @0@ use @1@ 12pt");
    }

    #[test]
    fn style_words_without_a_size_are_left_to_the_engine() {
        assert!(guard_terms("en", "ru", "A light and bold design.", &[]).is_none());
        assert!(guard_terms("en", "ru", "Regular updates are planned.", &[]).is_none());
    }

    #[test]
    fn dock_counts_only_as_a_noun() {
        assert!(guard_terms("en", "ru", "You can dock windows here.", &[]).is_none());
        let g = guard("Put it in the dock.");
        assert_eq!(g.text, "Put it in the widget.");
        assert_eq!(
            restore_terms(&g, "положите его в виджет.").unwrap(),
            "положите его в док."
        );
    }

    #[test]
    fn protected_names_keep_their_terms() {
        assert!(guard_terms(
            "en",
            "ru",
            "Get the IRIX Terminal Font here.",
            &["IRIX Terminal Font"]
        )
        .is_none());
    }

    /// «plasma» guessed as a name inside «global plasma theme» comes back in
    /// the author's spelling inside the Russian term.
    #[test]
    fn a_name_the_term_keeps_does_not_stop_it() {
        let g = guard_terms(
            "en",
            "ru",
            "and the Irixium global plasma theme (",
            &["plasma"],
        )
        .unwrap();
        assert_eq!(g.text, "and the Irixium theme (");
        assert_eq!(
            restore_terms(&g, "и тема Irixium (").unwrap(),
            "и глобальная тема plasma Irixium ("
        );
    }

    #[test]
    fn other_languages_are_untouched() {
        assert!(guard_terms("en", "de", "the terminal font", &[]).is_none());
        assert!(guard_terms("fr", "ru", "the terminal font", &[]).is_none());
        assert!(font_setting_line("en", "de", "Menu: Bold 12 pt").is_none());
    }

    #[test]
    fn font_setting_lines_are_ready() {
        let line = |s: &str| font_setting_line("en", "ru", s);
        assert_eq!(
            line("General: Regular 12 pt").unwrap(),
            "Обычный текст: обычный 12 pt"
        );
        assert_eq!(
            line("Small: Regular 10 pt").unwrap(),
            "Маленький: обычный 10 pt"
        );
        assert_eq!(
            line("Toolbar: Bold 12 pt").unwrap(),
            "Панель инструментов: жирный 12 pt"
        );
        assert_eq!(
            line("Menu: Bold italic 12 pt").unwrap(),
            "Меню: жирный курсив 12 pt"
        );
        assert_eq!(
            line("Window title: Bold italic 12 pt").unwrap(),
            "Заголовок окна: жирный курсив 12 pt"
        );
        assert_eq!(line("Bold Italic 12 pt").unwrap(), "Жирный курсив 12 pt");
        assert_eq!(line("Bold Italic").unwrap(), "Жирный курсив");
        assert_eq!(line("SemiBold Condensed").unwrap(), "Полужирный сжатый");
        // Not font settings.
        assert!(line("Light").is_none());
        assert!(line("General: fixed some bugs").is_none());
        assert!(line("Headings: Bold 14 pt").is_none());
        assert!(line("Bold 12 people").is_none());
    }

    #[test]
    fn prepositions_follow_the_new_word() {
        assert_eq!(
            fix_preposition("вместе со ", "терминальным шрифтом"),
            "вместе с "
        );
        assert_eq!(fix_preposition("вместе с ", "своим шрифтом"), "вместе со ");
        assert_eq!(fix_preposition("С ", "схемой"), "Со ");
        assert_eq!(fix_preposition("о ", "оформлении"), "об ");
        assert_eq!(fix_preposition("для ", "темы значков"), "для ");
    }
}
// i18n-exempt-end
