// HomePaths — the QML singleton that writes home paths from `~`.
//
// The status banner (`RexonToast.qml`) is shared by every page, and the
// messages it shows come from many actions: one call there makes every
// message say `~/.local/share/fonts` instead of `/home/<name>/…`. The rule
// itself (whole paths only, another person's home stays as it is) is
// `rexon_core::utils::home_tilde_in_text`, with its tests.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        type HomePaths = super::HomePathsRust;

        /// `text` with every path in this session's home written from `~`.
        #[qinvokable]
        fn shown(self: &HomePaths, text: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;

#[derive(Default)]
pub struct HomePathsRust;

impl qobject::HomePaths {
    fn shown(&self, text: &QString) -> QString {
        QString::from(&rexon_core::utils::shown_text(&text.to_string()))
    }
}
