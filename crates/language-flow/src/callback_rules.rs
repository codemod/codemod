//! PROTOTYPE: callback rules a model declares, applied when a query needs
//! them: "argument N of this call is called with value V".
//! Read from the JSON file in `CODEMOD_CALLBACK_RULES` for the comparison;
//! the proposal passes them from a workflow instead.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallbackRule {
    /// The module the called function comes from (`lodash`). Absent: a
    /// method call by name on any value (`.then`, `.map`).
    #[serde(default)]
    pub module: Option<String>,
    /// Functions of `module`, called as `map(xs, f)` or `_.map(xs, f)`.
    #[serde(default)]
    pub exports: Vec<String>,
    /// Method names, for rules without `module`.
    #[serde(default)]
    pub methods: Vec<String>,
    /// Position of the callback argument.
    pub callback: u32,
    /// What each parameter of the callback is, by position.
    #[serde(default)]
    pub params: Vec<Option<ParamSource>>,
}

#[derive(Debug, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum ParamSource {
    /// The call's argument at this position.
    Argument(u32),
    /// An element of the call's argument at this position.
    Element(u32),
    /// The object the method is called on.
    Receiver,
    /// An element of the object the method is called on.
    ReceiverElement,
}

pub fn rules() -> &'static [CallbackRule] {
    static RULES: OnceLock<Vec<CallbackRule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let Ok(path) = std::env::var("CODEMOD_CALLBACK_RULES") else {
            return Vec::new();
        };
        let text = std::fs::read_to_string(&path).expect("CODEMOD_CALLBACK_RULES file");
        serde_json::from_str(&text).expect("CODEMOD_CALLBACK_RULES json")
    })
}
