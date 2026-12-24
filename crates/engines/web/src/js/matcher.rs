//! The matchers that JavaScript gives, as in the library of the CLI. There,
//! a pattern that is none ends the isolate with what was wrong. A panic would
//! end this whole module, so it is an error here.

use ast_grep_core::Pattern;
use rquickjs::{Ctx, Exception, Result, Value};

use crate::language::Lang;
use crate::matcher::Matcher;

#[path = "../../../src/js/matcher.rs"]
mod shared;

pub(super) fn matcher<'js>(ctx: &Ctx<'js>, value: Value<'js>, language: Lang) -> Result<Matcher> {
    let Some(text) = value.as_string() else {
        return shared::matcher(ctx, value, language);
    };
    Pattern::try_new(&text.to_string()?, language)
        .map(Matcher::Pattern)
        .map_err(|why| Exception::throw_type(ctx, &why.to_string()))
}
