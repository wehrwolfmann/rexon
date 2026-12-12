//! Live auto-translation of descriptions: assembling the translation core from
//! ready parts into ONE door for the window — [`translate_live`] (and
//! [`translate_live_batch`], the same door for several texts at once).
//!
//! The parts were ready, but there was no translation: [`crate::translator`]
//! gives the decision («translate or not»), HTML segmentation, the cache key
//! and the «prose or technical» filter; [`crate::appearance_cache::LiveCache`]
//! can read and write translations; the vendored `fxtranslate` can translate.
//! Here they are glued together, and one function faces outward: give a text
//! and a locale — get a translation. The tab does not need to know about
//! sentence blocks, cache keys, or where the model lies.
//!
//! ⚠️ What IS here besides the glue (Python did not have this):
//!   * **one engine per process** ([`LiveEngine`], `OnceLock<Mutex<…>>`). The
//!     model is 43 MB of mapped file and ~70 MB of prepared matrices; a second
//!     instance for a second open item would silently double that. At most
//!     TWO models are loaded: en→ru pinned and one swappable X→en;
//!   * **a route, not just a pair** ([`plan_route`]). Mozilla publishes only
//!     X→en and en→X models, so a Portuguese comment goes pt→en→ru; both legs
//!     run the full guarding machinery ([`translate_pivot`]);
//!   * **a block for the engine is no more than [`MAX_BLOCK_SENTENCES`]
//!     sentences**. The batch path's encoder pads the WHOLE block to its
//!     longest line, so «let us translate all hundred sentences of the page at
//!     once» is not a speed-up but waste: one long line makes all the short
//!     ones more expensive;
//!   * **a block is filled ACROSS texts** ([`translate_live_batch`]). A
//!     comments page is twenty texts of one or two phrases each, and one by
//!     one they would give twenty almost empty blocks, i.e. the engine's batch
//!     path running idle;
//!   * **guarded names from the caller** ([`translate_live_guarded`]). The
//!     engine translates a theme name («Nordic Kvantum theme» →
//!     «Скандинавская Kvantum тема»), and the core has no list of names and
//!     cannot have one — but the window knows the item name and passes it
//!     next to the description;
//!   * **name substitution is spent only when needed** — two passes in
//!     [`translate_misses`]: first the sentence goes to the engine bare, and
//!     only if a name got lost in the answer is it asked again under
//!     placeholders. A placeholder itself confuses the decoder (measured
//!     24.09: `@0@` instead of `KDE` turned «Темы» into «Теммы»), so it is
//!     cheaper not to spend it;
//!   * **we raise the case of the first letter ourselves**
//!     ([`lift_first_letter`]). Measured 20.09 on FLORES-200: 88.6 % of lines
//!     (897 of 1012) arrive starting with a lowercase letter, and this is
//!     cured neither by the multiplication core nor by our vendor patch — the
//!     patch fixes CORRUPTION of the first word, while the case stays our job;
//!   * **the cache is per SEGMENT**, not per whole text. Workshop descriptions
//!     repeat each other paragraph by paragraph («Installation:», «Copy the
//!     folder to ~/.themes», lists of environments), and the segment key makes
//!     the second showing of a page free.
//!
//! The model does NOT lie in the tree (43 MB) — its place is in the delivery,
//! the [`MODEL_DIR_REL`] directory inside the `rexon/` package; models
//! downloaded on request — in [`user_model_root`]. No model — the
//! engine is honestly unavailable, [`translate_live`] returns the original and
//! `was_translated = false`; there are no errors in the customer's face then,
//! translation is a convenience, not a condition for the tab to work.
//!
//! Checks — `rust/rexon-core/tests/translator_engine.rs`: a fake engine with a
//! call counter on a temporary database (a second run of the same text — zero
//! calls) and an `#[ignore]` check of live translation on the real model.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::appearance_cache::LiveCache;
use crate::translator::{
    detect_lang_heuristic, drop_invented_repeats, fold_name_links, invented_latin_word,
    is_prose_segment, is_soft_guarded_name, mask_names_exact, mask_only, plan_translate_text,
    probe_text, render_folded, segment_html, split_sentence_edges, translatable_flags_with_links,
    translation_cache_key_stamped, unmask_tech_names, user_lang_from_locale, MaskedNames,
    NameLinkRun, Segment, TranslatePlan,
};

// ============================================================================
// Engine: the trait
// ============================================================================

/// Translation engine — exactly what the glue needs from it.
///
/// The shape of the trait answers two facts, not taste:
///
///   1. **the language pair is part of the availability question.** Firefox
///      models are one per direction (`en→ru` is a separate file), so «the
///      engine is available» makes no sense without a pair: `en→ru` may be in
///      the delivery, `en→de` not. This is also the original's
///      `_ensure_pair`, whose observation [`plan_translate_text`] expects;
///   2. **translation is batched.** The unit of work is a BLOCK of sentences,
///      because that is what the engine was measured on (the encoder
///      processes the block at once). Give the trait one line — and the batch
///      path would become unreachable, and the difference is measurable: 217
///      sentences/s in blocks vs ~12 one by one.
///
/// Splitting text into sentences, batching, curing case and going to the cache
/// are NOT assigned to the engine: the glue does that ([`translate_live`]),
/// the same way for the live engine and for the fake one in checks.
pub trait TranslateEngine {
    /// Whether `src`→`tgt` translation is possible right now: the model is in
    /// place (loaded, or loadable — the live engine brings it up on the first
    /// block). False is not an error but «there will be no translation».
    fn available(&self, src: &str, tgt: &str) -> bool;

    /// Translate a block of sentences in one go.
    ///
    /// Contract: the length and order of the answer EQUAL the input; an empty
    /// string in place of a sentence means «could not, take the original». An
    /// answer of a different length the glue counts as a refusal for the
    /// whole block.
    fn translate_block(&self, src: &str, tgt: &str, block: &[&str]) -> Vec<String>;

    /// Identity of the `src`→`tgt` model, for the cache key: a new model must
    /// not be served the old model's cached answers. Empty — the engine
    /// cannot tell (a stand-in in checks), and the cache keys stay as they
    /// were before models could change.
    fn model_stamp(&self, _src: &str, _tgt: &str) -> String {
        String::new()
    }
}

// ============================================================================
// Route: direct or through English
// ============================================================================

/// The hub language of the Firefox models: every published pair is either
/// X→en or en→X, there is no direct X→ru at all (registry, 29.11.2026).
pub const PIVOT_LANG: &str = "en";

/// How a `src`→`tgt` translation is assembled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// One model `src`→`tgt`.
    Direct,
    /// Two legs: `src`→[`PIVOT_LANG`], then [`PIVOT_LANG`]→`tgt`.
    Pivot,
}

/// The route for `src`→`tgt`, given which single models exist.
///
/// A direct model wins when there is one; otherwise the two legs through
/// English, if both exist. A pair that already has English on one side has
/// no pivot (that would be English→English). `None` — no route, the text
/// stays the original.
///
/// ONE truth for «can this pair be translated»: the glue
/// ([`translate_live_batch_guarded`]) asks it with the engine,
/// [`translation_may_follow`] — with the files on disk.
pub fn plan_route(
    src: &str,
    tgt: &str,
    has_pair: &mut dyn FnMut(&str, &str) -> bool,
) -> Option<Route> {
    if src == tgt {
        return None;
    }
    if has_pair(src, tgt) {
        return Some(Route::Direct);
    }
    if src == PIVOT_LANG || tgt == PIVOT_LANG {
        return None;
    }
    (has_pair(src, PIVOT_LANG) && has_pair(PIVOT_LANG, tgt)).then_some(Route::Pivot)
}

/// [`plan_route`] on a LIVE machine by the model files only (nothing is
/// loaded): the window asks it before deciding to show «Translating…».
pub fn route_possible_live(src: &str, tgt: &str) -> bool {
    plan_route(src, tgt, &mut |s, t| pick_model_live(s, t).is_some()).is_some()
}

/// How many sentences to give the engine at a time.
///
/// ⚠️ Not «the more the better». The batch encoder pads the block to its
/// longest line, i.e. one long sentence is paid for by all the short ones.
/// The 20.09 measurement ran block 8 (1012 FLORES-200 sentences in 4.67 s on
/// four threads); the working limit is 8–16, beyond that only padding grows.
/// We take the upper bound: look descriptions are short and of similar length.
pub const MAX_BLOCK_SENTENCES: usize = 16;

/// How many data threads to give the engine's batch path.
///
/// Not `0` (= all the machine's cores) on purpose: translation runs while the
/// person is looking at the tab, and there is no reason to take the whole CPU
/// for it — a page of twenty descriptions is translated in about a second even
/// on one. Four is the number the throughput was measured with.
const ENGINE_THREADS: usize = 4;

// ============================================================================
// Where the model lies
// ============================================================================

/// Environment variable with the model directory — the path for DEVELOPMENT
/// (the model is not put into the tree, and everyone has their own bench copy).
pub const MODEL_DIR_ENV: &str = "REXON_TRANSLATE_MODEL_DIR";

/// Directory of translation models inside the `rexon/` data package; inside it
/// — a directory per direction (`translate/enru`).
///
/// The owner decided to put the model IN THE PACKAGE, so it is looked up in the
/// same place and in the same order as the wallpaper tab's vendor QML and
/// `themes.json` — [`crate::installer::package_data_dir_candidates`]
/// (developer tree → distribution package → system install → home install).
/// No search order of its own is set up here: a second truth about where the
/// product lies has already once cost us QML plugins that were not found.
pub const MODEL_DIR_REL: &str = "translate";

/// Files of one direction's model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelFiles {
    /// Weights (`model.enru.intgemm.alphas.bin`).
    pub model: String,
    /// Source vocabulary (`vocab.enru.spm`).
    pub src_vocab: String,
    /// Target vocabulary: for pairs with a shared vocabulary — the same file.
    pub trg_vocab: String,
}

/// Direction name in Firefox file names: `en` + `ru` = `enru`.
pub fn model_pair(src: &str, tgt: &str) -> String {
    format!("{}{}", src.to_lowercase(), tgt.to_lowercase())
}

/// Where models downloaded on request live, relative to the user data
/// directory (`$XDG_DATA_HOME`, by default `~/.local/share`): inside — a
/// directory per direction (`rexon/translate/pten`), the same flat Firefox
/// layout as in the package ([`model_files_in`]).
///
/// ⚠️ This path is a contract with the downloader
/// (`crate::translator_models`): it writes exactly here, the engine looks
/// exactly here.
pub const USER_MODEL_DIR_REL: &str = "rexon/translate";

/// The root of the downloaded models: `$XDG_DATA_HOME/rexon/translate` or
/// `~/.local/share/rexon/translate`.
pub fn user_model_root(xdg_data_home: Option<&str>, home: &str) -> String {
    format!(
        "{}/{USER_MODEL_DIR_REL}",
        crate::utils::data_home(xdg_data_home, home)
    )
}

/// Directories where a direction's model may lie, in decreasing preference.
///
/// `env_dir` — the [`MODEL_DIR_ENV`] value (a directory with the model files
/// FLAT, as the bench provides it); `xdg_data_home` — `$XDG_DATA_HOME`;
/// `repo_root` — the developer tree root ([`crate::cli::repo_root`]), `home`
/// — the home directory.
///
/// The user directory of downloaded models ([`user_model_root`]) comes
/// LAST: a model that ships in the package (`enru`) is the one the package
/// was tested with, and a download only fills the pairs the package does not
/// have.
pub fn model_dir_candidates(
    env_dir: Option<&str>,
    xdg_data_home: Option<&str>,
    repo_root: &str,
    home: &str,
    src: &str,
    tgt: &str,
) -> Vec<String> {
    let mut dirs: Vec<String> = Vec::new();
    if let Some(dir) = env_dir {
        let dir = dir.trim().trim_end_matches('/');
        if !dir.is_empty() {
            dirs.push(dir.to_string());
        }
    }
    let pair = model_pair(src, tgt);
    for pkg in crate::installer::package_data_dir_candidates(repo_root, home) {
        dirs.push(format!("{pkg}/{MODEL_DIR_REL}/{pair}"));
    }
    // Without a home and without XDG_DATA_HOME there is no user directory
    // (otherwise it would be `/.local/share/…` from the root).
    if !home.trim().is_empty() || xdg_data_home.is_some_and(|d| !d.trim().is_empty()) {
        dirs.push(format!("{}/{pair}", user_model_root(xdg_data_home, home)));
    }
    let mut seen: Vec<String> = Vec::with_capacity(dirs.len());
    dirs.retain(|d| {
        let fresh = !seen.contains(d);
        if fresh {
            seen.push(d.clone());
        }
        fresh
    });
    dirs
}

/// Model files in ONE directory, or `None` if they are not there.
///
/// The layout is flat — the same as a downloaded Firefox model:
/// `model.<pair>.intgemm.alphas.bin` and `vocab.<pair>.spm`. Pairs with
/// separate vocabularies (CJK) have `srcvocab.…`/`trgvocab.…` instead of the
/// shared `vocab.…`; supported, although the delivery so far has only `en→ru`
/// with a shared vocabulary.
///
/// ⛔ The shortlist (`lex.*.bin`) is deliberately not looked for: measured
/// 20.09 — minus 0.4 chrF++ and plus 2.8 MB of delivery for a speed-up that
/// is not visible on dozens of short descriptions.
///
/// The file system probe comes as a callback: the core does not touch the
/// disk itself.
pub fn model_files_in(
    dir: &str,
    src: &str,
    tgt: &str,
    is_file: &dyn Fn(&str) -> bool,
) -> Option<ModelFiles> {
    let dir = dir.trim_end_matches('/');
    let pair = model_pair(src, tgt);
    let model = format!("{dir}/model.{pair}.intgemm.alphas.bin");
    if !is_file(&model) {
        return None;
    }
    let shared = format!("{dir}/vocab.{pair}.spm");
    if is_file(&shared) {
        return Some(ModelFiles {
            model,
            src_vocab: shared.clone(),
            trg_vocab: shared,
        });
    }
    let src_vocab = format!("{dir}/srcvocab.{pair}.spm");
    let trg_vocab = format!("{dir}/trgvocab.{pair}.spm");
    if is_file(&src_vocab) && is_file(&trg_vocab) {
        return Some(ModelFiles {
            model,
            src_vocab,
            trg_vocab,
        });
    }
    None
}

/// The first found model of a direction from [`model_dir_candidates`].
pub fn pick_model(
    env_dir: Option<&str>,
    xdg_data_home: Option<&str>,
    repo_root: &str,
    home: &str,
    src: &str,
    tgt: &str,
    is_file: &dyn Fn(&str) -> bool,
) -> Option<ModelFiles> {
    model_dir_candidates(env_dir, xdg_data_home, repo_root, home, src, tgt)
        .into_iter()
        .find_map(|dir| model_files_in(&dir, src, tgt, is_file))
}

/// A direction's model on a LIVE machine: the environment + tree/delivery +
/// the downloaded models.
pub fn pick_model_live(src: &str, tgt: &str) -> Option<ModelFiles> {
    let env_dir = std::env::var(MODEL_DIR_ENV).unwrap_or_default();
    let xdg_data_home = std::env::var("XDG_DATA_HOME").ok();
    let home = std::env::var("HOME").unwrap_or_default();
    pick_model(
        Some(env_dir.as_str()),
        xdg_data_home.as_deref(),
        &crate::cli::repo_root(),
        &home,
        src,
        tgt,
        &|path: &str| std::path::Path::new(path).is_file(),
    )
}

// ============================================================================
// Engine: the live implementation on top of fxtranslate
// ============================================================================

/// Work for the model thread: a block of sentences and where to put the answer.
struct Job {
    block: Vec<String>,
    reply: std::sync::mpsc::Sender<Vec<String>>,
}

/// The thread the loaded model lives on.
struct Worker {
    jobs: std::sync::mpsc::Sender<Job>,
}

/// One loaded direction: its pair, the weights file it was loaded from and
/// the thread it lives on.
struct Slot {
    pair: String,
    worker: Worker,
}

/// The loaded models of the process — at most TWO at a time.
///
/// ⭐ The scheme is «one pinned + one swappable» rather than an LRU, because
/// the traffic has a fixed shape: the target language is one per session
/// (the customer's locale), so every translation ends in the same en→ru, and
/// only the FIRST leg changes from comment to comment (pt→en, fr→en, …):
///   * `pinned` — the first loaded direction FROM English (en→ru): it is in
///     every route, a direct one and a pivot one, and is never unloaded;
///   * `swap` — any other direction (X→en); a new one REPLACES the old one.
///     Loading a base-memory X→en model is ~45 ms (mapped file), cheaper than
///     keeping a third model resident.
/// The memory ceiling is therefore en→ru (~43 MB mapped + ~70 MB matrices)
/// plus ONE X→en (~32 MB mapped, smaller matrices); an LRU on two slots
/// could evict en→ru for two X→en in a row and reload it on the very next
/// leg.
///
/// `broken` — weights files that are in place but did not load (truncated,
/// a foreign version): they are not retried on every segment. A MISSING
/// model is not remembered on purpose: a downloaded one may appear while the
/// window is open, and looking for files is a few `stat` calls.
#[derive(Default)]
struct Loaded {
    pinned: Option<Slot>,
    swap: Option<Slot>,
    broken: Vec<String>,
}

impl Loaded {
    fn find(&self, pair: &str) -> Option<&Worker> {
        [self.pinned.as_ref(), self.swap.as_ref()]
            .into_iter()
            .flatten()
            .find(|slot| slot.pair == pair)
            .map(|slot| &slot.worker)
    }
}

/// The engine is ONE per process: at most two loaded models ([`Loaded`]),
/// each on its own thread.
///
/// ⚠️ Why a model lives on a SEPARATE thread and the lock holds only its
/// mailbox. The crate's `Engine` is `Sync` (the crate even checks this
/// statically), but NOT `Send`: inside the prepared matrix lies a raw pointer
/// to memory handed out by a C++ shim. So `Mutex<Engine>` in a static
/// variable is impossible in principle — not because of our caution but by
/// types, and «forcing» it with `unsafe impl Send` would mean vouching for
/// someone else's library without proof. The model is loaded where it lives
/// and never moves; only strings travel outward. Dropping the mailbox ends
/// the thread, and the model is released with it.
///
/// The lock is still needed, and not for memory's sake: it prevents two tabs
/// from bringing a model up twice and also prevents the heavy batch pass from
/// sharing the CPU with itself. It is held for the whole job, so a swap
/// never happens under a running translation.
static ENGINE: OnceLock<Mutex<Loaded>> = OnceLock::new();

fn engine_slot() -> &'static Mutex<Loaded> {
    ENGINE.get_or_init(|| Mutex::new(Loaded::default()))
}

/// Bring up the thread with a direction's model. `None` — it did not read.
fn spawn_worker(files: ModelFiles) -> Option<Worker> {
    let (jobs, inbox) = std::sync::mpsc::channel::<Job>();
    let (ready, loaded) = std::sync::mpsc::channel::<bool>();
    std::thread::Builder::new()
        .name("rexon-translate".to_string())
        .spawn(move || {
            let engine = match fxtranslate::engine::Engine::load_mmapped(
                &files.model,
                &files.src_vocab,
                &files.trg_vocab,
            ) {
                Ok(engine) => engine.with_threads(ENGINE_THREADS),
                // The model is in place but did not read (a truncated file, a
                // foreign version) — the engine is unavailable, the tab works without
                // translation.
                Err(_) => {
                    let _ = ready.send(false);
                    return;
                }
            };
            if ready.send(true).is_err() {
                return;
            }
            drop(ready);
            // The mailbox closed (the slot was swapped or the process ends) —
            // the thread leaves by itself and the model goes with it.
            while let Ok(job) = inbox.recv() {
                let block: Vec<&str> = job.block.iter().map(String::as_str).collect();
                let _ = job.reply.send(engine.translate_batch(&block));
            }
        })
        .ok()?;
    match loaded.recv() {
        Ok(true) => Some(Worker { jobs }),
        _ => None,
    }
}

/// Give the job `f` the mailbox of the `src`→`tgt` direction's model, or `None`.
///
/// Brings the model up if needed, into the slot [`Loaded`] assigns: a
/// direction from English goes to `pinned` while it is free, everything
/// else to `swap`, replacing what was there. ⚠️ The old swap model is
/// released BEFORE the new one is loaded — three models must not meet in
/// memory even for a moment.
fn with_worker<R>(src: &str, tgt: &str, f: impl FnOnce(&Worker) -> R) -> Option<R> {
    let pair = model_pair(src, tgt);
    let mut loaded = engine_slot().lock().ok()?;
    if loaded.find(&pair).is_none() {
        // No files — nothing changes: the loaded models stay where they are.
        let files = pick_model_live(src, tgt)?;
        if loaded.broken.contains(&files.model) {
            return None;
        }
        let model = files.model.clone();
        let pinned = src == PIVOT_LANG && loaded.pinned.is_none();
        if !pinned {
            loaded.swap = None;
        }
        let Some(worker) = spawn_worker(files) else {
            crate::log_warn!(
                "translate",
                "translation model {pair} is in place but did not load: {model}"
            );
            loaded.broken.push(model);
            return None;
        };
        let slot = Some(Slot {
            pair: pair.clone(),
            worker,
        });
        if pinned {
            loaded.pinned = slot;
        } else {
            crate::log_info!(
                "translate",
                "translation model {pair} loaded into the swap slot"
            );
            loaded.swap = slot;
        }
    }
    loaded.find(&pair).map(f)
}

/// Identity of a model file for the cache key: its size and the SHA-1 of its
/// first 256 KiB (the header with the model config and the first tensors).
/// Reading the whole 30–45 MB on every start for a cache key would be waste,
/// and the mtime changes with every package reinstall of the SAME model.
/// Remembered per (path, size, mtime) for the life of the process.
fn file_stamp(path: &str) -> String {
    use std::io::Read;
    static STAMPS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let Ok(meta) = std::fs::metadata(path) else {
        return String::new();
    };
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let memo_key = format!("{path}:{}:{mtime}", meta.len());
    let memo = STAMPS.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = memo.lock().ok().and_then(|m| m.get(&memo_key).cloned()) {
        return hit;
    }
    let mut head = Vec::with_capacity(256 * 1024);
    let read = std::fs::File::open(path)
        .and_then(|f| f.take(256 * 1024).read_to_end(&mut head))
        .is_ok();
    if !read {
        return String::new();
    }
    let stamp = format!(
        "{}-{}",
        meta.len(),
        &crate::translator::sha1_hex(&head)[..12]
    );
    if let Ok(mut m) = memo.lock() {
        m.insert(memo_key, stamp.clone());
    }
    stamp
}

/// The live engine: the vendored `fxtranslate` on the models from the
/// delivery and the user directory.
///
/// The instance holds nothing — all the weight is in [`ENGINE`]; creating it
/// for every job of the tab is fine.
#[derive(Debug, Clone, Copy, Default)]
pub struct LiveEngine;

impl LiveEngine {
    pub fn new() -> Self {
        LiveEngine
    }
}

impl TranslateEngine for LiveEngine {
    /// The model is loaded, or its files are in place and did not fail to
    /// load before. ⚠️ Nothing is LOADED here: with two languages on one
    /// comments page the availability questions of the parse would swap the
    /// X→en slot back and forth for nothing (measured 29.11: four loads
    /// instead of two for a pt+fr page, and loads even when every answer
    /// came from the cache). The model is brought up by the first block.
    fn available(&self, src: &str, tgt: &str) -> bool {
        let pair = model_pair(src, tgt);
        let Ok(loaded) = engine_slot().lock() else {
            return false;
        };
        if loaded.find(&pair).is_some() {
            return true;
        }
        pick_model_live(src, tgt).is_some_and(|files| !loaded.broken.contains(&files.model))
    }

    fn translate_block(&self, src: &str, tgt: &str, block: &[&str]) -> Vec<String> {
        let asked: Vec<String> = block.iter().map(|s| s.to_string()).collect();
        let done = with_worker(src, tgt, |worker| {
            let (reply, answer) = std::sync::mpsc::channel::<Vec<String>>();
            worker
                .jobs
                .send(Job {
                    block: asked,
                    reply,
                })
                .ok()?;
            answer.recv().ok()
        });
        // The thread died or the mailbox is closed — refusal for the whole block (the trait contract).
        done.flatten()
            .unwrap_or_else(|| vec![String::new(); block.len()])
    }

    fn model_stamp(&self, src: &str, tgt: &str) -> String {
        pick_model_live(src, tgt)
            .map(|files| file_stamp(&files.model))
            .unwrap_or_default()
    }
}

// ============================================================================
// Curing the case of the first letter
// ============================================================================

/// Raise the first letter of the translation if it is capital in the source.
///
/// An engine defect reproduced on 88.6 % of FLORES-200 lines: the translation
/// arrives starting with a lowercase letter («поддерживаемые настольные
/// компьютеры: …»). Cured by the SOURCE, not unconditionally: an HTML text
/// node may be a continuation of a phrase after `<b>…</b>` and legitimately
/// start with a lowercase letter.
pub fn lift_first_letter(source: &str, translated: &str) -> String {
    let src_upper = source
        .chars()
        .find(|c| c.is_alphabetic())
        .map(|c| c.is_uppercase())
        .unwrap_or(false);
    if !src_upper {
        return translated.to_string();
    }
    let Some((idx, ch)) = translated.char_indices().find(|(_, c)| c.is_alphabetic()) else {
        return translated.to_string();
    };
    if ch.is_uppercase() {
        return translated.to_string();
    }
    let mut out = String::with_capacity(translated.len() + 1);
    out.push_str(&translated[..idx]);
    out.extend(ch.to_uppercase());
    out.push_str(&translated[idx + ch.len_utf8()..]);
    out
}

// ============================================================================
// Glue: translating one description
// ============================================================================

/// Result of [`translate_live`]: the text (translated or original) and a flag
/// that the translation really happened (port of the original's `was_translated`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveTranslation {
    pub text: String,
    pub was_translated: bool,
}

impl LiveTranslation {
    fn untouched(text: &str) -> Self {
        LiveTranslation {
            text: text.to_string(),
            was_translated: false,
        }
    }
}

/// Translate a description: from the user's locale to a ready string.
///
/// The order is exactly what Python had, plus our two insertions (the prose
/// filter and the segment cache):
///   1. target language — [`user_lang_from_locale`] from the locale string;
///   2. source language — [`detect_lang_heuristic`] over [`probe_text`]
///      (visible text without markup);
///   3. DECISION — [`plan_translate_text`]: empty, already in the target
///      language or no engine → the original without any work;
///   4. splitting into segments with [`segment_html`] and selecting prose
///      ([`translatable_flags`]) — technical text does not reach the engine;
///   5. cache per segment ([`translation_cache_key_stamped`]) — READ before the engine;
///   6. the engine on what was not found in the cache: sentences, blocks of
///      [`MAX_BLOCK_SENTENCES`], curing case;
///   7. WRITE to the cache and assembling the string [`render_segments_filtered`].
///
/// `locale` — the user's locale string (`ru_RU.UTF-8`, `en_US`, empty);
/// getting it is the caller's business, as in the original.
///
/// This is one text of [`translate_live_batch`], and there is deliberately no
/// second translation path in the tree (rule #12): the panel description and
/// the comments page go to the engine by one road.
pub fn translate_live(
    text: &str,
    locale: &str,
    engine: &dyn TranslateEngine,
    cache: &mut LiveCache,
) -> LiveTranslation {
    translate_live_guarded(text, locale, engine, cache, &[])
}

/// The same as [`translate_live`], but the caller adds ITS OWN guarded names:
/// the name of the open item, the author's name — everything that cannot be
/// in the core's list.
///
/// ⭐ WHY. The core protects technology names by its own list, but there was
/// nothing to protect a THEME NAME with — there is no list of names and there
/// cannot be one. The live engine answered «Скандинавская Kvantum тема» to
/// «Nordic Kvantum theme» and «Сладкая Kvantum тема» to «Sweet Kvantum
/// theme». The window KNOWS the item name (it arrives next to the
/// description), so the core takes names from it and hides them with the
/// same placeholder trick — see [`crate::translator::mask_names`].
///
/// The list contract: the core drops empty and very short (1-2 characters)
/// names itself, so the caller has nothing to check — the name and the
/// author's name can be given as is. Case: a multi-word name is recognized in
/// any case, a ONE-word name — only Capitalized or in caps (otherwise the item
/// «Dark» would eat the word `dark` in prose).
pub fn translate_live_guarded(
    text: &str,
    locale: &str,
    engine: &dyn TranslateEngine,
    cache: &mut LiveCache,
    guarded: &[&str],
) -> LiveTranslation {
    translate_live_batch_guarded(&[text], locale, engine, cache, guarded)
        .pop()
        .unwrap_or_else(|| LiveTranslation::untouched(text))
}

/// Translate SEVERAL texts in one trip to the engine. The answer is one text
/// per text, in the same order.
///
/// The order of work is the same as [`translate_live`], but batching is
/// end-to-end: the decision and parsing are computed per text (otherwise a
/// Russian comment among English ones would go to the engine), while sentence
/// blocks are filled ACROSS TEXTS — one go for the whole page.
///
/// ⭐ This is why the function appeared: workshop comments are short (one or
/// two phrases) and there are twenty of them per page. Twenty calls to
/// `translate_live` would give twenty blocks of one or two sentences, i.e. the
/// engine's batch path running idle (217 sentences/s in blocks vs ~12 one by
/// one, measured 20.09). Here the same twenty comments go as two or three full
/// blocks.
///
/// A text that [`plan_translate_text`] said «do not translate» to (empty,
/// already in the customer's language, no engine) is returned unchanged and
/// with `was_translated = false` — that is how the tab knows it need not draw
/// the «show original» link.
pub fn translate_live_batch(
    texts: &[&str],
    locale: &str,
    engine: &dyn TranslateEngine,
    cache: &mut LiveCache,
) -> Vec<LiveTranslation> {
    translate_live_batch_guarded(texts, locale, engine, cache, &[])
}

/// The same as [`translate_live_batch`], with the caller's guarded names
/// ([`translate_live_guarded`]). The list is ONE for the whole batch: a
/// comments page is comments on ONE item, and they share its name.
pub fn translate_live_batch_guarded(
    texts: &[&str],
    locale: &str,
    engine: &dyn TranslateEngine,
    cache: &mut LiveCache,
    guarded: &[&str],
) -> Vec<LiveTranslation> {
    let target = user_lang_from_locale(locale);

    // Pair availability is asked ONCE per pair: for the live engine it is
    // looking for the model on disk and loading it, and there are twenty
    // texts here.
    let mut availability: HashMap<String, bool> = HashMap::new();

    // Parsing and decision — per text.
    let mut prepared: Vec<Option<Prepared>> = Vec::with_capacity(texts.len());
    // Language pairs in order of appearance: usually there is one (`en`→`ru`),
    // but a comments page may well turn out multilingual.
    let mut pairs: Vec<(String, String)> = Vec::new();
    // The route of each pair, in the same order ([`plan_route`]).
    let mut routes: Vec<Route> = Vec::new();
    // Unique texts to translate under each pair: descriptions and comments
    // repeat each other, and there is no reason to pay twice for one line.
    let mut wanted: Vec<Vec<String>> = Vec::new();
    // Names from the name links of the whole batch ([`fold_name_links`]).
    let mut link_names: Vec<String> = Vec::new();
    // Name-like Latin chains the core guessed from the prose itself
    // ([`crate::translator_glossary::latin_names_in`]) — guarded as whole chains.
    let mut auto_names: Vec<String> = Vec::new();

    // Punctuation entities split a sentence into nodes; they are decoded first
    // ([`crate::translator_glossary::decode_punctuation_entities`]). A text
    // that is not translated in the end comes back as given.
    let decoded: Vec<String> = texts
        .iter()
        .map(|t| crate::translator_glossary::decode_punctuation_entities(t))
        .collect();
    for text in decoded.iter().map(String::as_str) {
        let probe = probe_text(text);
        let detected = source_language(&probe);
        // The source candidate — the same the decision will choose: detected or `en`.
        let candidate = detected
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("en");
        // The original's `src_pair_ensurable` = «the path for THIS candidate
        // can be assembled»; `engine_available` = «there is at least some
        // path» (the decision falls back to `en`, and if there is no model for
        // it either — there is nothing to translate with).
        // «Ready» means a ROUTE exists: a direct model, or both legs through
        // English ([`plan_route`]) — a Portuguese comment with `pten` and
        // `enru` on disk is translatable although there is no `ptru`.
        let pair_ready = route_available(engine, &mut availability, candidate, &target).is_some();
        let any_ready = pair_ready || pair_available(engine, &mut availability, "en", &target);

        // ⛔ No fallback to the English model for another language: a
        // Portuguese text through `en→ru` comes back as a mix of both
        // (OCS 2132097). Without a model for the detected language the text
        // stays the original, whole.
        if detected
            .as_deref()
            .is_some_and(|d| d != "en" && d != target)
            && !pair_ready
        {
            prepared.push(None);
            continue;
        }
        let plan = plan_translate_text(text, &target, detected.as_deref(), any_ready, pair_ready);
        let TranslatePlan::Translate { src, tgt, .. } = plan else {
            prepared.push(None);
            continue;
        };

        // ⚠️ The path is one for HTML and plain text, and this is not a
        // simplification: Python chose the plain path when `looks_like_html`
        // was false, i.e. the text has NEITHER tags NOR entities — and on such
        // text `segment_html` gives exactly one translatable node. Same
        // behaviour, one branch fewer.
        // A name link (`my <a href=…/p/1253385/>Sweet</a> theme`) is glued with
        // neighbouring nodes into one phrase: the engine sees the whole
        // sentence, not «Sweet» and «theme» separately ([`fold_name_links`]).
        let (segments, runs) = fold_name_links(segment_html(text));
        for run in runs.iter().flatten() {
            for name in run.names() {
                if !link_names.iter().any(|n| n == name) {
                    link_names.push(name.to_string());
                }
            }
        }
        // Prose is decided BY SENTENCE with the same boundaries the text later
        // goes to the engine with: the node «hddtemp shows only the first
        // digit. here is a screenshot http://…» is neither given whole nor
        // rejected whole.
        let mut flags = translatable_flags_with_links(&segments, &sentence_texts);
        // Package and program names of a requirements list are not prose
        // ([`crate::translator_glossary::requirement_names`]).
        let requirement = crate::translator_glossary::requirement_names(&segments);
        let credits = crate::translator_glossary::credit_names(&segments);
        // Font lists and variant labels are names too (29.11.2026).
        let fonts = crate::translator_glossary::font_list_names(&segments);
        let variants = crate::translator_glossary::variant_names(&segments);
        // Console output pasted into a comment stays as written.
        let console = crate::translator_glossary::console_lines(&segments);
        for (i, flag) in flags.iter_mut().enumerate() {
            let Segment::Text { stripped, .. } = &segments[i] else {
                continue;
            };
            if requirement[i]
                || credits[i]
                || fonts[i]
                || variants[i]
                || console[i]
                || crate::translator_glossary::is_item_title(stripped)
            {
                *flag = false;
            } else if crate::translator_glossary::is_lone_connective(stripped) {
                // «<i>a.sh</i> or <i>b.sh</i>»: too short for prose, but it
                // has a ready translation ([`glossary_segment`]).
                *flag = true;
            }
        }

        let pair = match pairs.iter().position(|(s, t)| *s == src && *t == tgt) {
            Some(at) => at,
            None => {
                // The plan may have fallen back to `en`: the route is asked
                // for the pair the plan chose (memoized, no second load).
                let route =
                    route_available(engine, &mut availability, &src, &tgt).unwrap_or(Route::Direct);
                routes.push(route);
                pairs.push((src, tgt));
                wanted.push(Vec::new());
                pairs.len() - 1
            }
        };
        for (seg, allow) in segments.iter().zip(flags.iter()) {
            if let (Segment::Text { stripped, .. }, true) = (seg, *allow) {
                let nick = crate::translator_glossary::trailing_nickname(stripped);
                for name in crate::translator_glossary::latin_names_in(stripped)
                    .into_iter()
                    .chain(nick)
                {
                    if !auto_names.contains(&name) {
                        auto_names.push(name);
                    }
                }
                if !wanted[pair].contains(stripped) {
                    wanted[pair].push(stripped.clone());
                }
            }
        }
        prepared.push(Some(Prepared {
            segments,
            flags,
            runs,
            pair,
        }));
    }

    // Names from links are guarded on a par with the item name: «Sweet» in
    // «…to fit my Sweet theme» is the name of a neighbouring theme, not «сладкий».
    let guarded_all: Vec<&str> = guarded
        .iter()
        .copied()
        .chain(link_names.iter().map(String::as_str))
        .collect();
    let guarded = guarded_all.as_slice();
    let exact: Vec<&str> = auto_names.iter().map(String::as_str).collect();

    // The cache comes BEFORE the engine; the engine on the rest, and the cache WRITE right after it.
    let mut ready: Vec<HashMap<String, String>> = vec![HashMap::new(); pairs.len()];
    for (pair, (src, tgt)) in pairs.iter().enumerate() {
        let route = routes[pair];
        // The key is the FINAL pair plus the identity of every model on the
        // route: a new `pten` or `enru` starts from an empty cache.
        let stamp = route_stamp(engine, route, src, tgt);
        let key = |w: &str| translation_cache_key_stamped(src, tgt, &stamp, w);
        let mut misses: Vec<&str> = Vec::new();
        for w in &wanted[pair] {
            match cache.get_translation(&key(w)) {
                Some(hit) => {
                    ready[pair].insert(w.clone(), hit);
                }
                None => misses.push(w.as_str()),
            }
        }
        if misses.is_empty() {
            continue;
        }
        // ⚠️ The cache key does NOT contain the guarded names — on purpose. The
        // key is computed from the segment text, and a name is substituted only
        // where it occurs in that text; add the name to the key — and a line
        // shared by all items («Installation:», «Copy the folder to ~/.themes»)
        // would be cached anew for every item, i.e. the segment cache would
        // lose its point.
        for (w, translated) in misses.iter().zip(match route {
            Route::Direct => translate_misses(&misses, src, tgt, engine, guarded, &exact),
            Route::Pivot => translate_pivot(&misses, src, tgt, engine, guarded, &exact),
        }) {
            let Some(translated) = translated else {
                continue;
            };
            cache.put_translation(&key(w), &translated);
            ready[pair].insert((*w).to_string(), translated);
        }
    }

    let mut out: Vec<LiveTranslation> = Vec::with_capacity(texts.len());
    for ((text, prep), decoded) in texts.iter().zip(prepared.iter()).zip(decoded.iter()) {
        let Some(prep) = prep else {
            out.push(LiveTranslation::untouched(text));
            continue;
        };
        let done = &ready[prep.pair];
        let rendered = render_folded(&prep.segments, &prep.flags, &prep.runs, |s| {
            done.get(s).cloned().unwrap_or_default()
        });
        let was_translated = rendered.trim() != decoded.trim();
        out.push(LiveTranslation {
            // Nothing translated → the text exactly as given, entities included.
            text: if was_translated {
                rendered
            } else {
                text.to_string()
            },
            was_translated,
        });
    }
    out
}

/// Whether a translation may follow for this text — the same decision as
/// [`plan_translate_text`], but WITHOUT the engine (the pair is assumed
/// available).
///
/// The window needs it to decide whether to show the «Translating the
/// description…» mark: Russian text for a Russian customer, an empty
/// description — «no» right away, and the mark does not flash even for a
/// moment. The model is not loaded here (for the live engine the availability
/// question means finding and loading 43 MB).
pub fn translation_may_follow(text: &str, locale: &str) -> bool {
    let target = user_lang_from_locale(locale);
    let detected = source_language(&probe_text(text));
    // Another source language: a translation follows only if a ROUTE for
    // it exists — a direct model or both legs through English, in the
    // delivery or downloaded (looking for the files does not load a model).
    if let Some(d) = detected
        .as_deref()
        .filter(|d| *d != "en" && *d != target.as_str())
    {
        if !route_possible_live(d, &target) {
            return false;
        }
    }
    matches!(
        plan_translate_text(text, &target, detected.as_deref(), true, true),
        TranslatePlan::Translate { .. }
    )
}

/// The language of a text that stays untranslated ONLY because its X→en model
/// is missing: detected, neither English nor the target, no route on disk,
/// while the second leg (en→target) is in place — so downloading the first
/// leg makes the text translatable. `None` for everything else (the text is
/// already translatable, in the customer's language, or even a downloaded
/// model would not help). For an English reader the X→en model is the
/// whole route. Nothing is loaded; the window asks it after a
/// translation came back untouched, to decide on the download offer.
pub fn missing_model_language(text: &str, locale: &str) -> Option<String> {
    let target = user_lang_from_locale(locale);
    let detected = source_language(&probe_text(text))?;
    if detected == PIVOT_LANG || detected == target || route_possible_live(&detected, &target) {
        return None;
    }
    // The download is always X→en: for an English reader it IS the route,
    // for anyone else the second leg en→target must already be here.
    if target != PIVOT_LANG && !route_possible_live(PIVOT_LANG, &target) {
        return None;
    }
    // The text itself must be something the decision would translate (not
    // empty, not technical): otherwise the offer would promise a translation
    // that never comes.
    matches!(
        plan_translate_text(text, &target, Some(&detected), true, true),
        TranslatePlan::Translate { .. }
    )
    .then_some(detected)
}

/// Unload the `src`→`tgt` model if it is loaded and forget that its files
/// once failed to load: called before a downloaded model is removed or
/// replaced, so the next translation reads the files on disk anew. The files
/// themselves are not touched. Waits for a running job (the engine lock).
pub fn release_model(src: &str, tgt: &str) {
    let pair = model_pair(src, tgt);
    let Ok(mut loaded) = engine_slot().lock() else {
        return;
    };
    let mut released = false;
    if loaded.swap.as_ref().is_some_and(|s| s.pair == pair) {
        loaded.swap = None;
        released = true;
    }
    if loaded.pinned.as_ref().is_some_and(|s| s.pair == pair) {
        loaded.pinned = None;
        released = true;
    }
    let tag = format!("model.{pair}.");
    loaded.broken.retain(|path| !path.contains(&tag));
    if released {
        crate::log_info!("translate", "translation model {pair} unloaded");
    }
}

/// The source language of a text: the core's script heuristic, and for Latin
/// script — the function-word judgement of the glossary
/// ([`crate::translator_glossary::latin_language`]).
fn source_language(probe: &str) -> Option<String> {
    if let Some(lang) = crate::translator_glossary::script_language(probe) {
        return Some(lang.to_string());
    }
    let by_script = detect_lang_heuristic(probe)?;
    if by_script != "en" {
        return Some(by_script);
    }
    Some(
        crate::translator_glossary::latin_language(probe)
            .unwrap_or("en")
            .to_string(),
    )
}

/// A text the decision said «translate» to: its segments, the «call the
/// engine or not» flags and the number of the language pair in the batch's
/// shared list.
///
/// The flags are stored rather than recomputed during assembly: computing
/// them twice means risking that selection and assembly diverge, and a
/// translated node would go to the output as the original.
struct Prepared {
    segments: Vec<Segment>,
    flags: Vec<bool>,
    /// Gluings through name links — in the place of their node ([`fold_name_links`]).
    runs: Vec<Option<NameLinkRun>>,
    pair: usize,
}

/// Sentence boundaries of one text — by the splitter the translation crate
/// itself uses. ONE truth about boundaries for the whole module: both prose
/// selection and filling engine blocks go by it.
fn sentence_texts(text: &str) -> Vec<String> {
    description_sentences(text)
        .iter()
        .map(|s| s.of(text).to_string())
        .collect()
}

/// Abbreviations a sentence does not end at: the crate's splitter breaks
/// after any `.` before a space, and «revolving profiles of Joker, Bane,
/// Mr. Freeze, Penguin…» went to the engine as two sentences («…Мистера.
/// Заморозка, пингвин…»), «(CPU, GPU, RAM, etc.) comes from…» — as «т. Д.)
/// Поступает…» (OCS 2366693, 28.11).
const NO_BREAK_ABBREVIATIONS: &[&str] = &[
    "Mr.", "Mrs.", "Ms.", "Dr.", "St.", "Jr.", "Sr.", "vs.", "etc.", "e.g.", "i.e.", "approx.",
    "incl.", "No.", "ca.", "cf.", "Fig.", "v.",
];

/// Sentence boundaries of a description: the crate's splitter
/// ([`fxtranslate::segment::BasicSegmenter`], ONE truth for the module),
/// with the sentences glued back where the «end» was an abbreviation
/// ([`NO_BREAK_ABBREVIATIONS`]). An `etc.)` followed by a lower-case word
/// and an `etc.` at the end of a phrase stay as the author wrote them.
fn description_sentences(text: &str) -> Vec<fxtranslate::segment::Span> {
    use fxtranslate::segment::{BasicSegmenter, Segmenter, Span};
    let raw = BasicSegmenter.sentences(text);
    let mut out: Vec<Span> = Vec::with_capacity(raw.len());
    for span in raw {
        if let Some(last) = out.last_mut() {
            let prev = &text[last.start..last.end];
            let word = prev.rsplit(char::is_whitespace).next().unwrap_or(prev);
            let word = word.trim_start_matches(|c: char| "([{\"'«".contains(c));
            if NO_BREAK_ABBREVIATIONS.contains(&word) {
                last.end = span.end;
                continue;
            }
        }
        out.push(span);
    }
    out
}

/// Whether the `src`→`tgt` pair is ready, remembering what was already asked.
///
/// The memo is not decoration: for the live engine
/// [`TranslateEngine::available`] means finding the model files and loading
/// it, and in a comments page batch the question would be asked anew for each
/// of twenty texts.
fn pair_available(
    engine: &dyn TranslateEngine,
    seen: &mut HashMap<String, bool>,
    src: &str,
    tgt: &str,
) -> bool {
    if let Some(known) = seen.get(&model_pair(src, tgt)) {
        return *known;
    }
    let ready = engine.available(src, tgt);
    seen.insert(model_pair(src, tgt), ready);
    ready
}

/// The route for `src`→`tgt` by the engine, remembering what was asked
/// ([`pair_available`]); `None` — neither a direct model nor both legs.
fn route_available(
    engine: &dyn TranslateEngine,
    seen: &mut HashMap<String, bool>,
    src: &str,
    tgt: &str,
) -> Option<Route> {
    plan_route(src, tgt, &mut |s, t| pair_available(engine, seen, s, t))
}

/// The cache stamp of a route: the stamps of all its models.
fn route_stamp(engine: &dyn TranslateEngine, route: Route, src: &str, tgt: &str) -> String {
    match route {
        Route::Direct => engine.model_stamp(src, tgt),
        Route::Pivot => {
            let first = engine.model_stamp(src, PIVOT_LANG);
            let second = engine.model_stamp(PIVOT_LANG, tgt);
            if first.is_empty() && second.is_empty() {
                String::new()
            } else {
                format!("{first}+{second}")
            }
        }
    }
}

/// Translate the texts that were not in the cache THROUGH ENGLISH: `src`→en,
/// then en→`tgt`. The answer has the shape of [`translate_misses`].
///
/// ⭐ Each leg is the WHOLE [`translate_misses`] machinery, not a bare engine
/// call — and that is the point:
///   * **leg 1** guards the names of the SOURCE (the caller's, the link
///     names, the Latin chains guessed from the source): «Nordic» must not
///     become «Nordique»-English «Scandinavian» on the way in. Checks that
///     only make sense for a non-Latin target (an «invented Latin word») are
///     off there — every word of an English answer is Latin;
///   * **leg 2** treats the intermediate English as THE source: its names are
///     guessed anew from it, the invented-Latin sieve, the term fixes and the
///     glossary work against it. Measured 29.11: «Merci beaucoup ce beau
///     conky» → «thank you very much this beautiful conky» → «большое спасибо
///     вам это красивое торки» — the loss of «conky» is visible ONLY when the
///     second leg is checked against the English it was given;
///   * a segment leg 1 could not translate cleanly is not given to leg 2 —
///     it stays the original whole (`None`), as in the direct route.
/// Batching is kept: leg 1 fills blocks across all the texts, leg 2 — across
/// all the intermediate English texts.
fn translate_pivot(
    misses: &[&str],
    src: &str,
    tgt: &str,
    engine: &dyn TranslateEngine,
    guarded: &[&str],
    exact: &[&str],
) -> Vec<Option<String>> {
    let english = translate_misses(misses, src, PIVOT_LANG, engine, guarded, exact);
    let mids: Vec<&str> = english.iter().flatten().map(String::as_str).collect();
    if mids.is_empty() {
        return english;
    }
    // Names of the intermediate English — the same guessers the direct
    // route runs over an English source.
    let mut exact_mid: Vec<String> = exact.iter().map(|n| n.to_string()).collect();
    for mid in &mids {
        let nick = crate::translator_glossary::trailing_nickname(mid);
        for name in crate::translator_glossary::latin_names_in(mid)
            .into_iter()
            .chain(nick)
        {
            if !exact_mid.contains(&name) {
                exact_mid.push(name);
            }
        }
    }
    let exact_mid: Vec<&str> = exact_mid.iter().map(String::as_str).collect();
    let mut second =
        translate_misses(&mids, PIVOT_LANG, tgt, engine, guarded, &exact_mid).into_iter();
    english
        .iter()
        .map(|mid| mid.as_ref().and_then(|_| second.next().flatten()))
        .collect()
}

/// Whether `tgt` is written in Latin script: then Latin in the answer is the
/// translation itself, not something carried over from the source, and the
/// «invented Latin word» sieve ([`invented_latin_word`]) has nothing to judge.
/// Today only the pivot language reaches here as a Latin target.
fn latin_target(tgt: &str) -> bool {
    tgt == PIVOT_LANG
}

/// Translate the texts that were not in the cache. `None` in place of a text —
/// the engine could not (not a single sentence), such a result is not written
/// to the cache: let the next attempt ask the engine again.
///
/// ⭐ TWO PASSES, and this is a measurement, not caution. A name placeholder
/// ITSELF confuses the decoder: «becoming a supporter for the KDE Themes and
/// Extensions section» the live model translates correctly — «стать
/// сторонником раздела KDE «Темы и расширения»», — while the same phrase with
/// `@0@` in place of `KDE` comes back with «Теммы и расширения» (acceptance
/// 24.09, the author's shared paragraph in the items «Nordic KDE» and «Sweet
/// Mars»). So substitution should be spent only where the name really gets
/// lost without it:
///   * **pass 1** — the sentence BARE, as the person wrote it. The answer is
///     taken if every guarded name stands in it VERBATIM;
///   * **pass 2** — only the sentences where the engine translated or inflected
///     a name («Nordic» → «скандинавская»): they go under placeholders, and
///     then the former [`unmask_tech_names`] sieves work. Since 06.11 ONLY the
///     names lost in the first pass go under placeholders;
///   * **pass 3** (without the engine) — if a name did not hold even under a
///     placeholder, but all lost names are «soft» (a word from the item name),
///     the bare answer of the first pass is taken instead of throwing away the
///     whole paragraph.
/// The second trip to the engine is paid only for corrupted sentences, and most
/// phrases of a description stopped seeing placeholders at all.
fn translate_misses(
    misses: &[&str],
    src: &str,
    tgt: &str,
    engine: &dyn TranslateEngine,
    guarded: &[&str],
    exact: &[&str],
) -> Vec<Option<String>> {
    use fxtranslate::segment::Span;

    // ⚠️ Sentences, not whole nodes: the engine's batch path feeds each line
    // to the decoder WHOLE, and a paragraph longer than the model window (127
    // tokens) is silently cut — the decoder emits EOS before the end. The
    // boundaries come from the same splitter the crate itself uses.
    let spans: Vec<Vec<Span>> = misses.iter().map(|t| description_sentences(t)).collect();

    // A flat list of sentences of all texts — so the block is filled ACROSS
    // nodes: otherwise a one-sentence paragraph would go to the engine alone.
    let mut flat: Vec<&str> = Vec::new();
    for (text, spans) in misses.iter().zip(spans.iter()) {
        for span in spans.iter() {
            flat.push(span.of(text));
        }
    }

    // What not to give the engine at all: a technical sentence (a command, a
    // line of a single path or link) stays the original even in the middle
    // of a translatable paragraph — the same rule that selected the node
    // itself ([`translatable_flags_by_sentence`]). A path or link INSIDE
    // prose (since 03.10) does not reject the sentence: [`mask_names`] hides
    // them on a par with names, and below they are checked and returned the
    // same way.
    let prose: Vec<bool> = flat.iter().map(|s| is_prose_segment(s)).collect();

    // Sentence edges (a list marker, «### ✨ », the colon after a bold
    // label, emoji at the end) are not shown to the engine at all and come
    // back byte for byte ([`split_sentence_edges`]). Everything below is about
    // the middle.
    let mut edges: Vec<(&str, &str, &str)> = flat.iter().map(|s| split_sentence_edges(s)).collect();
    // A leading label the glossary knows («DISCLAIMER: this theme…») gets
    // its ready form; only the rest of the sentence goes to the engine
    // ([`crate::translator_glossary::leading_label`]).
    let mut label: Vec<String> = vec![String::new(); flat.len()];
    for i in 0..flat.len() {
        if crate::translator_glossary::glossary_segment(src, tgt, edges[i].1).is_some() {
            continue;
        }
        if let Some((ready, body)) = crate::translator_glossary::leading_label(src, tgt, edges[i].1)
        {
            label[i] = ready;
            edges[i].1 = body;
        }
    }
    let core = |i: usize| edges[i].1;
    let wrap = |i: usize, t: String| format!("{}{}{t}{}", edges[i].0, label[i], edges[i].2);

    let mut done: Vec<String> = vec![String::new(); flat.len()];
    // The «placeholders did not match» mark: this sentence's translation is corrupted.
    let mut spoiled: Vec<bool> = vec![false; flat.len()];

    // ── pass 0: ready labels («Requirements» → «Требования») do not go to
    // the engine at all ([`crate::translator_glossary::glossary_segment`]).
    let mut ready_label: Vec<bool> = vec![false; flat.len()];
    for i in 0..flat.len() {
        // A label before technical text («requires: sudo apt install
        // conky-all»): the label is translated, the rest stays as written.
        if !label[i].is_empty() && !is_prose_segment(core(i)) {
            done[i] = wrap(i, core(i).to_string());
            ready_label[i] = true;
            continue;
        }
        // A line of font settings («General: Regular 12 pt») or a bare style
        // value («Bold Italic») has a ready form
        // ([`crate::translator_terms::font_setting_line`]).
        if let Some(line) = crate::translator_terms::font_setting_line(src, tgt, core(i)) {
            done[i] = wrap(i, line);
            ready_label[i] = true;
            continue;
        }
        if let Some(label) = crate::translator_glossary::glossary_segment(src, tgt, core(i)) {
            done[i] = wrap(i, label);
            ready_label[i] = true;
            continue;
        }
        // A sentence that is ONLY names (a heading «CorePulse», a label
        // «Share Tech Mono») has nothing to translate: the engine could only
        // add words of its own («Импульс CorePulse», OCS 2367501).
        let masked = mask_names_exact(core(i), guarded, exact);
        if !masked.names.is_empty() && !masked.text.chars().any(char::is_alphabetic) {
            done[i] = if label[i].is_empty() {
                flat[i].to_string()
            } else {
                wrap(i, core(i).to_string())
            };
            ready_label[i] = true;
        }
    }

    // ── pass 1: bare sentences, without placeholders.
    let bare: Vec<usize> = (0..flat.len())
        .filter(|i| !ready_label[*i] && prose[*i] && core(*i).chars().any(char::is_alphabetic))
        .collect();
    // Informal abbreviations are written out for the engine («temp» →
    // «temperature»), and domain phrases of other sources are put the way
    // the model reads them right ([`crate::translator_glossary::prepare_for_engine`]).
    let expanded: Vec<String> = bare
        .iter()
        .map(|i| crate::translator_glossary::prepare_for_engine(src, core(*i)))
        .collect();
    let asked: Vec<&str> = expanded.iter().map(String::as_str).collect();
    // ⚠️ Names (technologies — by the core's list, item and author — from the
    // caller) are hidden HERE, i.e. AFTER splitting into sentences, not
    // before. The order matters: the crate itself computes sentence
    // boundaries from the source text, and a substitution done earlier would
    // shift them (and `reassemble` below restores spaces from the ORIGINAL
    // and requires spans exactly from it).
    // Appearance terms go to the engine under carriers and come back in the
    // engine's case ([`crate::translator_terms`]); names stay names.
    let protect: Vec<&str> = guarded.iter().chain(exact.iter()).copied().collect();
    let mut retry: Vec<(usize, MaskedNames, Vec<bool>, String)> = Vec::new();
    for (i, answer) in bare.iter().zip(translate_blocks_with_terms(
        engine, src, tgt, &asked, &protect,
    )) {
        let source = core(*i);
        if answer.is_empty() {
            // The engine could not — the output will keep the sentence's original.
            continue;
        }
        let masked = mask_names_exact(source, guarded, exact);
        let lost = lost_names(&masked.names, &answer);
        if lost.iter().any(|l| *l) {
            retry.push((*i, masked, lost, answer));
            continue;
        }
        if let Some(text) = take_if_clean(src, tgt, source, &answer) {
            done[*i] = wrap(*i, text);
            continue;
        }
        // The bare answer has an invented Latin word: the engine mangled a
        // name it does not know (`playerctl` → «optl», `gnome-session-quit`
        // → «gnome-session-tit», OCS 2200954/2328802, 28.11). The source
        // words it came from go under placeholders, together with the
        // guarded names, and the sentence is asked again.
        if latin_target(tgt) {
            continue;
        }
        if let Some(invented) = invented_latin_word(source, &answer) {
            let suspects = mangled_sources(source, &invented);
            if !suspects.is_empty() {
                let mut all: Vec<&str> = exact.to_vec();
                all.extend(suspects.iter().map(String::as_str));
                let masked = mask_names_exact(source, guarded, &all);
                let lost = vec![true; masked.names.len()];
                if !masked.names.is_empty() {
                    retry.push((*i, masked, lost, answer));
                }
            }
        }
    }

    // ── pass 2: the same sentences, but under placeholders — ONLY the names
    // the engine lost in the first pass ([`mask_only`]). A placeholder itself
    // confuses the decoder, and with four at once it breaks; with one it does not.
    let hidden: Vec<MaskedNames> = retry
        .iter()
        .map(|(_, masked, lost, _)| mask_only(masked, lost))
        .collect();
    // The context words of the source fixes may be the hidden names
    // themselves: they are looked up in the original sentence.
    let expanded: Vec<String> = hidden
        .iter()
        .zip(retry.iter())
        .map(|(m, (i, ..))| {
            crate::translator_glossary::prepare_for_engine_in(src, &m.text, core(*i))
        })
        .collect();
    let asked: Vec<&str> = expanded.iter().map(String::as_str).collect();
    let second = translate_blocks_with_terms(engine, src, tgt, &asked, &protect);
    for (((i, masked, lost, first), only), answer) in retry.iter().zip(hidden.iter()).zip(second) {
        let source = core(*i);
        // Names left bare must survive in the second answer too.
        let restored = (!answer.is_empty())
            .then(|| unmask_tech_names(&answer, &only.names))
            .flatten()
            .filter(|r| !lost_names(&masked.names, r).iter().any(|l| *l));
        if let Some(restored) = restored {
            if let Some(text) = take_if_clean(src, tgt, source, &restored) {
                done[*i] = wrap(*i, text);
            }
            continue;
        }
        // ── pass 3: the name did not hold even under a placeholder. If all
        // lost names are «soft» (a word from the item name, not the name
        // itself, not a name from the core's lists and not technical text,
        // [`is_soft_guarded_name`]), we take the bare translation: a translated
        // word from the name is better than a whole English paragraph.
        // Otherwise — corruption.
        let soft = masked
            .names
            .iter()
            .zip(lost.iter())
            .filter(|(_, l)| **l)
            .all(|(n, _)| is_soft_guarded_name(n, guarded));
        if soft {
            if let Some(text) = take_if_clean(src, tgt, source, first) {
                done[*i] = wrap(*i, text);
                continue;
            }
        }
        // The placeholders did not match — the sentence is empty, and the whole
        // segment is marked corrupted (below).
        spoiled[*i] = true;
    }

    // ⭐ A paragraph is translated WHOLE or stays the original whole: a prose
    // sentence the engine could not give cleanly (an invented word, an empty
    // answer) spoils its segment. Half a paragraph in English in the middle
    // of a Russian text reads as a defect (OCS 2200954, 28.11).
    for i in &bare {
        if done[*i].is_empty() {
            spoiled[*i] = true;
        }
    }

    let mut out: Vec<Option<String>> = Vec::with_capacity(misses.len());
    let mut at = 0usize;
    for (text, spans) in misses.iter().zip(spans.iter()) {
        let mine = &done[at..at + spans.len()];
        let broken = spoiled[at..at + spans.len()].iter().any(|b| *b);
        at += spans.len();
        // ⚠️ One corrupted sentence cancels the WHOLE segment, not just itself.
        // Better not to translate than to hand over a mess: a paragraph where
        // one phrase is Russian and the second stayed English looks worse than
        // an honest original, and a translation with a lost name is simply
        // untrue. Such a segment is not written to the cache (`None`), and the
        // next attempt will ask the engine anew.
        if broken || mine.is_empty() || mine.iter().all(|s| s.is_empty()) {
            out.push(None);
            continue;
        }
        // An empty place is the sentence's original; the crate itself restores
        // the spaces between sentences from the source string.
        let pieces: Vec<String> = spans
            .iter()
            .zip(mine.iter())
            .map(|(span, t)| {
                if t.is_empty() {
                    span.of(text).to_string()
                } else {
                    t.clone()
                }
            })
            .collect();
        out.push(Some(fxtranslate::segment::reassemble(text, spans, &pieces)));
    }
    out
}

/// Source words an invented Latin word of the answer came from: a Latin
/// token of the source that shares its first three or its last two letters
/// with the invented word (`optl` ← `playerctl`, `tit` ← `gnome-session-quit`,
/// `toolbep` ← `tooltips`). Whole tokens with their hyphens, so the name
/// comes back verbatim.
fn mangled_sources(source: &str, invented: &str) -> Vec<String> {
    let inv = invented.to_lowercase();
    let head: String = inv.chars().take(3).collect();
    let tail: String = inv
        .chars()
        .rev()
        .take(2)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let mut out: Vec<String> = Vec::new();
    for tok in source.split_whitespace() {
        let core = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if core.len() < 3
            || !core
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        {
            continue;
        }
        let low = core.to_lowercase();
        let by_head = head.chars().count() == 3 && low.starts_with(&head);
        let by_tail = tail.chars().count() == 2 && low.ends_with(&tail);
        if (by_head || by_tail) && low != inv && !out.iter().any(|o| o == core) {
            out.push(core.to_string());
        }
    }
    out
}

/// [`translate_blocks`] with the appearance terms of every sentence
/// substituted before the engine and put back after it
/// ([`crate::translator_terms::guard_terms`] /
/// [`crate::translator_terms::restore_terms`]).
///
/// A sentence whose answer does not let the terms come back surely (a
/// carrier lost or doubled, a placeholder eaten) is asked once more as it
/// was given — the answer without the dictionary, never a half-substituted
/// one. Only those sentences pay for the second trip.
fn translate_blocks_with_terms(
    engine: &dyn TranslateEngine,
    src: &str,
    tgt: &str,
    asked: &[&str],
    protect: &[&str],
) -> Vec<String> {
    let guarded: Vec<Option<crate::translator_terms::GuardedTerms>> = asked
        .iter()
        .map(|t| crate::translator_terms::guard_terms(src, tgt, t, protect))
        .collect();
    if guarded.iter().all(Option::is_none) {
        return translate_blocks(engine, src, tgt, asked);
    }
    let given: Vec<&str> = asked
        .iter()
        .zip(guarded.iter())
        .map(|(t, g)| g.as_ref().map_or(*t, |g| g.text.as_str()))
        .collect();
    let mut out = translate_blocks(engine, src, tgt, &given);
    let mut again: Vec<usize> = Vec::new();
    for (i, g) in guarded.iter().enumerate() {
        let Some(g) = g else { continue };
        if out[i].is_empty() {
            continue;
        }
        match crate::translator_terms::restore_terms(g, &out[i]) {
            Some(restored) => out[i] = restored,
            None => again.push(i),
        }
    }
    if !again.is_empty() {
        let bare: Vec<&str> = again.iter().map(|i| asked[*i]).collect();
        for (i, answer) in again.iter().zip(translate_blocks(engine, src, tgt, &bare)) {
            out[*i] = answer;
        }
    }
    out
}

/// Give sentences to the engine in blocks of [`MAX_BLOCK_SENTENCES`]. The
/// answer is one line per sentence and in the same order; an empty line means
/// «the engine could not, take the original».
fn translate_blocks(
    engine: &dyn TranslateEngine,
    src: &str,
    tgt: &str,
    asked: &[&str],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(asked.len());
    for block in asked.chunks(MAX_BLOCK_SENTENCES) {
        let mut answer = engine.translate_block(src, tgt, block);
        // An answer of the wrong length — refusal for the whole block (the trait
        // contract). Silently shifting translations onto other sentences would be
        // worse than a refusal.
        if answer.len() != block.len() {
            answer = vec![String::new(); block.len()];
        }
        out.extend(answer.into_iter().map(|t| t.trim().to_string()));
    }
    out
}

/// Which names of the source the answer lost: a name the source has twice
/// must stand in the answer twice. «…if suddenly Conky doesn't appear…
/// restart Conky» came back as «…если вдруг Конки не появляется… перезапустите
/// Conky» — one verbatim copy was enough for the old check (OCS 2200954).
///
/// A name INSIDE a longer name of the same sentence counts there too:
/// «conky equilizer / conky amp» masks as «conky» and «conky amp», and the
/// answer «конки-равноправие / conky amp» has «conky» once — inside «conky
/// amp» — while the source needs it twice (OCS 2361879, 29.11.2026).
fn lost_names(names: &[String], answer: &str) -> Vec<bool> {
    names
        .iter()
        .map(|n| {
            let wanted: usize = names.iter().map(|m| verbatim_count(m, n)).sum();
            verbatim_count(answer, n) < wanted
        })
        .collect()
}

/// How many times the name stands in the answer verbatim as a separate word.
///
/// ⚠️ A substring occurrence is not enough: `Nord` is found inside `Nordic`,
/// and «…основана на палитре Севера» would pass as intact. Any
/// non-alphanumeric character or the line edge counts as a boundary.
fn verbatim_count(answer: &str, name: &str) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(at) = answer[from..].find(name) {
        let start = from + at;
        let end = start + name.len();
        let free_before = answer[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let free_after = answer[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if free_before && free_after {
            count += 1;
        }
        from = start + name.chars().next().map_or(1, char::len_utf8);
    }
    count
}

/// Take a sentence's translation, raising the first letter, or `None` — it
/// must not be taken.
///
/// There is one refusal, and it is about corruption that neither the prose
/// filter nor the placeholder sieves see: an INVENTED Latin word
/// ([`invented_latin_word`]) — «служба графических элементов - toolbep, bars»
/// instead of `tooltips` (acceptance 24.09, «Awesome Widgets»). The refusal
/// applies to ONE sentence: the other phrases of the paragraph stay
/// translated, and the original takes the corrupted one's place.
///
/// Before raising the letter the terms are fixed by the dictionary
/// ([`crate::translator::apply_term_fixes`]: «расстегните» from `unzip` →
/// «распакуйте»). Here and not earlier: the translation already has names and
/// paths returned, and the invented Latin sieve has already been passed.
fn take_if_clean(src: &str, tgt: &str, source: &str, translated: &str) -> Option<String> {
    // The first leg of a pivot route (X→en): the answer is checked only for
    // what survives any target — mentions; everything below is about a
    // Russian answer of an English source and is done by the second leg.
    if latin_target(tgt) {
        if !crate::translator::mentions_survive(source, translated) {
            return None;
        }
        // The words the model misread in this domain («the police are too
        // small» for a French font), before the second leg sees them.
        let fixed = crate::translator_glossary::apply_pivot_english_fixes(src, source, translated);
        return Some(lift_first_letter(source, &fixed));
    }
    if invented_latin_word(source, translated).is_some()
        || !crate::translator::mentions_survive(source, translated)
    {
        return None;
    }
    let fixed = crate::translator::apply_term_fixes(src, tgt, source, translated);
    // What the engine invented beyond the source — the repeat «и и», the
    // conjunction «и» at the start ([`drop_invented_repeats`]): after the term
    // fixes (the dictionary has its own collapses) and before raising the
    // letter (the conjunction could be the first word).
    let fixed = drop_invented_repeats(src, tgt, source, &fixed);
    // The glossary «as written in Russian»: established names («Мистер
    // Фриз», «Готэм»), the echo of a short source («Требования к
    // требованиям»), canonical Latin spellings (`Kwin` → `KWin`).
    let fixed = crate::translator_glossary::apply_established_names(src, tgt, source, &fixed);
    let fixed = crate::translator_glossary::drop_echo(source, &fixed);
    let fixed = crate::translator_glossary::canonical_spelling(&fixed);
    let fixed = crate::translator_glossary::imperative_start(source, &fixed);
    let fixed = crate::translator_glossary::fix_abbreviations(source, &fixed);
    let fixed = crate::translator_glossary::drop_stray_article(src, tgt, &fixed);
    let fixed = crate::translator_glossary::acronym_plurals(source, &fixed);
    let fixed = crate::translator_glossary::settings_sections(src, tgt, source, &fixed);
    Some(lift_first_letter(source, &fixed))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Model search order: the environment first, then the delivery layouts,
    /// exactly the same ones the vendor QML is looked up by (one truth about
    /// where the product lies).
    #[test]
    fn model_dirs_start_with_the_environment_then_follow_the_package() {
        let dirs = model_dir_candidates(
            Some("/стенд/модель"),
            None,
            "/дерево",
            "/home/w",
            "en",
            "ru",
        );
        assert_eq!(dirs[0], "/стенд/модель");
        let pkg = crate::installer::package_data_dir_candidates("/дерево", "/home/w");
        assert_eq!(dirs.len(), 2 + pkg.len());
        for (candidate, base) in dirs[1..].iter().zip(pkg.iter()) {
            assert_eq!(candidate, &format!("{base}/translate/enru"));
        }
        // The downloaded models come last.
        assert_eq!(
            dirs.last().map(String::as_str),
            Some("/home/w/.local/share/rexon/translate/enru")
        );
        // An empty variable is not the candidate «» (otherwise we would search from the root).
        let blank = model_dir_candidates(Some("  "), None, "", "", "en", "ru");
        assert!(
            blank.iter().all(|d| d.starts_with('/')),
            "пустая переменная попала в кандидаты: {blank:?}"
        );
    }

    /// Downloaded models live under `$XDG_DATA_HOME/rexon/translate/<pair>`
    /// (the contract with the downloader), `~/.local/share/…` without it.
    #[test]
    fn downloaded_models_follow_xdg_data_home() {
        let dirs = model_dir_candidates(None, Some("/xdg/data/"), "/tree", "/home/w", "pt", "en");
        assert_eq!(
            dirs.last().map(String::as_str),
            Some("/xdg/data/rexon/translate/pten")
        );
        assert_eq!(
            user_model_root(Some(""), "/home/w"),
            "/home/w/.local/share/rexon/translate"
        );
        let on_disk = |p: &str| {
            p == "/xdg/data/rexon/translate/pten/model.pten.intgemm.alphas.bin"
                || p == "/xdg/data/rexon/translate/pten/vocab.pten.spm"
        };
        let found = pick_model(
            None,
            Some("/xdg/data"),
            "/tree",
            "/home/w",
            "pt",
            "en",
            &on_disk,
        )
        .expect("downloaded pten");
        assert_eq!(
            found.model,
            "/xdg/data/rexon/translate/pten/model.pten.intgemm.alphas.bin"
        );
    }

    /// The route: direct when there is a model, through English when both
    /// legs exist, none otherwise; English on either side has no pivot.
    #[test]
    fn a_route_is_direct_or_through_english() {
        let have = |pairs: &'static [&'static str]| {
            move |s: &str, t: &str| pairs.contains(&model_pair(s, t).as_str())
        };
        let mut both = have(&["pten", "enru"]);
        assert_eq!(plan_route("pt", "ru", &mut both), Some(Route::Pivot));
        assert_eq!(plan_route("en", "ru", &mut both), Some(Route::Direct));
        assert_eq!(plan_route("pt", "en", &mut both), Some(Route::Direct));
        let mut direct = have(&["ptru", "pten", "enru"]);
        assert_eq!(plan_route("pt", "ru", &mut direct), Some(Route::Direct));
        let mut first_only = have(&["pten"]);
        assert_eq!(plan_route("pt", "ru", &mut first_only), None);
        let mut second_only = have(&["enru"]);
        assert_eq!(plan_route("fr", "ru", &mut second_only), None);
        let mut none = have(&[]);
        assert_eq!(plan_route("en", "ru", &mut none), None);
        assert_eq!(plan_route("ru", "ru", &mut both), None);
    }

    /// A model is recognized by weights + vocabulary; a shared vocabulary and
    /// separate ones — both Firefox layouts.
    #[test]
    fn a_model_needs_both_weights_and_a_vocabulary() {
        let shared = |p: &str| p == "/m/model.enru.intgemm.alphas.bin" || p == "/m/vocab.enru.spm";
        let files = model_files_in("/m", "en", "ru", &shared).expect("общий словарь");
        assert_eq!(files.src_vocab, files.trg_vocab);
        assert!(files.model.ends_with("model.enru.intgemm.alphas.bin"));

        let split = |p: &str| {
            p == "/m/model.jaen.intgemm.alphas.bin"
                || p == "/m/srcvocab.jaen.spm"
                || p == "/m/trgvocab.jaen.spm"
        };
        let files = model_files_in("/m", "ja", "en", &split).expect("раздельные словари");
        assert_ne!(files.src_vocab, files.trg_vocab);

        // Weights without a vocabulary are not a model.
        let weights_only = |p: &str| p == "/m/model.enru.intgemm.alphas.bin";
        assert!(model_files_in("/m", "en", "ru", &weights_only).is_none());
        // Neither is a vocabulary without weights.
        let vocab_only = |p: &str| p == "/m/vocab.enru.spm";
        assert!(model_files_in("/m", "en", "ru", &vocab_only).is_none());
    }

    /// The case is raised by the SOURCE: capital in the source — raise it,
    /// lowercase — leave it (a continuation of a phrase after a tag).
    #[test]
    fn the_first_letter_follows_the_source() {
        assert_eq!(lift_first_letter("This theme", "эта тема"), "Эта тема");
        assert_eq!(lift_first_letter("This theme", "Эта тема"), "Эта тема");
        assert_eq!(lift_first_letter("and also", "и ещё"), "и ещё");
        // A leading non-letter is kept, the first LETTER is raised.
        assert_eq!(
            lift_first_letter("«Dark» theme", "«тёмная» тема"),
            "«Тёмная» тема"
        );
        // No letters at all — the line is not touched.
        assert_eq!(lift_first_letter("Theme", "— 1.2.3 —"), "— 1.2.3 —");
    }
}
