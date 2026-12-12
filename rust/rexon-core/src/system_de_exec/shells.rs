//! Executor of the "compositor + shell" bundle (step 3 of shell support).
//!
//! Decisions live in [`crate::shell_bundle`]; here is only the order of steps
//! on top of the same [`DeOpsIo`] the desktop install uses. Packages go THE
//! SAME way as in the whole product: `system_plan::install_plan` (the named
//! helper `rexon-pkg-helper`, one password per session) and the desktop
//! executor's `pkg_remove` with its safeguards. No package manager commands
//! of our own here.
//!
//! ⭐ Reversibility: «Remove» takes out exactly our managed block (the shared
//! helper `compositor_autostart::remove_text`): the file comes back bit for
//! bit, and a file we created is deleted. The compositor itself is not touched.

use super::*;
use crate::compositor_autostart::TextEdit;
use crate::shell_bundle as sb;
use crate::system::DesktopShell;

fn installing_packages(list: &str) -> String {
    // TRANSLATORS: %1 is a list of package names.
    trf("📦 Installing packages: %1", &[&list])
}

fn removing_packages(list: &str) -> String {
    // TRANSLATORS: %1 is a list of package names.
    trf("🗑️ Removing packages: %1", &[&list])
}

fn adding_autostart(shell: &str, wm: &str) -> String {
    // TRANSLATORS: %1 is a desktop shell, %2 a compositor (niri, sway…).
    trf("📝 Adding %1 to the startup of %2", &[&shell, &wm])
}

fn removing_autostart(shell: &str, wm: &str) -> String {
    // TRANSLATORS: %1 is a desktop shell, %2 a compositor.
    trf("📝 Taking %1 out of the startup of %2", &[&shell, &wm])
}

fn shell_installed(shell: &str, wm: &str) -> String {
    // TRANSLATORS: %1 is a desktop shell, %2 a compositor.
    trf("✅ %1 is set up for %2", &[&shell, &wm])
}

fn shell_removed(shell: &str, wm: &str) -> String {
    // TRANSLATORS: %1 is a desktop shell, %2 a compositor that stays installed.
    trf("✅ %1 is removed — %2 stays as it was", &[&shell, &wm])
}

fn config_write_failed(path: &str, why: &str) -> String {
    trf("Couldn't change the settings file %1: %2", &[&path, &why])
}

fn config_rejected(wm: &str) -> String {
    // TRANSLATORS: %1 is a compositor.
    trf(
        "%1 didn't accept its settings file after the change — Rexon put the file back as it was.",
        &[&wm],
    )
}

fn no_config(wm: &str) -> String {
    // TRANSLATORS: %1 is a compositor.
    trf(
        "%1 has no settings file yet. Log in to %1 once — it creates the file itself — and install the shell again.",
        &[&wm],
    )
}

fn config_refused(path: &str, why: &str) -> String {
    // TRANSLATORS: %1 is a settings file path, %2 the reason.
    trf("Couldn't add the startup line to %1: %2.", &[&path, &why])
}

fn shell_not_set_up(shell: &str, wm: &str) -> String {
    trf(
        // TRANSLATORS: %1 is a desktop shell, %2 a compositor.
        "%1 isn't set up for %2 yet — install it first.",
        &[&shell, &wm],
    )
}

fn marker_failed(why: &str) -> String {
    trf("Couldn't remember which shell to start: %1", &[&why])
}

fn running_shell_hint(shell: &str) -> String {
    // TRANSLATORS: %1 is a desktop shell.
    trf("%1 keeps running until you log out.", &[&shell])
}

impl<'a, IO: DeOpsIo + ?Sized> DeOpsExec<'a, IO> {
    fn state_home(&self) -> Option<String> {
        self.env_opt("XDG_STATE_HOME")
    }

    fn wm_name(wm: &str) -> &'static str {
        system::DE_META
            .iter()
            .find(|m| m.id == wm)
            .map(|m| m.display_name)
            .unwrap_or("")
    }

    /// Compositor mode `wm`: `Some(shell)` means log in with this shell (its mark
    /// is put, the marks of others are removed), `None` means the desktop on its
    /// own (all marks are removed). A missing mark is not touched at all: for a
    /// compositor without shells, switching does not take a single extra step.
    pub(super) fn set_shell_mode(&self, wm: &str, shell: Option<DesktopShell>) -> Step<()> {
        if !sb::SHELL_WMS.contains(&wm) {
            return Ok(());
        }
        let home = self.home();
        let state = self.state_home();
        for s in DesktopShell::all() {
            let marker = sb::marker_path(wm, *s, &home, state.as_deref());
            if Some(*s) == shell {
                if self.io.is_file(&marker) {
                    continue;
                }
                let dir = sb::marker_dir(&home, state.as_deref());
                self.io
                    .make_dirs(&dir)
                    .and_then(|_| self.io.write_text(&marker, ""))
                    .map_err(|e| Stop::Failed(marker_failed(&e)))?;
            } else if self.io.is_file(&marker) {
                self.io.remove_file(&marker);
            }
        }
        Ok(())
    }

    fn wm_ready(&self, wm: &str) -> bool {
        let bins = system::de_installed_binaries(wm);
        !bins.is_empty() && bins.iter().all(|b| self.io.which(b))
    }

    /// Config check by the compositor itself (the same argv as the cursor
    /// write). `None`: nothing to check with.
    fn wm_config_valid(&self, wm: &str, path: &str) -> Option<bool> {
        let cw = crate::themes::CursorWm::from_de(wm)?;
        let mut argv =
            crate::themes::wm_cursor_config_plan(cw, "default", None, &self.home(), None).validate;
        if !argv.first().is_some_and(|b| self.io.which(b)) {
            return None;
        }
        argv.push(path.to_string());
        Some(self.io.run(&argv, Some(30), true).rc() == Some(0))
    }

    /// Install the missing shell packages with the product's common plan.
    fn shell_pkg_install(&self, family: PkgFamily, packages: &[String]) -> Step<()> {
        // The PackageKit way when the core chose it (`crate::packagekit`).
        if let Some(service) = self.packagekit() {
            if crate::packagekit::group_names(packages).is_empty() {
                return self.pk_install(service, packages, false);
            }
        }
        let ip = plan::install_plan(
            family,
            packages,
            false,
            None,
            self.sys.pkg_helper_available(),
        )
        .map_err(Stop::Failed)?;
        if let Some((ok, msg)) = ip.early_result {
            return if ok { Ok(()) } else { Err(Stop::Failed(msg)) };
        }
        let (free, msg) = self.wait_pkg_lock(&self.io.pkg_lock_paths(family), 300)?;
        if !free {
            return Err(Stop::Failed(msg));
        }
        for step in &ip.steps {
            if let PlanStep::Run { id, cmd, .. } = step {
                self.point_of_no_return()?;
                // Install from the shell table goes through the window's privilege session;
                // without it (or if the step is not root) the old plan command is used.
                let session = (*id == plan::RunStepId::PkgInstall
                    && cmd.argv.first().map(String::as_str) == Some("pkexec"))
                .then(|| PrivOp::PkgInstall {
                    family,
                    packages: packages.to_vec(),
                    source: PkgSource::Shell,
                })
                .and_then(|op| self.io.run_priv(&op, &[], None));
                let r =
                    session.unwrap_or_else(|| self.io.run(&cmd.argv, cmd.timeout_secs, cmd.lang_c));
                if r.rc() == Some(0) {
                    continue;
                }
                let text = format!("{}{}", r.stdout, r.stderr);
                if r.returncode == Some(126) || text.contains("Not authorized") {
                    return Err(Stop::Failed(ip.sudo_hint.clone()));
                }
                return Err(Stop::Failed(run_why(&r)));
            }
        }
        Ok(())
    }

    /// Install a shell into a compositor: packages (if missing) and the
    /// autostart line as a managed block.
    pub fn shell_install(&self, wm: &str, shell: DesktopShell) -> DeOpOutcome {
        let result = self.shell_install_steps(wm, shell);
        self.finish(result)
    }

    fn shell_install_steps(&self, wm: &str, shell: DesktopShell) -> Step<String> {
        let name = Self::wm_name(wm);
        if name.is_empty() {
            return Err(Stop::Failed(unknown_de_message(wm)));
        }
        self.set_cancellable(true);
        // Refusals come before the first side effect and before the password.
        if let Some(reason) = dc::SteamOsBlock::Desktops.on(self.on_steamos()) {
            return Err(Stop::Failed(reason));
        }
        if !self.wm_ready(wm) {
            return Err(Stop::Failed(sb::install_desktop_first(name)));
        }
        let family = self.sys.family();
        let packages = sb::packages(shell, wm, family)
            .map_err(|u| Stop::Failed(sb::unavailable_text(u, shell, name)))?;
        let home = self.home();
        let cfg = self.env_opt("XDG_CONFIG_HOME");
        let state = self.state_home();
        let read = |p: &str| self.io.read_text(p);
        let edit = sb::enable_plan(wm, shell, &home, cfg.as_deref(), state.as_deref(), &read);
        match &edit {
            sb::EnablePlan::NoConfig => return Err(Stop::Failed(no_config(name))),
            sb::EnablePlan::Refused { path, reason } => {
                return Err(Stop::Failed(config_refused(path, &reason.text())))
            }
            _ => {}
        }
        self.checkpoint()?;

        let missing: Vec<String> = packages
            .iter()
            .filter(|p| !self.sys.is_pkg_installed(p))
            .map(|p| p.to_string())
            .collect();
        if !missing.is_empty() {
            self.emit(
                "install",
                &installing_packages(&missing.join(" ")),
                Some(0.10),
            );
            self.shell_pkg_install(family, &missing)?;
        }
        self.set_cancellable(false);

        self.emit("config", &adding_autostart(shell.label(), name), Some(0.85));
        if let sb::EnablePlan::Write {
            path,
            content,
            created,
        } = edit
        {
            let before = if created {
                None
            } else {
                self.io.read_text(&path)
            };
            let was_valid = match &before {
                Some(_) => self.wm_config_valid(wm, &path),
                None => None,
            };
            if let Some(dir) = std::path::Path::new(&path)
                .parent()
                .and_then(|d| d.to_str())
            {
                self.io
                    .make_dirs(dir)
                    .map_err(|e| Stop::Failed(config_write_failed(&path, &e)))?;
            }
            self.io
                .write_text(&path, &content)
                .map_err(|e| Stop::Failed(config_write_failed(&path, &e)))?;
            // The config was valid (or created by us), and after the edit the
            // compositor rejects it: put it back as it was.
            let must_hold = created || was_valid == Some(true);
            if must_hold && self.wm_config_valid(wm, &path) == Some(false) {
                match before {
                    Some(text) => {
                        let _ = self.io.write_text(&path, &text);
                    }
                    None => self.io.remove_file(&path),
                }
                return Err(Stop::Failed(config_rejected(name)));
            }
        }
        self.emit("done", &shell_installed(shell.label(), name), Some(1.0));
        Ok(de_progress::MSG_OK.to_string())
    }

    /// «Switch» on a shell: the mode mark and logging into the compositor with it.
    pub fn shell_switch(&self, wm: &str, shell: DesktopShell, current_de: &str) -> DeOpOutcome {
        let result = self.shell_switch_steps(wm, shell, current_de);
        self.finish(result)
    }

    fn shell_switch_steps(&self, wm: &str, shell: DesktopShell, current_de: &str) -> Step<String> {
        let name = Self::wm_name(wm);
        if name.is_empty() {
            return Err(Stop::Failed(unknown_de_message(wm)));
        }
        let home = self.home();
        let cfg = self.env_opt("XDG_CONFIG_HOME");
        let read = |p: &str| self.io.read_text(p);
        if !self.io.which(sb::binary(shell))
            || !sb::block_installed(wm, shell, &home, cfg.as_deref(), &read)
        {
            return Err(Stop::Failed(shell_not_set_up(shell.label(), name)));
        }
        if current_de != wm {
            // The usual desktop switch path (copies, default applications, logout),
            // but the mark is put instead of removed.
            return self.switch_steps_with(wm, current_de, Some(shell));
        }
        // We are already in this compositor: log back into it with the shell.
        self.set_cancellable(true);
        self.point_of_no_return()?;
        self.set_shell_mode(wm, Some(shell))?;
        self.emit("done", &logout_message(), Some(1.0));
        self.logout_session()
    }

    /// «Remove» on a shell: its packages (if nobody else needs them), the mark
    /// and exactly our block in the config. The compositor stays.
    pub fn shell_remove(&self, wm: &str, shell: DesktopShell, current_de: &str) -> DeOpOutcome {
        let result = self.shell_remove_steps(wm, shell, current_de);
        self.finish(result)
    }

    fn shell_remove_steps(&self, wm: &str, shell: DesktopShell, current_de: &str) -> Step<String> {
        let name = Self::wm_name(wm);
        if name.is_empty() {
            return Err(Stop::Failed(unknown_de_message(wm)));
        }
        if let Some(reason) = dc::SteamOsBlock::Desktops.on(self.on_steamos()) {
            return Err(Stop::Failed(reason));
        }
        self.set_cancellable(true);
        let family = self.sys.family();
        let home = self.home();
        let cfg = self.env_opt("XDG_CONFIG_HOME");
        let read = |p: &str| self.io.read_text(p);
        let edit = sb::disable_plan(wm, shell, &home, cfg.as_deref(), &read);
        // Who else holds this shell: they still need its shared packages.
        let still: Vec<&str> = sb::SHELL_WMS
            .iter()
            .copied()
            .filter(|other| *other != wm)
            .filter(|other| sb::block_installed(other, shell, &home, cfg.as_deref(), &read))
            .collect();
        let packages: Vec<String> = sb::packages_to_remove(shell, wm, family, &still)
            .into_iter()
            .filter(|p| self.sys.is_pkg_installed(p))
            .map(str::to_string)
            .collect();
        self.checkpoint()?;

        // Packages first: a refused password changes nothing.
        if !packages.is_empty() {
            self.emit(
                "remove",
                &removing_packages(&packages.join(" ")),
                Some(0.10),
            );
            let keep = system::current_desktop_keep(
                family,
                current_de,
                self.sys.active_login_manager_opt().as_deref(),
            );
            let (ok, message) = self.pkg_remove(family, &packages, &keep)?;
            if !ok {
                return Err(Stop::Failed(message));
            }
        }
        self.set_cancellable(false);

        self.emit(
            "config",
            &removing_autostart(shell.label(), name),
            Some(0.85),
        );
        let marker = sb::marker_path(wm, shell, &home, self.state_home().as_deref());
        let was_on = self.io.is_file(&marker);
        if was_on {
            self.io.remove_file(&marker);
        }
        match edit.edit {
            TextEdit::Unchanged => {}
            TextEdit::Delete => self.io.remove_file(&edit.path),
            TextEdit::Write(content) => {
                self.io
                    .write_text(&edit.path, &content)
                    .map_err(|e| Stop::Failed(config_write_failed(&edit.path, &e)))?;
            }
        }
        if was_on && current_de == wm {
            self.note(&running_shell_hint(shell.label()));
        }
        self.emit("done", &shell_removed(shell.label(), name), Some(1.0));
        Ok(de_progress::MSG_OK.to_string())
    }
}

/// Install a shell on the live machine in one call.
pub fn shell_install_live(
    sink: Arc<dyn DeOpSink>,
    cancel: CancelToken,
    wm: &str,
    shell: DesktopShell,
) -> DeOpOutcome {
    let io = LiveDeOpsIo::new();
    DeOpsExec::new(&io, sink, cancel).shell_install(wm, shell)
}

/// Log into a compositor with a shell on the live machine.
pub fn shell_switch_live(
    sink: Arc<dyn DeOpSink>,
    cancel: CancelToken,
    wm: &str,
    shell: DesktopShell,
    current_de: &str,
) -> DeOpOutcome {
    let io = LiveDeOpsIo::new();
    DeOpsExec::new(&io, sink, cancel).shell_switch(wm, shell, current_de)
}

/// Remove a shell on the live machine.
pub fn shell_remove_live(
    sink: Arc<dyn DeOpSink>,
    cancel: CancelToken,
    wm: &str,
    shell: DesktopShell,
    current_de: &str,
) -> DeOpOutcome {
    let io = LiveDeOpsIo::new();
    DeOpsExec::new(&io, sink, cancel).shell_remove(wm, shell, current_de)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{healthy, out, FakeIo, Recorder};
    use super::*;

    const NIRI_CFG: &str = "/home/t/.config/niri/config.kdl";
    const NIRI_TEXT: &str = "input {\n    keyboard { }\n}\nspawn-at-startup \"waybar\"";
    const MARKER: &str = "/home/t/.local/state/rexon/shells/niri-noctalia";

    /// Machine: Arch, niri and sway installed, the niri config exists.
    /// `installed` is which packages are already installed (`pacman -Q` answer).
    fn machine(installed: &'static [&'static str]) -> FakeIo {
        let mut io = FakeIo::arch(Box::new(move |argv: &[String]| {
            let a: Vec<&str> = argv.iter().map(String::as_str).collect();
            match a.as_slice() {
                ["pacman", "-Q", p] if installed.contains(p) => out(0, &format!("{p} 1.0-1\n"), ""),
                _ => healthy(argv),
            }
        }));
        for b in ["niri", "sway", "noctalia", "dms"] {
            if b == "noctalia" || b == "dms" {
                if installed
                    .iter()
                    .any(|p| p.starts_with(if b == "dms" { "dux-shell" } else { b }))
                {
                    io.bins.insert(b.to_string());
                }
            } else {
                io.bins.insert(b.to_string());
            }
        }
        io.files
            .borrow_mut()
            .insert(NIRI_CFG.to_string(), NIRI_TEXT.to_string());
        io
    }

    fn exec(io: &FakeIo) -> (DeOpsExec<'_, FakeIo>, Arc<Recorder>) {
        let rec = Arc::new(Recorder::default());
        let sink: Arc<dyn DeOpSink> = rec.clone();
        (DeOpsExec::new(io, sink, CancelToken::new()), rec)
    }

    /// Install: one package manager run the same way as in the whole product,
    /// and exactly our block in the niri config. The `dms.service` unit and
    /// `systemctl --user enable` are not touched at all.
    #[test]
    fn install_puts_packages_and_one_block() {
        crate::i18n::set_language(Some(crate::i18n::SOURCE_LANGUAGE));
        let io = machine(&[]);
        let (ex, rec) = exec(&io);
        let outcome = ex.shell_install("niri", DesktopShell::Noctalia);
        assert!(outcome.ok, "{outcome:?}");
        let runs = io.runs();
        let pkexec: Vec<_> = runs.iter().filter(|r| r.starts_with("pkexec")).collect();
        assert_eq!(
            pkexec,
            vec!["pkexec pacman -S --needed --noconfirm noctalia"],
            "{runs:#?}"
        );
        assert!(!runs.iter().any(|r| r.contains("systemctl")), "{runs:#?}");
        let text = io.files.borrow().get(NIRI_CFG).cloned().unwrap();
        assert!(text.starts_with(NIRI_TEXT), "{text}");
        assert!(
            text.contains(&format!(
                "spawn-at-startup \"sh\" \"-c\" \"test -e {MARKER} && exec noctalia\""
            )),
            "{text}"
        );
        // Only «Switch» puts the mark: installing does not change the mode.
        assert!(!io.files.borrow().contains_key(MARKER));
        assert_eq!(rec.stages().last().map(String::as_str), Some("done"));
    }

    /// B9: there is a privilege session, so the shell packages go to the helper
    /// by the shell table (`Shell`), and its names pass; no `pkexec`.
    #[test]
    fn install_goes_through_privilege_session() {
        let mut io = machine(&[]);
        io.session = Some(out(0, "", ""));
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("niri", DesktopShell::Noctalia).ok);
        assert!(
            !io.runs().iter().any(|r| r.starts_with("pkexec")),
            "{:#?}",
            io.runs()
        );
        let ops = io.priv_ops.borrow();
        let [PrivOp::PkgInstall {
            family: PkgFamily::Arch,
            packages,
            source: PkgSource::Shell,
        }] = ops.as_slice()
        else {
            panic!("{ops:?}");
        };
        assert_eq!(packages, &vec!["noctalia".to_string()]);
        assert!(crate::privilege::validate::check_install(
            PkgFamily::Arch,
            packages,
            crate::privilege::validate::InstallSource::Shell
        )
        .is_ok());
    }

    /// The package is already installed: no password is asked at all.
    #[test]
    fn install_without_missing_packages_asks_no_password() {
        let io = machine(&["noctalia"]);
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("niri", DesktopShell::Noctalia).ok);
        assert!(
            !io.runs().iter().any(|r| r.starts_with("pkexec")),
            "{:#?}",
            io.runs()
        );
    }

    /// DMS under sway (Dux Shell 2.x runs there): the one `dux-shell` package
    /// goes to the package helper, not a refusal.
    #[test]
    fn dms_for_sway_installs_dux_shell() {
        let mut io = machine(&[]);
        io.session = Some(out(0, "", ""));
        io.files.borrow_mut().insert(
            "/home/t/.config/sway/config".to_string(),
            "bindsym $mod+q kill\n".to_string(),
        );
        let (ex, _rec) = exec(&io);
        let outcome = ex.shell_install("sway", DesktopShell::DankMaterialShell);
        let ops = io.priv_ops.borrow();
        let [PrivOp::PkgInstall { packages, .. }] = ops.as_slice() else {
            panic!("{ops:?} {}", outcome.message);
        };
        assert_eq!(packages, &vec!["dux-shell".to_string()]);
        assert!(crate::privilege::validate::check_install(
            PkgFamily::Arch,
            packages,
            crate::privilege::validate::InstallSource::Shell
        )
        .is_ok());
    }

    /// No compositor: «install the desktop first», no password.
    #[test]
    fn missing_compositor_is_refused() {
        crate::i18n::set_language(Some(crate::i18n::SOURCE_LANGUAGE));
        let mut io = machine(&[]);
        io.bins.remove("niri");
        let (ex, _rec) = exec(&io);
        let outcome = ex.shell_install("niri", DesktopShell::Noctalia);
        assert!(!outcome.ok);
        assert_eq!(outcome.message, sb::install_desktop_first("niri"));
        assert!(io.runs().iter().all(|r| !r.starts_with("pkexec")));
    }

    /// The compositor rejected the config after the edit: the file comes back bit for bit.
    #[test]
    fn rejected_config_is_rolled_back() {
        let io = FakeIo::arch(Box::new(|argv: &[String]| {
            let a: Vec<&str> = argv.iter().map(String::as_str).collect();
            match a.as_slice() {
                ["pacman", "-Q", "noctalia"] => out(0, "noctalia 5.2\n", ""),
                // Before the edit the config is valid, after it, not.
                ["niri", "validate", "--config", _] => out(
                    if VALIDATED.fetch_add(1, Ordering::SeqCst) == 0 {
                        0
                    } else {
                        1
                    },
                    "",
                    "",
                ),
                _ => healthy(argv),
            }
        }));
        static VALIDATED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let mut io = io;
        io.bins.insert("niri".into());
        io.bins.insert("noctalia".into());
        io.files
            .borrow_mut()
            .insert(NIRI_CFG.to_string(), NIRI_TEXT.to_string());
        let (ex, _rec) = exec(&io);
        let outcome = ex.shell_install("niri", DesktopShell::Noctalia);
        assert!(!outcome.ok, "{outcome:?}");
        assert_eq!(
            io.files.borrow().get(NIRI_CFG).map(String::as_str),
            Some(NIRI_TEXT)
        );
    }

    /// Full circle: install → switch → «Switch» on the desktop itself → remove.
    /// The config comes back bit for bit, the mark is removed, the package is
    /// removed with one command.
    #[test]
    fn full_cycle_is_reversible_bit_for_bit() {
        let io = machine(&["noctalia"]);
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("niri", DesktopShell::Noctalia).ok);
        let installed = io.files.borrow().get(NIRI_CFG).cloned().unwrap();
        assert_ne!(installed, NIRI_TEXT);

        // We are in sway → the usual desktop switch, but with the mark.
        let r = ex.shell_switch("niri", DesktopShell::Noctalia, "sway");
        assert!(
            io.files.borrow().contains_key(MARKER),
            "{r:?} {:#?}",
            io.calls.borrow()
        );

        // The plain «Switch» on niri removes the mark.
        let _ = ex.switch_de("niri", "sway");
        assert!(!io.files.borrow().contains_key(MARKER));

        // Already in niri: «Switch» on the shell means the mark and logout.
        let _ = ex.shell_switch("niri", DesktopShell::Noctalia, "niri");
        assert!(io.files.borrow().contains_key(MARKER));

        let outcome = ex.shell_remove("niri", DesktopShell::Noctalia, "niri");
        assert!(outcome.ok, "{outcome:?}");
        assert_eq!(
            io.files.borrow().get(NIRI_CFG).map(String::as_str),
            Some(NIRI_TEXT)
        );
        assert!(!io.files.borrow().contains_key(MARKER));
        let removes: Vec<_> = io
            .runs()
            .into_iter()
            .filter(|r| r.contains("-Rns"))
            .collect();
        assert_eq!(removes.len(), 1, "{:#?}", io.runs());
        assert!(removes[0].ends_with("noctalia"), "{removes:?}");
    }

    /// DMS installed by an earlier Rexon (`dms-shell` + `dms-shell-niri`, before
    /// Dux Shell): «Remove» uninstalls those, not only the config line.
    #[test]
    fn remove_takes_old_dms_packages() {
        let mut io = machine(&["dms-shell", "dms-shell-niri"]);
        io.bins.insert("dms".to_string());
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("niri", DesktopShell::DankMaterialShell).ok);
        let outcome = ex.shell_remove("niri", DesktopShell::DankMaterialShell, "kde");
        assert!(outcome.ok, "{outcome:?}");
        let removes: Vec<_> = io
            .runs()
            .into_iter()
            .filter(|r| r.contains("-Rns"))
            .collect();
        assert_eq!(removes.len(), 1, "{:#?}", io.runs());
        assert!(
            removes[0].ends_with("dms-shell-niri dms-shell"),
            "{removes:?}"
        );
    }

    /// The shell is installed both in niri and in sway: «Remove» from niri does
    /// not remove the shared package and does not touch the sway config.
    #[test]
    fn remove_keeps_package_used_by_another_desktop() {
        let io = machine(&["noctalia"]);
        let sway_cfg = "/home/t/.config/sway/config";
        io.files
            .borrow_mut()
            .insert(sway_cfg.to_string(), "bindsym $mod+q kill\n".to_string());
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("niri", DesktopShell::Noctalia).ok);
        assert!(ex.shell_install("sway", DesktopShell::Noctalia).ok);
        let sway_with = io.files.borrow().get(sway_cfg).cloned().unwrap();
        assert!(ex.shell_remove("niri", DesktopShell::Noctalia, "kde").ok);
        assert!(
            !io.runs().iter().any(|r| r.contains("-Rns")),
            "{:#?}",
            io.runs()
        );
        assert_eq!(io.files.borrow().get(sway_cfg), Some(&sway_with));
    }

    /// sway without a personal config: the file is created with an `include` of
    /// the system one, and «Remove» deletes it: the machine is as before us.
    #[test]
    fn sway_file_created_by_us_is_deleted_on_remove() {
        let io = machine(&["noctalia"]);
        io.files
            .borrow_mut()
            .insert("/etc/sway/config".to_string(), "# system\n".to_string());
        let path = "/home/t/.config/sway/config";
        let (ex, _rec) = exec(&io);
        assert!(ex.shell_install("sway", DesktopShell::Noctalia).ok);
        let text = io.files.borrow().get(path).cloned().unwrap();
        assert!(text.contains("include /etc/sway/config"), "{text}");
        assert!(ex.shell_remove("sway", DesktopShell::Noctalia, "kde").ok);
        assert!(!io.files.borrow().contains_key(path));
    }

    /// Switching WITHOUT shells takes no extra steps: no writes, no removal of
    /// marks that do not exist.
    #[test]
    fn plain_switch_without_shells_touches_no_markers() {
        let io = machine(&[]);
        let (ex, _rec) = exec(&io);
        let _ = ex.switch_de("niri", "kde");
        assert!(
            !io.calls.borrow().iter().any(|c| c.contains("rexon/shells")),
            "{:#?}",
            io.calls.borrow()
        );
    }
}
