//! The text of a progress journal — the steps and the "Details" of an
//! operation window (installing or checking a desktop, a package, a store
//! item) — judged by the rules a journal for a PERSON keeps.
//!
//! Nothing here knows about AT-SPI or the window: a text in, findings out.
//! The accessibility robot reads the journal over the tree (`do = "journal"`
//! in a scenario) and calls [`lint`]; a test can call it with a log it keeps.
//!
//! The rules ([`JournalRule`]):
//!   * **raw output** — a line the package manager printed for a machine:
//!     a table row `repo/package  1:1.12.0-1.1  51.96 MiB  15.06 MiB`, or any
//!     line made only of names, versions and sizes, with no words for a person;
//!   * **counter run** — two or more lines in a row that differ only by a
//!     counter `(k/N)` (or not at all): "🔧 (1/2) Finishing…", "🔧 (2/2)
//!     Finishing…" says one thing N times;
//!   * **count mismatch** — the numbers of the journal contradict each other:
//!     "Installing N packages" while the transaction has M ("Total packages:
//!     M"), or "Checking: N packages" while the journal lists K already
//!     installed and M to install, K + M ≠ N; "M of S are missing" with S
//!     not the announced set, K + M ≠ S, or a transaction smaller than M;
//!   * **plural** — a number and a noun that do not agree in the interface
//!     language ("4 пакетов" for "4 пакета"); the forms come from a small
//!     dictionary per language ([`plural_dictionary`]), Russian for now;
//!   * **step said twice** — a step header and right under it a line that
//!     repeats the header and adds the result: "⚙️ Login screen", "⚙️ Login
//!     screen already set up — skipping" says one thing in two lines.
//!
//! The counting lines are recognised by the product's OWN messages in the
//! current interface language ([`JournalVocab::current`]: the same functions
//! that write them), not by a second copy of their text — a changed wording
//! changes the check with it.

use crate::i18n::trf;

/// Which rule a line breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalRule {
    RawOutput,
    CounterRun,
    CountMismatch,
    Plural,
    StepSaidTwice,
}

impl JournalRule {
    pub fn as_str(self) -> &'static str {
        match self {
            JournalRule::RawOutput => "raw output",
            JournalRule::CounterRun => "counter run",
            JournalRule::CountMismatch => "count mismatch",
            JournalRule::Plural => "plural",
            JournalRule::StepSaidTwice => "step said twice",
        }
    }
}

/// One broken rule: where (1-based line number of the journal) and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalFinding {
    pub rule: JournalRule,
    pub line: usize,
    pub text: String,
    pub why: String,
}

impl JournalFinding {
    /// One report line: "[raw output] line 12: «…» — why".
    pub fn describe(&self) -> String {
        format!(
            "[{}] line {}: «{}» — {}",
            self.rule.as_str(),
            self.line,
            self.text,
            self.why
        )
    }
}

/// The counting messages of the product in one language, ready to be
/// recognised: each "Checking: N packages" as it is written for every N.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JournalVocab {
    /// Interface language code ("ru", "en"): picks the plural dictionary.
    pub language: String,
    /// The announced size of the desktop's set: "🔍 Checking: N packages",
    /// "📦 Installing: N packages", by N.
    pub announced: Vec<(String, u64)>,
    /// The start of the package manager step: "📦 Installing N packages…".
    pub installing: Vec<(String, u64)>,
    /// The start of the package manager step when the set's state is known:
    /// "📦 M of S packages are missing — installing them", by M, with
    /// [`SET_HOLE`] where S stands.
    pub missing: Vec<(String, u64)>,
    /// "✅ All S packages are in place": nothing of the set is missing, by S.
    pub all_in_place: Vec<(String, u64)>,
    /// The size of the transaction: "📋 Total packages: M".
    pub total: Vec<(String, u64)>,
    /// "✅ already installed: %1" cut at the hole: (before, after).
    pub already: Option<(String, String)>,
}

/// The largest number the vocabulary spells out (a desktop set with its
/// groups and dependencies stays well under it).
pub const VOCAB_MAX: u64 = 999;

/// Where the second number of a two-number message stands in the vocabulary.
pub const SET_HOLE: &str = "\u{1}";

impl JournalVocab {
    /// The product's messages in the CURRENT language of the core
    /// ([`crate::i18n::set_language`] first). `language` only picks the
    /// plural dictionary.
    pub fn current(language: &str) -> Self {
        let mut v = JournalVocab {
            language: language.to_string(),
            ..Default::default()
        };
        for n in 0..=VOCAB_MAX {
            let main = n as usize;
            v.announced
                .push((crate::system_de_exec::check_intro(main, 0), n));
            v.announced
                .push((crate::system_de_exec::install_intro(main, 0), n));
            v.installing.push((
                crate::system_plan::pkg_install_start_message(main, false),
                n,
            ));
            v.installing
                .push((crate::system_plan::pkg_install_start_message(main, true), n));
            v.total.push((crate::system_plan::pkg_total_message(n), n));
            v.missing
                .push((crate::system_plan::pkg_missing_template(n, &SET_HOLE), n));
            v.all_in_place.push((
                crate::system_plan::pkg_install_missing_message(0, main, false),
                n,
            ));
        }
        const HOLE: &str = "\u{1}";
        let already = trf("✅ already installed: %1", &[&HOLE]);
        if let Some((a, b)) = already.split_once(HOLE) {
            v.already = Some((a.trim().to_string(), b.trim().to_string()));
        }
        v
    }
}

/// The number of a counting message `line` is one of (`table`): the longest
/// instance that is the whole line or the line's start followed by a space
/// (the AUR tail: "… + 2 from the AUR").
fn count_of(table: &[(String, u64)], line: &str) -> Option<u64> {
    let mut best: Option<(usize, u64)> = None;
    for (inst, n) in table {
        let inst = inst.trim();
        if inst.is_empty() {
            continue;
        }
        let fits = line == inst
            || line
                .strip_prefix(inst)
                .is_some_and(|rest| rest.starts_with(char::is_whitespace));
        if fits && best.is_none_or(|(len, _)| inst.len() > len) {
            best = Some((inst.len(), *n));
        }
    }
    best.map(|(_, n)| n)
}

/// [`count_of`] for a two-number message: the table holds each instance with
/// [`SET_HOLE`] for the second number. `(first, second)`.
fn count2_of(table: &[(String, u64)], line: &str) -> Option<(u64, u64)> {
    for (inst, n) in table {
        let Some((before, after)) = inst.trim().split_once(SET_HOLE) else {
            continue;
        };
        let Some(rest) = line.strip_prefix(before) else {
            continue;
        };
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            continue;
        }
        let tail = &rest[digits..];
        let fits = tail == after
            || tail
                .strip_prefix(after)
                .is_some_and(|r| r.starts_with(char::is_whitespace));
        if fits {
            if let Ok(set) = rest[..digits].parse() {
                return Some((*n, set));
            }
        }
    }
    None
}

fn is_already_line(vocab: &JournalVocab, line: &str) -> bool {
    let Some((before, after)) = &vocab.already else {
        return false;
    };
    line.strip_prefix(before.as_str())
        .and_then(|rest| rest.trim_end().strip_suffix(after.as_str()))
        .is_some_and(|name| !name.trim().is_empty())
}

// ─────────────────────────────────────────────────────────────────────────────
// Raw output
// ─────────────────────────────────────────────────────────────────────────────

const SIZE_UNITS: &[&str] = &[
    "B", "KiB", "MiB", "GiB", "TiB", "kB", "KB", "MB", "GB", "TB", "K", "M", "G",
];

fn is_number(t: &str) -> bool {
    let t = t.trim_start_matches(['-', '+']);
    !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
        && t.chars().any(|c| c.is_ascii_digit())
}

/// "51.96" followed by "MiB", or "51.96MiB" glued.
fn size_at(tokens: &[&str], i: usize) -> Option<usize> {
    let t = tokens[i];
    if is_number(t) && tokens.get(i + 1).is_some_and(|u| SIZE_UNITS.contains(u)) {
        return Some(2);
    }
    let split = t.find(|c: char| c.is_ascii_alphabetic())?;
    let (num, unit) = t.split_at(split);
    (is_number(num) && SIZE_UNITS.contains(&unit) && unit.len() > 1).then_some(1)
}

fn is_pkg_name(t: &str) -> bool {
    !t.is_empty()
        && t.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && t.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_.+@".contains(c))
}

/// `repo/package`: one slash, two package-like names, not a path or a URL.
fn is_repo_pkg(t: &str) -> bool {
    match t.split_once('/') {
        Some((repo, pkg)) => !pkg.contains('/') && is_pkg_name(repo) && is_pkg_name(pkg),
        None => false,
    }
}

/// A package version: `1:1.12.0-1.1`, `47.0-2`, `6.8.1.arch1-1`, `2024.10.01`.
fn is_version(t: &str) -> bool {
    let t = t.split_once(':').map_or(t, |(epoch, rest)| {
        if !epoch.is_empty() && epoch.chars().all(|c| c.is_ascii_digit()) {
            rest
        } else {
            t
        }
    });
    t.chars().next().is_some_and(|c| c.is_ascii_digit())
        && (t.contains('.') || t.contains('-'))
        && t.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._+~-".contains(c))
}

/// Whether `line` is output for a machine: a package table row or a line of
/// nothing but names, versions and sizes. A line with words for a person (an
/// icon, a sentence) passes even when it names a package and a size.
pub fn is_raw_output(line: &str) -> bool {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.len() < 2 {
        return false;
    }
    let (mut sizes, mut versions, mut repo_pkgs, mut machine) = (0, 0, 0, 0);
    let mut i = 0;
    while i < tokens.len() {
        if let Some(step) = size_at(&tokens, i) {
            sizes += 1;
            machine += step;
            i += step;
            continue;
        }
        let t = tokens[i];
        if is_repo_pkg(t) {
            repo_pkgs += 1;
            machine += 1;
        } else if is_version(t) {
            versions += 1;
            machine += 1;
        } else if is_pkg_name(t)
            && (i == 0 || t.contains('-') || t.chars().any(|c| c.is_ascii_digit()))
        {
            // A table row starts with the package name, however plain it is.
            machine += 1;
        } else if is_number(t) {
            machine += 1;
        }
        i += 1;
    }
    let all_machine = machine == tokens.len();
    (repo_pkgs > 0 && (versions > 0 || sizes > 0))
        || (all_machine && (versions > 0 || sizes > 0) && tokens.len() >= 3)
}

// ─────────────────────────────────────────────────────────────────────────────
// Counter runs
// ─────────────────────────────────────────────────────────────────────────────

/// The line with every `(k/N)` counter replaced by `(k/N)`: two lines with
/// the same shape say the same thing.
pub fn counter_shape(line: &str) -> String {
    let b = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        if b[i] == b'(' {
            let rest = &line[i + 1..];
            let d1 = rest.bytes().take_while(u8::is_ascii_digit).count();
            if d1 > 0 && rest.as_bytes().get(d1) == Some(&b'/') {
                let rest2 = &rest[d1 + 1..];
                let d2 = rest2.bytes().take_while(u8::is_ascii_digit).count();
                if d2 > 0 && rest2.as_bytes().get(d2) == Some(&b')') {
                    out.push_str("(k/N)");
                    i += 1 + d1 + 1 + d2 + 1;
                    continue;
                }
            }
        }
        let c = line[i..].chars().next().unwrap_or(' ');
        out.push(c);
        i += c.len_utf8();
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// Plurals
// ─────────────────────────────────────────────────────────────────────────────

/// The counting forms of nouns in a language: (one, few, many) — the form
/// after 1, after 2–4, after 5–20 ("1 пакет", "2 пакета", "5 пакетов").
/// Empty for a language without a dictionary yet: the rule is skipped.
pub fn plural_dictionary(language: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    let base = language.split(['_', '-', '.']).next().unwrap_or("");
    match base {
        "ru" => &[
            // i18n-exempt-begin: recognition data, Russian counting forms looked for in the journal
            ("пакет", "пакета", "пакетов"),
            ("файл", "файла", "файлов"),
            ("группа", "группы", "групп"),
            ("зависимость", "зависимости", "зависимостей"),
            ("обновление", "обновления", "обновлений"),
            ("строка", "строки", "строк"),
            ("элемент", "элемента", "элементов"),
            ("программа", "программы", "программ"),
            ("тема", "темы", "тем"),
            ("виджет", "виджета", "виджетов"),
            ("ошибка", "ошибки", "ошибок"),
            ("шаг", "шага", "шагов"),
            ("минута", "минуты", "минут"),
            ("секунда", "секунды", "секунд"),
            ("час", "часа", "часов"),
            ("день", "дня", "дней"),
            ("зеркало", "зеркала", "зеркал"),
            ("рабочий стол", "рабочих стола", "рабочих столов"),
            // i18n-exempt-end
        ],
        _ => &[],
    }
}

/// Which form (0 one, 1 few, 2 many) a language wants after `n` (the
/// East Slavic rule; [`plural_dictionary`] has no other language yet).
fn plural_form(n: u64) -> usize {
    if n % 10 == 1 && n % 100 != 11 {
        0
    } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
        1
    } else {
        2
    }
}

/// Prepositions that put the counted noun in another case ("из 21 пакета",
/// "для 3 пакетов"): the number after them is not judged.
const RU_CASE_PREPOSITIONS: &[&str] = &[
    // i18n-exempt-begin: recognition data, Russian prepositions looked for in the journal
    "из",
    "для",
    "до",
    "от",
    "около",
    "без",
    "после",
    "кроме",
    "у",
    "с",
    "со",
    "по",
    "о",
    "об",
    "к",
    "ко",
    "в",
    "во",
    "на",
    "при",
    "над",
    "под",
    "за",
    "между",
    "среди",
    "вместо",
    // i18n-exempt-end
];

/// Every "<number> <noun>" of `line` whose noun is a counting form of the
/// dictionary but not the one the number wants: (number, written, expected).
pub fn plural_mismatches(line: &str, language: &str) -> Vec<(u64, String, String)> {
    let dict = plural_dictionary(language);
    if dict.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, w) in words.iter().enumerate() {
        // "(20" — a number may stand right after an opening bracket.
        let num = w.trim_start_matches(['(', '[', '«', '"']);
        if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(n) = num.parse::<u64>() else { continue };
        if i > 0 {
            let prev = words[i - 1]
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            if RU_CASE_PREPOSITIONS.contains(&prev.as_str()) {
                continue;
            }
        }
        let tail: Vec<String> = words[i + 1..]
            .iter()
            .take(2)
            .map(|t| {
                t.trim_end_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            })
            .collect();
        for forms in dict {
            let forms_arr = [forms.0, forms.1, forms.2];
            let n_words = forms.0.split(' ').count();
            if tail.len() < n_words {
                continue;
            }
            let written = tail[..n_words].join(" ");
            if let Some(idx) = forms_arr.iter().position(|f| *f == written) {
                let want = plural_form(n);
                if idx != want {
                    out.push((n, written, forms_arr[want].to_string()));
                }
                break;
            }
        }
    }
    out
}

// ─────────────────────────────────────────────────────────────────────────────
// The whole journal
// ─────────────────────────────────────────────────────────────────────────────

/// Every rule over the journal `text` (lines as the window shows them).
pub fn lint(text: &str, vocab: &JournalVocab) -> Vec<JournalFinding> {
    // A text area over AT-SPI separates its paragraphs with U+2029 (Qt), not
    // with a line feed.
    let lines: Vec<(usize, &str)> = text
        .split(['\n', '\r', '\u{2028}', '\u{2029}'])
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty())
        .collect();
    let mut out = Vec::new();

    // (a) raw output: one finding per block of such lines (a table of 21
    // packages is one place to fix, not 21).
    let mut i = 0;
    while i < lines.len() {
        if !is_raw_output(lines[i].1) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < lines.len() && is_raw_output(lines[j].1) {
            j += 1;
        }
        let what =
            "the package manager's own output (names, versions, sizes) with no words for a person";
        out.push(JournalFinding {
            rule: JournalRule::RawOutput,
            line: lines[i].0,
            text: lines[i].1.to_string(),
            why: if j - i == 1 {
                what.to_string()
            } else {
                format!(
                    "{what}; {} such lines in a row (lines {}–{})",
                    j - i,
                    lines[i].0,
                    lines[j - 1].0
                )
            },
        });
        i = j;
    }

    // (b) runs of lines that differ only by a counter.
    let mut i = 0;
    while i < lines.len() {
        let shape = counter_shape(lines[i].1);
        let mut j = i + 1;
        while j < lines.len() && counter_shape(lines[j].1) == shape {
            j += 1;
        }
        if j - i >= 2 {
            let counted = shape.contains("(k/N)");
            out.push(JournalFinding {
                rule: JournalRule::CounterRun,
                line: lines[i].0,
                text: if counted {
                    shape.clone()
                } else {
                    lines[i].1.to_string()
                },
                why: format!(
                    "{} lines in a row (lines {}–{}) say the same thing{}",
                    j - i,
                    lines[i].0,
                    lines[j - 1].0,
                    if counted {
                        ", only the counter changes"
                    } else {
                        ""
                    }
                ),
            });
        }
        i = j;
    }

    // (c) and (e): the numbers agree with each other.
    let mut announced: Option<(usize, &str, u64)> = None;
    let mut installing: Option<(usize, &str, u64)> = None;
    // "M of S are missing" / "all S in place": (line, text, M, S).
    let mut missing: Option<(usize, &str, u64, u64)> = None;
    let mut total: Option<(usize, &str, u64)> = None;
    let mut already = 0u64;
    for (no, l) in &lines {
        if let Some((m, set)) = count2_of(&vocab.missing, l) {
            missing.get_or_insert((*no, l, m, set));
        } else if let Some(set) = count_of(&vocab.all_in_place, l) {
            missing.get_or_insert((*no, l, 0, set));
        } else if let Some(n) = count_of(&vocab.installing, l) {
            installing.get_or_insert((*no, l, n));
        } else if let Some(n) = count_of(&vocab.announced, l) {
            announced.get_or_insert((*no, l, n));
        } else if let Some(n) = count_of(&vocab.total, l) {
            total = Some((*no, l, n));
        } else if is_already_line(vocab, l) {
            already += 1;
        }
    }
    if let Some((no, l, n)) = installing {
        let expected = match (total, announced) {
            (Some((_, _, m)), _) => Some((m, format!("the transaction has {m} (the total line)"))),
            (None, Some((_, _, a))) if already > 0 && already <= a => Some((
                a - already,
                format!("{a} announced minus {already} already installed"),
            )),
            _ => None,
        };
        if let Some((m, why)) = expected.filter(|(m, _)| *m != n) {
            out.push(JournalFinding {
                rule: JournalRule::CountMismatch,
                line: no,
                text: l.to_string(),
                why: format!("says {n} packages are installed, but {why}: {m}"),
            });
        }
    }
    // "M of S are missing": S is the announced set, the already installed and
    // the missing make it, and the transaction installs at least the missing
    // (more with dependencies).
    if let Some((no, l, m, set)) = missing {
        let mut why: Vec<String> = Vec::new();
        if let Some((_, _, a)) = announced.filter(|(_, _, a)| *a != set) {
            why.push(format!("the set has {set} here, but {a} were announced"));
        }
        if let Some(a) = announced.map(|(_, _, a)| a).or(Some(set)) {
            if already > 0 && already + m != a {
                why.push(format!(
                    "{already} already installed and {m} missing make {}, not {a}",
                    already + m
                ));
            }
        }
        if let Some((_, _, t)) = total.filter(|(_, _, t)| *t < m) {
            why.push(format!(
                "says {m} are missing, but the transaction installs only {t}"
            ));
        }
        if !why.is_empty() {
            out.push(JournalFinding {
                rule: JournalRule::CountMismatch,
                line: no,
                text: l.to_string(),
                why: why.join("; "),
            });
        }
    }
    if let Some((no, l, a)) = announced.filter(|_| missing.is_none()) {
        let to_install = total.map(|(_, _, m)| m).unwrap_or(0);
        let listed = already + to_install;
        if (total.is_some() || already > 0) && listed != a {
            out.push(JournalFinding {
                rule: JournalRule::CountMismatch,
                line: no,
                text: l.to_string(),
                why: format!(
                    "announces {a} packages, but the journal lists {already} already installed \
                     and {to_install} to install: {listed}"
                ),
            });
        }
    }

    // (d) plurals.
    for (no, l) in &lines {
        for (n, written, expected) in plural_mismatches(l, &vocab.language) {
            out.push(JournalFinding {
                rule: JournalRule::Plural,
                line: *no,
                text: l.to_string(),
                why: format!("«{n} {written}» — after {n} the form is «{expected}»"),
            });
        }
    }
    // (f) a header whose next line repeats it with the result.
    for w in lines.windows(2) {
        let ((no, head), (_, next)) = (w[0], w[1]);
        if repeats_header(head, next) {
            out.push(JournalFinding {
                rule: JournalRule::StepSaidTwice,
                line: no,
                text: head.to_string(),
                why: format!("the next line «{next}» repeats it: one line says it"),
            });
        }
    }
    out.sort_by_key(|f| f.line);
    out
}

/// Whether `next` is `head` and more words after it ("⚙️ Login screen" →
/// "⚙️ Login screen already set up — skipping"): the header had nothing of
/// its own to say. A header of one word or less ("✅") is not judged.
pub fn repeats_header(head: &str, next: &str) -> bool {
    let words = head
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count();
    if words < 2 {
        return false;
    }
    let head = head.trim_end_matches(['…', '.', ':']).trim_end();
    next.strip_prefix(head)
        .is_some_and(|rest| rest.starts_with(char::is_whitespace) && !rest.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    // i18n-exempt-begin: test data, Russian journal lines of the operation window

    /// The Russian messages of 0.1.3 as the window wrote them (06.12.2026).
    fn ru_vocab() -> JournalVocab {
        let ru_count = |n: u64, one: &str, few: &str, many: &str| match plural_form(n) {
            0 => one.replace("%n", &n.to_string()),
            1 => few.replace("%n", &n.to_string()),
            _ => many.replace("%n", &n.to_string()),
        };
        let mut v = JournalVocab {
            language: "ru".into(),
            already: Some(("✅ уже установлено:".into(), String::new())),
            ..Default::default()
        };
        for n in 0..=200 {
            v.announced.push((
                ru_count(
                    n,
                    "🔍 Проверка: %n пакет",
                    "🔍 Проверка: %n пакета",
                    "🔍 Проверка: %n пакетов",
                ),
                n,
            ));
            // The catalog of 0.1.3: [0] «пакета», [1] and [2] «пакетов».
            v.installing.push((
                ru_count(
                    n,
                    "📦 Установка %n пакета…",
                    "📦 Установка %n пакетов…",
                    "📦 Установка %n пакетов…",
                ),
                n,
            ));
            v.total.push((format!("📋 Всего пакетов: {n}"), n));
        }
        v
    }

    /// The journal of 06.12.2026 (COSMIC, «Check / Repair», 2 of 29 missing).
    fn cosmic() -> String {
        let mut t = String::from("🔍 Проверка: 29 пакетов\n📦 Установка 29 пакетов…\n");
        for i in 0..27 {
            t.push_str(&format!("✅ уже установлено: cosmic-{i}\n"));
        }
        t.push_str(
            "📋 Всего пакетов: 2
cachyos-extra-znver4/cosmic-initial-setup  1:1.12.0-1.1   51.96 MiB      15.06 MiB
cachyos-extra-znver4/cosmic-store          1:1.12.0-1.1   47.37 MiB      13.26 MiB
⬇️  Загрузка: 28.32 MiB
🔧 (1/2) Завершение установки…
🔧 (2/2) Завершение установки…
📦 (1/2) установка: cosmic-initial-setup
📦 (2/2) установка: cosmic-store
🔧 (1/6) Завершение установки…
🔧 (2/6) Завершение установки…
✅ Основные пакеты установлены — в наборе: 29, вместе с группами и зависимостями поставлено пакетов: 2",
        );
        t
    }

    fn rules(f: &[JournalFinding]) -> Vec<(JournalRule, usize)> {
        f.iter().map(|f| (f.rule, f.line)).collect()
    }

    #[test]
    fn raw_rows_are_found_and_human_lines_pass() {
        assert!(is_raw_output(
            "cachyos-extra-znver4/cosmic-initial-setup  1:1.12.0-1.1   51.96 MiB      15.06 MiB"
        ));
        assert!(is_raw_output("extra/xfce4-taskmanager 1.6.0-1 0.98 MiB"));
        // No repository, still nothing but a name, a version and sizes.
        assert!(is_raw_output(
            "cosmic-store 1:1.12.0-1.1 47.37 MiB 13.26 MiB"
        ));
        assert!(is_raw_output("lightdm  1.32.0-6  2.10MiB"));
        for human in [
            "⬇️  Загрузка: 28.32 MiB",
            "📋 Всего пакетов: 2",
            "📦 (1/2) установка: cosmic-store",
            "✅ уже установлено: cosmic-session",
            "⬇️  Downloading: cosmic-store-1:1.12.0-1.1-x86_64.pkg.tar.zst",
            "Installed cosmic-store 1.12.0 (47.37 MiB) from extra",
            "🔍 Checking: 29 packages",
            "~/.config/cosmic/panel 2 files",
            "https://example.org/a/b 1.0",
        ] {
            assert!(!is_raw_output(human), "{human}");
        }
    }

    /// The stand of 06.12.2026: "⚙️ Экран входа" over "⚙️ Экран входа уже
    /// настроен — пропуск". A header with lines of its own under it passes.
    #[test]
    fn a_header_repeated_by_its_result_is_found() {
        let text = "⚙️ Экран входа\n⚙️ Экран входа уже настроен — пропуск\n\
                    🔧 Доустановочная настройка\n🔧 Раскладка клавиатуры: us, ru\n\
                    ✅\n✅ Готово";
        let f = lint(text, &JournalVocab::default());
        assert_eq!(rules(&f), vec![(JournalRule::StepSaidTwice, 1)]);
        assert!(repeats_header(
            "⚙️ Login screen…",
            "⚙️ Login screen already set up"
        ));
        assert!(!repeats_header("⚙️ Login screen", "⚙️ Login screens"));
        assert!(!repeats_header("⚙️ Login screen", "⚙️ Login screen"));
    }

    #[test]
    fn counter_runs_are_one_finding_each() {
        assert_eq!(
            counter_shape("🔧 (1/6) Завершение установки…"),
            "🔧 (k/N) Завершение установки…"
        );
        assert_eq!(counter_shape("(a/6) x (12/3"), "(a/6) x (12/3");
        let text = "a\n🔧 (1/2) Готово\n🔧 (2/2) Готово\n🔧 (1/7) Готово\n\nb\nb\n📦 (1/2) x: p\n📦 (2/2) x: q";
        let f = lint(text, &JournalVocab::default());
        assert_eq!(
            rules(&f),
            vec![(JournalRule::CounterRun, 2), (JournalRule::CounterRun, 6)]
        );
        assert!(
            f[0].why.starts_with("3 lines in a row (lines 2–4)"),
            "{}",
            f[0].why
        );
        assert!(!f[1].why.contains("counter"), "{}", f[1].why);
    }

    #[test]
    fn the_cosmic_journal_of_06_12_breaks_three_rules() {
        let f = lint(&cosmic(), &ru_vocab());
        assert_eq!(
            rules(&f),
            vec![
                (JournalRule::CountMismatch, 2),
                (JournalRule::RawOutput, 31),
                (JournalRule::CounterRun, 34),
                (JournalRule::CounterRun, 38),
            ],
            "{f:#?}"
        );
        assert!(
            f[0].why.contains("says 29") && f[0].why.contains(": 2"),
            "{}",
            f[0].why
        );
        assert!(
            f[1].why.ends_with("2 such lines in a row (lines 31–32)"),
            "{}",
            f[1].why
        );
    }

    #[test]
    fn the_xfce_journal_breaks_the_counts_and_the_plural() {
        let mut text = String::from("🔍 Проверка: 4 пакета\n📦 Установка 4 пакетов…\n");
        for i in 0..30 {
            text.push_str(&format!("✅ уже установлено: xfce-{i}\n"));
        }
        text.push_str(
            "🧩 Группа xfce4-goodies (20 пакетов) — ставим целиком, вопрос не задаётся\n",
        );
        text.push_str("📋 Всего пакетов: 21\n");
        let f = lint(&text, &ru_vocab());
        let r = rules(&f);
        assert!(r.contains(&(JournalRule::Plural, 2)), "{f:#?}");
        let counts: Vec<_> = f
            .iter()
            .filter(|f| f.rule == JournalRule::CountMismatch)
            .collect();
        assert_eq!(counts.len(), 2, "{f:#?}");
        assert!(counts
            .iter()
            .any(|f| f.line == 1 && f.why.contains("30 already installed and 21")));
        assert!(counts.iter().any(|f| f.line == 2 && f.why.contains(": 21")));
        // «(20 пакетов)» agrees: no finding on line 33.
        assert!(!r.iter().any(|(_, l)| *l == 33), "{f:#?}");
    }

    #[test]
    fn a_consistent_journal_passes() {
        let text = "🔍 Проверка: 29 пакетов
📦 Установка 2 пакетов…
✅ уже установлено: a
✅ уже установлено: b
📋 Всего пакетов: 2
📦 (1/2) установка: x
📦 (2/2) установка: y
🔧 Завершение установки: 8 шагов";
        let mut v = ru_vocab();
        // 27 more "already installed" make 29.
        let mut t = text.to_string();
        for i in 0..25 {
            t.push_str(&format!("\n✅ уже установлено: c{i}"));
        }
        let f = lint(&t, &v);
        // «Установка 2 пакетов» is the 0.1.3 catalog's form: only the plural.
        assert_eq!(rules(&f), vec![(JournalRule::Plural, 2)], "{f:#?}");
        v.language = "en".into();
        assert!(lint(&t, &v).is_empty());
    }

    /// The vocabulary with the 0.1.4 start of the package step: "M of S are
    /// missing" and "all S in place".
    fn ru_vocab_missing() -> JournalVocab {
        let mut v = ru_vocab();
        for n in 0..=200 {
            v.missing
                .push((format!("📦 Не хватает {n} из {SET_HOLE} — ставлю"), n));
            v.all_in_place.push((format!("✅ Все {n} на месте"), n));
        }
        v
    }

    #[test]
    fn the_missing_count_adds_up() {
        let v = ru_vocab_missing();
        assert_eq!(
            count2_of(&v.missing, "📦 Не хватает 8 из 52 — ставлю"),
            Some((8, 52))
        );
        assert_eq!(count2_of(&v.missing, "📦 Не хватает 8 из — ставлю"), None);
        // Xfce: 44 in place + 8 missing = 52; the transaction has 21 with the
        // dependencies, more than the missing: fine.
        let mut ok = String::from("🔍 Проверка: 52 пакета\n📦 Не хватает 8 из 52 — ставлю\n");
        for i in 0..44 {
            ok.push_str(&format!("✅ уже установлено: x{i}\n"));
        }
        ok.push_str("📋 Всего пакетов: 21\n");
        assert!(lint(&ok, &v).is_empty(), "{:#?}", lint(&ok, &v));
        // The steps alone: no "already installed" lines, still consistent.
        let steps = "🔍 Проверка: 52 пакета\n📦 Не хватает 8 из 52 — ставлю\n📋 Всего пакетов: 21";
        assert!(lint(steps, &v).is_empty());
        let all = "🔍 Проверка: 29 пакетов\n✅ Все 29 на месте";
        assert!(lint(all, &v).is_empty());
        // Wrong: another set than announced, a sum that does not add up, fewer
        // installed than missing.
        let bad = "🔍 Проверка: 4 пакета\n📦 Не хватает 8 из 52 — ставлю\n\
                   ✅ уже установлено: a\n📋 Всего пакетов: 2";
        let f = lint(bad, &v);
        assert_eq!(rules(&f), vec![(JournalRule::CountMismatch, 2)], "{f:#?}");
        assert!(f[0].why.contains("52 here, but 4"), "{}", f[0].why);
        assert!(
            f[0].why.contains("1 already installed and 8 missing"),
            "{}",
            f[0].why
        );
        assert!(f[0].why.contains("installs only 2"), "{}", f[0].why);
    }

    #[test]
    fn paragraph_separators_split_lines() {
        let f = lint("a (1/2) b\u{2029}a (2/2) b", &JournalVocab::default());
        assert_eq!(rules(&f), vec![(JournalRule::CounterRun, 1)]);
    }

    #[test]
    fn russian_plurals() {
        let m = |s: &str| plural_mismatches(s, "ru");
        assert!(
            m("1 пакет, 2 пакета, 5 пакетов, 11 пакетов, 21 пакет, 22 пакета, 112 пакетов")
                .is_empty()
        );
        assert_eq!(
            m("Установка 4 пакетов"),
            vec![(4, "пакетов".into(), "пакета".into())]
        );
        assert_eq!(
            m("Установка 1 пакета…"),
            vec![(1, "пакета".into(), "пакет".into())]
        );
        assert_eq!(
            m("(21 пакетов)"),
            vec![(21, "пакетов".into(), "пакет".into())]
        );
        assert_eq!(
            m("ещё 3 рабочих столов"),
            vec![(3, "рабочих столов".into(), "рабочих стола".into())]
        );
        // After a preposition the case is another: not judged.
        assert!(m("из 21 пакета").is_empty());
        assert!(m("для 3 пакетов").is_empty());
        // Not a counted noun, a number inside a version, another language.
        assert!(m("версия 1.12.0 пакетов").is_empty());
        assert!(m("4 яблок").is_empty());
        assert!(plural_mismatches("Installing 4 package", "en").is_empty());
        assert!(!plural_dictionary("ru_RU.UTF-8").is_empty());
    }

    #[test]
    fn counting_lines_are_recognised_by_whole_instances() {
        let v = ru_vocab();
        assert_eq!(count_of(&v.announced, "🔍 Проверка: 29 пакетов"), Some(29));
        assert_eq!(
            count_of(&v.announced, "🔍 Проверка: 2 пакета + 1 из AUR"),
            Some(2)
        );
        assert_eq!(count_of(&v.announced, "🔍 Проверка: 2 пакетаx"), None);
        assert!(is_already_line(&v, "✅ уже установлено: cosmic-session"));
        assert!(!is_already_line(&v, "✅ уже установлено: "));
    }
    // i18n-exempt-end
}
