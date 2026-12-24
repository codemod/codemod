//! JavaScript values as bytes, for the page.
//!
//! A value is a tag and what the tag says follows, little-endian: a number as
//! 8 bytes; a string, array or object as its length in 4 bytes, then its bytes,
//! items, or keys (without a tag) and values.

use rquickjs::{Type, Value};

const UNDEFINED: u8 = 0;
const NULL: u8 = 1;
const FALSE: u8 = 2;
const TRUE: u8 = 3;
const NUMBER: u8 = 4;
const STRING: u8 = 5;
const ARRAY: u8 = 6;
const OBJECT: u8 = 7;

/// Deeper than any value code means to pass, and than the stack allows for.
const DEEPEST: usize = 256;

fn length(out: &mut Vec<u8>, length: usize) {
    out.extend_from_slice(&(length as u32).to_le_bytes());
}

fn text(out: &mut Vec<u8>, text: &str) {
    length(out, text.len());
    out.extend_from_slice(text.as_bytes());
}

/// Start an array, whose items come next.
pub(super) fn items(out: &mut Vec<u8>, count: usize) {
    out.push(ARRAY);
    length(out, count);
}

pub(super) fn string(out: &mut Vec<u8>, value: &str) {
    out.push(STRING);
    text(out, value);
}

/// Write a value. What means nothing outside JavaScript is undefined, and
/// what throws when it is read is left out. An error cannot leave: its message
/// is the reason.
pub(super) fn write(value: &Value<'_>, out: &mut Vec<u8>) -> Result<(), String> {
    write_at(value, out, 0)
}

fn write_at(value: &Value<'_>, out: &mut Vec<u8>, depth: usize) -> Result<(), String> {
    if depth > DEEPEST {
        return Err("the value is nested too deeply, or contains itself".to_string());
    }
    match value.type_of() {
        Type::Null => out.push(NULL),
        Type::Bool => out.push(if value.as_bool() == Some(true) {
            TRUE
        } else {
            FALSE
        }),
        Type::Int | Type::Float => {
            out.push(NUMBER);
            out.extend_from_slice(&value.as_number().unwrap_or_default().to_le_bytes());
        }
        Type::String => {
            let given = value.as_string().and_then(|value| value.to_string().ok());
            string(out, &given.unwrap_or_default());
        }
        Type::Array => {
            let given: Vec<_> = value
                .as_array()
                .into_iter()
                .flat_map(|items| (0..items.len()).filter_map(|at| items.get::<Value>(at).ok()))
                .collect();
            items(out, given.len());
            for item in given {
                write_at(&item, out, depth + 1)?;
            }
        }
        Type::Object => {
            let given: Vec<_> = value
                .as_object()
                .into_iter()
                .flat_map(|object| object.props::<String, Value>().flatten())
                .collect();
            out.push(OBJECT);
            length(out, given.len());
            for (key, value) in given {
                text(out, &key);
                write_at(&value, out, depth + 1)?;
            }
        }
        Type::Exception => {
            let message = value.as_exception().and_then(|error| error.message());
            return Err(message.unwrap_or_default());
        }
        _ => out.push(UNDEFINED),
    }
    Ok(())
}
