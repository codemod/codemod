//! The languages, and the one parser that the page has at a time.

use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use std::str::FromStr;

use ast_grep_core::matcher::{Pattern, PatternBuilder, PatternError};
use ast_grep_core::{AstGrep, Language};
use serde::{Deserialize, Deserializer};

use crate::{page, tree};

pub(crate) use tree::Doc;

pub(crate) fn source(grep: &AstGrep<Doc>) -> &str {
    grep.root().get_doc().text()
}

/// A language, by its place among all.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Lang(usize);

/// A name, and what stands for `$` in patterns, where the language has no
/// `$`.
type Known = (String, char);

/// What the parser calls its kinds and fields, by number.
#[derive(Default, Deserialize)]
pub(crate) struct Names {
    pub kinds: Vec<String>,
    pub fields: Vec<String>,
}

thread_local! {
    static LANGUAGES: RefCell<Vec<Known>> = const { RefCell::new(Vec::new()) };
    static PARSER: RefCell<Option<Rc<Names>>> = const { RefCell::new(None) };
}

pub(crate) fn set_languages(input: &[u8]) {
    page::tell_panics();
    LANGUAGES.set(serde_json::from_slice(input).unwrap_or_default());
}

pub(crate) fn set_parser(input: &[u8]) {
    PARSER.set(serde_json::from_slice(input).ok().map(Rc::new));
}

pub(crate) fn has_parser() -> bool {
    PARSER.with_borrow(Option::is_some)
}

pub(crate) fn names() -> Rc<Names> {
    PARSER.with_borrow(Option::clone).unwrap_or_default()
}

/// Ask the parser for the number of a kind or a field.
fn number(what: &str, name: &str) -> u16 {
    page::ask(what, name.as_bytes())
        .ok()
        .and_then(|answer| Some(u16::from_le_bytes(*answer.first_chunk()?)))
        .unwrap_or(0)
}

/// The number of a field that the parser knows.
pub(crate) fn field(name: &str) -> Option<u16> {
    Some(number("field", name)).filter(|id| *id != 0)
}

impl FromStr for Lang {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        LANGUAGES
            .with_borrow(|all| all.iter().position(|(known, _)| known == name))
            .map(Self)
            .ok_or_else(|| format!("Language {name} is not supported."))
    }
}

impl<'de> Deserialize<'de> for Lang {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        name.parse().map_err(serde::de::Error::custom)
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        LANGUAGES.with_borrow(|all| f.write_str(&all[self.0].0))
    }
}

impl Language for Lang {
    fn expando_char(&self) -> char {
        LANGUAGES.with_borrow(|all| all[self.0].1)
    }

    /// As ast-grep does it for the languages that it knows: the `$` of
    /// `$A`, `$$A`, `$$$A` and `$$$` becomes what the parser accepts.
    fn pre_process_pattern<'q>(&self, query: &'q str) -> Cow<'q, str> {
        let expando = self.expando_char();
        let mut out = String::with_capacity(query.len());
        let mut dollars = 0;
        let put = |out: &mut String, dollars: usize, replace: bool| {
            let sigil = if replace || dollars == 3 {
                expando
            } else {
                '$'
            };
            out.extend(std::iter::repeat_n(sigil, dollars));
        };
        for c in query.chars() {
            if c == '$' {
                dollars += 1;
                continue;
            }
            put(&mut out, dollars, matches!(c, 'A'..='Z' | '_'));
            dollars = 0;
            out.push(c);
        }
        put(&mut out, dollars, false);
        Cow::Owned(out)
    }

    fn kind_to_id(&self, kind: &str) -> u16 {
        number("kind", kind)
    }

    fn field_to_id(&self, name: &str) -> Option<u16> {
        field(name)
    }

    fn build_pattern(&self, builder: &PatternBuilder) -> Result<Pattern, PatternError> {
        builder.build(|text| Doc::parse(text, *self))
    }
}
