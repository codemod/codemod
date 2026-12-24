//! The matchers that JavaScript gives.

use rquickjs::{Ctx, Exception, Result, Value};
use serde_json::Value as Json;

use crate::language::Lang;
use crate::matcher::Matcher;

pub(super) fn matcher<'js>(ctx: &Ctx<'js>, value: Value<'js>, language: Lang) -> Result<Matcher> {
    if let Some(pattern) = value.as_string() {
        return Ok(Matcher::pattern(&pattern.to_string()?, language));
    }
    if let Some(kind) = value.as_number() {
        return Ok(Matcher::kind(kind as u16));
    }
    let given = if value.is_object() {
        json(&value)?
    } else {
        Json::Null
    };
    Matcher::from_json(given, language).map_err(|why| Exception::throw_type(ctx, &why))
}

/// A rule object as JSON. What JSON cannot say becomes null, and properties
/// that throw are left out.
fn json(value: &Value<'_>) -> Result<Json> {
    if let Some(value) = value.as_bool() {
        Ok(Json::Bool(value))
    } else if let Some(value) = value.as_int() {
        Ok(Json::from(value))
    } else if let Some(value) = value.as_float() {
        Ok(number(value))
    } else if let Some(value) = value.as_big_int() {
        Ok(Json::from(value.clone().to_i64()?))
    } else if let Some(value) = value.as_string() {
        Ok(Json::String(value.to_string()?))
    } else if value.is_function() {
        Ok(Json::Null)
    } else if let Some(items) = value.as_array() {
        items
            .iter::<Value>()
            .flatten()
            .map(|item| json(&item))
            .collect()
    } else if let Some(object) = value.as_object() {
        let mut map = serde_json::Map::new();
        for key in object.keys::<String>().flatten() {
            if let Ok(value) = object.get::<_, Value>(&key) {
                let value = json(&value)?;
                map.insert(key, value);
            }
        }
        Ok(Json::Object(map))
    } else {
        Ok(Json::Null)
    }
}

/// `16.0` as `16`: a range of a rule built from another step's result crossed
/// an isolate as a float, and a rule wants a whole number there.
fn number(value: f64) -> Json {
    if value.fract() != 0.0 {
        Json::from(value)
    } else if (0.0..=u64::MAX as f64).contains(&value) {
        Json::from(value as u64)
    } else if (i64::MIN as f64..0.0).contains(&value) {
        Json::from(value as i64)
    } else {
        Json::from(value)
    }
}
