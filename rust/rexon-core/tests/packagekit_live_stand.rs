//! Stand for the PackageKit way on a REAL machine with the service: the live
//! `install_de_packages_live` / `remove_de_live` with the live executor and
//! the live D-Bus client (`rexon_core::packagekit::LivePackageKit`).
//!
//! ⛔ It installs and removes real packages, so it runs ONLY when asked:
//! `REXON_PK_STAND=1`, and only on a disposable machine (a VM of the robot's
//! stand). Anywhere else, the regular `cargo test-core` included, it says
//! «НЕ ПРОВЕРЕНО» and passes without touching the bus.
//!
//! Knobs:
//!   * `REXON_PK_STAND_DE` — the desktop id (default `sway`: small, no comps
//!     groups on Fedora);
//!   * `REXON_PK_STAND_OP` — `install` (default), `remove`, or `audit`: ask
//!     the service to resolve the set of EVERY desktop for this family and
//!     print the names its repositories do not have (stale names of the
//!     database break the native way too); changes nothing;
//!   * `REXON_PK_STAND_EXPECT` — `ok` (default) or `fail`: a run as a user
//!     without a password window must fail with the password text, not hang.
//!
//! Every progress line goes to stdout, so the run is the journal.

use std::sync::Arc;

use rexon_core::packagekit::{self as pk, PkTransport};
use rexon_core::system_de_exec as dx;
use rexon_core::utils;

struct PrintSink;

impl dx::DeOpSink for PrintSink {
    fn progress(&self, stage: &str, message: &str, fraction: Option<f64>) {
        let bar = fraction.map_or(String::from("    "), |f| format!("{:3.0}%", f * 100.0));
        println!("[{bar}] {stage}: {message}");
    }
    fn cancellable(&self, allowed: bool) {
        println!("[    ] (cancellable: {allowed})");
    }
}

#[test]
fn packagekit_live_stand() {
    if std::env::var("REXON_PK_STAND").as_deref() != Ok("1") {
        eprintln!("НЕ ПРОВЕРЕНО: живой стенд PackageKit запускается только с REXON_PK_STAND=1 на одноразовой машине");
        return;
    }
    let de = std::env::var("REXON_PK_STAND_DE").unwrap_or_else(|_| "sway".to_string());
    let op = std::env::var("REXON_PK_STAND_OP").unwrap_or_else(|_| "install".to_string());
    let expect_ok = std::env::var("REXON_PK_STAND_EXPECT").as_deref() != Ok("fail");
    // The desktop the session runs (what removal must leave alone).
    let current = std::env::var("REXON_PK_STAND_CURRENT").unwrap_or_else(|_| "gnome".to_string());

    let service = pk::LivePackageKit::connect();
    let answers = service.as_ref().is_some_and(|s| s.probe());
    println!(
        "stand: system bus {}, service answers {answers}",
        service.is_some()
    );

    if op == "audit" {
        let service = service.expect("system bus");
        let family = rexon_core::system::DistroDetector::detect_live()
            .family(&|b| utils::which(b, None).is_some());
        let mut stale = 0;
        for meta in rexon_core::system::DE_META {
            let names = rexon_core::system::get_packages(meta.id, family);
            let names: Vec<String> = names.into_iter().filter(|n| !n.starts_with('@')).collect();
            if names.is_empty() {
                continue;
            }
            let r = pk::run_tx(
                &service,
                &pk::PkCall::Resolve {
                    filter: pk::bits(&[pk::filter::NEWEST, pk::filter::ARCH]),
                    names: names.clone(),
                },
                None,
                &mut |_| {},
            );
            let res = pk::resolve_pick(&names, &r.packages);
            if !res.missing.is_empty() {
                stale += 1;
                println!(
                    "audit: {} ({}): missing {:?}",
                    meta.id,
                    family.as_str(),
                    res.missing
                );
            }
        }
        println!("audit: {stale} desktop set(s) with names the repositories lack");
        return;
    }

    let sink: Arc<dyn dx::DeOpSink> = Arc::new(PrintSink);
    let cancel = dx::CancelToken::new();
    let outcome = match op.as_str() {
        "remove" => dx::remove_de_live(sink, cancel, &de, &current),
        _ => dx::install_de_packages_live(sink, cancel, &de, &current),
    };
    println!("stand: outcome {outcome:#?}");
    assert_eq!(outcome.ok, expect_ok, "{}", outcome.message);
}
