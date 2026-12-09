use rquickjs::{Ctx, Error as QError, FromJs, IntoJs, Object, Result, Value};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsPosition {
    pub line: usize,
    pub column: usize,
    pub index: usize,
}

impl<'js> FromJs<'js> for JsPosition {
    fn from_js(_ctx: &Ctx<'js>, value: Value<'js>) -> Result<Self> {
        let ty_name = value.type_name();
        let obj = value
            .as_object()
            .ok_or(QError::new_from_js(ty_name, "Object"))?;
        let line = obj.get("line")?;
        let column = obj.get("column")?;
        let index = obj.get("index")?;
        Ok(Self {
            line,
            column,
            index,
        })
    }
}

impl<'js> IntoJs<'js> for JsPosition {
    fn into_js(self, ctx: &Ctx<'js>) -> Result<Value<'js>> {
        let obj = Object::new(ctx.clone())?;
        obj.set("line", self.line)?;
        obj.set("column", self.column)?;
        obj.set("index", self.index)?;
        obj.into_js(ctx)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsNodeRange {
    pub start: JsPosition,
    pub end: JsPosition,
}

impl<'js> FromJs<'js> for JsNodeRange {
    fn from_js(_ctx: &Ctx<'js>, value: Value<'js>) -> Result<Self> {
        let obj = value
            .as_object()
            .ok_or(QError::new_from_js(value.type_name(), "Object"))?;
        let start = obj.get("start")?;
        let end = obj.get("end")?;
        Ok(Self { start, end })
    }
}

impl<'js> IntoJs<'js> for JsNodeRange {
    fn into_js(self, ctx: &Ctx<'js>) -> Result<Value<'js>> {
        let obj = Object::new(ctx.clone())?;
        obj.set("start", self.start)?;
        obj.set("end", self.end)?;
        obj.into_js(ctx)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsEdit {
    #[serde(rename = "startPos")]
    pub start_pos: u32,
    #[serde(rename = "endPos")]
    pub end_pos: u32,
    #[serde(rename = "insertedText")]
    pub inserted_text: String,
    /// Set on edits from `codemod/ast-edit`: the nodes the text copies and
    /// the script line that made it.
    #[serde(rename = "astEdit", default, skip_serializing_if = "Option::is_none")]
    pub ast_edit: Option<AstEditMeta>,
    /// The text the edit was made on (`SgRootInner::text_id`), when a node
    /// made it: it is only valid on that text. A hidden property in JS.
    #[serde(skip)]
    pub tree: Option<usize>,
    /// The file the edit was made on (its root's `filename()`), when a node
    /// of a file made it: a workspace `commitChanges()` puts it there. A hidden
    /// property in JS.
    #[serde(skip)]
    pub file: Option<String>,
}

/// The hidden property that carries [`JsEdit::tree`].
const TREE: &str = "__codemodTree";
/// The hidden property that carries [`JsEdit::file`].
const FILE: &str = "__codemodFile";

impl JsEdit {
    /// The tree the edit was made from, if it is known.
    pub fn tree(&self) -> Option<usize> {
        self.tree
            .or_else(|| self.ast_edit.as_ref()?.root.map(|root| root as usize))
    }

    /// The file the edit was made on, if it is known.
    pub fn file(&self) -> Option<&str> {
        self.file
            .as_deref()
            .or_else(|| self.ast_edit.as_ref()?.file.as_deref())
            .filter(|file| !file.is_empty())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AstEditMeta {
    #[serde(default)]
    pub holes: Vec<AstEditHole>,
    #[serde(default)]
    pub origin: Option<String>,
    /// The tree the edit was made from (`rootId` of its target).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<f64>,
    /// The file of the edit's target (its root's `filename()`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AstEditHole {
    #[serde(rename = "startPos")]
    pub start_pos: u32,
    #[serde(rename = "endPos")]
    pub end_pos: u32,
    pub at: u32,
    pub length: u32,
    #[serde(default)]
    pub dedent: u32,
    #[serde(default)]
    pub indent: String,
}

impl JsEdit {
    pub fn into_splice(self) -> crate::ast_grep::splice::SpliceEdit {
        let (holes, origin) = match self.ast_edit {
            Some(meta) => (
                meta.holes
                    .into_iter()
                    .map(|hole| crate::ast_grep::splice::Hole {
                        from: (hole.start_pos as usize, hole.end_pos as usize),
                        at: hole.at as usize,
                        len: hole.length as usize,
                        dedent: hole.dedent as usize,
                        indent: hole.indent,
                    })
                    .collect(),
                Some(
                    meta.origin
                        .unwrap_or_else(|| "codemod/ast-edit".to_string()),
                ),
            ),
            None => (Vec::new(), None),
        };
        crate::ast_grep::splice::SpliceEdit {
            start: self.start_pos as usize,
            end: self.end_pos as usize,
            text: self.inserted_text,
            holes,
            origin,
        }
    }
}

impl<'js> FromJs<'js> for JsEdit {
    fn from_js(_ctx: &Ctx<'js>, value: Value<'js>) -> Result<Self> {
        let obj = value
            .as_object()
            .ok_or(QError::new_from_js(value.type_name(), "Object"))?;
        let start_pos = obj.get("startPos")?;
        let end_pos = obj.get("endPos")?;
        let inserted_text = obj.get("insertedText")?;
        let tree = obj.get::<_, Option<f64>>(TREE)?.map(|tree| tree as usize);
        let file = obj.get::<_, Option<String>>(FILE)?;
        let ast_edit = match obj.get::<_, Value>("astEdit")? {
            value if value.is_undefined() || value.is_null() => None,
            value => {
                let json = _ctx
                    .json_stringify(value)?
                    .map(|json| json.to_string())
                    .transpose()?
                    .unwrap_or_default();
                Some(serde_json::from_str(&json).map_err(|error| {
                    QError::new_from_js_message("value", "astEdit", error.to_string())
                })?)
            }
        };
        Ok(Self {
            start_pos,
            end_pos,
            inserted_text,
            ast_edit,
            tree,
            file,
        })
    }
}

impl<'js> IntoJs<'js> for JsEdit {
    fn into_js(self, ctx: &Ctx<'js>) -> Result<Value<'js>> {
        let obj = Object::new(ctx.clone())?;
        obj.set("startPos", self.start_pos)?;
        obj.set("endPos", self.end_pos)?;
        obj.set("insertedText", self.inserted_text)?;
        if let Some(meta) = self.ast_edit {
            let json = serde_json::to_string(&meta).map_err(|error| {
                QError::new_into_js_message("astEdit", "value", error.to_string())
            })?;
            obj.set("astEdit", ctx.json_parse(json)?)?;
        }
        if let Some(tree) = self.tree {
            obj.prop(TREE, tree as f64)?;
        }
        if let Some(file) = self.file {
            obj.prop(FILE, file)?;
        }
        obj.into_js(ctx)
    }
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
