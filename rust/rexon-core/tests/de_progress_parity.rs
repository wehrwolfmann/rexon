//! Golden check of the `de_progress.rs` port against the original
//! `rexon/qt_main/de_progress.py`.
//!
//! The golden file was captured from the LIVE dialog: PySide6 was raised offscreen, the
//! real `DEProgressDialog.on_progress` / `set_done` were called, and after each
//! call the state of all four elements was captured — the bar value,
//! the title, the current package line and the log text, plus the label and
//! availability of the close button. The worker rule was captured live the same way:
//! `_DEOperationWorker` was run as a real thread, and the emitted signals
//! were recorded.
//!
//! `golden/de_progress_cases.json` — the captured values.
//!
//! The golden file is Russian: captions now go through the translation catalog, so
//! the checks against it pin the Russian from `po/ru.po` (`i18n_pin::ru`) — that is
//! the "in Russian as it was" check. The English interface is checked
//! separately at the end of the file.

mod i18n_pin;

use rexon_core::de_progress as dp;
use serde_json::Value;

fn fx() -> Value {
    serde_json::from_str(include_str!("golden/de_progress_cases.json")).unwrap()
}

/// The dialog state as the golden file sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Dialog {
    bar: i32,
    status: String,
    current: String,
    log: Vec<String>,
    close_text: String,
    close_enabled: bool,
}

impl Dialog {
    /// A fresh dialog — exactly what its constructor builds.
    fn new() -> Self {
        Self {
            bar: 0,
            status: dp::initial_status(),
            current: String::new(),
            log: Vec::new(),
            close_text: dp::close_text_busy(),
            close_enabled: false,
        }
    }

    fn apply(&mut self, u: &dp::ProgressUpdate) {
        if let Some(v) = u.bar {
            self.bar = v;
        }
        if let Some(s) = &u.status {
            self.status = s.clone();
        }
        if let Some(c) = &u.current {
            self.current = c.clone();
        }
        if let Some(l) = &u.log_line {
            self.log.push(l.clone());
        }
    }

    fn apply_done(&mut self, u: &dp::DoneUpdate) {
        if let Some(v) = u.bar {
            self.bar = v;
        }
        self.status = u.status.clone();
        if let Some(c) = &u.current {
            self.current = c.clone();
        }
        if let Some(l) = &u.log_line {
            self.log.push(l.clone());
        }
        self.close_text = u.close_text.clone();
        self.close_enabled = u.close_enabled;
    }

    /// The log text: `appendPlainText` puts each line as a separate
    /// paragraph, and `toPlainText` joins the paragraphs with a line break.
    fn log_text(&self) -> String {
        self.log.join("\n")
    }

    fn assert_matches(&self, want: &Value, case: &str) {
        assert_eq!(
            self.bar,
            want["bar"].as_i64().unwrap() as i32,
            "полоса, случай {case}"
        );
        assert_eq!(
            self.status,
            want["status"].as_str().unwrap(),
            "заголовок, случай {case}"
        );
        assert_eq!(
            self.current,
            want["current"].as_str().unwrap(),
            "текущий пакет, случай {case}"
        );
        assert_eq!(
            self.log_text(),
            want["log"].as_str().unwrap(),
            "журнал, случай {case}"
        );
        assert_eq!(
            self.close_text,
            want["close_text"].as_str().unwrap(),
            "надпись кнопки, случай {case}"
        );
        assert_eq!(
            self.close_enabled,
            want["close_enabled"].as_bool().unwrap(),
            "доступность кнопки, случай {case}"
        );
    }
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn initial_state_matches_original() {
    let _lang = i18n_pin::ru();
    let g = fx();
    Dialog::new().assert_matches(&g["initial"], "initial");
}

/// Stages renamed after the golden file was taken: `(former, new, new Russian
/// title)`. `plasma_backup` → `panel_backup` (25.11.2026): before installing
/// or switching, Rexon copies the panels of every installed desktop, not only
/// of KDE Plasma.
const STAGE_RENAMES: &[(&str, &str, &str)] = &[(
    "plasma_backup",
    "panel_backup",
    "Сохраняем копии панелей...",
)];

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn stage_titles_match_original() {
    let _lang = i18n_pin::ru();
    let g = fx();
    let want = g["stage_titles"].as_object().unwrap();
    assert_eq!(
        dp::STAGE_TITLES.len(),
        want.len(),
        "число этапов с заголовком"
    );
    for (stage, title) in want {
        // A stage renamed after the golden file was taken: its new name and words.
        if let Some((_, new, words)) = STAGE_RENAMES.iter().find(|(old, _, _)| old == stage) {
            assert_eq!(
                dp::stage_title(stage),
                None,
                "{stage} is back under its former name"
            );
            assert_ne!(
                title.as_str(),
                Some(*words),
                "{stage}: the golden file already knows the new words"
            );
            assert_eq!(
                dp::stage_title(new).as_deref(),
                Some(*words),
                "заголовок этапа {new}"
            );
            continue;
        }
        assert_eq!(
            dp::stage_title(stage).as_deref(),
            title.as_str(),
            "заголовок этапа {stage}"
        );
    }
    // A stage that is not in the table does not change the title.
    assert_eq!(dp::stage_title("warning"), None);
    assert_eq!(dp::stage_title("pkg_install"), None);
    assert_eq!(dp::stage_title("raw"), None);
    assert_eq!(dp::stage_title(""), None);
}

/// Every single message — on a fresh dialog, the way the golden file was captured.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn single_messages_match_original() {
    let _lang = i18n_pin::ru();
    let g = fx();
    let cases: &[(&str, &str, &str, Option<f64>)] = &[
        ("install_frac", "install", "ставим", Some(0.25)),
        ("install_no_frac", "install", "ставим", None),
        ("frac_zero", "install", "", Some(0.0)),
        ("frac_one", "install", "", Some(1.0)),
        ("frac_truncates", "install", "", Some(0.98765)),
        ("frac_negative", "install", "", Some(-0.5)),
        ("frac_over_one", "install", "", Some(2.0)),
        ("frac_nan", "install", "", Some(f64::NAN)),
        ("pkg_install", "pkg_install", "plasma-desktop", None),
        ("pkg_install_empty", "pkg_install", "", None),
        ("download", "download", "качаем 1/10", None),
        ("download_empty", "download", "", None),
        ("check", "check", "проверяем", None),
        ("raw_padded", "raw", "  строка вывода  ", None),
        ("raw_blank", "raw", "     ", None),
        ("raw_empty", "raw", "", None),
        ("error", "error", "всё сломалось", None),
        ("warning", "warning", "будь осторожен", None),
        ("unknown_stage", "чегототакое", "просто текст", None),
        ("known_stage_no_msg", "done_main", "", None),
        ("aur_warn", "aur_warn", "часть не встала", Some(0.5)),
    ];
    for (name, stage, message, fraction) in cases {
        let mut dlg = Dialog::new();
        dlg.apply(&dp::on_progress(stage, message, *fraction));
        dlg.assert_matches(&g[*name], name);
    }
}

/// ⚠️ FIXED (rule #16). An infinite fraction crashed the dialog: the original caught
/// `TypeError`/`ValueError`, while casting infinity to an integer gives
/// `OverflowError`. The golden file recorded that crash; instead of crashing, the port
/// leaves the bar in place — as with "not a number".
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn infinite_fraction_no_longer_crashes() {
    let _lang = i18n_pin::ru();
    let g = fx();
    assert_eq!(
        g["frac_inf"]["raised"].as_str(),
        Some("OverflowError: cannot convert float infinity to integer"),
        "оригинал падал именно так"
    );
    assert_eq!(dp::bar_value(Some(f64::INFINITY)), None);
    assert_eq!(dp::bar_value(Some(f64::NEG_INFINITY)), None);
    assert_eq!(dp::bar_value(Some(f64::NAN)), None);

    // The dialog stays alive meanwhile and handles the next message.
    let mut dlg = Dialog::new();
    dlg.apply(&dp::on_progress("install", "ставим", Some(f64::INFINITY)));
    assert_eq!(dlg.bar, 0, "полоса не двинулась");
    assert_eq!(dlg.status, "Установка пакетов...", "остальное отработало");
    dlg.apply(&dp::on_progress("install", "", Some(0.5)));
    assert_eq!(dlg.bar, 500, "следующее сообщение принято");
}

/// The fraction is truncated toward zero, not rounded.
#[test]
fn fraction_truncates_towards_zero() {
    assert_eq!(dp::bar_value(Some(0.98765)), Some(987));
    assert_eq!(dp::bar_value(Some(0.9999)), Some(999));
    assert_eq!(dp::bar_value(Some(0.05)), Some(50));
    assert_eq!(dp::bar_value(Some(0.4)), Some(400));
    assert_eq!(dp::bar_value(None), None);
    // Out of the bar's range — we do not move it.
    assert_eq!(dp::bar_value(Some(-0.001)), None);
    assert_eq!(dp::bar_value(Some(1.1)), None);
    // But 1.001 DOES fall into the bar: 1.001 × 1000 as a binary fraction is slightly
    // less than 1001, and truncation gives exactly 1000. The original behaves the same way.
    assert_eq!(dp::bar_value(Some(1.001)), Some(dp::BAR_MAX));
    assert_eq!(dp::bar_value(Some(0.0)), Some(0));
    assert_eq!(dp::bar_value(Some(1.0)), Some(dp::BAR_MAX));
}

/// Run the sequence recorded by the golden file, checking the state AFTER
/// EACH message, not only at the end.
fn replay(case: &str) {
    let g = fx();
    let input = g[case]["input"].as_array().unwrap();
    let steps = g[case]["steps"].as_array().unwrap();
    assert_eq!(input.len(), steps.len());

    let mut dlg = Dialog::new();
    for (i, (msg, want)) in input.iter().zip(steps).enumerate() {
        let stage = msg[0].as_str().unwrap();
        let text = msg[1].as_str().unwrap();
        let fraction = msg[2].as_f64();
        dlg.apply(&dp::on_progress(stage, text, fraction));
        dlg.assert_matches(want, &format!("{case}[{i}] {stage}"));
    }
}

/// A real installation sequence.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn sequence_matches_original_step_by_step() {
    let _lang = i18n_pin::ru();
    replay("sequence");
}

/// The current package line is already filled, an EMPTY message arrives. The stages
/// behave differently, and that is not an accident: `pkg_install` sets the line
/// without checking and therefore wipes it, while `download`/`check` only when
/// there is something to show. On a fresh dialog the difference is not visible (it is empty anyway),
/// so it is checked exactly this way.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn empty_message_overwrites_only_for_pkg_install() {
    let _lang = i18n_pin::ru();
    replay("current_overwrite");
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn done_matches_original() {
    let _lang = i18n_pin::ru();
    let g = fx();
    let cases: &[(&str, bool, &str)] = &[
        ("done_ok_msg", true, "поставлено 42 пакета"),
        ("done_ok_literal_ok", true, "ok"),
        ("done_ok_empty", true, ""),
        ("done_fail", false, "не вышло"),
        ("done_fail_empty", false, ""),
    ];
    for (name, ok, msg) in cases {
        let mut dlg = Dialog::new();
        dlg.apply_done(&dp::on_done(*ok, msg));
        dlg.assert_matches(&g[*name], name);
    }
}

/// On failure the log is NOT appended: the error text is already there, put there by
/// the `error` stage. And the bar stays where it was.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn failure_keeps_log_and_bar() {
    let _lang = i18n_pin::ru();
    let g = fx();
    let mut dlg = Dialog::new();
    dlg.apply(&dp::on_progress("error", "первая беда", None));
    dlg.apply_done(&dp::on_done(false, "первая беда"));
    dlg.assert_matches(&g["done_fail_after_error"], "done_fail_after_error");
    assert_eq!(
        dlg.log_text(),
        "❌ первая беда",
        "ошибка в журнале ровно одна"
    );
}

/// Completion on top of a FILLED dialog — only this way can one see what exactly it
/// touches: a failure clears the current package line and leaves the bar in
/// place, a success brings the bar to the end and clears the line too (the original did not
/// touch it, and the last raw pacman line hung under «Завершено ✅» —
/// live River installation 24.10.2026). On a fresh dialog both differences are not
/// visible — the bar is at zero there and the line is empty.
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn done_over_populated_dialog() {
    let _lang = i18n_pin::ru();
    let g = fx();

    let mut failed = Dialog::new();
    failed.apply(&dp::on_progress("pkg_install", "plasma-desktop", Some(0.4)));
    failed.apply(&dp::on_progress("error", "пакет не найден", None));
    failed.apply_done(&dp::on_done(false, "пакет не найден"));
    failed.assert_matches(&g["done_fail_after_pkg"], "done_fail_after_pkg");
    assert_eq!(failed.bar, 400, "полоса осталась там, где стояла");
    assert_eq!(failed.current, "", "строка текущего пакета очищена");

    let mut succeeded = Dialog::new();
    succeeded.apply(&dp::on_progress("pkg_install", "plasma-desktop", Some(0.4)));
    succeeded.apply_done(&dp::on_done(true, "готово"));
    succeeded.assert_matches(&g["done_ok_after_pkg"], "done_ok_after_pkg");
    assert_eq!(
        succeeded.current, "",
        "под итогом не должна висеть последняя строка пакетного менеджера"
    );

    // The same trouble with a raw output line (the `raw` stage does not set the step line,
    // but the pacman parsing stage does).
    let mut raw = Dialog::new();
    raw.apply(&dp::on_progress(
        "pkg_install",
        "🔍 looking for conflicting packages...",
        Some(0.6),
    ));
    raw.apply_done(&dp::on_done(true, ""));
    assert_eq!(raw.current, "", "строка шага пережила итог");
    assert_eq!(raw.status, "Завершено ✅");
}

/// The worker rule: a failure without a declared error is declared by the worker itself.
#[test]
fn worker_error_emit_matches_original() {
    let g = fx();

    let cases: &[(&str, bool, bool, &str)] = &[
        // (case, success, error already declared, message)
        ("worker_fail_silent", false, false, "тихий отказ"),
        ("worker_fail_after_error", false, true, "громкий отказ"),
        ("worker_ok", true, false, "ок"),
        ("worker_fail_no_msg", false, false, ""),
        ("worker_raises", false, false, "бум"),
    ];

    for (name, ok, error_seen, msg) in cases {
        // The golden file recorded ALL progress signals. When the operation declared
        // the error itself, the recorded signal is its own, and the worker has nothing to add;
        // otherwise the recorded signal (if any) is exactly the one emitted by the worker.
        let signals = g[*name]["progress"].as_array().unwrap().clone();
        for s in &signals {
            assert_eq!(s[0].as_str(), Some("error"), "случай {name}: этап");
        }
        let want_own = if *error_seen {
            None
        } else {
            signals.first().map(|s| s[1].as_str().unwrap().to_string())
        };
        assert_eq!(
            dp::worker_error_emit(*ok, *error_seen, msg),
            want_own,
            "случай {name}"
        );
    }

    // An exception inside the operation turns into a failure with its text —
    // and the text reaches the log.
    assert_eq!(
        g["worker_raises"]["finished"][0][1].as_str(),
        Some("бум"),
        "текст исключения становится сообщением"
    );
    assert_eq!(
        dp::worker_error_emit(false, false, "бум"),
        Some("бум".into())
    );
}

// ── Install confirmation and the "decoration fell behind" window ───────────
//
// The golden reference is the code of `confirm_de_install` and `offer_aeroshell_rebuild` as of the day
// of the move: the branching by verdict, building the question body, the window texts and the
// «Подробнее» block. ⛔ Nothing is installed, Qt does not start.

fn verdict(allowed: bool, outcome: &str, title: &str, explanation: &str) -> dp::InstallVerdict {
    dp::InstallVerdict {
        allowed,
        outcome: outcome.to_string(),
        title: title.to_string(),
        explanation: explanation.to_string(),
    }
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn blocked_verdict_gets_window_without_install_button() {
    let _lang = i18n_pin::ru();
    let v = verdict(
        false,
        "blocked",
        "Astra Linux SE: ЗПС включена",
        "Что мешает\nЧто делать",
    );
    match dp::confirm_install_plan(Some(&v), "Установить KDE?") {
        dp::ConfirmPlan::Blocked {
            window_title,
            text,
            informative,
            button,
        } => {
            assert_eq!(window_title, "Установка невозможна");
            assert_eq!(text, "<b>Astra Linux SE: ЗПС включена</b>");
            // The explanation goes as is: the window has a separate field, line breaks
            // are line breaks there anyway.
            assert_eq!(informative, "Что мешает\nЧто делать");
            assert_eq!(button, "Понятно");
        }
        other => panic!("отказ должен быть отдельным окном: {other:?}"),
    }
}

#[test]
fn warning_verdict_shares_the_question_window() {
    // Chains of dialogs in a row are inconvenient in Big Picture (rule #16):
    // the warning goes INTO THE SAME question window.
    let v = verdict(
        true,
        "warning",
        "ROSA: нет метапакета",
        "Строка один\nСтрока два",
    );
    match dp::confirm_install_plan(Some(&v), "Установить XFCE?") {
        dp::ConfirmPlan::Ask { body } => {
            assert_eq!(
                body,
                "<b>ROSA: нет метапакета</b><br><br>Строка один<br>Строка два<br><br>\
Установить XFCE?"
            );
        }
        other => panic!("предупреждение не должно отказывать: {other:?}"),
    }
}

#[test]
fn ok_verdict_asks_the_plain_question() {
    let v = verdict(true, "ok", "OK", "");
    match dp::confirm_install_plan(Some(&v), "Установить GNOME?") {
        dp::ConfirmPlan::Ask { body } => assert_eq!(body, "Установить GNOME?"),
        other => panic!("{other:?}"),
    }
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn unknown_verdict_warns_but_does_not_block() {
    let _lang = i18n_pin::ru();
    // "Unknown" is not "forbidden": otherwise Rexon is useless on an unknown distro.
    // But staying silent is not allowed either.
    match dp::confirm_install_plan(None, "Установить MATE?") {
        dp::ConfirmPlan::Ask { body } => {
            assert!(body.starts_with(&dp::confirm_unknown_note()), "{body}");
            assert!(body.ends_with("Установить MATE?"), "{body}");
        }
        other => panic!("проверка не удалась — но запрещать нельзя: {other:?}"),
    }
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn aeroshell_details_describe_every_package() {
    let _lang = i18n_pin::ru();
    let packages = vec![
        dp::AeroshellPackage {
            package: "aeroshell-plasma".into(),
            built_for: "6.4.3".into(),
            installed: "6.5.0".into(),
            stale: true,
        },
        dp::AeroshellPackage {
            package: "aeroshell-decoration".into(),
            built_for: "6.5.0".into(),
            installed: "6.5.0".into(),
            stale: false,
        },
        // The build version is not given — both halves are considered unknown.
        dp::AeroshellPackage {
            package: "aeroshell-icons".into(),
            built_for: String::new(),
            installed: "6.5.0".into(),
            stale: false,
        },
    ];
    assert_eq!(
        dp::aeroshell_details(&packages),
        "aeroshell-plasma: собрано под 6.4.3, установлено 6.5.0 — устарело\n\
aeroshell-decoration: собрано под 6.5.0, установлено 6.5.0 — в порядке\n\
aeroshell-icons: версия сборки не указана"
    );
    assert_eq!(dp::aeroshell_details(&[]), "");
}

#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn aeroshell_result_keeps_the_builder_output() {
    let _lang = i18n_pin::ru();
    let (title, body) = dp::aeroshell_result(true, "неважно");
    assert_eq!(title, "Оформление восстановлено");
    assert!(
        !body.contains("неважно"),
        "при удаче вывод сборщика не нужен"
    );

    let (title, body) = dp::aeroshell_result(false, "makepkg: ошибка &lt;3&gt;");
    assert_eq!(title, "Восстановить не удалось");
    assert!(
        body.starts_with("makepkg: ошибка &lt;3&gt;<br><br>"),
        "{body}"
    );
    // The main thing in the failure window is that the system is intact.
    assert!(body.contains("система не пострадала"), "{body}");
}

/// The accept button names the same thing as the window title: with only a
/// risk ("needs a rebuild") — «Пересобрать», with a breakage ("stopped
/// working") — «Восстановить».
#[test]
#[cfg_attr(
    feature = "isolated-checks",
    ignore = "needs a live machine: builds po/ru.po with the real msgfmt"
)]
fn aeroshell_confirm_button_matches_the_title() {
    use rexon_core::aeroshell::{self, Marker, PackageVerdict, Report};
    let _lang = i18n_pin::ru();
    let report = |built: &str| Report {
        stale: vec!["aeroshell-libplasma-git".to_string()],
        rebuild: vec!["aeroshell-libplasma-git".to_string()],
        needs_rebuild: true,
        packages: vec![PackageVerdict {
            package: "aeroshell-libplasma-git".to_string(),
            marker: Marker::PlasmaLibrary,
            built_for: Some(built.to_string()),
            installed: Some("6.7.5".to_string()),
            compiled: true,
            stale: true,
            problems: vec![
                "libcorebindingsplugin.so: Qt 6.11 private API, installed Qt 6.12".to_string(),
            ],
        }],
        ..Report::empty()
    };

    // Built for the same Plasma, only Qt diverged — a risk, the desktop works.
    let risk = report("6.7.5");
    assert!(risk.at_risk_only());
    assert_eq!(
        aeroshell::confirm_title_for(&risk),
        "Оформление нужно пересобрать"
    );
    assert_eq!(aeroshell::confirm_button_for(&risk), "🛠️ Пересобрать");

    // The Plasma version diverged — a breakage, the caption is the same.
    let broken = report("6.7.4");
    assert!(!broken.at_risk_only());
    assert_eq!(
        aeroshell::confirm_title_for(&broken),
        "Оформление перестало работать"
    );
    assert_eq!(aeroshell::confirm_button_for(&broken), "🛠️ Восстановить");
}

// ── English interface ──────────────────────────────────────────────────────

fn cyrillic(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё'))
}

/// All captions of the progress window and the confirmation windows in English — not a single
/// Russian letter: a forgotten string is seen here, not by the buyer.
#[test]
fn english_progress_has_no_russian() {
    let _lang = i18n_pin::en();
    let mut all: Vec<String> = vec![
        dp::initial_status(),
        dp::close_text_busy(),
        dp::close_text_done(),
        dp::status_done(),
        dp::status_failed(),
        dp::log_done_plain(),
        dp::confirm_blocked_title(),
        dp::confirm_blocked_button(),
        dp::confirm_unknown_note(),
        dp::aeroshell_title(),
        dp::aeroshell_text(),
        dp::aeroshell_informative(),
        dp::aeroshell_fix_button(),
        dp::aeroshell_rebuild_button(),
        dp::aeroshell_skip_button(),
        dp::aeroshell_run_title(),
        dp::aeroshell_ok_title(),
        dp::aeroshell_ok_text(),
        dp::aeroshell_fail_title(),
        dp::aeroshell_fail_note(),
    ];
    for (stage, _) in dp::STAGE_TITLES {
        all.push(dp::stage_title(stage).expect("заголовок этапа"));
    }
    let done = dp::on_done(true, "");
    all.extend([done.status, done.close_text, done.log_line.unwrap()]);
    all.push(dp::on_done(false, "x").status);
    all.push(dp::aeroshell_details(&[
        dp::AeroshellPackage {
            package: "aeroshell-plasma".into(),
            built_for: "6.4.3".into(),
            installed: "6.5.0".into(),
            stale: true,
        },
        dp::AeroshellPackage {
            package: "aeroshell-icons".into(),
            built_for: String::new(),
            installed: String::new(),
            stale: false,
        },
    ]));
    let (t, b) = dp::aeroshell_result(false, "out");
    all.extend([t, b]);
    let (t, b) = dp::aeroshell_result(true, "out");
    all.extend([t, b]);
    assert!(all.len() > 40, "сверять было нечего: {}", all.len());
    for text in &all {
        assert!(!cyrillic(text), "русское в английском интерфейсе: {text}");
    }
}

/// English phrases read as phrases.
#[test]
fn english_progress_reads_naturally() {
    let _lang = i18n_pin::en();
    assert_eq!(
        dp::stage_title("install").as_deref(),
        Some("Installing packages…")
    );
    assert_eq!(dp::stage_title("done").as_deref(), Some("Finished"));
    assert_eq!(dp::initial_status(), "Preparing…");
    assert_eq!(dp::on_done(true, "").log_line.as_deref(), Some("\n✅ Done"));
    assert_eq!(dp::on_done(false, "").status, "Failed ❌");
    let v = verdict(false, "blocked", "Blocked", "Why");
    match dp::confirm_install_plan(Some(&v), "Install KDE?") {
        dp::ConfirmPlan::Blocked {
            window_title,
            button,
            ..
        } => {
            assert_eq!(window_title, "Can't Install");
            assert_eq!(button, "Got It");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        dp::aeroshell_details(&[dp::AeroshellPackage {
            package: "aeroshell-plasma".into(),
            built_for: "6.4.3".into(),
            installed: "6.5.0".into(),
            stale: true,
        }]),
        "aeroshell-plasma: built for 6.4.3, installed 6.5.0 — outdated"
    );
    let (title, body) = dp::aeroshell_result(false, "makepkg: error");
    assert_eq!(title, "Couldn't Repair");
    assert_eq!(
        body,
        "makepkg: error<br><br>Your appearance was left as it was — your system is fine. \
Try again later."
    );
}

// ── Steps and details: what the window lists and what it only counts ──────

use rexon_core::system_plan::{self as plan, LogTailKind};

/// The window as the progress window sees it: the steps, the details and the
/// counter line.
#[derive(Default)]
struct Window {
    tracker: dp::ProgressTracker,
    steps: Vec<String>,
    details: Vec<String>,
    current: String,
    bar: i32,
}

impl Window {
    fn feed(&mut self, stage: &str, message: &str) {
        let u = self.tracker.on_progress(stage, message, None);
        if let Some(c) = u.current {
            self.current = c;
        }
        if let Some(b) = u.bar {
            self.bar = b;
        }
        if let Some(line) = u.log_line {
            if u.step {
                self.steps.push(line.clone());
            }
            self.details.push(line);
        }
    }

    /// A line of pacman's install log, through the same reader the install
    /// step uses (`LogTailKind::Pacman`).
    fn pacman(&mut self, raw: &str) {
        if let Some((stage, message)) = plan::log_tail_line(LogTailKind::Pacman, raw) {
            self.feed(&stage, &message);
        }
    }
}

/// A shortened copy of the live Pantheon install log of 29.11.2026 (pacman
/// under LC_ALL=C, `--noprogressbar`, VerbosePkgLists on, output to a file).
const PANTHEON_LOG: &str = "\
resolving dependencies...
looking for conflicting packages...

Package (86)                        New Version  Net Change  Download Size

extra/granite7                      7.6.0-1        2.10 MiB       0.45 MiB
extra/pantheon-files                7.1.0-1        9.80 MiB       2.70 MiB

Total Download Size:    90.29 MiB
Total Installed Size:  192.52 MiB

:: Proceed with installation? [Y/n]
:: Retrieving packages...
 granite7-7.6.0-1-x86_64 downloading...
 pantheon-files-7.1.0-1-x86_64 downloading...
checking keyring...
checking package integrity...
loading package files...
checking for file conflicts...
checking available disk space...
:: Processing package changes...
installing granite7...
installing pantheon-files...
:: Running post-transaction hooks...
( 1/13) Reloading system manager configuration...
( 9/13) Compiling GSettings XML schema files...
(10/13) Updating icon theme caches...
(13/13) Updating the desktop file MIME type cache...
";

fn pantheon_window() -> Window {
    let mut w = Window::default();
    for line in PANTHEON_LOG.lines() {
        w.pacman(line);
        if line.trim_start().starts_with("granite7-") {
            assert_eq!(w.current, "Downloading packages: 1 of 86");
        }
        if line == "installing pantheon-files..." {
            assert_eq!(w.current, "Installing packages: 2 of 86");
        }
        if line.starts_with("( 1/13)") {
            assert_eq!(w.current, "Finishing the installation: 1 of 13");
        }
        if line.starts_with("( 9/13)") {
            assert_eq!(w.current, "Finishing the installation: 9 of 13");
        }
    }
    w
}

/// The steps are our lines only; every raw English line of the log is under
/// "Details" or counted, none of them is listed.
#[test]
fn pacman_install_lists_steps_and_counts_the_rest() {
    let _lang = i18n_pin::en();
    let w = pantheon_window();
    assert_eq!(
        w.steps,
        [
            "📋 In this operation: 86 packages",
            "⬇️  Download size: 90 MB",
            "💾 Installed size: 193 MB",
            "⬇️  Downloading packages…",
            "🔧 Setting up the system after the installation (13 steps)",
        ],
        "{:#?}",
        w.details
    );
    // The table rows are said for a person, under "Details" (06.12.2026: they
    // went there raw).
    assert!(
        w.details
            .iter()
            .any(|l| l == "📦 granite7 7.6.0 — 461 KB to download, 2.1 MB on disk"),
        "{:#?}",
        w.details
    );
    assert!(!w.details.iter().any(|l| l.starts_with("extra/")));
    // The hooks are one line, not one per hook.
    assert_eq!(
        w.details.iter().filter(|l| l.starts_with("🔧")).count(),
        1,
        "{:#?}",
        w.details
    );
    // No hook goes raw any more ("( 1/13)" was not understood before).
    assert!(
        !w.details
            .iter()
            .any(|l| l.contains("Reloading system manager")),
        "{:#?}",
        w.details
    );
    assert_eq!(w.current, "Finishing the installation: 13 of 13");
    // The bar moved with the packages although pacman printed no counter.
    assert!(w.bar > 0, "{}", w.bar);
}

#[test]
fn pacman_install_reads_in_russian() {
    let _lang = i18n_pin::ru();
    let mut w = Window::default();
    for line in PANTHEON_LOG.lines() {
        w.pacman(line);
        if line.trim_start().starts_with("pantheon-files-") {
            assert_eq!(w.current, "Скачиваю пакеты: 2 из 86");
        }
        if line == "installing granite7..." {
            assert_eq!(w.current, "Устанавливаю пакеты: 1 из 86");
        }
        if line.starts_with("( 1/13)") {
            assert_eq!(w.current, "Завершение установки: 1 из 13");
        }
    }
    assert_eq!(w.current, "Завершение установки: 13 из 13");
    for step in &w.steps {
        assert!(
            cyrillic(step),
            "a step not in the interface language: {step}"
        );
    }
    assert_eq!(dp::details_label(), "Подробности");
}

// ── The journals of «Check / Repair» judged as the robot judges them ───────

/// The canned pacman log of a robot scenario (`[[stand.privileged]] output`):
/// the same log the stand gives the window.
fn scenario_log(file: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/robot-scenarios")
        .join(file);
    let text = std::fs::read_to_string(&path).expect("the scenario is there");
    let value: toml::Value = toml::from_str(&text).expect("the scenario parses");
    value["stand"]["privileged"][0]["output"]
        .as_str()
        .expect("a canned log")
        .to_string()
}

/// The window of a «Check / Repair» with `missing` of `set` packages missing:
/// the executor's lines around the canned pacman log.
fn repair_window(file: &str, set: usize, missing: usize, installed: u64) -> Window {
    use rexon_core::system_de_exec as exec;
    let mut w = Window::default();
    w.feed("install", &exec::check_intro(set, 0));
    w.feed(
        "install",
        &plan::pkg_install_missing_message(missing, set, false),
    );
    for line in scenario_log(file).lines() {
        w.pacman(line);
    }
    w.feed(
        "done_main",
        &exec::main_installed_summary(set, missing, installed),
    );
    w
}

/// Both text areas of the window keep the robot's journal rules
/// (`journal_lint`): what `desktop-repair-journal-*` checks on the stand.
fn assert_journal_clean(w: &Window) {
    use rexon_core::journal_lint::{lint, JournalVocab};
    let vocab = JournalVocab::current("ru");
    for (area, lines) in [("steps", &w.steps), ("details", &w.details)] {
        let findings = lint(&lines.join("\n"), &vocab);
        assert!(
            findings.is_empty(),
            "{area}:\n{}\n\n{}",
            findings
                .iter()
                .map(|f| f.describe())
                .collect::<Vec<_>>()
                .join("\n"),
            lines.join("\n")
        );
    }
}

/// COSMIC, 2 of 29 missing (the owner's screenshot of 06.12.2026).
#[test]
fn cosmic_repair_journal_reads_well() {
    let _lang = i18n_pin::ru();
    let w = repair_window("desktop-repair-journal-cosmic.toml", 29, 2, 2);
    assert_eq!(
        w.steps,
        [
            "🔍 Проверка: 29 пакетов",
            "📦 Не хватает 2 из 29 — ставлю",
            "📋 В операции: 2 пакета",
            "⬇️  Скачать: 28 МБ",
            "💾 На диске: 99 МБ",
            "⬇️  Скачивание пакетов…",
            "🔧 Готовлю систему (2 шага)",
            "🔧 Настраиваю систему после установки (6 шагов)",
            "✅ Проверено 29, не хватало 2, поставлено 2",
        ],
        "{:#?}",
        w.details
    );
    assert!(
        w.details
            .contains(&"📦 cosmic-store 1.12.0 — 13 МБ скачать, 47 МБ на диске".to_string()),
        "{:#?}",
        w.details
    );
    assert_journal_clean(&w);
}

/// Xfce with the xfce4-goodies group, 8 of 52 missing, 13 dependencies.
#[test]
fn xfce_repair_journal_reads_well() {
    let _lang = i18n_pin::ru();
    let w = repair_window("desktop-repair-journal-xfce.toml", 52, 8, 21);
    assert_eq!(w.steps[0], "🔍 Проверка: 52 пакета");
    assert_eq!(w.steps[1], "📦 Не хватает 8 из 52 — ставлю");
    assert!(w.steps.contains(&"📋 В операции: 21 пакет".to_string()));
    // The group is checked whole and only its missing members are installed:
    // "ставим целиком" was untrue on a check (06.12.2026).
    assert!(
        w.steps.contains(
            &"🧩 Группа xfce4-goodies (36 пакетов) — проверяю всю, недостающее ставлю".to_string()
        ),
        "{:#?}",
        w.steps
    );
    assert_eq!(
        w.steps.last().map(String::as_str),
        Some("✅ Проверено 52, не хватало 8, поставлено 21 (из них 13 — зависимости)")
    );
    assert_journal_clean(&w);
}

/// A build (`repo_rebuild`, makepkg + ninja): the compiler lines go to
/// "Details", the counter names what is being built.
#[test]
fn build_output_is_counted_under_the_last_step() {
    let _lang = i18n_pin::en();
    let mut w = Window::default();
    w.feed("rebuild", "🔨 Building deepin-session-treeland…");
    w.feed(dp::STAGE_RAW, "==> Starting build()...");
    w.feed(
        dp::STAGE_RAW,
        "[42/76] Building CXX object src/CMakeFiles/treeland.dir/main.cpp.o",
    );
    assert_eq!(w.current, "🔨 Building deepin-session-treeland: 42 of 76");
    w.feed(
        dp::STAGE_RAW,
        "/build/src/main.cpp:12:5: warning: unused variable 'x' [-Wunused-variable]",
    );
    w.feed(dp::STAGE_RAW, "[ 57%] Linking CXX executable treeland");
    assert_eq!(w.current, "🔨 Building deepin-session-treeland: 57%");
    assert_eq!(w.steps, ["🔨 Building deepin-session-treeland…"]);
    assert_eq!(w.details.len(), 5);

    let _ru = {
        drop(_lang);
        i18n_pin::ru()
    };
    let mut w = Window::default();
    w.feed(dp::STAGE_RAW, "[3/10] Building C object a.o");
    assert_eq!(w.current, "Сборка: 3 из 10");
}

/// pacman lines passed on raw (the rebuild's install step, a rollback) are
/// counted the same way as the parsed ones.
#[test]
fn raw_pacman_lines_are_counted_too() {
    let _lang = i18n_pin::en();
    let mut w = Window::default();
    w.feed(dp::STAGE_RAW, "Packages (2) a-1-1  b-2-1");
    w.feed(dp::STAGE_RAW, "installing a...");
    assert_eq!(w.current, "Installing packages: 1 of 2");
    w.feed(dp::STAGE_RAW, "removing c...");
    assert_eq!(w.current, "Removing packages: 2 of 2");
    assert!(w.steps.is_empty(), "{:?}", w.steps);
}

/// The AUR tail: the helper's headers are program output, our parsed lines
/// are steps, package lines are counted.
#[test]
fn aur_tail_keeps_our_lines_only() {
    let _lang = i18n_pin::en();
    let mut w = Window::default();
    let (stage, intro) = plan::batch_aur_intro(false, 2);
    w.feed(&stage, &intro);
    for raw in [
        "==> Making package: foo 1.0-1 (Sat Nov 29 12:00:00 2026)",
        ":: Synchronizing package databases...",
        "  -> Found foo.tar.gz",
        " -> librda-0.0.5-1 is up to date -- skipping",
        "installing foo...",
    ] {
        if let Some((_, line)) = plan::log_tail_line(LogTailKind::Aur, raw) {
            w.feed("aur", &line);
        }
    }
    assert_eq!(
        w.steps,
        [
            intro.clone(),
            "    ✅ already installed: librda".to_string()
        ],
        "{:#?}",
        w.details
    );
    assert_eq!(w.current, "Installing packages: 1");
}

/// Our own notes and the stages with a title stay steps; a new title clears
/// the counter of the previous stage.
#[test]
fn notes_are_steps_and_a_new_stage_clears_the_counter() {
    let _lang = i18n_pin::en();
    let mut w = Window::default();
    w.feed("install", "📦 Installing: 3 packages");
    w.feed("pkg_install", "📦 Installing: granite7");
    assert_eq!(w.current, "Installing packages: 1");
    w.feed(dp::STAGE_NOTE, "  Default apps are set");
    w.feed("done_main", "✅ Main packages installed");
    assert_eq!(w.current, "");
    assert_eq!(
        w.steps,
        [
            "📦 Installing: 3 packages",
            "Default apps are set",
            "✅ Main packages installed"
        ]
    );
    assert!(dp::line_is_step(dp::STAGE_ERROR, "❌ x"));
    assert!(dp::line_is_step(dp::STAGE_WARNING, "x"));
    assert!(!dp::line_is_step(dp::STAGE_RAW, "x"));
    assert!(!dp::line_is_step(
        "section",
        "📌 Synchronizing package databases..."
    ));
}

/// The parser fixes found on the live log: the padded hook counter, the
/// VerbosePkgLists header, the "<file> downloading..." form, and the size of
/// the transaction for the honest result line.
#[test]
fn pacman_parser_reads_the_live_forms() {
    let _lang = i18n_pin::en();
    let hook =
        plan::parse_pacman_line("( 1/13) Reloading system manager configuration...").unwrap();
    assert_eq!(hook.stage, "hook");
    assert_eq!((hook.current, hook.total), (Some(1), Some(13)));
    let head = plan::parse_pacman_line("Package (86)   New Version   Net Change").unwrap();
    assert_eq!((head.stage.as_str(), head.count), ("summary", Some(86)));
    let dl = plan::parse_pacman_line(" granite7-7.6.0-1-x86_64 downloading...").unwrap();
    assert_eq!(dl.stage, "download");
    assert_eq!(dl.filename.as_deref(), Some("granite7-7.6.0-1-x86_64"));
    assert_eq!(plan::pkg_transaction_size(PANTHEON_LOG), Some(86));
    assert_eq!(plan::pkg_transaction_size("there is nothing to do"), None);
    assert_eq!(
        plan::pkg_total_of_message(&plan::pkg_total_message(86)),
        Some(86)
    );
    assert_eq!(
        plan::pkg_counter_of_message(&plan::pkg_download_start_message()),
        None
    );
    assert_eq!(
        plan::pkg_counter_of_message("    🔧 (2/5) Finishing the installation…"),
        Some(plan::PkgCounter {
            kind: plan::PkgCounterKind::Hook,
            current: Some(2),
            total: Some(5),
        })
    );
    // The intro line has the same shape as a package line ("📦 Installing: 3
    // packages") — it is only decoded for the counted stages.
    assert!(dp::line_is_step("install", "📦 Installing: 3 packages"));
}

/// The executor's "ok" is not words for the person: a note joined to it
/// stands alone (the Deepin install ended with "✅ ok", 29.11.2026).
#[test]
fn ok_result_does_not_leak_into_the_summary() {
    assert_eq!(dp::join_result_message(dp::MSG_OK, "Log out."), "Log out.");
    assert_eq!(
        dp::join_result_message("Built.", "Log out."),
        "Built.\n\nLog out."
    );
    assert_eq!(dp::join_result_message("", "Log out."), "Log out.");
}
