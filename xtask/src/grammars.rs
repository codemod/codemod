//! `cargo xtask grammars`: the grammar data `codemod/ast-edit` checks
//! templates with, taken from the grammar crates the engine links, so it
//! always matches the parsers. (Node builders are `root.builder`, from
//! `codemod/ast-grep`.)

use anyhow::{anyhow, Context, Result};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The engine's built-in languages: name, crate, and the grammar's folder
/// in that crate.
const LANGUAGES: &[(&str, &str, &str)] = &[
    ("bash", "tree-sitter-bash", ""),
    ("c", "tree-sitter-c", ""),
    ("cpp", "tree-sitter-cpp", ""),
    ("csharp", "tree-sitter-c-sharp", ""),
    ("css", "tree-sitter-css", ""),
    ("dart", "tree-sitter-dart", ""),
    ("elixir", "tree-sitter-elixir", ""),
    ("go", "tree-sitter-go", ""),
    ("haskell", "tree-sitter-haskell", ""),
    ("hcl", "tree-sitter-hcl", ""),
    ("html", "tree-sitter-html", ""),
    ("java", "tree-sitter-java", ""),
    ("javascript", "tree-sitter-javascript", ""),
    ("json", "tree-sitter-json", ""),
    ("kotlin", "tree-sitter-kotlin-sg", ""),
    ("lua", "tree-sitter-lua", ""),
    ("nix", "tree-sitter-nix", ""),
    ("php", "tree-sitter-php", "php_only"),
    ("python", "tree-sitter-python", ""),
    ("ruby", "tree-sitter-ruby", ""),
    ("rust", "tree-sitter-rust", ""),
    ("scala", "tree-sitter-scala", ""),
    ("solidity", "tree-sitter-solidity", ""),
    ("swift", "tree-sitter-swift", ""),
    ("tsx", "tree-sitter-typescript", "tsx"),
    ("typescript", "tree-sitter-typescript", "typescript"),
    ("yaml", "tree-sitter-yaml", ""),
];

pub fn generate(out: &Path) -> Result<()> {
    let crates = crate_dirs()?;
    std::fs::create_dir_all(out)?;
    for (name, krate, folder) in LANGUAGES {
        let dir = crates
            .get(*krate)
            .ok_or_else(|| anyhow!("{krate} is not a dependency of the workspace"))?
            .join(folder)
            .join("src");
        let grammar = read_json(&dir.join("grammar.json"))?;
        let node_types = read_json(&dir.join("node-types.json"))?;
        let data = compact(&grammar, &node_types)?;
        let text = serde_json::to_string(&data)? + "\n";
        std::fs::write(out.join(format!("{name}.json")), text)?;
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<Value> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

/// The source folder of each package in the workspace's dependency graph.
fn crate_dirs() -> Result<BTreeMap<String, PathBuf>> {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["metadata", "--format-version", "1", "--locked"])
        .output()?;
    if !output.status.success() {
        return Err(anyhow!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let mut dirs = BTreeMap::new();
    for package in metadata["packages"].as_array().into_iter().flatten() {
        let (Some(name), Some(manifest)) =
            (package["name"].as_str(), package["manifest_path"].as_str())
        else {
            continue;
        };
        if name.starts_with("tree-sitter-") {
            dirs.insert(
                name.to_string(),
                PathBuf::from(manifest).parent().unwrap().to_path_buf(),
            );
        }
    }
    Ok(dirs)
}

/// What ast-edit needs from a grammar:
/// - `rules`: how each node is written, without precedences, for builders;
/// - `supertypes`: the kinds each supertype stands for;
/// - `slots`: the kinds each field (and `""`, the children without a field)
///   of each node accepts, for checking what fills a template's hole.
fn compact(grammar: &Value, node_types: &Value) -> Result<Value> {
    let rules = grammar["rules"]
        .as_object()
        .ok_or_else(|| anyhow!("grammar.json has no rules"))?;
    let rules: Map<String, Value> = rules
        .iter()
        .map(|(name, rule)| (name.clone(), strip(rule)))
        .collect();
    let names = |key: &str| -> Vec<Value> {
        grammar[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().or_else(|| item["name"].as_str()))
            .map(|name| json!(name))
            .collect()
    };

    let mut supertypes = BTreeMap::new();
    let mut slots = BTreeMap::new();
    for node in node_types.as_array().into_iter().flatten() {
        let Some(kind) = node["type"].as_str() else {
            continue;
        };
        if !node["named"].as_bool().unwrap_or(false) {
            continue;
        }
        if let Some(subtypes) = node["subtypes"].as_array() {
            supertypes.insert(kind.to_string(), type_names(subtypes));
        }
        let mut node_slots = BTreeMap::new();
        for (field, info) in node["fields"].as_object().into_iter().flatten() {
            node_slots.insert(field.clone(), slot(info));
        }
        if node["children"].is_object() {
            node_slots.insert(String::new(), slot(&node["children"]));
        }
        if !node_slots.is_empty() {
            slots.insert(kind.to_string(), node_slots);
        }
    }
    Ok(json!({
        "word": grammar["word"],
        "extras": grammar["extras"].as_array().into_iter().flatten().map(strip).collect::<Vec<_>>(),
        "externals": names("externals"),
        "inline": names("inline"),
        "supertypes": supertypes,
        "slots": slots,
        "rules": rules,
    }))
}

fn type_names(types: &[Value]) -> Vec<String> {
    types
        .iter()
        .filter_map(|t| {
            let name = t["type"].as_str()?;
            Some(if t["named"].as_bool().unwrap_or(false) {
                name.to_string()
            } else {
                format!("'{name}")
            })
        })
        .collect()
}

/// `[multiple, required, kinds...]`; an unnamed token is written `'token`.
fn slot(info: &Value) -> Value {
    let types = type_names(
        info["types"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default(),
    );
    json!({
        "multiple": info["multiple"].as_bool().unwrap_or(false),
        "required": info["required"].as_bool().unwrap_or(false),
        "types": types,
    })
}

/// A rule without the parts that only steer the parser: precedences and
/// reserved-word sets.
fn strip(rule: &Value) -> Value {
    let kind = rule["type"].as_str().unwrap_or_default();
    match kind {
        "PREC" | "PREC_LEFT" | "PREC_RIGHT" | "PREC_DYNAMIC" | "RESERVED" => {
            strip(&rule["content"])
        }
        "TOKEN" | "IMMEDIATE_TOKEN" => json!({ "type": kind, "content": strip(&rule["content"]) }),
        "SEQ" | "CHOICE" => json!({
            "type": kind,
            "members": rule["members"].as_array().into_iter().flatten().map(strip).collect::<Vec<_>>(),
        }),
        "REPEAT" | "REPEAT1" => json!({ "type": kind, "content": strip(&rule["content"]) }),
        "FIELD" => {
            json!({ "type": kind, "name": rule["name"], "content": strip(&rule["content"]) })
        }
        "ALIAS" => json!({
            "type": kind,
            "value": rule["value"],
            "named": rule["named"],
            "content": strip(&rule["content"]),
        }),
        _ => rule.clone(),
    }
}
