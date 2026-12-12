use crate::ast_grep::types::AstGrepError;
#[cfg(all(feature = "wasm", target_arch = "wasm32"))]
use crate::ast_grep::wasm_lang::WasmLang as SupportLang;
#[cfg(feature = "native")]
use crate::sandbox::engine::codemod_lang::CodemodLang as SupportLang;
use ast_grep_config::{DeserializeEnv, RuleCore, SerializableRuleCore};
use ast_grep_core::{
    matcher::{KindMatcher, Matcher},
    meta_var::MetaVarEnv,
    Doc, Node, Pattern,
};
#[cfg(all(
    not(all(feature = "wasm", target_arch = "wasm32")),
    not(feature = "native")
))]
use ast_grep_language::SupportLang;
use rquickjs::{Ctx, Exception, FromJs, Result as QResult, Value};
use bit_set::BitSet;
use std::borrow::Cow;
use std::str::FromStr;

use super::serde::JsValue;

#[allow(clippy::large_enum_variant)]
pub enum JsMatcherRjs {
    Pattern(Pattern),
    Kind(KindMatcher),
    Config(RuleCore),
}

impl Matcher for JsMatcherRjs {
    fn match_node_with_env<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        env: &mut Cow<'_, MetaVarEnv<'tree, D>>,
    ) -> Option<Node<'tree, D>> {
        match self {
            JsMatcherRjs::Pattern(p) => p.match_node_with_env(node, env),
            JsMatcherRjs::Kind(k) => k.match_node_with_env(node, env),
            JsMatcherRjs::Config(c) => c.match_node_with_env(node, env),
        }
    }

    fn potential_kinds(&self) -> Option<BitSet> {
        match self {
            JsMatcherRjs::Pattern(p) => p.potential_kinds(),
            JsMatcherRjs::Kind(k) => k.potential_kinds(),
            JsMatcherRjs::Config(c) => c.potential_kinds(),
        }
    }
}

// Convert a JavaScript value to an appropriate ast-grep matcher
pub fn convert_matcher<'js>(
    value: Value<'js>,
    lang: SupportLang,
    ctx: &Ctx<'js>,
) -> QResult<JsMatcherRjs> {
    if value.is_string() {
        let pattern_str = value.as_string().unwrap().to_string()?;
        let pattern = Pattern::new(&pattern_str, lang);
        return Ok(JsMatcherRjs::Pattern(pattern));
    } else if value.is_number() {
        let kind_id = value.as_number().unwrap() as u16;
        let kind_matcher = KindMatcher::from_id(kind_id);
        return Ok(JsMatcherRjs::Kind(kind_matcher));
    } else if value.is_object() {
        let js_value = JsValue::from_js(ctx, value)?;
        return rule_matcher(js_value.0, lang).map_err(|e| Exception::throw_type(ctx, &e));
    }

    Err(Exception::throw_type(
        ctx,
        "Matcher must be an object with a 'pattern' or 'kind' property",
    ))
}

/// Numbers that crossed an isolate boundary as `16.0` become `16`, so a
/// `range` rule built from another step's result deserializes.
fn integral_floats(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|_| !n.is_i64() && !n.is_u64()) {
                if f.fract() == 0.0 && f >= 0.0 && f <= u64::MAX as f64 {
                    *value = serde_json::Value::from(f as u64);
                } else if f.fract() == 0.0 && f < 0.0 && f >= i64::MIN as f64 {
                    *value = serde_json::Value::from(f as i64);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(integral_floats),
        serde_json::Value::Object(map) => map.values_mut().for_each(integral_floats),
        _ => {}
    }
}

/// A matcher from a rule object (`{ rule: { pattern: ... } }`, as JSON).
pub fn rule_matcher(
    mut rule: serde_json::Value,
    lang: SupportLang,
) -> Result<JsMatcherRjs, String> {
    integral_floats(&mut rule);
    let serde_value: SerializableRuleCore =
        serde_json::from_value(rule).map_err(|e| e.to_string())?;
    let env = DeserializeEnv::new(lang);
    let config = serde_value.get_matcher(env).map_err(|e| with_causes(&e))?;
    Ok(JsMatcherRjs::Config(config))
}

/// An error with the errors under it: ast-grep's own message is only
/// "`rule` is not configured correctly.", the reason is in its source.
fn with_causes(error: &dyn std::error::Error) -> String {
    let mut parts = vec![error.to_string()];
    let mut source = error.source();
    while let Some(cause) = source {
        parts.push(cause.to_string());
        source = cause.source();
    }
    parts
        .iter()
        .map(|part| part.trim_end_matches('.'))
        .collect::<Vec<_>>()
        .join(": ")
}

/// A matcher from a JSON value: a pattern string, a kind id, or a rule object.
pub fn json_matcher(value: serde_json::Value, lang: SupportLang) -> Result<JsMatcherRjs, String> {
    match value {
        serde_json::Value::String(pattern) => {
            Ok(JsMatcherRjs::Pattern(Pattern::new(&pattern, lang)))
        }
        serde_json::Value::Number(kind) => {
            let kind = kind
                .as_u64()
                .and_then(|kind| u16::try_from(kind).ok())
                .ok_or_else(|| format!("{kind} is not a node kind id"))?;
            Ok(JsMatcherRjs::Kind(KindMatcher::from_id(kind)))
        }
        rule @ serde_json::Value::Object(_) => rule_matcher(rule, lang),
        _ => Err("Matcher must be an object with a 'pattern' or 'kind' property".to_string()),
    }
}

pub fn detect_language_from_extension(extension: &str) -> Result<&'static str, AstGrepError> {
    detect_language_from_extension_with_xml_availability(extension, || {
        SupportLang::from_str("xml").is_ok()
    })
}

fn detect_language_from_extension_with_xml_availability(
    extension: &str,
    xml_parser_available: impl FnOnce() -> bool,
) -> Result<&'static str, AstGrepError> {
    match extension.to_lowercase().as_str() {
        "js" | "mjs" | "cjs" => Ok("javascript"),
        "ts" | "mts" | "cts" => Ok("typescript"),
        "tsx" => Ok("tsx"),
        "jsx" => Ok("javascript"), // JSX files often use .js extension
        "py" | "pyi" => Ok("python"),
        "rs" => Ok("rust"),
        "go" => Ok("go"),
        "java" => Ok("java"),
        "c" => Ok("c"),
        "cpp" | "cc" | "cxx" | "c++" => Ok("cpp"),
        "h" | "hpp" | "hxx" => Ok("cpp"), // Header files
        "cs" => Ok("csharp"),
        "php" => Ok("php"),
        "rb" => Ok("ruby"),
        "swift" => Ok("swift"),
        "kt" | "kts" => Ok("kotlin"),
        "scala" => Ok("scala"),
        "html" | "htm" => Ok("html"),
        "css" => Ok("css"),
        "scss" => Ok("scss"),
        "less" => Ok("less"),
        "json" => Ok("json"),
        "yaml" | "yml" => Ok("yaml"),
        "xml" | "csproj" | "props" | "targets" | "config" | "resx" | "xaml" => {
            if xml_parser_available() {
                Ok("xml")
            } else {
                Err(AstGrepError::Language(
                    "Unsupported file extension: XML parser is not available".to_string(),
                ))
            }
        }
        "sql" => Ok("sql"),
        "sh" | "bash" => Ok("bash"),
        "lua" => Ok("lua"),
        "dart" => Ok("dart"),
        "elixir" | "ex" | "exs" => Ok("elixir"),
        "elm" => Ok("elm"),
        "haskell" | "hs" => Ok("haskell"),
        "thrift" => Ok("thrift"),
        _ => Err(AstGrepError::Language(format!(
            "Unsupported file extension: {extension}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        detect_language_from_extension, detect_language_from_extension_with_xml_availability,
    };

    #[test]
    #[cfg(all(feature = "wasm", target_arch = "wasm32"))]
    fn detects_xml_family_extensions_when_parser_is_available() {
        for extension in [
            "xml", "csproj", "props", "targets", "config", "resx", "xaml",
        ] {
            assert_eq!(detect_language_from_extension(extension).unwrap(), "xml");
        }
    }

    #[test]
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    fn detects_native_xml_family_extensions_when_parser_is_available() {
        for extension in [
            "xml", "csproj", "props", "targets", "config", "resx", "xaml",
        ] {
            assert_eq!(
                detect_language_from_extension_with_xml_availability(extension, || true).unwrap(),
                "xml"
            );
        }
    }

    #[test]
    #[cfg(all(feature = "native", not(target_arch = "wasm32")))]
    fn rejects_native_xml_family_extensions_when_parser_is_unavailable() {
        let error = detect_language_from_extension_with_xml_availability("csproj", || false)
            .expect_err("csproj should require the XML parser");

        assert!(error
            .to_string()
            .contains("Unsupported file extension: XML parser is not available"));
    }

    #[test]
    fn rejects_unknown_extensions() {
        assert!(detect_language_from_extension("unknown").is_err());
    }
}

#[cfg(test)]
mod rule_error_tests {
    use super::{rule_matcher, SupportLang};

    /// A rule ast-grep refuses says why, not only that it is wrong.
    #[test]
    fn a_refused_rule_says_why() {
        let rule = serde_json::json!({ "rule": { "kind": "variable_declarator", "has": { "field": "name" } } });
        let Err(error) = rule_matcher(
            rule,
            "typescript"
                .parse::<SupportLang>()
                .unwrap_or_else(|_| panic!("typescript")),
        ) else {
            panic!("the rule was accepted");
        };
        let reason = error.strip_prefix("`rule` is not configured correctly: ");
        assert!(reason.is_some_and(|reason| !reason.is_empty()), "{error}");
    }
}
