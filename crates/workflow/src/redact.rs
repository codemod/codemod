//! Keeping known credentials out of what a run records and reports.
//!
//! A run knows some of the secrets it handles: parameters the workflow marks
//! secret (`@secret` in `workflow.ts`, `secret: true` in workflow.yaml),
//! the values of environment variables whose names say they hold one
//! (`GITHUB_TOKEN`, `*_API_KEY`, ...), header values an `http()` step reads
//! from the environment, and an `agent()` step's `apiKey`. The run's
//! [`Redactor`] holds them, and everything the run writes down or reports
//! goes through it first: run and step records (`RedactingStore`), events
//! (and so the journal, `--format jsonl` and the TUI: `RedactingSink`), and
//! the questions it asks. Each value is replaced by a marker naming where it
//! came from, `[redacted:param.token]`, `[redacted:env.GITHUB_TOKEN]`, never
//! by anything derived from the value.
//!
//! The workflow itself still gets the real values. A resumed run gets them
//! back too: markers for a parameter or an environment variable are filled
//! in again from what the resumed run was given (the parameter passed
//! again, the variable set again) in the step history the body replays, so
//! finished steps still match and are not run again. A run that cannot fill
//! one in refuses to resume and says what it needs.
//!
//! This is not a secret scanner. Only values the run knows are replaced:
//! a credential in a parameter that is not marked secret, in a file, or
//! printed by a command in another form (encoded, split, quoted) is not
//! detected. Values shorter than [`MIN_SECRET_LEN`] (environment variables
//! read for their name: [`MIN_ENV_SECRET_LEN`]; values a resume cannot get
//! back, see [`is_restorable`]: [`MIN_UNKEPT_LEN`]) are not searched for in
//! text, where they would match too much; a secret parameter's own value is
//! replaced whatever its length.
//!
//! A value on several lines (a private key) is also searched for a line at
//! a time, each line of at least [`MIN_FRAGMENT_LEN`] characters standing
//! for that part of it (`[redacted:param.key#2]`): output is reported a line
//! at a time, and cut. Shorter lines of it are not searched for.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, RwLock};

use butterflow_state::run_store::{
    Redactions, RunLease, RunRecord, RunStore, SharedValue, StepRecord, StoreResult, TargetHolder,
    UnreadableRun, REDACTIONS_FORMAT,
};
use serde_json::Value;

use crate::events::{Event, EventSink, StepResult};
use crate::interaction::Approval;

/// The shortest secret value searched for in text.
pub const MIN_SECRET_LEN: usize = 4;
/// The shortest value of a credential-like environment variable searched
/// for in text: shorter ones are flags and ids rather than credentials.
pub const MIN_ENV_SECRET_LEN: usize = 8;
/// The shortest value a resume cannot get back (`agent.apiKey`,
/// `http.header`, `http.set-cookie`) searched for in text. Replaced in a
/// later step's key, such a value keeps that step from being matched on
/// resume, so a short one (`test`) would make ordinary commands
/// (`npm test`) unresumable.
pub const MIN_UNKEPT_LEN: usize = 8;
/// The shortest line of a value on several lines searched for on its own.
pub const MIN_FRAGMENT_LEN: usize = 8;

/// The process environment, without the variables whose name or value is
/// not UTF-8 (which [`std::env::vars`] panics on): a run does not fail over
/// a variable it does not read.
pub fn environment() -> impl Iterator<Item = (String, String)> {
    std::env::vars_os()
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
}

const MARKER_OPEN: &str = "[redacted:";
/// What starts a marker, or the escaped literal text (see [`Redactions`]).
const OPEN_WORD: &str = "[redacted";
/// The literal text `[redacted` in the stored form.
const LITERAL_OPEN: &str = "[redacted!";

/// What replaces a secret from `source` (`param.token`, `env.NPM_TOKEN`).
pub fn marker(source: &str) -> String {
    format!("{MARKER_OPEN}{source}]")
}

/// Whether `source` can be a marker's source.
fn is_source(source: &str) -> bool {
    !source.is_empty()
        && source
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '#'))
}

/// The source a line of a value on several lines comes from: `param.key`
/// for `param.key#2`.
pub fn base_source(source: &str) -> &str {
    source.split_once('#').map_or(source, |(base, _)| base)
}

/// The sources of the marker-shaped text in `text`, read as plain text
/// (what a run shows; not the stored form).
pub fn sources_in(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find(MARKER_OPEN) {
        rest = &rest[start + MARKER_OPEN.len()..];
        let Some(end) = rest.find(']') else { break };
        let source = &rest[..end];
        if is_source(source) {
            found.insert(source.to_string());
        }
        rest = &rest[end..];
    }
    found
}

/// The sources of the markers in stored-form text (escaped literals are
/// not markers), or why it is not in that form.
fn stored_markers(text: &str) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find(OPEN_WORD) {
        let after = &rest[start + OPEN_WORD.len()..];
        if let Some(next) = after.strip_prefix('!') {
            rest = next;
            continue;
        }
        let body = after
            .strip_prefix(':')
            .ok_or_else(|| format!("'{OPEN_WORD}' is neither a marker nor escaped"))?;
        let end = body.find(']').ok_or("a marker is not closed")?;
        if !is_source(&body[..end]) {
            return Err(format!(
                "a marker names no valid source ('{}')",
                &body[..end]
            ));
        }
        found.insert(body[..end].to_string());
        rest = &body[end + 1..];
    }
    Ok(found)
}

/// Why a record without [`Redactions`] that holds marker-shaped `what`
/// is not replayed.
fn unproven(what: &str) -> String {
    format!(
        "it was recorded without the provenance this version keeps for replaced values, and holds {what}, which could be a value a codemod replaced or text the run produced"
    )
}

/// Whether a marker's value comes back on resume: a parameter (given
/// again) or an environment variable (set again). Others (`agent.apiKey`,
/// `http.header`, `http.set-cookie`) are left as they are, also in step
/// keys, which leave those values out in the first place.
pub fn is_restorable(source: &str) -> bool {
    source.starts_with("param.") || source.starts_with("env.") || is_nested(source)
}

/// The shortest value from `source` searched for in text.
fn min_len(source: &str) -> usize {
    if is_restorable(source) {
        MIN_SECRET_LEN
    } else {
        MIN_UNKEPT_LEN
    }
}

/// Whether a marker's source is a nested codemod's own secret parameter
/// (`nested.<step>.param.<name>`, see [`Redactor::add_nested_params`]). Its
/// value comes back when the nested codemod runs again with its parameters,
/// not from what the resume is given: a resume does not ask for it, and a
/// record replayed without the codemod running again keeps the marker.
pub fn is_nested(source: &str) -> bool {
    source.starts_with("nested.")
}

/// Whether an environment variable's name says it holds a credential:
/// one of its `_`-separated words is `TOKEN`, `SECRET`, `PASSWORD`,
/// `PASSWD`, `APIKEY`, `CREDENTIAL(S)`, `COOKIE` or `AUTH`, or it has
/// `API_KEY`, `ACCESS_KEY` or `PRIVATE_KEY` in it. Names that hold paths
/// or sockets (`*_FILE`, `*_PATH`, `*_DIR`, `*_SOCK`) do not.
pub fn is_secret_env(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    let words: Vec<&str> = upper.split('_').filter(|w| !w.is_empty()).collect();
    if matches!(
        words.last().copied(),
        Some("FILE" | "PATH" | "DIR" | "SOCK" | "SOCKET")
    ) {
        return false;
    }
    words.iter().any(|word| {
        matches!(
            *word,
            "TOKEN"
                | "SECRET"
                | "PASSWORD"
                | "PASSWD"
                | "APIKEY"
                | "CREDENTIAL"
                | "CREDENTIALS"
                | "COOKIE"
                | "AUTH"
        )
    }) || words
        .windows(2)
        .any(|pair| matches!(pair, ["API" | "ACCESS" | "PRIVATE", "KEY"]))
}

#[derive(Clone)]
struct Secret {
    source: String,
    /// Other sources known to give the same value (a resume may know it
    /// from another one first).
    also: Vec<String>,
    value: String,
    /// The value as it appears inside a JSON string.
    escaped: String,
    /// Common percent-encoded spellings, for reports only.
    url_encoded: Vec<String>,
    /// Searched for in text (long enough).
    searched: bool,
}

/// The secrets a run knows, and what replaces them. Shared by a run and the
/// codemods nested in it; secrets met while the run goes on are added.
#[derive(Default)]
pub struct Redactor {
    inner: RwLock<Inner>,
}

impl std::fmt::Debug for Redactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redactor").finish_non_exhaustive()
    }
}

#[derive(Default)]
struct Inner {
    /// Longest value first, so a secret containing another is replaced
    /// whole.
    secrets: Vec<Secret>,
    /// Extra spellings and fragments searched only in reports, never for
    /// building markers that resume needs to fill in.
    report_values: BTreeMap<String, String>,
    /// Parameters the workflow marks secret: replaced in the run's
    /// recorded parameters by name, whatever their value.
    params: BTreeSet<String>,
    /// The run store's local key, for fingerprints of values several
    /// sources give (see [`SharedValue`]).
    key: Option<Vec<u8>>,
}

fn escaped_json_string(value: &str) -> String {
    serde_json::to_string(value)
        .map(|quoted| quoted[1..quoted.len() - 1].to_string())
        .unwrap_or_else(|_| value.to_string())
}

fn url_spellings(value: &str) -> Vec<String> {
    use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
    const URI: &AsciiSet = &NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');
    const JS_URI: &AsciiSet = &URI
        .remove(b'!')
        .remove(b'\'')
        .remove(b'(')
        .remove(b')')
        .remove(b'*');
    const FORM: &AsciiSet = &URI.add(b'~').remove(b'*');
    let mut spellings = Vec::new();
    for (set, form) in [(URI, false), (JS_URI, false), (FORM, true)] {
        if let Cow::Owned(encoded) = Cow::from(utf8_percent_encode(value, set)) {
            let encoded = if form {
                encoded.replace("%20", "+")
            } else {
                encoded
            };
            if !spellings.contains(&encoded) {
                spellings.push(encoded);
            }
        }
    }
    spellings
}

impl Inner {
    fn add_report_leaves(&mut self, source: &str, value: &Value) {
        match value {
            Value::String(text) => {
                if text.len() >= MIN_SECRET_LEN {
                    self.add_report_value(source, text);
                    self.add_report_line(source, text);
                }
                if text.contains('\n') {
                    for line in text
                        .lines()
                        .filter(|line| line.trim().len() >= MIN_FRAGMENT_LEN)
                    {
                        self.add_report_value(source, line);
                    }
                }
            }
            Value::Array(items) => {
                for item in items {
                    self.add_report_leaves(source, item);
                }
            }
            Value::Object(fields) => {
                for value in fields.values() {
                    self.add_report_leaves(source, value);
                }
            }
            // Keys and non-string leaves are often common schema terms
            // or scalars, not standalone credentials. The whole structure
            // still gets redacted as usual.
            _ => {}
        }
    }

    fn add_report_value(&mut self, source: &str, value: &str) {
        for spelling in [value.to_string(), escaped_json_string(value)]
            .into_iter()
            .chain(url_spellings(value))
        {
            self.report_values
                .entry(spelling)
                .or_insert_with(|| source.to_string());
        }
    }

    /// A diff includes the line ending as syntax, not as part of its
    /// searchable content. A single line with a trailing newline counts as
    /// a whole secret, not a fragment of a multi-line secret.
    fn add_report_line(&mut self, source: &str, value: &str) {
        let line = value.trim_end_matches(['\r', '\n']);
        if line != value && line.len() >= min_len(source) && !line.contains(['\r', '\n']) {
            self.add_report_value(source, line);
        }
    }

    fn add(&mut self, source: &str, value: &str, min_len: usize) {
        if value.is_empty() {
            return;
        }
        if let Some(secret) = self.secrets.iter_mut().find(|secret| secret.value == value) {
            if secret.source != source && !secret.also.iter().any(|s| s == source) {
                if is_restorable(source) && !is_restorable(&secret.source) {
                    // Replaced by a marker a resume can fill in again.
                    let first = std::mem::replace(&mut secret.source, source.to_string());
                    secret.also.push(first);
                } else {
                    secret.also.push(source.to_string());
                }
            }
            secret.searched |= value.len() >= min_len;
            return;
        }
        self.secrets.push(Secret {
            source: source.to_string(),
            also: Vec::new(),
            value: value.to_string(),
            escaped: escaped_json_string(value),
            url_encoded: url_spellings(value),
            searched: value.len() >= min_len,
        });
    }

    /// The secret known from `source`.
    fn known(&self, source: &str) -> Option<&Secret> {
        self.secrets
            .iter()
            .find(|secret| secret.source == source || secret.also.iter().any(|s| s == source))
    }
}

impl Redactor {
    pub fn new() -> Self {
        Self::default()
    }

    /// A redactor knowing the credential-like variables of `vars` (see
    /// [`is_secret_env`]); the run's are [`environment`].
    pub fn with_env(vars: impl IntoIterator<Item = (String, String)>) -> Self {
        let redactor = Self::new();
        for (name, value) in vars {
            if is_secret_env(&name) && value.len() >= MIN_ENV_SECRET_LEN {
                redactor.add(&format!("env.{name}"), &value);
            }
        }
        redactor
    }

    /// Fingerprint values under `key` (the run store's local key), so a
    /// resume can tell which of several sources that gave the same value
    /// still gives it.
    pub fn set_key(&self, key: Vec<u8>) {
        self.write().key = Some(key);
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, Inner> {
        self.inner.read().unwrap_or_else(|e| e.into_inner())
    }

    fn write(&self) -> std::sync::RwLockWriteGuard<'_, Inner> {
        self.inner.write().unwrap_or_else(|e| e.into_inner())
    }

    /// Know `value` as a secret from `source`, and each line of one on
    /// several lines as the part of it from `<source>#<line>`. A value
    /// already known keeps its first source, so markers stay the same
    /// across resumes (it is known from `source` too).
    pub fn add(&self, source: &str, value: &str) {
        let mut inner = self.write();
        inner.add(source, value, min_len(source));
        inner.add_report_line(source, value);
        if value.contains('\n') {
            for (index, line) in value.split('\n').enumerate() {
                let line = line.strip_suffix('\r').unwrap_or(line);
                if line.trim().len() >= MIN_FRAGMENT_LEN {
                    inner.add(&format!("{source}#{}", index + 1), line, MIN_FRAGMENT_LEN);
                }
            }
        }
        inner
            .secrets
            .sort_by_key(|secret| std::cmp::Reverse(secret.value.len()));
    }

    /// Know a credential fragment for report and feedback copies only.
    pub(crate) fn add_report_secret(&self, source: &str, value: &str) {
        if value.len() >= min_len(source) {
            self.write().add_report_value(source, value);
        }
    }

    /// Know the values of the environment variables `sources` name
    /// (`env.NAME`, or a line of one), read from the environment whatever
    /// their name or length: what a resumed run needs to fill in the
    /// markers its records hold for them.
    pub fn add_env_sources<'s>(&self, sources: impl IntoIterator<Item = &'s String>) {
        for source in sources {
            let source = base_source(source);
            let Some(name) = source.strip_prefix("env.") else {
                continue;
            };
            if self.value_of(source).is_some() {
                continue;
            }
            if let Some(value) = std::env::var_os(name).and_then(|value| value.into_string().ok()) {
                self.add(source, &value);
            }
        }
    }

    /// Know the parameters `names` of `params` as secret.
    pub fn add_params(&self, names: &[String], params: &Value) {
        for name in names {
            self.write().params.insert(name.clone());
            self.add_param_value(&format!("param.{name}"), params.get(name));
        }
    }

    /// Know a nested codemod's secret parameters `names` of `params`, for
    /// the codemod run by step `scope` (its position path, such as `3` or
    /// `3-1`). They are its own: their markers name the step
    /// (`nested.<scope>.param.<name>`), and they are not the run's secret
    /// parameters, so the run's own parameters of those names stay as they
    /// are and a resume does not ask for them.
    pub fn add_nested_params(&self, scope: &str, names: &[String], params: &Value) {
        for name in names {
            self.add_param_value(&format!("nested.{scope}.param.{name}"), params.get(name));
        }
    }

    fn add_param_value(&self, source: &str, value: Option<&Value>) {
        match value {
            Some(Value::String(text)) => self.add(source, text),
            Some(Value::Null) | None => {}
            Some(value) => {
                self.add(source, &value.to_string());
                self.write().add_report_leaves(source, value);
            }
        }
    }

    /// The parameters known as secret.
    pub fn secret_params(&self) -> BTreeSet<String> {
        self.read().params.clone()
    }

    /// The value known from `source`, if any.
    pub fn value_of(&self, source: &str) -> Option<String> {
        self.read().known(source).map(|secret| secret.value.clone())
    }

    pub fn is_empty(&self) -> bool {
        let inner = self.read();
        inner.secrets.is_empty() && inner.params.is_empty()
    }

    /// `text` with every known secret replaced by its marker.
    pub fn text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        self.replace(text, |secret| &secret.value)
    }

    /// A report is display only. Match both whole secrets and the strings
    /// inside structured secret params, including common encodings, without
    /// introducing restore markers.
    pub fn report_text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        let inner = self.read();
        let needles = inner
            .secrets
            .iter()
            .filter(|secret| secret.searched)
            .flat_map(|secret| {
                std::iter::once(secret.value.as_str())
                    .chain((secret.escaped != secret.value).then_some(secret.escaped.as_str()))
                    .chain(secret.url_encoded.iter().map(String::as_str))
                    .map(|form| (form, secret.source.as_str()))
            })
            .chain(
                inner
                    .report_values
                    .iter()
                    .map(|(value, source)| (value.as_str(), source.as_str())),
            );
        let mut matches = Vec::new();
        for (value, source) in needles {
            let advance = value.chars().next().map_or(1, char::len_utf8);
            let mut from = 0;
            while let Some(at) = text[from..].find(value) {
                let start = from + at;
                matches.push((start, start + value.len(), source));
                // Search for overlaps even when the same value repeats.
                from = start + advance;
            }
        }
        if matches.is_empty() {
            return Cow::Borrowed(text);
        }
        matches.sort_by_key(|&(start, end, _)| (start, std::cmp::Reverse(end)));
        let mut out = String::with_capacity(text.len());
        let mut copied = 0;
        let mut matches = matches.into_iter().peekable();
        while let Some((start, mut end, source)) = matches.next() {
            while let Some(&(_, next_end, _)) = matches.peek().filter(|&&(next, _, _)| next < end) {
                end = end.max(next_end);
                matches.next();
            }
            out.push_str(&text[copied..start]);
            out.push_str(&marker(source));
            copied = end;
        }
        out.push_str(&text[copied..]);
        Cow::Owned(out)
    }

    /// Like [`Self::text`], for JSON text (a step's key): secrets are
    /// matched as they are written inside a JSON string.
    pub fn json_text<'t>(&self, text: &'t str) -> Cow<'t, str> {
        self.replace(text, |secret| &secret.escaped)
    }

    /// `text`, the end of a longer output whose start was cut off, without
    /// the end of a known secret it starts with: the cut may have fallen
    /// inside one, leaving a part no longer matched as that secret.
    pub fn without_cut_secret<'t>(&self, text: &'t str) -> &'t str {
        let inner = self.read();
        let mut cut = 0;
        for secret in &inner.secrets {
            let value = secret.value.as_str();
            if let Some((at, _)) = value
                .char_indices()
                .skip(1)
                .find(|(at, _)| text.starts_with(&value[*at..]))
            {
                cut = cut.max(value.len() - at);
            }
        }
        &text[cut..]
    }

    fn replace<'t>(&self, text: &'t str, form: impl Fn(&Secret) -> &String) -> Cow<'t, str> {
        let inner = self.read();
        let mut out = Cow::Borrowed(text);
        for secret in inner.secrets.iter().filter(|secret| secret.searched) {
            let needle = form(secret);
            if out.contains(needle.as_str()) {
                out = Cow::Owned(out.replace(needle.as_str(), &marker(&secret.source)));
            }
        }
        out
    }

    /// `value` with every known secret in its strings (and object keys)
    /// replaced.
    pub fn value(&self, value: &Value) -> Value {
        if self.is_empty() {
            return value.clone();
        }
        self.map_strings(value, &|text| self.text(text).into_owned())
    }

    fn map_strings(&self, value: &Value, f: &dyn Fn(&str) -> String) -> Value {
        match value {
            Value::String(text) => Value::String(f(text)),
            Value::Array(items) => {
                Value::Array(items.iter().map(|v| self.map_strings(v, f)).collect())
            }
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, v)| (f(key), self.map_strings(v, f)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    /// `text` in the stored form of [`Redactions`]: each known secret
    /// replaced by its marker (its source added to `used`), and the literal
    /// text `[redacted` written `[redacted!`, so nothing the run gave can be
    /// read back as a marker. `json`: secrets are matched as they are
    /// written inside a JSON string (a step's key).
    fn encode(&self, text: &str, json: bool, used: &mut BTreeSet<String>) -> String {
        let inner = self.read();
        let needles: Vec<(&str, &str)> = inner
            .secrets
            .iter()
            .filter(|secret| secret.searched)
            .map(|secret| {
                let form = if json { &secret.escaped } else { &secret.value };
                (form.as_str(), secret.source.as_str())
            })
            .filter(|(form, _)| !form.is_empty())
            .collect();
        if !text.contains(OPEN_WORD) && !needles.iter().any(|(form, _)| text.contains(form)) {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        while at < text.len() {
            let rest = &text[at..];
            // Longest value first (`secrets` is kept in that order).
            if let Some((form, source)) = needles.iter().find(|(form, _)| rest.starts_with(form)) {
                out.push_str(&marker(source));
                used.insert((*source).to_string());
                at += form.len();
            } else if rest.starts_with(OPEN_WORD) {
                out.push_str(LITERAL_OPEN);
                at += OPEN_WORD.len();
            } else {
                let ch = rest.chars().next().unwrap_or_default();
                out.push(ch);
                at += ch.len_utf8().max(1);
            }
        }
        out
    }

    /// Stored-form `text` read back: `[redacted!` is the literal
    /// `[redacted`; a marker is filled in with its value when its source is
    /// one the record lists (`allowed`) and one a resumed run gets again
    /// (see [`is_restorable`]); a marker of a value that was never kept
    /// (`agent.apiKey`, `http.header`, `http.set-cookie`) stays a marker.
    /// Anything else (a marker the record does not list, a restorable one
    /// this run does not know, malformed text) is refused: it is not read
    /// as something it might not be. `aliases` maps a marker's source to
    /// the one to fill it in from (see [`Self::aliases`]).
    fn decode(
        &self,
        text: &str,
        json: bool,
        allowed: &BTreeSet<String>,
        aliases: &BTreeMap<String, String>,
        found: &mut BTreeSet<String>,
    ) -> Result<String, String> {
        if !text.contains(OPEN_WORD) {
            return Ok(text.to_string());
        }
        let inner = self.read();
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(OPEN_WORD) {
            out.push_str(&rest[..start]);
            let after = &rest[start + OPEN_WORD.len()..];
            if let Some(next) = after.strip_prefix('!') {
                out.push_str(OPEN_WORD);
                rest = next;
                continue;
            }
            let Some(body) = after.strip_prefix(':') else {
                return Err(format!("'{OPEN_WORD}' is neither a marker nor escaped"));
            };
            let Some(end) = body.find(']') else {
                return Err("a marker is not closed".to_string());
            };
            let source = &body[..end];
            if !is_source(source) {
                return Err(format!("a marker names no valid source ('{source}')"));
            }
            if !allowed.contains(source) {
                return Err(format!(
                    "a marker for '{source}' is not among the values the record says were replaced"
                ));
            }
            found.insert(source.to_string());
            let known = inner.known(aliases.get(source).map_or(source, String::as_str));
            if is_restorable(source) && (known.is_some() || !is_nested(source)) {
                let Some(secret) = known else {
                    return Err(format!("the value of '{source}' is not known to this run"));
                };
                out.push_str(if json { &secret.escaped } else { &secret.value });
            } else {
                out.push_str(&marker(source));
            }
            rest = &body[end + 1..];
        }
        out.push_str(rest);
        Ok(out)
    }

    fn encode_value(&self, value: &Value, used: &mut BTreeSet<String>) -> Value {
        match value {
            Value::String(text) => Value::String(self.encode(text, false, used)),
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| self.encode_value(item, used))
                    .collect(),
            ),
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, item)| {
                        (self.encode(key, false, used), self.encode_value(item, used))
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }

    fn decode_value(
        &self,
        value: &Value,
        allowed: &BTreeSet<String>,
        aliases: &BTreeMap<String, String>,
        found: &mut BTreeSet<String>,
    ) -> Result<Value, String> {
        Ok(match value {
            Value::String(text) => {
                Value::String(self.decode(text, false, allowed, aliases, found)?)
            }
            Value::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item| self.decode_value(item, allowed, aliases, found))
                    .collect::<Result<_, _>>()?,
            ),
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, item)| {
                        Ok((
                            self.decode(key, false, allowed, aliases, found)?,
                            self.decode_value(item, allowed, aliases, found)?,
                        ))
                    })
                    .collect::<Result<_, String>>()?,
            ),
            other => other.clone(),
        })
    }

    /// A recorded step as the workflow body replays it: the values the
    /// engine replaced in it, and that this run knows, filled in again;
    /// literal text as it was (see [`Redactions`]). A record this version
    /// did not write in that form is only taken as it is when nothing in it
    /// looks like a marker: otherwise what it holds cannot be told apart
    /// and the record is refused.
    pub fn restore_step(&self, step: &StepRecord) -> Result<StepRecord, String> {
        let mut step = step.clone();
        let Some(redactions) = step.redactions.take() else {
            let text = [step.label.as_str(), step.key.as_str()]
                .into_iter()
                .chain(step.error.as_deref())
                .map(str::to_string)
                .chain(step.result.as_ref().map(Value::to_string));
            for text in text {
                if let Some(source) = sources_in(&text).into_iter().next() {
                    return Err(unproven(&format!("'{}'", marker(&source))));
                }
            }
            return Ok(step);
        };
        if redactions.format != REDACTIONS_FORMAT {
            return Err(format!(
                "it was recorded in stored form {} by another version of codemod (this one reads {REDACTIONS_FORMAT})",
                redactions.format
            ));
        }
        let allowed: BTreeSet<String> = redactions.sources.iter().cloned().collect();
        let aliases = self.aliases(&redactions.shared);
        let mut found = BTreeSet::new();
        step.label = self.decode(&step.label, false, &allowed, &aliases, &mut found)?;
        step.key = self.decode(&step.key, true, &allowed, &aliases, &mut found)?;
        step.result = step
            .result
            .as_ref()
            .map(|value| self.decode_value(value, &allowed, &aliases, &mut found))
            .transpose()?;
        step.error = step
            .error
            .as_deref()
            .map(|e| self.decode(e, false, &allowed, &aliases, &mut found))
            .transpose()?;
        Ok(step)
    }

    /// The values behind `sources` that other sources a resume gets again
    /// also gave, each with its fingerprint. None without a key.
    fn shared(&self, sources: &BTreeSet<String>) -> Vec<SharedValue> {
        let inner = self.read();
        let Some(key) = &inner.key else {
            return Vec::new();
        };
        sources
            .iter()
            .filter(|source| is_restorable(source))
            .filter_map(|source| {
                let secret = inner.secrets.iter().find(|s| &s.source == source)?;
                let others = secret.also.iter().filter(|s| is_restorable(s));
                let sources: Vec<String> = std::iter::once(source).chain(others).cloned().collect();
                (sources.len() > 1).then(|| SharedValue {
                    sources,
                    fingerprint: fingerprint(key, &secret.value),
                })
            })
            .collect()
    }

    /// For each shared value whose marker's source gives another value now,
    /// the source that still gives the recorded one, if any.
    fn aliases(&self, shared: &[SharedValue]) -> BTreeMap<String, String> {
        let inner = self.read();
        let Some(key) = &inner.key else {
            return BTreeMap::new();
        };
        shared
            .iter()
            .filter_map(|shared| {
                let gives = |source: &String| {
                    inner
                        .known(source)
                        .is_some_and(|s| fingerprint(key, &s.value) == shared.fingerprint)
                };
                let (marked, others) = shared.sources.split_first()?;
                if gives(marked) {
                    return None;
                }
                Some((marked.clone(), others.iter().find(|s| gives(s))?.clone()))
            })
            .collect()
    }

    /// The sources of values replaced in a stored step's key that a resumed
    /// run cannot fill in again: such a step can never match its record.
    pub fn unkept_in_key(&self, step: &StepRecord) -> BTreeSet<String> {
        let Some(redactions) = &step.redactions else {
            return BTreeSet::new();
        };
        // Malformed text is reported by `restore_step`.
        let mut found = stored_markers(&step.key).unwrap_or_default();
        found.retain(|source| redactions.sources.contains(source) && !is_restorable(source));
        found
    }

    /// A step as it is recorded: in the stored form of [`Redactions`] when
    /// there is anything to replace or keep apart. A step already in that
    /// form (read from the store) is kept as it is.
    pub fn step(&self, step: &StepRecord) -> StepRecord {
        let mut step = step.clone();
        if step.redactions.is_some() {
            return step;
        }
        let mentions = |text: &str| text.contains(OPEN_WORD);
        if self.is_empty()
            && !mentions(&step.label)
            && !mentions(&step.key)
            && !step.error.as_deref().is_some_and(mentions)
            && !step
                .result
                .as_ref()
                .is_some_and(|r| mentions(&r.to_string()))
        {
            return step;
        }
        let mut used = BTreeSet::new();
        step.label = self.encode(&step.label, false, &mut used);
        step.key = self.encode(&step.key, true, &mut used);
        step.result = step
            .result
            .as_ref()
            .map(|value| self.encode_value(value, &mut used));
        step.error = step.error.map(|e| self.encode(&e, false, &mut used));
        step.redactions = Some(Redactions {
            format: REDACTIONS_FORMAT,
            shared: self.shared(&used),
            sources: used.into_iter().collect(),
            params: Vec::new(),
        });
        step
    }

    /// A run as it is recorded: its parameters in the stored form of
    /// [`Redactions`] (secret ones replaced by name), and known secrets
    /// replaced in what it shows (name, error, output), which is never read
    /// back. A run whose parameters are already in that form (read from the
    /// store) keeps them.
    pub fn run(&self, run: &RunRecord) -> RunRecord {
        let mut run = run.clone();
        if run.redactions.is_none()
            && (!self.is_empty() || run.params.to_string().contains(OPEN_WORD))
        {
            let secret = self.secret_params();
            let mut used = BTreeSet::new();
            let mut replaced = Vec::new();
            if let Value::Object(map) = &run.params {
                let mut stored = serde_json::Map::new();
                for (name, value) in map {
                    let name_stored = self.encode(name, false, &mut used);
                    if secret.contains(name) && !value.is_null() {
                        replaced.push(name.clone());
                        stored.insert(name_stored, Value::String(marker(&format!("param.{name}"))));
                    } else {
                        stored.insert(name_stored, self.encode_value(value, &mut used));
                    }
                }
                run.params = Value::Object(stored);
            } else {
                run.params = self.encode_value(&run.params, &mut used);
            }
            run.redactions = Some(Redactions {
                format: REDACTIONS_FORMAT,
                sources: used.into_iter().collect(),
                params: replaced,
                shared: Vec::new(),
            });
        }
        if self.is_empty() {
            return run;
        }
        run.name = run.name.map(|n| self.text(&n).into_owned());
        run.error = run.error.map(|e| self.text(&e).into_owned());
        run.awaiting = run.awaiting.map(|a| self.text(&a).into_owned());
        run.output = run.output.as_ref().map(|o| self.value(o));
        run
    }

    /// A stored run's parameters read back, apart from the secret ones
    /// replaced by name (left as their markers; the resume gives them):
    /// literal text as it was, values the run knows filled in again. See
    /// [`Self::restore_step`] for a record not in the stored form.
    pub fn restore_params(&self, run: &RunRecord) -> Result<Value, String> {
        let Some(redactions) = &run.redactions else {
            if let Some(source) = sources_in(&run.params.to_string()).into_iter().next() {
                return Err(unproven(&format!("'{}'", marker(&source))));
            }
            return Ok(run.params.clone());
        };
        if redactions.format != REDACTIONS_FORMAT {
            return Err(format!(
                "it was recorded in stored form {} by another version of codemod (this one reads {REDACTIONS_FORMAT})",
                redactions.format
            ));
        }
        let allowed: BTreeSet<String> = redactions.sources.iter().cloned().collect();
        let none = BTreeMap::new();
        let mut found = BTreeSet::new();
        let Value::Object(map) = &run.params else {
            return self.decode_value(&run.params, &allowed, &none, &mut found);
        };
        let mut params = serde_json::Map::new();
        for (name, value) in map {
            let name = self.decode(name, false, &allowed, &none, &mut found)?;
            if redactions.params.contains(&name) {
                params.insert(name, value.clone());
            } else {
                params.insert(name, self.decode_value(value, &allowed, &none, &mut found)?);
            }
        }
        // A parameter is never read back as a marker: a value the run gave
        // a nested codemod's secret parameter is not known until it runs.
        if let Some(source) = found
            .iter()
            .find(|source| is_nested(source) && self.value_of(source).is_none())
        {
            return Err(format!(
                "a parameter holds a value a nested codemod keeps secret ('{source}'); mark that parameter @secret so a resume can be given it"
            ));
        }
        Ok(Value::Object(params))
    }

    /// A run's parameters as an event reports them.
    /// A run's parameters as they are recorded and reported: secret ones
    /// replaced by name, known secrets in the others replaced.
    pub fn params(&self, params: &Value) -> Value {
        if self.is_empty() {
            return params.clone();
        }
        let secret = self.secret_params();
        let mut params = params.clone();
        if let Value::Object(map) = &mut params {
            for (name, value) in map.iter_mut() {
                if secret.contains(name) && !value.is_null() {
                    *value = Value::String(marker(&format!("param.{name}")));
                }
            }
        }
        self.value(&params)
    }

    /// A question as it is asked: the person sees, and the journal keeps,
    /// markers in place of secrets.
    pub fn approval(&self, approval: &Approval) -> Approval {
        if self.is_empty() {
            return approval.clone();
        }
        let t = |text: &String| self.text(text).into_owned();
        match approval {
            Approval::Manual { message } => Approval::Manual {
                message: t(message),
            },
            Approval::ShellCommand { command } => Approval::ShellCommand {
                command: t(command),
            },
            Approval::Capabilities { modules } => Approval::Capabilities {
                modules: modules.clone(),
            },
            Approval::PullRequest { title, branch } => Approval::PullRequest {
                title: t(title),
                branch: t(branch),
            },
            Approval::InterruptedStep { label, position } => Approval::InterruptedStep {
                label: t(label),
                position: *position,
            },
            Approval::Agent {
                agent,
                prompt,
                autonomy,
                endpoint,
            } => Approval::Agent {
                agent: agent.clone(),
                prompt: t(prompt),
                autonomy: autonomy.clone(),
                endpoint: endpoint.as_ref().map(t),
            },
            Approval::HttpRequest { method, url, env } => Approval::HttpRequest {
                method: method.clone(),
                url: t(url),
                env: env.clone(),
            },
            Approval::UncommittedChanges {
                path,
                not_a_repository,
            } => Approval::UncommittedChanges {
                path: path.clone(),
                not_a_repository: *not_a_repository,
            },
        }
    }

    /// An event as it is reported.
    pub fn event(&self, event: Event) -> Event {
        if self.is_empty() {
            return event;
        }
        let t = |text: String| match self.text(&text) {
            Cow::Borrowed(_) => text,
            Cow::Owned(redacted) => redacted,
        };
        let o = |text: Option<String>| text.map(t);
        match event {
            Event::RunStarted {
                run_id,
                workflow,
                resumed,
                target,
                params,
                dry_run,
                settings,
            } => Event::RunStarted {
                run_id,
                workflow,
                resumed,
                target,
                params: self.params(&params),
                dry_run,
                settings,
            },
            Event::StepStarted { at, label, kind } => Event::StepStarted {
                at,
                label: t(label),
                kind,
            },
            Event::StepReplayed { at, label, kind } => Event::StepReplayed {
                at,
                label: t(label),
                kind,
            },
            Event::StepLog { at, line, stdout } => Event::StepLog {
                at,
                line: t(line),
                stdout,
            },
            Event::RunLog { line, step, stdout } => Event::RunLog {
                line: t(line),
                step,
                stdout,
            },
            Event::StepAgent {
                at,
                agent,
                activity,
            } => {
                let activity = serde_json::to_value(&activity)
                    .ok()
                    .map(|value| self.value(&value))
                    .and_then(|value| serde_json::from_value(value).ok())
                    .unwrap_or(activity);
                Event::StepAgent {
                    at,
                    agent,
                    activity,
                }
            }
            Event::StepRetrying {
                at,
                label,
                attempt,
                attempts,
                error,
            } => Event::StepRetrying {
                at,
                label: t(label),
                attempt,
                attempts,
                error: t(error),
            },
            Event::StepFinished {
                at,
                label,
                kind,
                status,
                error,
                duration_ms,
            } => Event::StepFinished {
                at,
                label: t(label),
                kind,
                status,
                error: o(error),
                duration_ms,
            },
            Event::StepDiff {
                at,
                path,
                diff,
                additions,
                deletions,
                diff_omitted,
            } => Event::StepDiff {
                at,
                path: t(path),
                diff: t(diff),
                additions,
                deletions,
                diff_omitted,
            },
            Event::Question {
                id,
                kind,
                step,
                message,
                approval,
                choices,
            } => Event::Question {
                id,
                kind,
                step,
                message: t(message),
                approval: approval.as_ref().map(|a| self.approval(a)),
                choices,
            },
            Event::ControlError { message, line } => Event::ControlError {
                message: t(message),
                line: t(line),
            },
            Event::RunDiff {
                path,
                diff,
                additions,
                deletions,
            } => Event::RunDiff {
                path: t(path),
                diff: t(diff),
                additions,
                deletions,
            },
            Event::RunFinished {
                run_id,
                status,
                error,
                awaiting,
                question,
                failed_files,
                partial_steps,
                output,
                output_omitted,
                steps,
            } => Event::RunFinished {
                run_id,
                status,
                error: o(error),
                awaiting: o(awaiting),
                question,
                failed_files,
                partial_steps: partial_steps
                    .into_iter()
                    .map(|mut step| {
                        step.label = t(step.label);
                        step
                    })
                    .collect(),
                output: self.value(&output),
                output_omitted,
                steps: steps
                    .into_iter()
                    .map(|step| StepResult {
                        label: t(step.label),
                        result: self.value(&step.result),
                        ..step
                    })
                    .collect(),
            },
            event @ (Event::Experimental { .. }
            | Event::Deprecated { .. }
            | Event::Compat { .. }
            | Event::StepProgress { .. }
            | Event::QuestionClosed { .. }) => event,
        }
    }

    /// How a run ended, as it is reported.
    pub fn ending(&self, ending: &crate::run::Ending) -> crate::run::Ending {
        use crate::run::Ending;
        if self.is_empty() {
            return ending.clone();
        }
        let t = |text: &String| self.text(text).into_owned();
        match ending {
            Ending::Succeeded(output) => Ending::Succeeded(self.value(output)),
            Ending::Failed(error) => Ending::Failed(t(error)),
            Ending::FailedWithOutput {
                error,
                output,
                exit_code,
            } => Ending::FailedWithOutput {
                error: t(error),
                output: self.value(output),
                exit_code: *exit_code,
            },
            Ending::Rejected(message) => Ending::Rejected(t(message)),
            Ending::AwaitingApproval(message) => Ending::AwaitingApproval(t(message)),
            Ending::Stopped(label) => Ending::Stopped(t(label)),
            other => other.clone(),
        }
    }
}

/// Reports events with known secrets replaced: the one way a run's events
/// reach the CLI (text, TUI, JSONL, the journal) or a host.
pub(crate) struct RedactingSink {
    pub inner: Arc<dyn EventSink>,
    pub redactor: Arc<Redactor>,
}

impl EventSink for RedactingSink {
    fn emit(&self, event: Event) {
        self.inner.emit(self.redactor.event(event));
    }
}

/// Records runs and steps with known secrets replaced; reads as stored.
pub(crate) struct RedactingStore {
    pub inner: Arc<dyn RunStore>,
    pub redactor: Arc<Redactor>,
}

impl RunStore for RedactingStore {
    fn put_run(&self, run: &RunRecord) -> StoreResult<()> {
        self.inner.put_run(&self.redactor.run(run))
    }
    fn get_run(&self, run_id: &str) -> StoreResult<Option<RunRecord>> {
        self.inner.get_run(run_id)
    }
    fn list_runs(&self, limit: usize) -> StoreResult<Vec<RunRecord>> {
        self.inner.list_runs(limit)
    }
    fn list_unreadable(&self) -> StoreResult<Vec<UnreadableRun>> {
        self.inner.list_unreadable()
    }
    fn put_step(&self, run_id: &str, step: &StepRecord) -> StoreResult<()> {
        self.inner.put_step(run_id, &self.redactor.step(step))
    }
    fn load_steps(&self, run_id: &str) -> StoreResult<Vec<StepRecord>> {
        self.inner.load_steps(run_id)
    }
    fn acquire(&self, run_id: &str) -> StoreResult<Option<Box<dyn RunLease>>> {
        self.inner.acquire(run_id)
    }
    fn is_held(&self, run_id: &str) -> StoreResult<bool> {
        self.inner.is_held(run_id)
    }
    fn lock_run_state(&self, run_id: &str) -> StoreResult<Box<dyn RunLease>> {
        self.inner.lock_run_state(run_id)
    }
    fn lock_target(
        &self,
        target: &std::path::Path,
        run_id: &str,
    ) -> StoreResult<Result<Box<dyn RunLease>, TargetHolder>> {
        self.inner.lock_target(target, run_id)
    }
    fn request_cancel(&self, run_id: &str) -> StoreResult<()> {
        self.inner.request_cancel(run_id)
    }
    fn cancel_requested(&self, run_id: &str) -> StoreResult<bool> {
        self.inner.cancel_requested(run_id)
    }
    fn clear_cancel(&self, run_id: &str) -> StoreResult<()> {
        self.inner.clear_cancel(run_id)
    }
    fn send_event(&self, run_id: &str, name: &str, data: &Value) -> StoreResult<()> {
        self.inner.send_event(run_id, name, data)
    }
    fn take_event(&self, run_id: &str, name: &str) -> StoreResult<Option<Value>> {
        self.inner.take_event(run_id, name)
    }
    fn append_journal(&self, run_id: &str, line: &str) -> StoreResult<()> {
        self.inner
            .append_journal(run_id, &self.redactor.json_text(line))
    }
    fn read_journal(&self, run_id: &str, cursor: u64) -> StoreResult<(Vec<String>, u64)> {
        self.inner.read_journal(run_id, cursor)
    }
    fn local_key(&self) -> StoreResult<Vec<u8>> {
        self.inner.local_key()
    }
}

/// `hmac-sha256:<hex>` of `text` under `key`: what a step key holds in
/// place of values it must not (a nested codemod's parameters). It tells
/// whether two values are the same, and without the key it cannot be
/// checked against a guess.
pub fn fingerprint(key: &[u8], text: &str) -> String {
    use sha2::{Digest, Sha256};
    const BLOCK: usize = 64;
    let mut block = [0u8; BLOCK];
    if key.len() > BLOCK {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let pad = |byte: u8| block.iter().map(|b| b ^ byte).collect::<Vec<u8>>();
    let inner = Sha256::new()
        .chain_update(pad(0x36))
        .chain_update(text.as_bytes())
        .finalize();
    let outer = Sha256::new()
        .chain_update(pad(0x5c))
        .chain_update(inner)
        .finalize();
    let hex: String = outer.iter().map(|b| format!("{b:02x}")).collect();
    format!("hmac-sha256:{hex}")
}

/// Stored-form `text` as it is shown: the literal text `[redacted` as it
/// was (stored `[redacted!`), markers as they are. For reports and
/// listings; a record read back for a resume goes through
/// [`Redactor::restore_step`].
pub fn shown(text: &str) -> Cow<'_, str> {
    if text.contains(LITERAL_OPEN) {
        Cow::Owned(text.replace(LITERAL_OPEN, OPEN_WORD))
    } else {
        Cow::Borrowed(text)
    }
}

fn shown_value(value: &Value) -> Value {
    match value {
        Value::String(text) => Value::String(shown(text).into_owned()),
        Value::Array(items) => Value::Array(items.iter().map(shown_value).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (shown(key).into_owned(), shown_value(item)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// A step as read from the store, as it is shown (see [`shown`]). A step
/// not in the stored form, or already shown, is as it was.
pub fn shown_step(step: &StepRecord) -> StepRecord {
    let mut step = step.clone();
    if step.redactions.take().is_none() {
        return step;
    }
    step.label = shown(&step.label).into_owned();
    step.key = shown(&step.key).into_owned();
    step.error = step.error.map(|error| shown(&error).into_owned());
    step.result = step.result.as_ref().map(shown_value);
    step
}

/// A run as read from the store, as it is shown: its parameters, the one
/// part of it kept in the stored form (see [`shown`]).
pub fn shown_run(run: &RunRecord) -> RunRecord {
    let mut run = run.clone();
    if run.redactions.take().is_some() {
        run.params = shown_value(&run.params);
    }
    run
}

/// The sources of the values the engine recorded replacing in `run`'s
/// parameters and in `steps`.
pub(crate) fn recorded_sources(run: &RunRecord, steps: &[StepRecord]) -> BTreeSet<String> {
    run.redactions
        .iter()
        .chain(steps.iter().filter_map(|step| step.redactions.as_ref()))
        .flat_map(|r| r.sources.iter().cloned())
        .collect()
}

/// What a resumed run needs given again before it can go on: the secret
/// parameters the engine recorded replacing in `run` that `given` lacks,
/// and the sources of values it recorded replacing in the run's parameters
/// and steps that a resume gets again (see [`is_restorable`]) and this one
/// does not know. Only recorded provenance counts, never text that looks
/// like a marker.
pub(crate) fn missing_for_resume(
    redactor: &Redactor,
    run: &RunRecord,
    given: &serde_json::Map<String, Value>,
    steps: &[StepRecord],
) -> (Vec<String>, Vec<String>) {
    let missing_params: Vec<String> = run
        .redactions
        .iter()
        .flat_map(|r| r.params.iter())
        .filter(|name| !given.contains_key(name.as_str()))
        .cloned()
        .collect();
    // A line of a value is named as the value.
    let sources: BTreeSet<String> = recorded_sources(run, steps)
        .iter()
        .map(|source| base_source(source).to_string())
        .collect();
    let missing_env = sources
        .into_iter()
        .filter(|source| is_restorable(source) && !is_nested(source))
        .filter(|source| redactor.value_of(source).is_none())
        .filter(|source| {
            // A parameter asked for above is named once.
            !source
                .strip_prefix("param.")
                .is_some_and(|name| missing_params.iter().any(|p| p == name))
        })
        .collect();
    (missing_params, missing_env)
}

#[cfg(test)]
mod tests {
    #[test]
    fn report_covers_overlapping_matches_and_keeps_line_endings_out_of_markers() {
        let redactor = Redactor::new();
        redactor.add("env.API_TOKEN", "prefix-KEYQ");
        redactor.add("param.token", "KEYQ-long-rest-9931");
        redactor.add("param.repeat", "abab");
        redactor.add("param.line", "pw12345\r\n");
        redactor.add("param.short", "q/z\n");
        assert_eq!(
            redactor.report_text("prefix-KEYQ-long-rest-9931! ababab"),
            "[redacted:env.API_TOKEN]! [redacted:param.repeat]"
        );
        assert_eq!(
            redactor.report_text("// pw12345"),
            "// [redacted:param.line]"
        );
        assert_eq!(redactor.report_text("// q/z"), "// q/z");
        assert_eq!(
            redactor.value_of("param.line").as_deref(),
            Some("pw12345\r\n")
        );
    }

    #[test]
    fn report_spellings_are_only_for_display_and_keep_the_minimum_length() {
        let redactor = Redactor::new();
        let leaf = r#"fixture /"'\value+24680"#;
        let short = "q/z";
        redactor.add_params(
            &["token".to_string()],
            &serde_json::json!({ "token": { "leaves": [leaf, short] } }),
        );
        for form in [
            leaf,
            r#"fixture /\"'\\value+24680"#,
            "fixture%20%2F%22%27%5Cvalue%2B24680",
            "fixture%20%2F%22'%5Cvalue%2B24680",
            "fixture+%2F%22%27%5Cvalue%2B24680",
        ] {
            assert_eq!(redactor.report_text(form), "[redacted:param.token]");
            assert_eq!(redactor.text(form), form);
        }
        assert_eq!(redactor.report_text("q/z q%2Fz"), "q/z q%2Fz");
    }

    use super::*;

    const SENTINEL: &str = "SENTINEL-not-a-real-token-1234";

    fn step_with(label: &str, key: &str, result: Option<Value>) -> StepRecord {
        StepRecord {
            position: 0,
            label: label.into(),
            key: key.into(),
            status: butterflow_state::run_store::StepStatus::Succeeded,
            result,
            error: None,
            finished_at: None,
            seq: None,
            given: false,
            since: None,
            attempts: None,
            files: None,
            duration_ms: None,
            redactions: None,
        }
    }

    fn key_of(text: &str) -> String {
        serde_json::to_string(&serde_json::json!([null, { "command": text }])).unwrap()
    }

    #[test]
    fn a_step_stays_matched_when_another_secret_that_shared_its_value_changes() {
        let first = Redactor::new();
        first.set_key(b"local key".to_vec());
        first.add_params(
            &["a".into(), "b".into()],
            &serde_json::json!({ "a": "tok-SAME-1234", "b": "tok-SAME-1234" }),
        );
        let uses_b = key_of("deploy --token tok-SAME-1234");
        let stored = first.step(&step_with("deploy", &uses_b, None));

        let resumed = Redactor::new();
        resumed.set_key(b"local key".to_vec());
        resumed.add_params(
            &["a".into(), "b".into()],
            &serde_json::json!({ "a": "tok-CHANGED-5678", "b": "tok-SAME-1234" }),
        );
        assert_eq!(resumed.restore_step(&stored).unwrap().key, uses_b);
    }

    #[test]
    fn fingerprints_are_hmac_sha256() {
        // RFC 4231, test cases 2 and 6 (a key longer than a block).
        assert_eq!(
            fingerprint(b"Jefe", "what do ya want for nothing?"),
            "hmac-sha256:5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        assert_eq!(
            fingerprint(
                &[0xaa; 131],
                "Test Using Larger Than Block-Size Key - Hash Key First"
            ),
            "hmac-sha256:60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn known_values_become_markers_and_come_back() {
        let redactor = Redactor::new();
        redactor.add("param.token", SENTINEL);
        let text = format!("curl -H 'Authorization: Bearer {SENTINEL}' https://example.test");
        let redacted = redactor.text(&text);
        assert!(!redacted.contains(SENTINEL));
        assert!(redacted.contains("[redacted:param.token]"));
        let stored = redactor.step(&step_with(&text, &key_of(&text), None));
        assert!(!serde_json::to_string(&stored).unwrap().contains(SENTINEL));
        assert_eq!(
            stored.redactions.as_ref().unwrap().sources,
            ["param.token".to_string()]
        );
        let back = redactor.restore_step(&stored).unwrap();
        assert_eq!(back.label, text);
        assert_eq!(back.key, key_of(&text));
        assert!(back.redactions.is_none());
    }

    #[test]
    fn values_with_json_escapes_are_found_in_keys() {
        let redactor = Redactor::new();
        let secret = "quote\"and\\slash-SENTINEL";
        redactor.add("param.token", secret);
        let key = key_of(&format!("x {secret}"));
        let stored = redactor.step(&step_with("l", &key, None));
        assert!(!stored.key.contains("SENTINEL"), "{}", stored.key);
        serde_json::from_str::<Value>(&stored.key).expect("still JSON");
        assert_eq!(redactor.restore_step(&stored).unwrap().key, key);
    }

    #[test]
    fn literal_marker_text_round_trips_as_literal_text() {
        // A run's own text that looks like markers, known sources included.
        let redactor = Redactor::new();
        redactor.add("env.SYNTHETIC_TOKEN", SENTINEL);
        redactor.add("param.token", "SENTINEL-param-value-9999");
        let literal =
            "see [redacted:env.SYNTHETIC_TOKEN] and [redacted:param.token], [redacted!x, [redacted";
        let result = serde_json::json!({ "out": literal, literal: [literal] });
        let step = step_with(literal, &key_of(literal), Some(result.clone()));
        let stored = redactor.step(&step);
        let redactions = stored.redactions.clone().unwrap();
        assert!(redactions.sources.is_empty(), "nothing was replaced");
        assert!(!stored.label.contains("[redacted:"), "{}", stored.label);
        let back = redactor.restore_step(&stored).unwrap();
        assert_eq!(back.label, literal);
        assert_eq!(back.key, key_of(literal));
        assert_eq!(back.result, Some(result));
        assert!(!serde_json::to_string(&back).unwrap().contains(SENTINEL));
        // Stored once more (as the store would after reading), it is kept as it is.
        assert_eq!(redactor.step(&stored), stored);
    }

    #[test]
    fn a_replaced_value_next_to_literal_marker_text_comes_back_alone() {
        let redactor = Redactor::new();
        redactor.add("env.SYNTHETIC_TOKEN", SENTINEL);
        let text = format!("{SENTINEL} [redacted:env.SYNTHETIC_TOKEN]");
        let stored = redactor.step(&step_with(&text, &key_of(&text), None));
        assert_eq!(
            stored.redactions.as_ref().unwrap().sources,
            ["env.SYNTHETIC_TOKEN".to_string()]
        );
        let back = redactor.restore_step(&stored).unwrap();
        assert_eq!(back.label, text);
        assert_eq!(back.key, key_of(&text));
    }

    #[test]
    fn a_resume_without_the_value_refuses_instead_of_guessing() {
        let first = Redactor::new();
        first.add("env.SYNTHETIC_TOKEN", SENTINEL);
        let stored = first.step(&step_with(SENTINEL, &key_of(SENTINEL), None));
        let resumed = Redactor::new();
        let error = resumed.restore_step(&stored).unwrap_err();
        assert!(error.contains("env.SYNTHETIC_TOKEN"), "{error}");
        assert!(!error.contains(SENTINEL));
    }

    #[test]
    fn only_markers_the_record_lists_are_read_and_others_are_refused() {
        let redactor = Redactor::new();
        redactor.add("env.SYNTHETIC_TOKEN", SENTINEL);
        let mut stored = redactor.step(&step_with("plain", &key_of("plain"), None));
        // Marker text the engine did not record replacing.
        stored.label = "[redacted:env.SYNTHETIC_TOKEN]".into();
        let error = redactor.restore_step(&stored).unwrap_err();
        assert!(error.contains("not among"), "{error}");
        for malformed in [
            "[redacted",
            "[redacted:env.X",
            "[redacted:bad source]",
            "[redactedz",
        ] {
            stored.label = malformed.into();
            assert!(redactor.restore_step(&stored).is_err(), "{malformed}");
        }
        stored.label = "plain".into();
        stored.redactions.as_mut().unwrap().format = REDACTIONS_FORMAT + 1;
        assert!(redactor
            .restore_step(&stored)
            .unwrap_err()
            .contains("another version"));
    }

    #[test]
    fn a_record_without_provenance_is_literal_or_refused() {
        let redactor = Redactor::new();
        redactor.add("env.SYNTHETIC_TOKEN", SENTINEL);
        let plain = step_with("plain", &key_of("plain"), Some(serde_json::json!("ok")));
        assert_eq!(redactor.restore_step(&plain).unwrap(), plain);
        let looks = step_with("[redacted:env.SYNTHETIC_TOKEN]", &key_of("x"), None);
        let error = redactor.restore_step(&looks).unwrap_err();
        assert!(error.contains("without the provenance"), "{error}");
        assert!(!error.contains(SENTINEL));
    }

    #[test]
    fn a_value_that_is_not_kept_stays_a_marker_and_is_flagged_in_a_key() {
        let redactor = Redactor::new();
        redactor.add("agent.apiKey", SENTINEL);
        let text = format!("use {SENTINEL}");
        let stored = redactor.step(&step_with("l", &key_of(&text), Some(Value::String(text))));
        let resumed = Redactor::new();
        let back = resumed.restore_step(&stored).unwrap();
        assert_eq!(
            back.result,
            Some(Value::String("use [redacted:agent.apiKey]".into()))
        );
        assert_eq!(
            resumed
                .unkept_in_key(&stored)
                .into_iter()
                .collect::<Vec<_>>(),
            ["agent.apiKey"]
        );
        // The orchestrator's own placeholder text in a key is literal.
        let placeholder = key_of("[redacted:agent.apiKey]");
        let stored = redactor.step(&step_with("l", &placeholder, None));
        assert!(resumed.unkept_in_key(&stored).is_empty());
        assert_eq!(resumed.restore_step(&stored).unwrap().key, placeholder);
    }

    #[test]
    fn parameters_keep_secret_ones_by_name_and_literal_text_apart() {
        let redactor = Redactor::new();
        let params = serde_json::json!({
            "token": SENTINEL,
            "note": "[redacted:param.token]",
            "uses": format!("x {SENTINEL}"),
        });
        redactor.add_params(&["token".to_string()], &params);
        let run = RunRecord {
            id: "r".into(),
            name: None,
            workflow_path: "w.ts".into(),
            target: ".".into(),
            params: params.clone(),
            status: butterflow_state::run_store::RunStatus::Running,
            started_at: chrono::Utc::now(),
            ended_at: None,
            awaiting: None,
            question: None,
            error: None,
            output: None,
            exit_code: None,
            settings: Default::default(),
            codemod_version: None,
            redactions: None,
        };
        let stored = redactor.run(&run);
        assert!(!stored.params.to_string().contains(SENTINEL));
        let redactions = stored.redactions.clone().unwrap();
        assert_eq!(redactions.params, ["token".to_string()]);
        assert_eq!(redactions.sources, ["param.token".to_string()]);
        // Read back: the literal note is literal, the secret one stays for the resume to give.
        let resumed = Redactor::new();
        resumed.add("param.token", SENTINEL);
        let back = resumed.restore_params(&stored).unwrap();
        assert_eq!(back["note"], "[redacted:param.token]");
        assert_eq!(back["uses"], format!("x {SENTINEL}"));
        assert_eq!(back["token"], "[redacted:param.token]");
        // Stored again as read, it is kept.
        assert_eq!(redactor.run(&stored).params, stored.params);
        // Without provenance, marker-shaped parameters are refused.
        let legacy = RunRecord {
            params: serde_json::json!({ "token": "[redacted:param.token]" }),
            ..run
        };
        assert!(resumed.restore_params(&legacy).is_err());
    }

    #[test]
    fn credential_like_variables_are_known_and_others_are_not() {
        let redactor = Redactor::with_env([
            ("GITHUB_TOKEN".to_string(), SENTINEL.to_string()),
            (
                "MY_SERVICE_API_KEY".to_string(),
                "key-SENTINEL-5678".to_string(),
            ),
            (
                "GIT_AUTHOR_NAME".to_string(),
                "Some Author Name".to_string(),
            ),
            (
                "SSH_AUTH_SOCK".to_string(),
                "/tmp/agent.sock.123".to_string(),
            ),
            ("SHORT_TOKEN".to_string(), "1".to_string()),
        ]);
        assert_eq!(
            redactor.value_of("env.GITHUB_TOKEN").as_deref(),
            Some(SENTINEL)
        );
        assert!(redactor.value_of("env.MY_SERVICE_API_KEY").is_some());
        assert!(redactor.value_of("env.GIT_AUTHOR_NAME").is_none());
        assert!(redactor.value_of("env.SSH_AUTH_SOCK").is_none());
        assert!(redactor.value_of("env.SHORT_TOKEN").is_none());
        assert_eq!(redactor.text("Some Author Name"), "Some Author Name");
    }

    #[test]
    fn a_secret_param_is_replaced_by_name_and_others_stay() {
        let redactor = Redactor::new();
        let params = serde_json::json!({ "token": "ab", "name": "api" });
        redactor.add_params(&["token".to_string()], &params);
        let shown = redactor.params(&params);
        assert_eq!(
            shown,
            serde_json::json!({ "token": "[redacted:param.token]", "name": "api" })
        );
        // Too short to search for in text, where it would match too much.
        assert_eq!(redactor.text("about"), "about");
    }

    #[test]
    fn nothing_known_changes_nothing() {
        let redactor = Redactor::new();
        assert!(redactor.is_empty());
        assert!(matches!(redactor.text("hello"), Cow::Borrowed(_)));
        let plain = step_with("hello", &key_of("hello"), None);
        assert_eq!(redactor.step(&plain), plain, "no stored form needed");
    }

    const PEM: &str = "-----BEGIN SENTINEL KEY-----\nU0VOVElORUwtbGluZS1vbmUtMDAwMQ==\nU0VOVElORUwtbGluZS10d28tMDAwMg==\nAB==\n-----END SENTINEL KEY-----";

    #[test]
    fn a_value_on_several_lines_is_found_a_line_at_a_time() {
        let redactor = Redactor::new();
        redactor.add("param.key", PEM);
        // Output is reported a line at a time.
        for (index, line) in PEM.lines().enumerate() {
            let shown = redactor.text(line);
            if line.len() >= MIN_FRAGMENT_LEN {
                assert_eq!(shown, marker(&format!("param.key#{}", index + 1)));
            } else {
                assert_eq!(shown, line, "too short to search for");
            }
        }
        // Whole, it is one marker.
        assert_eq!(redactor.text(&format!("x{PEM}x")), "x[redacted:param.key]x");
        // A record holding part of it reads back as that part.
        let part = PEM.lines().skip(1).collect::<Vec<_>>().join("\n");
        let stored = redactor.step(&step_with(
            "l",
            &key_of("k"),
            Some(Value::String(part.clone())),
        ));
        assert!(!serde_json::to_string(&stored)
            .unwrap()
            .contains("U0VOVElORUwtbGluZS1vbmUtMDAwMQ"));
        let resumed = Redactor::new();
        resumed.add("param.key", PEM);
        assert_eq!(
            resumed.restore_step(&stored).unwrap().result,
            Some(Value::String(part))
        );
        // Without the value, the resume names the parameter, not the line.
        let run = RunRecord {
            redactions: None,
            ..run_with(Value::Null)
        };
        let (_, missing) =
            missing_for_resume(&Redactor::new(), &run, &Default::default(), &[stored]);
        assert_eq!(missing, ["param.key"]);
    }

    #[test]
    fn a_short_value_that_is_not_kept_is_not_searched_for() {
        let redactor = Redactor::new();
        redactor.add("http.header", "test");
        redactor.add("agent.apiKey", "abc12");
        let key = key_of("npm test; echo abc12");
        let stored = redactor.step(&step_with("npm test", &key, None));
        assert_eq!(stored.key, key);
        assert!(redactor.unkept_in_key(&stored).is_empty());
        // Long enough, it is.
        redactor.add("http.header", "Bearer SENTINEL-header");
        assert_eq!(
            redactor.text("Bearer SENTINEL-header"),
            "[redacted:http.header]"
        );
        // A restorable source of the same value comes first.
        redactor.add("env.SOME_VAR", "Bearer SENTINEL-header");
        assert_eq!(
            redactor.text("Bearer SENTINEL-header"),
            "[redacted:env.SOME_VAR]"
        );
        assert!(redactor.value_of("http.header").is_some());
    }

    #[test]
    fn a_value_known_from_two_sources_is_known_from_both() {
        let redactor = Redactor::new();
        redactor.add("env.GITHUB_TOKEN", SENTINEL);
        redactor.add("env.GH_PAT", SENTINEL);
        assert_eq!(redactor.text(SENTINEL), "[redacted:env.GITHUB_TOKEN]");
        // A record that named the other one reads back.
        let first = Redactor::new();
        first.add("env.GH_PAT", SENTINEL);
        let stored = first.step(&step_with(SENTINEL, &key_of(SENTINEL), None));
        assert_eq!(redactor.restore_step(&stored).unwrap().label, SENTINEL);
    }

    #[test]
    fn recorded_variables_come_back_whatever_their_name_or_length() {
        const NAME: &str = "CODEMOD_UNIT_REDACT_PLAIN_NAME";
        const SHORT: &str = "CODEMOD_UNIT_REDACT_SHORT_TOKEN";
        std::env::set_var(NAME, SENTINEL);
        std::env::set_var(SHORT, "ab12");
        let redactor = Redactor::with_env(environment());
        assert!(redactor.value_of(&format!("env.{NAME}")).is_none());
        assert!(redactor.value_of(&format!("env.{SHORT}")).is_none());
        redactor.add_env_sources(&[
            format!("env.{NAME}"),
            format!("env.{SHORT}#2"),
            "param.x".into(),
        ]);
        std::env::remove_var(NAME);
        std::env::remove_var(SHORT);
        assert_eq!(
            redactor.value_of(&format!("env.{NAME}")).as_deref(),
            Some(SENTINEL)
        );
        assert_eq!(
            redactor.value_of(&format!("env.{SHORT}")).as_deref(),
            Some("ab12")
        );
        assert!(redactor.value_of("param.x").is_none());
    }

    #[test]
    fn output_cut_inside_a_secret_loses_its_part() {
        let redactor = Redactor::new();
        redactor.add("param.token", SENTINEL);
        let cut = &SENTINEL[7..];
        assert_eq!(redactor.without_cut_secret(&format!("{cut} rest")), " rest");
        assert_eq!(redactor.without_cut_secret("plain rest"), "plain rest");
    }

    #[test]
    fn stored_form_is_shown_as_the_run_produced_it() {
        assert_eq!(
            shown("a [redacted!:x] [redacted!! [redacted:param.y]"),
            "a [redacted:x] [redacted! [redacted:param.y]"
        );
        let redactor = Redactor::new();
        redactor.add("param.token", SENTINEL);
        let literal = "print [redacted:x]";
        let stored = redactor.step(&step_with(
            literal,
            &key_of(literal),
            Some(serde_json::json!({ literal: SENTINEL })),
        ));
        assert_ne!(stored.label, literal);
        let step = shown_step(&stored);
        assert_eq!(step.label, literal);
        assert_eq!(
            step.result,
            Some(serde_json::json!({ literal: "[redacted:param.token]" }))
        );
        // Shown once: showing it again changes nothing.
        assert_eq!(shown_step(&step), step);
    }

    fn run_with(params: Value) -> RunRecord {
        RunRecord {
            id: "r".into(),
            name: None,
            workflow_path: "w.ts".into(),
            target: ".".into(),
            params,
            status: butterflow_state::run_store::RunStatus::Running,
            started_at: chrono::Utc::now(),
            ended_at: None,
            awaiting: None,
            question: None,
            error: None,
            output: None,
            exit_code: None,
            settings: Default::default(),
            codemod_version: None,
            redactions: None,
        }
    }

    #[test]
    fn markers_name_their_sources() {
        let sources =
            sources_in("a [redacted:param.token] b [redacted:env.NPM_TOKEN] [redacted:bad source]");
        assert_eq!(
            sources.into_iter().collect::<Vec<_>>(),
            ["env.NPM_TOKEN", "param.token"]
        );
    }
}
