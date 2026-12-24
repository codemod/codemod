//! Where the modules of a session come from.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use rquickjs::loader::{BuiltinResolver, Loader, Resolver};
use rquickjs::module::Declared;
use rquickjs::{Ctx, Error, Module, Object, Result};
use serde::Deserialize;

use super::library::{self, Library, LIBRARY};

/// What the names of the program's own modules start with. Only they can
/// import each other.
const OWN: &str = "codemod-internal:";

/// What code can import.
#[derive(Deserialize)]
pub(super) struct Modules {
    /// Names, and JavaScript.
    given: Vec<(String, String)>,
    /// Names that mean one of the program's own modules, where `given` has
    /// none.
    names: Vec<(String, String)>,
}

pub(super) struct Names {
    known: BuiltinResolver,
    own: HashSet<String>,
}

pub(super) struct Sources {
    given: HashMap<String, String>,
    names: HashMap<String, String>,
}

impl Modules {
    pub(super) fn split(self) -> (Names, Sources) {
        let given: HashMap<_, _> = self.given.into_iter().collect();
        let mut names: HashMap<_, _> = self.names.into_iter().collect();
        names.retain(|name, _| !given.contains_key(name));
        let mut known = BuiltinResolver::default();
        for name in given.keys().chain(names.keys()) {
            known.add_module(name);
        }
        let own = names.keys().cloned().collect();
        (Names { known, own }, Sources { given, names })
    }
}

impl Resolver for Names {
    fn resolve<'js>(&mut self, ctx: &Ctx<'js>, base: &str, name: &str) -> Result<String> {
        // The library itself imports from no module.
        let base_is_own = base.is_empty() || base.starts_with(OWN) || self.own.contains(base);
        if name.starts_with(OWN) && (base_is_own || LOADING.take()) {
            return Ok(name.to_string());
        }
        self.known.resolve(ctx, base, name)
    }
}

thread_local! {
    /// Whether the next import is [`load`]'s.
    static LOADING: Cell<bool> = const { Cell::new(false) };
    /// The JavaScript of the program's modules, which is the same for every
    /// session and not free to make.
    static OWN_SOURCES: RefCell<HashMap<String, String>> = RefCell::default();
}

/// The exports of a module, at once: it cannot wait for anything. QuickJS takes
/// the code that runs for the one that imports, which here is whichever called
/// one of the program's functions.
pub(super) fn load<'js>(ctx: &Ctx<'js>, name: String) -> Result<Object<'js>> {
    LOADING.set(true);
    let loaded = Module::import(ctx, name);
    LOADING.set(false);
    loaded?.finish()
}

fn own_source(ctx: &Ctx<'_>, name: &str) -> Result<String> {
    if let Some(source) = OWN_SOURCES.with_borrow(|sources| sources.get(name).cloned()) {
        return Ok(source);
    }
    let source = library::ask_program(ctx, "module", name)?;
    OWN_SOURCES.with_borrow_mut(|sources| sources.insert(name.to_string(), source.clone()));
    Ok(source)
}

impl Loader for Sources {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str) -> Result<Module<'js, Declared>> {
        if name == LIBRARY {
            return Module::declare_def::<Library, _>(ctx.clone(), name);
        }
        if let Some(source) = self.given.remove(name) {
            return Module::declare(ctx.clone(), name, source);
        }
        let own = self.names.get(name).map_or(name, String::as_str);
        let own = own
            .strip_prefix(OWN)
            .ok_or_else(|| Error::new_loading(name))?;
        Module::declare(ctx.clone(), name, own_source(ctx, own)?)
    }
}
