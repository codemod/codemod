//! The module that has this library's functions, for the program's own
//! modules to build what code sees.

use std::cell::RefCell;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;

use ast_grep_core::{AstGrep, Language};
use rquickjs::function::Rest;
use rquickjs::module::{Declarations, Exports, ModuleDef};
use rquickjs::{Class, Ctx, Exception, Function, JsLifetime, Object, Persistent, Result, Value};

use super::loader;
use super::nodes::{Roots, SgNode, SgRoot, Tree};
use super::value;
use crate::answers::{handed, read};
use crate::language::{has_parser, Doc, Lang};
use crate::{data, page};

pub(super) const LIBRARY: &str = "codemod-internal:library";

#[cfg(target_arch = "wasm32")]
extern "C" {
    /// The program's answer to a call: a line with `{}`, `{ error }` or
    /// `{ type_error }`, then the answer. It hands it over.
    fn playground_host(data: *const u8, len: usize) -> u64;
}

/// The program's own tests are linked without what it exports.
#[cfg(not(target_arch = "wasm32"))]
unsafe fn playground_host(_data: *const u8, _len: usize) -> u64 {
    0
}

/// What the library's functions and the session both see.
#[derive(Default)]
pub(super) struct Shared {
    roots: Roots,
    /// What answers of the page go to.
    waker: RefCell<Option<Persistent<Function<'static>>>>,
}

struct Kept(Rc<Shared>);

// SAFETY: it holds nothing of the runtime's but what is made to be kept.
unsafe impl JsLifetime<'_> for Kept {
    type Changed<'to> = Kept;
}

impl Shared {
    pub(super) fn keep_in(self: &Rc<Self>, ctx: &Ctx<'_>) -> Result<()> {
        ctx.store_userdata(Kept(Rc::clone(self)))
            .map(drop)
            .map_err(|e| Exception::throw_internal(ctx, &e.to_string()))
    }

    fn of(ctx: &Ctx<'_>) -> Result<Rc<Self>> {
        ctx.userdata::<Kept>()
            .map(|kept| Rc::clone(&kept.0))
            .ok_or_else(|| Exception::throw_internal(ctx, "the session is gone"))
    }

    pub(super) fn waker(&self) -> Option<Persistent<Function<'static>>> {
        self.waker.borrow().clone()
    }

    pub(super) fn let_go(&self) {
        self.waker.take();
    }
}

pub(super) struct Library;

impl ModuleDef for Library {
    fn declare(declare: &Declarations) -> Result<()> {
        for name in [
            "ask",
            "call",
            "hasParser",
            "kind",
            "language",
            "load",
            "parse",
            "rootId",
            "table",
            "tell",
            "textId",
            "waker",
            "SgNode",
            "SgRoot",
        ] {
            declare.declare(name)?;
        }
        Ok(())
    }

    fn evaluate<'js>(ctx: &Ctx<'js>, exports: &Exports<'js>) -> Result<()> {
        exports.export("ask", Function::new(ctx.clone(), ask)?)?;
        exports.export("call", Function::new(ctx.clone(), call)?)?;
        exports.export("hasParser", Function::new(ctx.clone(), has_parser)?)?;
        exports.export("kind", Function::new(ctx.clone(), kind)?)?;
        exports.export("language", Function::new(ctx.clone(), language)?)?;
        exports.export("load", Function::new(ctx.clone(), load)?)?;
        exports.export("parse", Function::new(ctx.clone(), parse)?)?;
        exports.export("rootId", Function::new(ctx.clone(), root_id)?)?;
        exports.export("table", Function::new(ctx.clone(), table)?)?;
        exports.export("tell", Function::new(ctx.clone(), tell)?)?;
        exports.export("textId", Function::new(ctx.clone(), text_id)?)?;
        exports.export("waker", Function::new(ctx.clone(), waker)?)?;
        exports.export("SgNode", Class::<SgNode>::prototype(ctx)?)?;
        exports.export("SgRoot", Class::<SgRoot>::create_constructor(ctx)?)?;
        Ok(())
    }
}

/// `call(name, text)`: call the program with a text, and get one.
fn call(ctx: Ctx<'_>, name: String, text: String) -> Result<String> {
    ask_program(&ctx, &name, &text)
}

pub(super) fn ask_program(ctx: &Ctx<'_>, name: &str, text: &str) -> Result<String> {
    let message = format!("{name}\n{text}").into_bytes();
    // SAFETY: it reads the message, and hands its answer over.
    unsafe { playground_host(message.as_ptr(), message.len()) };
    let answer = handed();
    let (head, text) =
        read::<Refused>(&answer).map_err(|why| Exception::throw_internal(ctx, &why))?;
    match (head.error, head.type_error) {
        (Some(why), _) => Err(Exception::throw_message(ctx, &why)),
        (None, Some(why)) => Err(Exception::throw_type(ctx, &why)),
        (None, None) => Ok(text.to_string()),
    }
}

#[derive(serde::Deserialize)]
struct Refused {
    error: Option<String>,
    type_error: Option<String>,
}

/// `ask(name, text)`: have the page do something at once, which gives a text.
fn ask(ctx: Ctx<'_>, name: String, text: String) -> Result<String> {
    page::ask(&name, text.as_bytes())
        .map(|answer| String::from_utf8_lossy(&answer).into_owned())
        .map_err(|why| Exception::throw_message(&ctx, &why))
}

/// `tell(name, instead, ...values)`: give the page values. `instead` stands
/// for those that cannot leave.
fn tell(ctx: Ctx<'_>, name: String, instead: String, values: Rest<Value<'_>>) -> Result<()> {
    let mut message = Vec::new();
    value::items(&mut message, values.0.len());
    for given in &values.0 {
        let start = message.len();
        if value::write(given, &mut message).is_err() {
            message.truncate(start);
            value::string(&mut message, &instead);
        }
    }
    page::ask(&name, &message)
        .map(drop)
        .map_err(|why| Exception::throw_message(&ctx, &why))
}

/// `waker(function)`: what gets the page's later answers.
fn waker<'js>(ctx: Ctx<'js>, function: Function<'js>) -> Result<()> {
    *Shared::of(&ctx)?.waker.borrow_mut() = Some(Persistent::save(&ctx, function));
    Ok(())
}

/// `parse(language, text, path?, relative?)`.
fn parse(
    ctx: Ctx<'_>,
    language: String,
    text: String,
    path: rquickjs::prelude::Opt<Option<String>>,
    relative: rquickjs::prelude::Opt<Option<String>>,
) -> Result<SgRoot> {
    let parsed = Lang::from_str(&language).and_then(|language| Doc::parse(&text, language));
    let grep = parsed
        .map(AstGrep::doc)
        .map_err(|why| Exception::throw_message(&ctx, &why))?;
    Ok(SgRoot::new(Tree::of(
        grep,
        path.0.flatten(),
        relative.0.flatten(),
    )))
}

fn kind(ctx: Ctx<'_>, language: String, kind: String) -> Result<u16> {
    let language = Lang::from_str(&language)
        .map_err(|why| Exception::throw_message(&ctx, &format!("Language error: {why}")))?;
    Ok(language.kind_to_id(&kind))
}

fn table(language: String) -> Option<&'static str> {
    data::table(&language)
}

/// `load(name)`: the exports of one of the program's modules, at once.
fn load<'js>(ctx: Ctx<'js>, name: String) -> Result<Object<'js>> {
    loader::load(&ctx, name)
}

/// The tree that a node or root is of.
fn tree_of(ctx: &Ctx<'_>, of: &Value<'_>) -> Result<Arc<Tree>> {
    if let Ok(root) = Class::<SgRoot>::from_value(of) {
        return Ok(Arc::clone(root.borrow().tree()));
    }
    let node = Class::<SgNode>::from_value(of)
        .map_err(|_| Exception::throw_type(ctx, "expected a node or a root"))?;
    let tree = Arc::clone(node.borrow().root());
    Ok(tree)
}

fn language(ctx: Ctx<'_>, of: Value<'_>) -> Result<String> {
    Ok(tree_of(&ctx, &of)?.language().to_string())
}

fn text_id(ctx: Ctx<'_>, of: Value<'_>) -> Result<f64> {
    Ok(tree_of(&ctx, &of)?.text_id() as f64)
}

/// `rootId(of)`: a number for the tree of a node or root.
fn root_id(ctx: Ctx<'_>, of: Value<'_>) -> Result<u32> {
    let tree = tree_of(&ctx, &of)?;
    Ok(Shared::of(&ctx)?.roots.number_of(&tree))
}
