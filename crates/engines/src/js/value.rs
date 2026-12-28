//! JavaScript values as bytes, both ways: what code passes to the program,
//! and what the program answers with.
//!
//! A value is a tag and what the tag says follows, little-endian: a number as
//! 8 bytes; a string, array or object as its length in 4 bytes, then its bytes,
//! items, or keys (without a tag) and values.

use rquickjs::{
    Array, Class, Ctx, Exception, FromJs, IntoJs, Object, Result, String as JsString, Value,
};

use super::nodes::{Roots, SgNode, SgRoot};

const UNDEFINED: u8 = 0;
const NULL: u8 = 1;
const FALSE: u8 = 2;
const TRUE: u8 = 3;
const NUMBER: u8 = 4;
const STRING: u8 = 5;
const ARRAY: u8 = 6;
const OBJECT: u8 = 7;
/// A syntax node: its root's number, its range, and its kind as a string
/// without a tag.
const NODE: u8 = 8;
/// A syntax tree: its number.
const ROOT: u8 = 9;
/// A function, or anything else that means nothing outside JavaScript.
const OPAQUE: u8 = 10;
/// JSON text, which becomes the value it says. Only the program sends it.
const JSON: u8 = 11;
/// An error to throw: the name of its class, its message, and an object with
/// other properties. Only the program sends it, and only as a whole answer.
const THROW: u8 = 12;

/// Deeper than any value code means to pass, and than the stack allows for.
const DEEPEST: usize = 256;

fn length(out: &mut Vec<u8>, length: usize) {
    out.extend_from_slice(&(length as u32).to_le_bytes());
}

pub(super) fn text(out: &mut Vec<u8>, text: &str) {
    length(out, text.len());
    out.extend_from_slice(text.as_bytes());
}

pub(super) fn string(out: &mut Vec<u8>, value: &str) {
    out.push(STRING);
    text(out, value);
}

pub(super) fn string_or_null(out: &mut Vec<u8>, value: Option<&str>) {
    match value {
        Some(value) => string(out, value),
        None => out.push(NULL),
    }
}

/// Start an array, whose items come next.
pub(super) fn items(out: &mut Vec<u8>, count: usize) {
    out.push(ARRAY);
    length(out, count);
}

fn boolean(out: &mut Vec<u8>, value: bool) {
    out.push(if value { TRUE } else { FALSE });
}

pub(super) fn write<'js>(
    ctx: &Ctx<'js>,
    roots: &Roots,
    value: &Value<'js>,
    out: &mut Vec<u8>,
) -> Result<()> {
    write_at(ctx, roots, value, out, 0)
}

fn write_at<'js>(
    ctx: &Ctx<'js>,
    roots: &Roots,
    value: &Value<'js>,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<()> {
    if depth > DEEPEST {
        return Err(Exception::throw_type(
            ctx,
            "the value is nested too deeply, or contains itself",
        ));
    }
    if value.is_undefined() {
        out.push(UNDEFINED);
    } else if value.is_null() {
        out.push(NULL);
    } else if let Some(value) = value.as_bool() {
        boolean(out, value);
    } else if let Some(value) = value.as_number() {
        out.push(NUMBER);
        out.extend_from_slice(&value.to_le_bytes());
    } else if let Some(value) = value.as_big_int() {
        out.push(NUMBER);
        out.extend_from_slice(&(value.clone().to_i64()? as f64).to_le_bytes());
    } else if let Some(value) = value.as_string() {
        string(out, &value.to_string()?);
    } else if value.is_function() || value.is_symbol() {
        out.push(OPAQUE);
    } else if let Some(items) = value.as_array() {
        self::items(out, items.len());
        for item in items.iter::<Value>() {
            write_at(ctx, roots, &item?, out, depth + 1)?;
        }
    } else if let Ok(node) = Class::<SgNode>::from_value(value) {
        let node = node.borrow();
        let range = node.range();
        out.push(NODE);
        out.extend_from_slice(&roots.number_of(node.root()).to_le_bytes());
        length(out, range.start);
        length(out, range.end);
        text(out, &node.kind());
    } else if let Ok(root) = Class::<SgRoot>::from_value(value) {
        out.push(ROOT);
        out.extend_from_slice(&roots.number_of(root.borrow().tree()).to_le_bytes());
    } else if let Some(object) = value.as_object() {
        out.push(OBJECT);
        let start = out.len();
        length(out, 0);
        let mut count = 0_u32;
        for key in object.keys::<String>() {
            let key = key?;
            let value: Value = object.get(&key)?;
            text(out, &key);
            write_at(ctx, roots, &value, out, depth + 1)?;
            count += 1;
        }
        out[start..start + 4].copy_from_slice(&count.to_le_bytes());
    } else {
        out.push(OPAQUE);
    }
    Ok(())
}

/// Reads what the program answered. It is ours, so what cannot be read is a
/// bug, which becomes an error the code can throw.
pub(super) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn take(&mut self, ctx: &Ctx<'_>, count: usize) -> Result<&'a [u8]> {
        if count > self.bytes.len() {
            return Err(Exception::throw_internal(ctx, "the answer ends too early"));
        }
        let (taken, rest) = self.bytes.split_at(count);
        self.bytes = rest;
        Ok(taken)
    }

    fn number(&mut self, ctx: &Ctx<'_>) -> Result<u32> {
        let bytes = self.take(ctx, 4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn text(&mut self, ctx: &Ctx<'_>) -> Result<&'a str> {
        let count = self.number(ctx)? as usize;
        std::str::from_utf8(self.take(ctx, count)?)
            .map_err(|e| Exception::throw_internal(ctx, &e.to_string()))
    }

    /// The value, or the error to throw.
    pub(super) fn read<'js>(&mut self, ctx: &Ctx<'js>, roots: &Roots) -> Result<Value<'js>> {
        match self.take(ctx, 1)?[0] {
            UNDEFINED => Ok(Value::new_undefined(ctx.clone())),
            NULL => Ok(Value::new_null(ctx.clone())),
            FALSE => Ok(Value::new_bool(ctx.clone(), false)),
            TRUE => Ok(Value::new_bool(ctx.clone(), true)),
            NUMBER => {
                let mut bytes = [0; 8];
                bytes.copy_from_slice(self.take(ctx, 8)?);
                Ok(Value::new_number(ctx.clone(), f64::from_le_bytes(bytes)))
            }
            STRING => JsString::from_str(ctx.clone(), self.text(ctx)?)?.into_js(ctx),
            ARRAY => {
                let array = Array::new(ctx.clone())?;
                for index in 0..self.number(ctx)? as usize {
                    array.set(index, self.read(ctx, roots)?)?;
                }
                Ok(array.into_value())
            }
            OBJECT => Ok(self.object(ctx, roots)?.into_value()),
            NODE => {
                let tree = self.tree(ctx, roots)?;
                let (start, end) = (self.number(ctx)? as usize, self.number(ctx)? as usize);
                let kind = self.text(ctx)?;
                let node = if kind.is_empty() {
                    SgNode::covering(&tree, start, end)
                } else if kind == "*" {
                    SgNode::innermost(&tree, start, end)
                } else {
                    SgNode::exactly(&tree, start, end, kind)
                };
                node.map_or_else(
                    || Ok(Value::new_null(ctx.clone())),
                    |node| node.into_js(ctx),
                )
            }
            ROOT => SgRoot::new(self.tree(ctx, roots)?).into_js(ctx),
            JSON => ctx.json_parse(self.text(ctx)?),
            THROW => Err(self.error(ctx, roots)?),
            tag => Err(Exception::throw_internal(
                ctx,
                &format!("the answer has a value of unknown type {tag}"),
            )),
        }
    }

    fn tree(&mut self, ctx: &Ctx<'_>, roots: &Roots) -> Result<std::sync::Arc<super::nodes::Tree>> {
        let number = self.number(ctx)?;
        roots
            .get(number)
            .ok_or_else(|| Exception::throw_internal(ctx, "the answer names a tree that is gone"))
    }

    fn object<'js>(&mut self, ctx: &Ctx<'js>, roots: &Roots) -> Result<Object<'js>> {
        let object = Object::new(ctx.clone())?;
        for _ in 0..self.number(ctx)? {
            let key = self.text(ctx)?;
            object.set(key, self.read(ctx, roots)?)?;
        }
        Ok(object)
    }

    fn error(&mut self, ctx: &Ctx<'_>, roots: &Roots) -> Result<rquickjs::Error> {
        let class: rquickjs::function::Constructor = ctx.globals().get(self.text(ctx)?)?;
        let error: Object = class.construct((self.text(ctx)?,))?;
        let properties = self.object(ctx, roots)?;
        for property in properties.props::<String, Value>() {
            let (key, value) = property?;
            error.set(key, value)?;
        }
        Ok(ctx.throw(Value::from_js(ctx, error.into_value())?))
    }
}
