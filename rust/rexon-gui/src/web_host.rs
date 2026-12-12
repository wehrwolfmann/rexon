// The web wallpaper host in Rust: a replacement for the removed
// `python -m rexon.web_wallpaper`.
//
// What this piece is and why it appeared again. On 30.07.2026 the hosts of
// web, app and parallax wallpapers (2 179 lines) were removed from the
// tree on the pretext that the waywallen engine draws all of that. For app
// and parallax that is true, for the web it is not: the wallpaper engine
// kept building the `python -m rexon.web_wallpaper` command line
// (`wallpaper_engine::web_plan`), the module behind it no longer existed,
// and from that day the "web" format was not shown on A SINGLE desktop.
// Meanwhile `qt6-webengine` kept being installed for every customer
// (`installer::dep_packages`) and was not used once in the code.
//
// The division of duties is exactly the same as for the video host:
//
//   * WHAT to show, which properties to put into the QML root and which JS
//     to inject into the page — `rexon-core::wallpaper`
//     (`web_context_properties`, `web_defaults_json`, `WE_POLYFILL_JS`,
//     `web_apply_defaults_js`, `WE_TICKER_JS`, `web_host_reject_reason`).
//     There are no strings or numbers of our own here;
//   * HOW to put the window into the background — three ways, and all three
//     are shared with the video host: `WallpaperLayer` (src/layer_shell.rs)
//     and `WallpaperPlacement` (src/wallpaper_host.rs). There is no second
//     decision about the layer, xprop or the frame stream in the project
//     (rule #12).
//
// Since 15.09.2026 this is a MODE of the single wallpaper host
// `rexon-wallpaper-host` (`--mode web`), not a separate `rexon-web-host`
// binary: it was decided not to multiply hosts. Bringing up Qt is shared —
// src/bin/wallpaper_host/main.rs; what to show —
// src/bin/wallpaper_host/web.rs.
//
// Warning: the only thing video does not have: `QtWebEngineQuick::initialize()`
// must run BEFORE `QGuiApplication` is created. cxx-qt-lib has no binding
// for it, and there is no C++ shim either.
//
// Why the function is taken with `dlopen`/`dlsym` rather than with a cxx
// bridge, as the separate web host did. The bridge gave a direct reference
// to the symbol, and the binary was linked with libQt6WebEngineQuick and
// through it with Chromium: the web host had 240 libraries among its
// dependencies versus 96 for video. In one binary with video this would
// mean loading Chromium on EVERY start of a video wallpaper. Measurement
// before the merge (offscreen platform, `--selftest=500`, 5 runs, median):
// the video host 956 ms and a 335.5 MiB peak, the same with QtWebEngineQuick
// force-loaded (`LD_PRELOAD`) — 997 ms and 347.2 MiB. So the library is
// opened here and only in web mode; the `QtWebEngine` QML import then finds
// it already loaded.
//
// There is still zero C++ of our own, and rule #16 is not broken:
// `void QtWebEngineQuick::initialize()` is a free function without
// arguments and without a return value; under the Itanium ABI calling it
// is no different from an `extern "C" fn()`. The mangled name is stable
// across all of Qt 6 (symbol version `Qt_6`), and if it turns out to be
// missing — a refusal with an explanation, not a loader crash with code
// 127.

use std::ffi::{c_char, c_int, c_void, CStr};

/// The QtWebEngine library for Qt Quick (the `qt6-webengine` package).
const WEB_ENGINE_QUICK_LIB: &CStr = c"libQt6WebEngineQuick.so.6";

/// Mangled name of `QtWebEngineQuick::initialize()`.
const INITIALIZE_SYMBOL: &CStr = c"_ZN16QtWebEngineQuick10initializeEv";

const RTLD_NOW: c_int = 0x2;
/// Global: the `QtWebEngine` QML plugin, loaded later, must see THE SAME
/// copy of the library that has already brought up Chromium.
const RTLD_GLOBAL: c_int = 0x100;

unsafe extern "C" {
    fn dlopen(filename: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

fn dl_error() -> String {
    // SAFETY: dlerror returns either NULL or a string that lives until the
    // next dl* call in this thread; we copy it at once.
    let raw = unsafe { dlerror() };
    if raw.is_null() {
        // TRANSLATORS: stands in for the system loader's error text when it gives none.
        tr("no reason given")
    } else {
        unsafe { CStr::from_ptr(raw) }
            .to_string_lossy()
            .into_owned()
    }
}

/// Which QtWebEngine the host opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebEngine {
    /// The distribution's Qt: its QtWebEngine by soname (the `qt6-webengine`
    /// package).
    System,
    /// A Qt of our own (the AppImage): ONLY the QtWebEngine built with it,
    /// next to its `libQt6Core`, and its own `QtWebEngineProcess`. The
    /// distribution's copy uses Qt's private interface of another build and
    /// does not even load ("undefined symbol … Qt_6_PRIVATE_API").
    Bundled { lib: String, process: String },
}

/// The bundled `QtWebEngineProcess` relative to the Qt library directory
/// (Qt's `LibraryExecutables` = `<prefix>/libexec`, the library directory is
/// `<prefix>/lib`: where linuxdeploy's Qt plugin puts it).
const BUNDLED_PROCESS: &str = "../libexec/QtWebEngineProcess";

/// The QtWebEngine for a process on `system_qt` with its `libQt6Core` in
/// `qt_dir`. A bundled Qt without its own QtWebEngine is a refusal: the
/// system's is never a fallback there.
pub fn web_engine_for(
    system_qt: bool,
    qt_dir: Option<&str>,
    exists: &dyn Fn(&str) -> bool,
) -> Result<WebEngine, String> {
    if system_qt {
        return Ok(WebEngine::System);
    }
    let dir = qt_dir.unwrap_or_default().trim_end_matches('/');
    let lib = format!("{dir}/{}", WEB_ENGINE_QUICK_LIB.to_string_lossy());
    let process = format!("{dir}/{BUNDLED_PROCESS}");
    if dir.is_empty() || !exists(&lib) || !exists(&process) {
        return Err(tr(
            "This copy of Rexon brings its own Qt without QtWebEngine, and the system's QtWebEngine does not work with that Qt: web pages cannot be shown.",
        ));
    }
    Ok(WebEngine::Bundled { lib, process })
}

/// Open QtWebEngineQuick and find `initialize` in it WITHOUT calling it.
fn resolve_initialize(engine: &WebEngine) -> Result<extern "C" fn(), String> {
    let lib = match engine {
        WebEngine::System => WEB_ENGINE_QUICK_LIB.to_owned(),
        WebEngine::Bundled { lib, .. } => {
            std::ffi::CString::new(lib.as_str()).map_err(|e| e.to_string())?
        }
    };
    let shown = lib.to_string_lossy().into_owned();
    // SAFETY: the library name is a NUL-terminated string; the handle is
    // deliberately not closed: the process needs the library until exit.
    let handle = unsafe { dlopen(lib.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
    if handle.is_null() {
        return Err(match engine {
            WebEngine::System => fill_plain(
                // TRANSLATORS: printed to the terminal. %1 — the loader's error,
                // %2 — the library file name.
                &tr("QtWebEngine failed to load (%1): web wallpapers need %2 from the qt6-webengine package"),
                &[&dl_error(), &shown],
            ),
            WebEngine::Bundled { .. } => fill_plain(
                // TRANSLATORS: printed to the terminal. %1 — the library file
                // inside this copy of Rexon, %2 — the loader's error.
                &tr("The QtWebEngine of this copy of Rexon failed to load (%1: %2)"),
                &[&shown, &dl_error()],
            ),
        });
    }
    // SAFETY: the handle was obtained above, the symbol name is a
    // NUL-terminated string.
    let symbol = unsafe { dlsym(handle, INITIALIZE_SYMBOL.as_ptr()) };
    if symbol.is_null() {
        return Err(fill_plain(
            // TRANSLATORS: printed to the terminal. %1 — the library file name,
            // %2 — the loader's error.
            &tr("%1 has no QtWebEngineQuick::initialize (%2)"),
            &[&shown, &dl_error()],
        ));
    }
    // SAFETY: the symbol is `void QtWebEngineQuick::initialize()`, a free
    // function without arguments or return value (see the analysis at the
    // start of the file).
    Ok(unsafe { std::mem::transmute::<*mut c_void, extern "C" fn()>(symbol) })
}

/// Whether this process may create a user namespace: Chromium's sandbox
/// (the only one QtWebEngine has on Linux — no setuid `chrome-sandbox`) is
/// built on it. Tried for real in a child process, as Chromium will:
/// `kernel.unprivileged_userns_clone=0`, Ubuntu's AppArmor restriction
/// (`kernel.apparmor_restrict_unprivileged_userns=1`, a binary without a
/// profile — an AppImage has none) and a container's seccomp all refuse it.
pub fn user_namespaces_usable() -> bool {
    // SAFETY: the child calls only async-signal-safe functions (unshare,
    // _exit) before it exits; the parent waits for exactly that pid.
    unsafe {
        let pid = libc::fork();
        if pid == 0 {
            let ok = libc::unshare(libc::CLONE_NEWUSER) == 0;
            libc::_exit(if ok { 0 } else { 1 });
        }
        if pid < 0 {
            return false;
        }
        let mut status = 0;
        libc::waitpid(pid, &mut status, 0) == pid
            && libc::WIFEXITED(status)
            && libc::WEXITSTATUS(status) == 0
    }
}

/// Bring up QtWebEngine. Call ONLY in web mode and BEFORE `QGuiApplication`:
/// the subsystem sets up a shared OpenGL context for all windows of the
/// process, and after the application is created it is too late.
///
/// On a bundled Qt the renderer is ITS `QtWebEngineProcess`
/// (`QTWEBENGINEPROCESS_PATH` is set to it, whatever the environment held),
/// and Chromium's sandbox stays on wherever the system allows user
/// namespaces; where it refuses them, Chromium would stop with "No usable
/// sandbox", so the sandbox is switched off for this process and the journal
/// says so. The pages the host shows are the person's own choice (a
/// wallpaper, a Steam screensaver), not the open web.
pub fn init_web_engine() -> Result<(), String> {
    let engine = web_engine_for(
        rexon_core::self_locate::system_qt_loaded(),
        rexon_core::self_locate::own_qt_dir().as_deref(),
        &|p| std::path::Path::new(p).exists(),
    )?;
    if let WebEngine::Bundled { process, .. } = &engine {
        // SAFETY: called from main before the Qt application is created and
        // before any threads — there are no environment readers yet.
        unsafe { std::env::set_var("QTWEBENGINEPROCESS_PATH", process) };
        if std::env::var_os("QTWEBENGINE_DISABLE_SANDBOX").is_none() && !user_namespaces_usable() {
            rexon_core::log_warn!(
                "wallpaper-host",
                "QtWebEngine: the system refuses user namespaces, Chromium's sandbox is off for this host"
            );
            // SAFETY: as above.
            unsafe { std::env::set_var("QTWEBENGINE_DISABLE_SANDBOX", "1") };
        }
    }
    let initialize = resolve_initialize(&engine)?;
    initialize();
    Ok(())
}

// ── Argument parsing ───────────────────────────────────────────────────────

/// Command line options of the host.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cli {
    /// A link (`http://`, `https://`, `file://`), a path to HTML or a wallpaper
    /// directory with `project.json`.
    pub target: String,
    pub windowed: bool,
    pub verbose: bool,
    /// Full-screen preview on top of everything; any key or click closes it.
    pub preview: bool,
    /// Self-test: after how many milliseconds the window reports and closes.
    pub selftest_ms: i64,
    /// Sign-in window of a site (`--login=<site>`); `target` is then the
    /// browser profile directory.
    pub login: String,
}

/// Default self-test pause. Longer than for video (3 s): Chromium comes up
/// more slowly than the player, and on a cold start three seconds are not
/// enough even for an empty page — the report would say "did not load"
/// where it did load.
pub const DEFAULT_SELFTEST_MS: i64 = 6000;

/// Parsing of web mode arguments (the `--mode` option has already been
/// removed by [`crate::wallpaper_host::take_mode`]). An error is a ready
/// string for the user; `--help` answers with the host's shared help.
pub fn parse_args(argv: &[String]) -> Result<Cli, String> {
    let mut cli = Cli::default();
    for arg in argv {
        match arg.as_str() {
            "-w" | "--windowed" => cli.windowed = true,
            // A full-screen look at a page (the Steam screensavers in the «Steam»
            // tab): not a wallpaper, so it takes no host lock, like --windowed.
            "--preview" => {
                cli.windowed = true;
                cli.preview = true;
            }
            "-v" | "--verbose" => cli.verbose = true,
            // A site's sign-in page in a window (Wallhaven comments): not a
            // wallpaper, takes no host lock.
            other if other.starts_with("--login=") => {
                cli.windowed = true;
                cli.login = other["--login=".len()..].to_string();
            }
            "-h" | "--help" => return Err(USAGE.to_string()),
            "--audio" | "--no-audio" | "--volume" => {
                // The sound of web wallpapers is driven by the page itself; silently
                // swallowing the option would pretend it turned something on.
                return Err(fill_plain(
                    // TRANSLATORS: a command line error; %1 — the option, "video" is a mode name.
                    &tr("the %1 option is only available in video mode"),
                    &[arg],
                ));
            }
            "--selftest" => cli.selftest_ms = DEFAULT_SELFTEST_MS,
            other if other.starts_with("--selftest=") => {
                cli.selftest_ms = other["--selftest=".len()..]
                    .parse()
                    .map_err(|_| tr("--selftest= needs a number of milliseconds"))?;
            }
            other if other.starts_with('-') && other.len() > 1 => {
                return Err(fill_plain(&tr("unknown option: %1"), &[&other]));
            }
            other => {
                if !cli.target.is_empty() {
                    // TRANSLATORS: a command line error: a second address after the first one.
                    return Err(fill_plain(&tr("extra address: %1"), &[&other]));
                }
                cli.target = other.to_string();
            }
        }
    }
    if cli.target.is_empty() {
        return Err(tr("no link, HTML file or wallpaper directory given"));
    }
    Ok(cli)
}

use crate::wallpaper_host::USAGE;
use rexon_core::i18n::{fill_plain, tr};

#[cfg(test)]
mod tests {
    use super::*;

    /// The library and the symbol that web mode opens are in place — without
    /// calling: there is no reason to bring up Chromium in the test process.
    /// Goes red if Qt changes the library name or the function's name mangling.
    #[test]
    fn qtwebengine_initialize_found_without_linking() {
        let found = resolve_initialize(&WebEngine::System);
        assert!(found.is_ok(), "{:?}", found.err());
    }

    /// A bundled Qt (the AppImage) opens only its own QtWebEngine and its own
    /// renderer process, never the system's — and without them says so,
    /// without pointing at the qt6-webengine package.
    #[test]
    fn a_bundled_qt_takes_only_its_own_web_engine() {
        let dir = "/tmp/.mount_RexonAb12/usr/lib";
        let lib = format!("{dir}/libQt6WebEngineQuick.so.6");
        let process = format!("{dir}/../libexec/QtWebEngineProcess");
        let both = |p: &str| p == lib || p == process;
        assert_eq!(
            web_engine_for(false, Some(dir), &both),
            Ok(WebEngine::Bundled {
                lib: lib.clone(),
                process: process.clone()
            })
        );
        assert_eq!(
            web_engine_for(true, Some("/usr/lib"), &|_| false),
            Ok(WebEngine::System)
        );
        let only_lib = |p: &str| p == lib;
        let none = |_: &str| false;
        let checks: [&dyn Fn(&str) -> bool; 2] = [&only_lib, &none];
        for exists in checks {
            let err = web_engine_for(false, Some(dir), exists).unwrap_err();
            assert!(!err.contains("qt6-webengine"), "{err}");
        }
        assert!(web_engine_for(false, None, &|_| true).is_err());
    }

    #[test]
    fn sound_options_only_for_video() {
        let err = parse_args(&["/a.html".into(), "--no-audio".into()]).unwrap_err();
        assert!(err.contains("video"), "{err}");
    }

    #[test]
    fn address_required_and_single() {
        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&["/a.html".into(), "/b.html".into()]).is_err());
        assert!(parse_args(&["--nosuchoption".into(), "/a.html".into()]).is_err());
    }

    #[test]
    fn login_window_takes_a_site_and_a_profile_dir() {
        let cli = parse_args(&["--login=wallhaven".into(), "/run/user/1/p".into()]).unwrap();
        assert_eq!(cli.login, "wallhaven");
        assert_eq!(cli.target, "/run/user/1/p");
        assert!(cli.windowed);
        assert!(!rexon_core::wallpaper_engine::host_takes_session_lock(
            rexon_core::wallpaper_engine::HostMode::Web,
            &["--login=wallhaven".into(), "/p".into()]
        ));
    }

    #[test]
    fn url_accepted_as_is() {
        let cli = parse_args(&["https://example.com".to_string()]).unwrap();
        assert_eq!(cli.target, "https://example.com");
        assert!(!cli.windowed);
        assert_eq!(cli.selftest_ms, 0);
    }

    #[test]
    fn selftest_with_default_and_number() {
        assert_eq!(
            parse_args(&["/a.html".into(), "--selftest".into()])
                .unwrap()
                .selftest_ms,
            DEFAULT_SELFTEST_MS
        );
        assert_eq!(
            parse_args(&["/a.html".into(), "--selftest=900".into()])
                .unwrap()
                .selftest_ms,
            900
        );
        assert!(parse_args(&["/a.html".into(), "--selftest=soon".into()]).is_err());
    }

    #[test]
    fn preview_is_a_window_not_a_wallpaper() {
        let cli = parse_args(&["--preview".into(), "/a.html".into()]).unwrap();
        assert!(cli.preview && cli.windowed);
        assert!(!parse_args(&["/a.html".into()]).unwrap().preview);
    }

    #[test]
    fn help_is_not_parse_error() {
        assert_eq!(parse_args(&["--help".to_string()]), Err(USAGE.to_string()));
    }
}
