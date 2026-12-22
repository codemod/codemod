//! `codemod/semantic` for a host that binds the ast-grep API itself (the
//! Node.js addon): the host's code calls the module's functions here, in a
//! QuickJS context the step's semantic provider is stored in, so every
//! answer comes from the same code as the CLI's.
//!
//! Requests and answers are JSON. Values cross as they are, except:
//!
//! - a node is `{ "$node": key, "source": id }` going in, with its full text
//!   and language in the request's `sources` the first time this bridge sees
//!   that parse (a parse of a string has no file to read).
//!   Coming out it is
//!   `{ "$node": key, "root": n }`, where `n` indexes the answer's `roots`:
//!   `{ file, relative, language, textId, text? }`, the file's text sent the
//!   first time this bridge names that file, language and text version, so
//!   the host parses each distinct tree once;
//! - a root going in is `{ "$rootOf": key, "source": id }`; coming
//!   out it is `{ "$root": n }`;
//! - a lookup or a function is a handle, `{ "$handle": id, type }`, kept
//!   here until the host releases it; going in it is `{ "$handle": id }`;
//! - `undefined` is `{ "$undefined": true }`.
//!
//! A request is `{ call, args }` for one of the module's functions,
//! `{ handle, method, args }` for a method of a handle (or `"call"` for a
//! function handle), or `{ handle, property }`; any may carry `release`,
//! handles the host is done with. The answer is `{ ok, roots }` or
//! `{ error: { name, message } }`.

use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use std::sync::Arc;

use rquickjs::function::{Rest, This};
use rquickjs::{
    Array, Class, Ctx, Exception, Function, IntoJs, Object, Promise, Result, Type, Value,
};
use serde::Deserialize;
use serde_json::{json, Map, Value as Json};

use super::analysis::{hosted_root_for_text, Lookup, Nodes};
use super::sg_node::{document_source, parse_node_key, SgNodeRjs, SgRootInner, SgRootRjs};
use crate::sandbox::engine::codemod_lang::CodemodLang;

/// The global the handles are kept in.
const HANDLES: &str = "__codemodSemanticHandles";
/// The global the module's functions are kept in.
const MODULE: &str = "__codemodSemanticModule";
/// How deep an answer may nest; edges are a few levels at most.
const MAX_DEPTH: usize = 64;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Request {
    call: Option<String>,
    handle: Option<u32>,
    method: Option<String>,
    property: Option<String>,
    args: Vec<Json>,
    release: Vec<u32>,
    sources: Vec<InputText>,
}

#[derive(Deserialize)]
struct InputText {
    id: u32,
    text: String,
    #[serde(default)]
    language: Option<String>,
}

enum InputSource {
    Text {
        text: String,
        language: Option<String>,
    },
    Root(Arc<SgRootInner>),
}

impl InputSource {
    /// The text and language of a parse not yet checked against a snapshot.
    fn hosted(&self) -> Option<(&str, Option<&str>)> {
        match self {
            Self::Text { text, language } => Some((text, language.as_deref())),
            Self::Root(_) => None,
        }
    }

    fn root<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        snapshot: Arc<SgRootInner>,
    ) -> Result<Arc<SgRootInner>> {
        match self {
            Self::Root(root) => Ok(Arc::clone(root)),
            Self::Text { text, language } => {
                let lang = match language {
                    Some(language) => CodemodLang::from_str(language).map_err(|_| {
                        Exception::throw_type(
                            ctx,
                            "codemod/semantic: unsupported language for the input node",
                        )
                    })?,
                    None => *snapshot.grep.lang(),
                };
                let root = snapshot.with_hosted_source(std::mem::take(text), lang);
                *self = Self::Root(Arc::clone(&root));
                Ok(root)
            }
        }
    }
}

/// A tree named by the wire entry's `(canonical, language, textId)`.
type RootKey = (String, CodemodLang, usize);

/// One host's bridge: the texts it was sent and the handles it holds. Use
/// it with one context.
#[derive(Default)]
pub struct SemanticBridge {
    /// Each tree whose text has already been sent.
    sent: HashSet<RootKey>,
    next_handle: u32,
    /// The files keys named so far, each parsed once: a step's files read
    /// the same for the whole step.
    nodes: Nodes,
    /// A host parse's root, after its source has been checked once.
    sources: HashMap<u32, InputSource>,
}

/// The `roots` of one answer.
#[derive(Default)]
struct Roots {
    list: Vec<Json>,
    index: HashMap<RootKey, usize>,
}

impl SemanticBridge {
    pub fn new() -> Self {
        Self::default()
    }

    /// Answer `request` (JSON) in `ctx`. Always answers with JSON: what the
    /// call threw becomes `{ error }`.
    pub async fn call<'js>(&mut self, ctx: &Ctx<'js>, request: &str) -> String {
        let request: Request = match serde_json::from_str(request) {
            Ok(request) => request,
            Err(e) => return error("Error", &format!("bad semantic request: {e}")),
        };
        match self.answer(ctx, request).await {
            Ok(answer) => answer.to_string(),
            Err(rquickjs::Error::Exception) => {
                let thrown = ctx.catch();
                match thrown.as_object() {
                    Some(object) => {
                        let name = object
                            .get::<_, Option<String>>("name")
                            .ok()
                            .flatten()
                            .unwrap_or_else(|| "Error".into());
                        let message = object
                            .get::<_, Option<String>>("message")
                            .ok()
                            .flatten()
                            .unwrap_or_default();
                        error(&name, &message)
                    }
                    None => {
                        let message = thrown
                            .as_string()
                            .and_then(|s| s.to_string().ok())
                            .unwrap_or_else(|| "an exception".into());
                        error("Error", &message)
                    }
                }
            }
            Err(other) => error("Error", &other.to_string()),
        }
    }

    async fn answer<'js>(&mut self, ctx: &Ctx<'js>, request: Request) -> Result<Json> {
        for InputText { id, text, language } in request.sources {
            self.sources
                .insert(id, InputSource::Text { text, language });
        }
        let handles = global_object(ctx, HANDLES)?;
        for id in &request.release {
            handles.remove(id.to_string())?;
        }
        let args = request
            .args
            .iter()
            .map(|arg| self.decode(ctx, &handles, arg))
            .collect::<Result<Vec<_>>>()?;
        let undefined = || Value::new_undefined(ctx.clone());
        let value = if let Some(name) = &request.call {
            let module = match ctx.globals().get::<_, Option<Object>>(MODULE)? {
                Some(module) => module,
                None => {
                    let module = super::semantic::module_object(ctx)?;
                    ctx.globals().set(MODULE, module.clone())?;
                    module
                }
            };
            let function: Option<Function> = module.get(name.as_str())?;
            let function = function.ok_or_else(|| {
                rquickjs::Exception::throw_type(
                    ctx,
                    &format!("codemod/semantic has no export `{name}`"),
                )
            })?;
            function.call((This(undefined()), Rest(args)))?
        } else if let Some(id) = request.handle {
            let target: Value = handles.get(id.to_string())?;
            if target.is_undefined() {
                return Err(rquickjs::Exception::throw_message(
                    ctx,
                    "codemod/semantic: this lookup was released",
                ));
            }
            match (&request.property, request.method.as_deref()) {
                (Some(property), _) => target
                    .as_object()
                    .map(|object| object.get::<_, Value>(property.as_str()))
                    .transpose()?
                    .unwrap_or_else(undefined),
                (None, Some("call")) if target.is_function() => {
                    let function: Function = target.get()?;
                    function.call((This(undefined()), Rest(args)))?
                }
                (None, Some("forEach")) => {
                    // The lookup's own forEach, so it fails as it does there.
                    let each: Function = ctx.eval(
                        "(lookup, ...args) => { const out = []; lookup.forEach((value, key) => out.push([key, value]), ...args); return out; }",
                    )?;
                    each.call((target, Rest(args)))?
                }
                (None, Some(method)) => {
                    let object = target.as_object().cloned().ok_or_else(|| {
                        rquickjs::Exception::throw_type(ctx, "codemod/semantic: not an object")
                    })?;
                    let function: Function = object.get(method)?;
                    let value: Value = function.call((This(target), Rest(args)))?;
                    if matches!(method, "keys" | "values" | "entries") {
                        drain(ctx, value)?
                    } else {
                        value
                    }
                }
                (None, None) => target,
            }
        } else {
            return Ok(json!({ "ok": null, "roots": [] }));
        };
        let value = if value.is_promise() {
            let promise: Promise = value.get()?;
            promise.into_future::<Value>().await?
        } else {
            value
        };
        let mut roots = Roots::default();
        let ok = self.encode(ctx, &handles, &value, &mut roots, 0)?;
        Ok(json!({ "ok": ok, "roots": roots.list }))
    }

    fn encode<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        handles: &Object<'js>,
        value: &Value<'js>,
        roots: &mut Roots,
        depth: usize,
    ) -> Result<Json> {
        if depth > MAX_DEPTH {
            return Err(rquickjs::Exception::throw_range(
                ctx,
                "codemod/semantic: an answer nested too deep to pass to the host",
            ));
        }
        Ok(match value.type_of() {
            Type::Undefined | Type::Uninitialized => json!({ "$undefined": true }),
            Type::Null => Json::Null,
            Type::Bool => Json::Bool(value.as_bool().unwrap_or_default()),
            Type::Int => json!(value.as_int().unwrap_or_default()),
            Type::Float => serde_json::Number::from_f64(value.as_float().unwrap_or_default())
                .map(Json::Number)
                .unwrap_or(Json::Null),
            Type::String => Json::String(value.get::<String>()?),
            Type::Array => {
                let array: Array = value.get()?;
                let mut items = Vec::with_capacity(array.len());
                for item in array.iter::<Value>() {
                    items.push(self.encode(ctx, handles, &item?, roots, depth + 1)?);
                }
                Json::Array(items)
            }
            Type::Function | Type::Constructor => {
                let name = value
                    .as_object()
                    .and_then(|o| o.get::<_, Option<String>>("name").ok().flatten())
                    .unwrap_or_default();
                let id = self.keep(handles, value)?;
                json!({ "$handle": id, "type": "function", "name": name })
            }
            Type::Object => {
                if let Ok(node) = Class::<SgNodeRjs>::from_value(value) {
                    let node = node.borrow();
                    let root = self.root_entry(&node.root, roots);
                    return Ok(json!({ "$node": node.key(), "root": root }));
                }
                if let Ok(root) = Class::<SgRootRjs>::from_value(value) {
                    let root = self.root_entry(&root.borrow().inner, roots);
                    return Ok(json!({ "$root": root }));
                }
                if let Ok(lookup) = Class::<Lookup>::from_value(value) {
                    let builtin = lookup.borrow().is_builtin();
                    let id = self.keep(handles, value)?;
                    return Ok(json!({ "$handle": id, "type": "lookup", "builtin": builtin }));
                }
                let object: Object = value.get()?;
                let mut fields = Map::new();
                for prop in object.props::<String, Value>() {
                    let (name, field) = prop?;
                    let field = self.encode(ctx, handles, &field, roots, depth + 1)?;
                    fields.insert(name, field);
                }
                Json::Object(fields)
            }
            _ => Json::Null,
        })
    }

    fn keep<'js>(&mut self, handles: &Object<'js>, value: &Value<'js>) -> Result<u32> {
        self.next_handle += 1;
        handles.set(self.next_handle.to_string(), value.clone())?;
        Ok(self.next_handle)
    }

    /// `root`'s place in this answer's `roots`, with its text the first time
    /// this bridge names it.
    fn root_entry(&mut self, root: &Arc<SgRootInner>, roots: &mut Roots) -> usize {
        let file = root.canonical_filename().to_string();
        let language = *root.grep.lang();
        let text_id = root.text_id();
        let key = (file, language, text_id);
        if let Some(&at) = roots.index.get(&key) {
            return at;
        }
        let mut entry = json!({
            "file": root.filename(),
            "canonical": key.0,
            "relative": root.relative_filename(),
            "language": language.to_string(),
            "textId": text_id,
        });
        if self.sent.insert(key.clone()) {
            entry["text"] = Json::String(document_source(&root.grep).into_owned());
        }
        let at = roots.list.len();
        roots.list.push(entry);
        roots.index.insert(key, at);
        at
    }
    fn decode<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        handles: &Object<'js>,
        value: &Json,
    ) -> Result<Value<'js>> {
        Ok(match value {
            Json::Null => Value::new_null(ctx.clone()),
            Json::Bool(b) => Value::new_bool(ctx.clone(), *b),
            Json::Number(n) => match n.as_i64().and_then(|n| i32::try_from(n).ok()) {
                Some(n) => Value::new_int(ctx.clone(), n),
                None => Value::new_float(ctx.clone(), n.as_f64().unwrap_or(f64::NAN)),
            },
            Json::String(s) => s.as_str().into_js(ctx)?,
            Json::Array(items) => {
                let array = Array::new(ctx.clone())?;
                for (at, item) in items.iter().enumerate() {
                    array.set(at, self.decode(ctx, handles, item)?)?;
                }
                array.into_value()
            }
            Json::Object(fields) => {
                if let Some(Json::String(key)) =
                    fields.get("$node").or_else(|| fields.get("$rootOf"))
                {
                    let source = fields
                        .get("source")
                        .and_then(Json::as_u64)
                        .and_then(|id| u32::try_from(id).ok());
                    let source =
                        source
                            .and_then(|id| self.sources.get_mut(&id))
                            .ok_or_else(|| {
                                rquickjs::Exception::throw_type(
                                    ctx,
                                    "codemod/semantic: no source for the input node",
                                )
                            })?;
                    // A key with no file names a parse of a string: its
                    // snapshot is the host's text, not a file in the target.
                    if parse_node_key(key).is_some_and(|(file, ..)| file.is_empty()) {
                        if let Some((text, language)) = source.hosted() {
                            let root =
                                hosted_root_for_text(ctx, language, text).ok_or_else(|| {
                                    Exception::throw_type(
                                        ctx,
                                        "codemod/semantic: unsupported language for the input node",
                                    )
                                })?;
                            self.nodes.cache_hosted_root(root);
                        }
                    }
                    let node =
                        self.nodes
                            .resolve_with(ctx, key, "codemod/semantic", |snapshot| {
                                if let InputSource::Root(root) = source {
                                    if root.canonical_filename() != snapshot.canonical_filename() {
                                        return Err(rquickjs::Exception::throw_type(
                                        ctx,
                                        "codemod/semantic: input source belongs to another file",
                                    ));
                                    }
                                }
                                source.root(ctx, snapshot)
                            })?;
                    return if fields.contains_key("$node") {
                        node.into_js(ctx)
                    } else {
                        node.get_root(ctx.clone())?.into_js(ctx)
                    };
                }
                if let Some(id) = fields.get("$handle").and_then(Json::as_u64) {
                    let held: Value = handles.get(id.to_string())?;
                    if held.is_undefined() {
                        return Err(rquickjs::Exception::throw_message(
                            ctx,
                            "codemod/semantic: this lookup was released",
                        ));
                    }
                    return Ok(held);
                }
                if fields.get("$undefined").is_some() {
                    return Ok(Value::new_undefined(ctx.clone()));
                }
                let object = Object::new(ctx.clone())?;
                for (name, field) in fields {
                    object.set(name.as_str(), self.decode(ctx, handles, field)?)?;
                }
                object.into_value()
            }
        })
    }
}

fn error(name: &str, message: &str) -> String {
    json!({ "error": { "name": name, "message": message } }).to_string()
}

fn global_object<'js>(ctx: &Ctx<'js>, name: &str) -> Result<Object<'js>> {
    if let Some(object) = ctx.globals().get::<_, Option<Object>>(name)? {
        return Ok(object);
    }
    let object = Object::new(ctx.clone())?;
    ctx.globals().set(name, object.clone())?;
    Ok(object)
}

/// An iterator's items, as an array.
fn drain<'js>(ctx: &Ctx<'js>, iterator: Value<'js>) -> Result<Value<'js>> {
    let collect: Function = ctx.eval("(iterator) => Array.from(iterator)")?;
    collect.call((iterator,))
}
