//! Windows theme import on REAL files: the live path of the «Install from
//! file» button (`ext_exec::install_from_file`) on a temporary profile.
//!
//! The regular tests convert our own CC0 files (`tests/data/windows_themes/`,
//! see the LICENSE there) and Wine's `aero.msstyles` (LGPL, read from the
//! system Wine when it is installed) with the live executor, without the
//! wallpaper upscaler and without touching the profile: a `.rxn` goes to a
//! scratch folder, its originals are checked, the source is removed and the
//! theme is converted again from the originals alone.
//!
//! `explore_samples` (ignored) is a local probe: it imports every file named
//! in `REXON_WIN_SAMPLES` (one path per line) into the current `HOME` and
//! prints what was installed. Run it only through a throwaway profile.

use rexon_core::imp_live::LiveImpIo;
use rexon_core::{ext_exec, ext_utils, importers as imp};
use serde_json::Value;
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/windows_themes")
        .join(name)
}

/// A fresh scratch folder whose path has a space and Cyrillic in it — the
/// names Windows themes arrive with.
fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("win import/{test} тест"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_tree(src: &Path, dest: &Path) {
    std::fs::create_dir_all(dest).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dest.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// Convert, keep the originals, unpack. Returns the unpacked package.
fn convert(
    src: &Path,
    out: &Path,
    run: impl FnOnce(&mut LiveImpIo, &str, &str) -> Result<String, imp::ImpError>,
) -> PathBuf {
    let mut io = LiveImpIo::new(None);
    let rxn = run(&mut io, &s(src), &s(out))
        .unwrap_or_else(|e| panic!("{}: {}", src.display(), e.message));
    assert!(io.io_err.is_none(), "{:?}", io.io_err);
    let with = imp::attach_windows_originals(&mut io, &s(src), &rxn)
        .unwrap_or_else(|e| panic!("originals: {}", e.message))
        .expect("a Windows import keeps originals");
    assert!(io.io_err.is_none(), "{:?}", io.io_err);
    unpack(Path::new(&with), &out.join("unpacked"))
}

fn unpack(rxn: &Path, dest: &Path) -> PathBuf {
    let _ = std::fs::remove_dir_all(dest);
    ext_utils::safe_zip_extract(rxn, dest).unwrap_or_else(|_| panic!("unpack {}", rxn.display()));
    dest.to_path_buf()
}

fn manifest(dir: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap()
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect()
}

/// Pretend the package came from converter 1 and convert it again from its
/// originals alone (the source is gone by then). Returns the new package.
fn retranslate(pkg: &Path, out: &Path) -> PathBuf {
    let mut m = manifest(pkg);
    m["windows_import"]["converter"] = 1.into();
    std::fs::write(
        pkg.join("manifest.json"),
        serde_json::to_string_pretty(&m).unwrap(),
    )
    .unwrap();
    assert!(imp::windows_import_retranslate_due(&m));
    let again = out.join("again");
    let rxn = rexon_core::imp_live::retranslate_windows_import(pkg, &again).unwrap();
    let dir = unpack(&rxn, &out.join("again-unpacked"));
    let m2 = manifest(&dir);
    assert!(
        !imp::windows_import_retranslate_due(&m2),
        "the new package is up to date"
    );
    dir
}

fn png_size(path: &Path) -> (u32, u32) {
    let b = std::fs::read(path).unwrap();
    assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n", "{}", path.display());
    (
        u32::from_be_bytes(b[16..20].try_into().unwrap()),
        u32::from_be_bytes(b[20..24].try_into().unwrap()),
    )
}

#[test]
fn themepack_cp1251_keeps_originals_once_and_converts_again() {
    let dir = scratch("themepack");
    let src = dir.join("Робот мини.themepack");
    std::fs::copy(data("robot-mini.themepack"), &src).unwrap();
    if !Path::new("/usr/bin/cabextract").exists() && !Path::new("/usr/bin/7z").exists() {
        eprintln!("SKIPPED: neither cabextract nor 7z is installed");
        return;
    }
    let pkg = convert(&src, &dir, |io, p, o| {
        imp::themepack_import_to_rxn(io, p, Some(o))
    });
    let m = manifest(&pkg);
    // The .theme is Windows-1251: the name must come out readable.
    assert_eq!(m["name"], "Робот Кириллица", "{m:#}");
    // The theme's own wallpaper (Wallpaper=…Robot 1.jpg) comes first.
    let first = pkg.join(m["wallpapers"][0]["file"].as_str().unwrap());
    assert_eq!(
        std::fs::read(first).unwrap(),
        std::fs::read(data("Моя тема/DesktopBackground/Robot 1.jpg")).unwrap()
    );

    let w = &m["windows_import"];
    assert_eq!(w["kind"], "themepack");
    assert_eq!(w["converter"], imp::windows_import_converter("themepack"));
    assert_eq!(w["source"], "Робот мини.themepack");
    let originals = strs(&w["originals"]);
    for want in [
        "robot1251.theme",
        "Cursors/Robot Busy.ani",
        "Icons/TrashFull.ico",
    ] {
        assert!(
            originals.iter().any(|o| o == want),
            "{want} not in {originals:?}"
        );
        assert!(pkg.join("originals").join(want).is_file());
    }
    // Wallpapers are stored once: links, not copies.
    let links = w["links"].as_object().unwrap();
    assert_eq!(links.len(), 2, "{links:?}");
    assert!(!pkg.join("originals/DesktopBackground").exists());
    assert!(strs(&w["skipped"]).is_empty());

    std::fs::remove_file(&src).unwrap();
    let again = retranslate(&pkg, &dir);
    let m2 = manifest(&again);
    assert_eq!(m2["id"], m["id"]);
    assert_eq!(m2["name"], m["name"]);
    assert_eq!(m2["wallpapers"], m["wallpapers"]);
    assert_eq!(
        m2["windows_import"]["originals"],
        m["windows_import"]["originals"]
    );
    assert_eq!(m2["windows_import"]["links"], m["windows_import"]["links"]);
    for f in m2["wallpapers"].as_array().unwrap() {
        let f = f["file"].as_str().unwrap();
        assert_eq!(
            std::fs::read(again.join(f)).unwrap(),
            std::fs::read(pkg.join(f)).unwrap(),
            "{f}"
        );
    }
}

#[test]
fn icon_file_gives_every_size_and_converts_again() {
    let dir = scratch("ico");
    let src = dir.join("Robot Folder.ico");
    std::fs::copy(data("Robot Folder.ico"), &src).unwrap();
    let pkg = convert(&src, &dir, |io, p, o| {
        imp::icon_import_to_rxn(io, p, "", Some(o))
    });
    let m = manifest(&pkg);
    assert_eq!(m["name"], "Robot Folder", "the name keeps its case: {m:#}");
    let pngs: Vec<PathBuf> = walk(&pkg.join("data"))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "png"))
        .collect();
    for size in [16u32, 32, 48, 256] {
        let p = pngs
            .iter()
            .find(|p| p.to_string_lossy().contains(&format!("/{size}x{size}/")))
            .unwrap_or_else(|| panic!("no {size}px icon in {pngs:?}"));
        assert_eq!(png_size(p), (size, size), "{}", p.display());
    }
    let preview = pkg.join("preview.png");
    assert_eq!(png_size(&preview), (620, 348));
    assert_eq!(
        strs(&m["windows_import"]["originals"]),
        ["Robot Folder.ico"]
    );

    std::fs::remove_file(&src).unwrap();
    let again = retranslate(&pkg, &dir);
    assert_eq!(manifest(&again)["id"], m["id"]);
    let a: Vec<String> = walk(&again.join("data"))
        .iter()
        .map(|p| s(p.strip_prefix(&again).unwrap()))
        .collect();
    let b: Vec<String> = pngs
        .iter()
        .map(|p| s(p.strip_prefix(&pkg).unwrap()))
        .collect();
    for f in &b {
        assert!(a.contains(f), "{f} lost on the second conversion: {a:?}");
    }
}

#[test]
fn damaged_icon_is_refused_not_installed_empty() {
    let dir = scratch("broken-ico");
    let mut io = LiveImpIo::new(None);
    let err = imp::icon_import_to_rxn(&mut io, &s(&data("truncated.ico")), "", Some(&s(&dir)))
        .unwrap_err();
    assert!(err.message.contains("truncated.ico"), "{}", err.message);
    assert!(
        std::fs::read_dir(&dir).unwrap().next().is_none(),
        "no package is left behind"
    );
}

#[test]
fn loose_theme_takes_only_its_own_pictures_and_converts_again() {
    let dir = scratch("theme");
    let theme_dir = dir.join("Моя тема");
    copy_tree(&data("Моя тема"), &theme_dir);
    // A stranger picture in a neighbouring folder: a .theme saved into
    // Downloads must not sweep it up.
    std::fs::create_dir_all(theme_dir.join("Чужое")).unwrap();
    std::fs::write(theme_dir.join("Чужое/photo.jpg"), vec![0xffu8; 200_000]).unwrap();
    let src = theme_dir.join("Моя тема.theme");
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let pkg = convert(&src, &out, |io, p, o| {
        imp::theme_file_import_to_rxn(io, p, Some(o))
    });
    let m = manifest(&pkg);
    assert_eq!(m["name"], "Моя тема");
    assert_eq!(m["wallpapers"].as_array().unwrap().len(), 2, "{m:#}");
    let w = &m["windows_import"];
    assert_eq!(strs(&w["originals"]), ["Моя тема.theme"]);
    assert_eq!(w["links"].as_object().unwrap().len(), 2);

    std::fs::remove_dir_all(&theme_dir).unwrap();
    let again = retranslate(&pkg, &out);
    let m2 = manifest(&again);
    assert_eq!(m2["id"], m["id"]);
    assert_eq!(m2["wallpapers"], m["wallpapers"]);
}

#[test]
fn wine_msstyles_reads_without_icoutils_and_converts_again() {
    let wine = Path::new("/usr/lib/wine/x86_64-windows/aero.msstyles");
    if !wine.is_file() {
        eprintln!("SKIPPED: Wine's aero.msstyles is not installed");
        return;
    }
    let dir = scratch("msstyles");
    let src = dir.join("aero.msstyles");
    std::fs::copy(wine, &src).unwrap();
    let pkg = convert(&src, &dir, |io, p, o| {
        imp::msstyles_import_to_rxn(io, p, Some(o))
    });
    let m = manifest(&pkg);
    let files: Vec<String> = walk(&pkg.join("data")).iter().map(|p| s(p)).collect();
    for part in ["window-close.png", "window-titlebar.png", "gtk-3.0/gtk.css"] {
        assert!(
            files.iter().any(|f| f.ends_with(part)),
            "{part} not in {files:?}"
        );
    }
    assert_eq!(strs(&m["windows_import"]["originals"]), ["aero.msstyles"]);

    std::fs::remove_file(&src).unwrap();
    let again = retranslate(&pkg, &dir);
    assert_eq!(manifest(&again)["id"], m["id"]);
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p);
        }
    }
    out.sort();
    out
}

fn tree(dir: &Path, out: &mut Vec<String>, base: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let rel = p.strip_prefix(base).unwrap_or(&p).display().to_string();
        let meta = std::fs::symlink_metadata(&p).unwrap();
        if meta.file_type().is_symlink() {
            out.push(format!(
                "{rel} -> {}",
                std::fs::read_link(&p).unwrap().display()
            ));
        } else if meta.is_dir() {
            tree(&p, out, base);
        } else {
            out.push(format!("{rel} ({} B)", meta.len()));
        }
    }
}

#[test]
#[ignore = "local probe: needs REXON_WIN_SAMPLES and a throwaway HOME"]
fn explore_samples() {
    let Ok(list) = std::env::var("REXON_WIN_SAMPLES") else {
        return;
    };
    let home = PathBuf::from(std::env::var("HOME").unwrap());
    assert!(
        home.to_string_lossy().contains("windows-themes"),
        "HOME is not a throwaway profile: {home:?}"
    );
    for sample in list.lines().filter(|l| !l.trim().is_empty()) {
        println!("=== {sample}");
        let before: Vec<String> = {
            let mut v = Vec::new();
            tree(&home, &mut v, &home);
            v
        };
        match ext_exec::install_from_file(sample) {
            Ok(done) => {
                println!("OK name={:?} notes={:?}", done.name, done.notes);
            }
            Err(e) => println!("ERR {e}"),
        }
        let mut after = Vec::new();
        tree(&home, &mut after, &home);
        for line in after.iter().filter(|l| !before.contains(l)) {
            println!("  + {line}");
        }
    }
}
