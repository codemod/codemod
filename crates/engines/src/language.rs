//! The languages that ast-grep parses: those built into it, and those whose
//! parser the program downloaded (`blood/grammars`) and added here.

use std::borrow::Cow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::str::FromStr;
use std::sync::RwLock;

use ast_grep_core::matcher::{Pattern, PatternBuilder, PatternError};
use ast_grep_core::tree_sitter::{LanguageExt, StrDoc, TSLanguage};
use ast_grep_core::{AstGrep, Language};
use ast_grep_language::SupportLang;
use libloading::{Library, Symbol};
use serde::{Deserialize, Deserializer};
use serde_json::json;

use crate::{failure, message, read};

/// What a parsed text is to ast-grep.
pub(crate) type Doc = StrDoc<Lang>;

pub(crate) fn source(grep: &AstGrep<Doc>) -> &str {
    grep.source()
}

#[derive(Clone, Copy)]
pub(crate) enum Lang {
    BuiltIn(SupportLang),
    Added(&'static Added),
}

/// A language with a parser of its own. It is never freed, and neither is the
/// parser's library: trees point into it.
pub(crate) struct Added {
    name: String,
    /// What stands for `$` in patterns, where the language has no `$`.
    expando: char,
    parser: TSLanguage,
}

static ADDED: RwLock<Vec<&'static Added>> = RwLock::new(Vec::new());

fn added() -> Vec<&'static Added> {
    ADDED.read().map(|all| all.clone()).unwrap_or_default()
}

/// Why the parsers that could not be made ready are not.
static REFUSED: RwLock<Vec<(String, String)>> = RwLock::new(Vec::new());

fn refused(name: &str) -> Option<String> {
    let all = REFUSED.read().ok()?;
    let (_, why) = all.iter().find(|(known, _)| known == name)?;
    Some(why.clone())
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Given {
    Parser(Parser),
    /// It could not be downloaded.
    Refused {
        name: String,
        refused: String,
    },
}

pub(crate) fn given(input: &[u8]) -> Vec<u8> {
    let (name, why) = match read::<Given>(input) {
        Ok((Given::Parser(parser), _)) => {
            let name = parser.name.clone();
            match add(parser) {
                Ok(()) => return message(&json!({}), &[]),
                Err(why) => (name, why),
            }
        }
        Ok((Given::Refused { name, refused }, _)) => (name, refused),
        Err(why) => return failure(why),
    };
    if let Ok(mut all) = REFUSED.write() {
        all.push((name, why));
    }
    message(&json!({}), &[])
}

pub(crate) fn about(name: &str) -> Vec<u8> {
    let unknown = name.parse::<Lang>().err();
    message(
        &json!({ "unknown": unknown, "refused": refused(name).is_some() }),
        &[],
    )
}

/// A parser to load.
#[derive(Deserialize)]
struct Parser {
    name: String,
    library: String,
    symbol: String,
    expando: char,
}

/// Load a parser. One that is loaded already stays as it is.
fn add(parser: Parser) -> Result<(), String> {
    // Held while loading: the same parser may come from two tasks.
    let mut all = ADDED.write().map_err(|e| e.to_string())?;
    if all.iter().any(|known| known.name == parser.name) {
        return Ok(());
    }
    let language = load(&parser)?;
    all.push(Box::leak(Box::new(Added {
        name: parser.name,
        expando: parser.expando,
        parser: language,
    })));
    Ok(())
}

fn load(parser: &Parser) -> Result<TSLanguage, String> {
    let told = |what: &str, why: &dyn fmt::Display| format!("{what} {}: {why}", parser.library);
    // SAFETY: the program made sure that the library is a tree-sitter parser
    // with this entry point, and it stays loaded.
    let language = unsafe {
        let library = Library::new(&parser.library).map_err(|e| told("cannot load", &e))?;
        let library: &'static Library = Box::leak(Box::new(library));
        let entry: Symbol<unsafe extern "C" fn() -> tree_sitter::Language> = library
            .get(parser.symbol.as_bytes())
            .map_err(|e| told("no parser in", &e))?;
        entry()
    };
    let version = language.abi_version();
    let known = tree_sitter::MIN_COMPATIBLE_LANGUAGE_VERSION..=tree_sitter::LANGUAGE_VERSION;
    if known.contains(&version) {
        Ok(language)
    } else {
        Err(told(
            "no use for",
            &format_args!("it is of version {version}"),
        ))
    }
}

impl FromStr for Lang {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, String> {
        if let Ok(language) = name.parse() {
            return Ok(Self::BuiltIn(language));
        }
        let found = added().into_iter().find(|language| language.name == name);
        found.map(Self::Added).ok_or_else(|| match refused(name) {
            Some(why) => format!("Unsupported language: {name}. Its parser is not there: {why}"),
            None => format!("Unsupported language: {name}"),
        })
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
        match self {
            Self::BuiltIn(language) => language.fmt(f),
            Self::Added(language) => f.write_str(&language.name),
        }
    }
}

impl fmt::Debug for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl PartialEq for Lang {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::BuiltIn(a), Self::BuiltIn(b)) => a == b,
            (Self::Added(a), Self::Added(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

impl Eq for Lang {}

impl Hash for Lang {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::BuiltIn(language) => language.hash(state),
            Self::Added(language) => language.name.hash(state),
        }
    }
}

impl Language for Lang {
    fn pre_process_pattern<'q>(&self, query: &'q str) -> Cow<'q, str> {
        match self {
            Self::BuiltIn(language) => language.pre_process_pattern(query),
            Self::Added(language) => {
                Cow::Owned(query.replace('$', language.expando.encode_utf8(&mut [0; 4])))
            }
        }
    }

    fn meta_var_char(&self) -> char {
        match self {
            Self::BuiltIn(language) => language.meta_var_char(),
            Self::Added(_) => '$',
        }
    }

    fn expando_char(&self) -> char {
        match self {
            Self::BuiltIn(language) => language.expando_char(),
            Self::Added(language) => language.expando,
        }
    }

    fn kind_to_id(&self, kind: &str) -> u16 {
        match self {
            Self::BuiltIn(language) => language.kind_to_id(kind),
            Self::Added(language) => language.parser.id_for_node_kind(kind, true),
        }
    }

    fn field_to_id(&self, field: &str) -> Option<u16> {
        match self {
            Self::BuiltIn(language) => language.field_to_id(field),
            Self::Added(language) => language.parser.field_id_for_name(field).map(|id| id.get()),
        }
    }

    /// Only what is built in: the program knows the files of the others.
    fn from_path<P: AsRef<Path>>(path: P) -> Option<Self> {
        SupportLang::from_path(path).map(Self::BuiltIn)
    }

    fn build_pattern(&self, builder: &PatternBuilder) -> Result<Pattern, PatternError> {
        match self {
            Self::BuiltIn(language) => language.build_pattern(builder),
            Self::Added(_) => builder.build(|text| StrDoc::try_new(text, *self)),
        }
    }
}

impl LanguageExt for Lang {
    fn get_ts_language(&self) -> TSLanguage {
        match self {
            Self::BuiltIn(language) => language.get_ts_language(),
            Self::Added(language) => language.parser.clone(),
        }
    }
}
