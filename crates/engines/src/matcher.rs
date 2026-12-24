//! What `find`, `matches` and the like look for: a pattern, a kind, or an
//! ast-grep rule.

use std::borrow::Cow;

use ast_grep_config::{DeserializeEnv, RuleCore, SerializableRuleCore};
use ast_grep_core::matcher::KindMatcher;
use ast_grep_core::meta_var::MetaVarEnv;
use ast_grep_core::{Doc, Node, Pattern};
use serde_json::Value as Json;

use crate::language::Lang;

/// Why something else than those is refused.
const NOTHING: &str = "Matcher must be an object with a 'pattern' or 'kind' property";

#[allow(clippy::large_enum_variant)]
pub enum Matcher {
    Pattern(Pattern),
    Kind(KindMatcher),
    Rule(RuleCore),
}

impl ast_grep_core::Matcher for Matcher {
    fn match_node_with_env<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        env: &mut Cow<'_, MetaVarEnv<'tree, D>>,
    ) -> Option<Node<'tree, D>> {
        match self {
            Self::Pattern(pattern) => pattern.match_node_with_env(node, env),
            Self::Kind(kind) => kind.match_node_with_env(node, env),
            Self::Rule(rule) => rule.match_node_with_env(node, env),
        }
    }
}

impl Matcher {
    pub(crate) fn pattern(text: &str, language: Lang) -> Self {
        Self::Pattern(Pattern::new(text, language))
    }

    pub(crate) fn kind(id: u16) -> Self {
        Self::Kind(KindMatcher::from_id(id))
    }

    pub(crate) fn from_json(given: Json, language: Lang) -> Result<Self, String> {
        match given {
            Json::String(pattern) => Ok(Self::pattern(&pattern, language)),
            Json::Number(kind) => {
                let id = kind.as_u64().and_then(|kind| u16::try_from(kind).ok());
                id.map(Self::kind)
                    .ok_or_else(|| format!("{kind} is not a node kind id"))
            }
            Json::Object(_) => {
                let rule: SerializableRuleCore =
                    serde_json::from_value(given).map_err(|e| e.to_string())?;
                let rule = rule.get_matcher(DeserializeEnv::new(language));
                rule.map(Self::Rule).map_err(|e| e.to_string())
            }
            _ => Err(NOTHING.into()),
        }
    }
}
