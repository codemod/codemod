use serde::{Deserialize, Serialize};
use thiserror::Error;

/// A position in a file: `{ line, column, index }` in JavaScript.
#[derive(Serialize, Deserialize, Debug, Clone, codemod_bind::Object)]
pub struct JsPosition {
    pub line: usize,
    pub column: usize,
    pub index: usize,
}

/// `{ start, end }` in JavaScript.
#[derive(Serialize, Deserialize, Debug, Clone, codemod_bind::Object)]
pub struct JsNodeRange {
    pub start: JsPosition,
    pub end: JsPosition,
}

/// An edit: `{ startPos, endPos, insertedText }` in JavaScript.
#[derive(Serialize, Deserialize, Debug, Clone, codemod_bind::Object)]
pub struct JsEdit {
    #[serde(rename = "startPos")]
    pub start_pos: u32,
    #[serde(rename = "endPos")]
    pub end_pos: u32,
    #[serde(rename = "insertedText")]
    pub inserted_text: String,
}

#[derive(Error, Debug)]
pub enum AstGrepError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[cfg(feature = "native")]
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("Language error: {0}")]
    Language(String),
    #[error("Config error: {0}")]
    Config(String),
    #[error("Path error: {0}")]
    Path(String),
    #[error("Glob error: {0}")]
    Glob(String),
}

#[derive(Debug, Clone)]
pub struct AstGrepMatch {
    pub file_path: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub start_column: usize,
    pub end_line: usize,
    pub end_column: usize,
    pub match_text: String,
    pub rule_id: String,
}
