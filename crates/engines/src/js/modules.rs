//! What imports mean and load: LLRT's modules and the bindings of this
//! library come from here, and the program is asked about every other.

use std::rc::Rc;

use llrt_modules::module::{loader::ModuleLoader, resolver::ModuleResolver};
use rquickjs::loader::{Loader, Resolver};
use rquickjs::module::{Declarations, Declared, Exports, ModuleDef};
use rquickjs::{Class, Ctx, Error, Exception, Function, Module, Object, Result, Value};
use std::str::FromStr;

use crate::language::Lang;
use ast_grep_core::tree_sitter::LanguageExt;

use super::isolate::{host, Shared};
use super::nodes::{SgNode, SgRoot, Tree};
use super::value;

/// The module that has this library's functions. The program decides who may
/// import it.
const ENGINE: &str = "codemod-internal:engine";

pub(super) fn asking(
    shared: &Rc<Shared>,
    names: ModuleResolver,
    sources: ModuleLoader,
) -> (Names, Sources) {
    let names = Names {
        shared: Rc::clone(shared),
        llrt: names,
    };
    let sources = Sources {
        shared: Rc::clone(shared),
        llrt: sources,
    };
    (names, sources)
}

pub(super) struct Names {
    shared: Rc<Shared>,
    llrt: ModuleResolver,
}

/// Why a module cannot be had, as the program says it: `{ why }`.
fn refused(answer: &Value<'_>, name: &str) -> Option<Error> {
    let why = answer.as_object()?.get::<_, Option<String>>("why").ok()??;
    Some(Error::new_loading_message(name, why))
}

impl Resolver for Names {
    fn resolve(&mut self, ctx: &Ctx<'_>, base: &str, name: &str) -> Result<String> {
        if name == ENGINE {
            // Only the program's own modules get this far with it.
            let allowed = self.ask(ctx, base, name, None)?;
            return if allowed.as_string().is_some() {
                Ok(name.to_string())
            } else {
                Err(refused(&allowed, name).unwrap_or_else(|| Error::new_resolving(base, name)))
            };
        }
        let llrt = self.llrt.resolve(ctx, base, name).ok();
        let answer = self.ask(ctx, base, name, llrt.as_deref())?;
        if let Some(resolved) = answer.as_string() {
            return resolved.to_string();
        }
        Err(refused(&answer, name).unwrap_or_else(|| Error::new_resolving(base, name)))
    }
}

impl Names {
    fn ask<'js>(
        &self,
        ctx: &Ctx<'js>,
        base: &str,
        name: &str,
        llrt: Option<&str>,
    ) -> Result<Value<'js>> {
        self.shared.call(ctx, "module.resolve", |message| {
            value::items(message, 3);
            value::string(message, base);
            value::string(message, name);
            value::string_or_null(message, llrt);
            Ok(())
        })
    }
}

pub(super) struct Sources {
    shared: Rc<Shared>,
    llrt: ModuleLoader,
}

impl Loader for Sources {
    fn load<'js>(&mut self, ctx: &Ctx<'js>, name: &str) -> Result<Module<'js, Declared>> {
        if name == ENGINE {
            let engine = Module::declare_def::<Engine, _>(ctx.clone(), name)?;
            // Module definitions have no state: the runtime carries it.
            ctx.store_userdata(Isolate(Rc::downgrade(&self.shared)))
                .map_err(|e| Exception::throw_internal(ctx, &e.to_string()))?;
            return Ok(engine);
        }
        match self.llrt.load(ctx, name) {
            Err(Error::Loading { .. }) => {}
            loaded => return loaded,
        }
        given(&self.shared, ctx, name)
    }
}

/// A module that the program has.
fn given<'js>(shared: &Shared, ctx: &Ctx<'js>, name: &str) -> Result<Module<'js, Declared>> {
    let answer = shared.call(ctx, "module.load", |message| {
        value::items(message, 1);
        value::string(message, name);
        Ok(())
    })?;
    if let Some(error) = refused(&answer, name) {
        return Err(error);
    }
    let Some(loaded) = answer.as_object() else {
        return Err(Error::new_loading(name));
    };
    declare(ctx, name, loaded)
}

/// `{ source, typescript?, file?, meta? }` as a module. `file` is what errors
/// call it, and `meta` what `import.meta` has.
fn declare<'js>(ctx: &Ctx<'js>, name: &str, loaded: &Object<'js>) -> Result<Module<'js, Declared>> {
    let mut source = loaded.get::<_, String>("source")?.into_bytes();
    let file = loaded.get::<_, Option<String>>("file")?;
    let file = file.as_deref().unwrap_or(name);
    if loaded.get::<_, Option<bool>>("typescript")? == Some(true) {
        let text = String::from_utf8(source)?;
        source = crate::transpiler::transpile(text, file.to_string())
            .map_err(|e| Error::new_loading_message(file, format!("Transpilation failed: {e}")))?;
    }
    let module = match Module::declare(ctx.clone(), name, source) {
        Err(Error::Exception) => return Err(unparsed(ctx, file)),
        declared => declared?,
    };
    if let Some(given) = loaded.get::<_, Option<Object>>("meta")? {
        let meta = module.meta()?;
        for property in given.props::<String, Value>() {
            let (key, value) = property?;
            meta.set(key, value)?;
        }
    }
    Ok(module)
}

/// The error of a module that is not JavaScript, naming its file.
fn unparsed(ctx: &Ctx<'_>, file: &str) -> Error {
    let thrown = ctx.catch();
    let text = |key: &str| thrown.as_object()?.get::<_, String>(key).ok();
    if text("name").as_deref() == Some("SyntaxError") {
        if let Some(message) = text("message") {
            return Error::new_loading_message(file, format!("Parse error: {message}"));
        }
    }
    ctx.throw(thrown)
}

struct Isolate(std::rc::Weak<Shared>);

// SAFETY: it holds nothing of the runtime's.
unsafe impl rquickjs::JsLifetime<'_> for Isolate {
    type Changed<'to> = Isolate;
}

/// `host`, ast-grep's `parse` and `kind`, and the classes, for the program's
/// modules to build what code sees.
struct Engine;

/// The names of what [`Engine`] exports.
const EXPORTS: [&str; 9] = [
    "declare", "host", "load", "parse", "kind", "language", "textId", "SgRoot", "SgNode",
];

impl ModuleDef for Engine {
    fn declare(declare: &Declarations) -> Result<()> {
        for name in EXPORTS {
            declare.declare(name)?;
        }
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        let shared = ctx
            .userdata::<Isolate>()
            .and_then(|isolate| isolate.0.upgrade())
            .ok_or_else(|| Exception::throw_internal(ctx, "the isolate is gone"))?;
        exports.export("host", host(ctx, &shared)?)?;
        let program = Rc::downgrade(&shared);
        let load = move |ctx: Ctx<'js>, name: String| load(&ctx, &program, &name);
        exports.export("load", Function::new(ctx.clone(), load)?)?;
        let program = Rc::downgrade(&shared);
        let declare = move |ctx: Ctx<'js>, name: String| declare_only(&ctx, &program, &name);
        exports.export("declare", Function::new(ctx.clone(), declare)?)?;
        exports.export("textId", Function::new(ctx.clone(), text_id)?)?;
        exports.export("parse", Function::new(ctx.clone(), parse)?)?;
        exports.export("kind", Function::new(ctx.clone(), kind)?)?;
        exports.export("language", Function::new(ctx.clone(), language)?)?;
        exports.export("SgRoot", Class::<SgRoot>::create_constructor(ctx)?)?;
        exports.export("SgNode", Class::<SgNode>::prototype(ctx)?)?;
        Ok(())
    }
}

/// `parse(language, text, path?, relative?)`.
fn parse(
    ctx: Ctx<'_>,
    language: String,
    text: String,
    path: rquickjs::prelude::Opt<Option<String>>,
    relative: rquickjs::prelude::Opt<Option<String>>,
) -> Result<SgRoot> {
    let found = known(&ctx, &language).map_err(|e| Exception::throw_message(&ctx, &e))?;
    let (path, relative) = (path.0.flatten(), relative.0.flatten());
    Ok(SgRoot::new(Tree::new(found, text, path, relative)))
}

/// A language by its name. The program may have to get its parser first.
fn known(ctx: &Ctx<'_>, name: &str) -> std::result::Result<Lang, String> {
    Lang::from_str(name).or_else(|why| {
        let shared = ctx
            .userdata::<Isolate>()
            .and_then(|isolate| isolate.0.upgrade());
        let Some(shared) = shared else {
            return Err(why);
        };
        let told = shared.call(ctx, "language", |message| {
            value::items(message, 1);
            value::string(message, name);
            Ok(())
        });
        told.map_err(|_| why)?;
        Lang::from_str(name)
    })
}

fn kind(ctx: Ctx<'_>, language: String, kind: String) -> Result<u16> {
    let language = known(&ctx, &language)
        .map_err(|e| Exception::throw_message(&ctx, &format!("Language error: {e}")))?;
    Ok(language.get_ts_language().id_for_node_kind(&kind, true))
}

/// `declare(name)`: read a module and what it imports, and run none of it. An
/// import of it finds it.
fn declare_only(ctx: &Ctx<'_>, shared: &std::rc::Weak<Shared>, name: &str) -> Result<()> {
    let shared = shared
        .upgrade()
        .ok_or_else(|| Exception::throw_internal(ctx, "the isolate is gone"))?;
    given(&shared, ctx, name).map(drop)
}

/// `load(name)`: the exports of a module of the program's, at once. It cannot
/// wait for anything.
fn load<'js>(ctx: &Ctx<'js>, shared: &std::rc::Weak<Shared>, name: &str) -> Result<Object<'js>> {
    let shared = shared
        .upgrade()
        .ok_or_else(|| Exception::throw_internal(ctx, "the isolate is gone"))?;
    let (module, done) = given(&shared, ctx, name)?.eval()?;
    done.finish::<()>()?;
    module.namespace()
}

/// The tree that a node or root is of.
fn tree_of(ctx: &Ctx<'_>, of: &Value<'_>) -> Result<std::sync::Arc<Tree>> {
    if let Ok(root) = Class::<SgRoot>::from_value(of) {
        return Ok(std::sync::Arc::clone(root.borrow().tree()));
    }
    let node = Class::<SgNode>::from_value(of)
        .map_err(|_| Exception::throw_type(ctx, "expected a node or a root"))?;
    let tree = std::sync::Arc::clone(node.borrow().root());
    Ok(tree)
}

/// The language of a node or root.
fn language(ctx: Ctx<'_>, of: Value<'_>) -> Result<String> {
    Ok(tree_of(&ctx, &of)?.language().to_string())
}

/// Which text a node or root was parsed from: see [`Tree::text_id`].
fn text_id(ctx: Ctx<'_>, of: Value<'_>) -> Result<f64> {
    Ok(tree_of(&ctx, &of)?.text_id() as f64)
}
