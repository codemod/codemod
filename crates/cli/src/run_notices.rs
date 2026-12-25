//! The compatibility-mode and deprecated-API notices of this process's run,
//! kept for telemetry: which published codemods still run in 2.1
//! compatibility mode, or still call removed APIs, after 2.2. Every way of
//! running a workflow numbers its events through `journal::Recorder`, which
//! records them here once each.

use std::collections::BTreeSet;
use std::sync::Mutex;

use codemod_workflow::events::Event;

/// What a run said about the APIs it used.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Notices {
    /// Packages that ran in 2.1 compatibility mode (the run's own and
    /// nested codemods): a registry package's name, or [`LOCAL_PACKAGE`]
    /// for one run from a directory, whose name may be private.
    pub compat: BTreeSet<String>,
    /// Deprecated APIs the run used (`SgNode#definition`, ...).
    pub deprecated: BTreeSet<String>,
}

static NOTICES: Mutex<Notices> = Mutex::new(Notices {
    compat: BTreeSet::new(),
    deprecated: BTreeSet::new(),
});

/// What telemetry calls a package that was not downloaded from the
/// registry: its codemod.yaml name may be private.
pub(crate) const LOCAL_PACKAGE: &str = "local package";

/// Keep a run's compatibility or deprecation notice.
pub(crate) fn record(event: &Event) {
    let mut notices = NOTICES.lock().unwrap_or_else(|e| e.into_inner());
    match event {
        Event::Compat {
            package, published, ..
        } => {
            notices.compat.insert(if *published {
                package.clone()
            } else {
                LOCAL_PACKAGE.to_string()
            });
        }
        Event::Deprecated { api, .. } => {
            notices.deprecated.insert(api.clone());
        }
        _ => {}
    }
}

/// The notices recorded so far, which are then forgotten.
pub(crate) fn take() -> Notices {
    std::mem::take(&mut *NOTICES.lock().unwrap_or_else(|e| e.into_inner()))
}
