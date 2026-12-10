//! What `jssg test` checks of every fixture beyond its expected output: the
//! transform, run again on its own output, changes nothing (`idempotent`), and
//! the output has no syntax errors its input didn't have (`parses`). They are
//! warnings unless `--strict-properties` makes them failures; a fixture's
//! test config can turn either off with `"properties": { "idempotent": false }`.

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, DiffOp, TextDiff};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use testing_utils::CaseEnd;

/// A diff shown under a warning stops after this many lines.
const DIFF_LINES: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Property {
    Idempotent,
    Parses,
}

impl Property {
    fn name(self) -> &'static str {
        match self {
            Self::Idempotent => "idempotent",
            Self::Parses => "parses",
        }
    }
}

/// `properties` in a test config: each check is on unless set to `false`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PropertiesConfig {
    pub idempotent: Option<bool>,
    pub parses: Option<bool>,
}

impl PropertiesConfig {
    /// `other`'s settings win, key by key: a fixture's config turning one
    /// check off keeps what a parent config said about the other.
    pub fn merge(&mut self, other: &PropertiesConfig) {
        self.idempotent = other.idempotent.or(self.idempotent);
        self.parses = other.parses.or(self.parses);
    }

    pub fn checks(&self, property: Property) -> bool {
        match property {
            Property::Idempotent => self.idempotent,
            Property::Parses => self.parses,
        }
        .unwrap_or(true)
    }
}

/// A check one file of a fixture didn't pass.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub property: Property,
    /// The file, from the fixture's input, when the fixture has several.
    pub file: Option<String>,
    pub message: String,
    pub changed_lines: Option<usize>,
    pub diff: Option<String>,
}

/// The second run's output against the first's: a finding when it changed it.
pub fn idempotence(first: &str, second: &str, file: Option<String>) -> Option<Finding> {
    if first == second {
        return None;
    }
    let diff = TextDiff::from_lines(first, second);
    let changed: usize = diff
        .ops()
        .iter()
        .map(|op| match *op {
            DiffOp::Equal { .. } => 0,
            DiffOp::Delete { old_len, .. } => old_len,
            DiffOp::Insert { new_len, .. } => new_len,
            DiffOp::Replace {
                old_len, new_len, ..
            } => old_len.max(new_len),
        })
        .sum();
    let changed = changed.max(1);
    Some(Finding {
        property: Property::Idempotent,
        file,
        message: format!(
            "not idempotent, second run changed {changed} line{}",
            if changed == 1 { "" } else { "s" }
        ),
        changed_lines: Some(changed),
        diff: Some(short_diff(&diff)),
    })
}

/// A second run that failed on the first run's output, or moved the file
/// again: not idempotent either.
pub fn second_run_problem(problem: String, file: Option<String>) -> Finding {
    Finding {
        property: Property::Idempotent,
        file,
        message: format!("not idempotent, second run {problem}"),
        changed_lines: None,
        diff: None,
    }
}

/// The output against the input, parsed as `language`: a finding when the
/// output has more syntax errors. The rule is the one the 2.2 engine applies
/// before it writes a file, so a fixture warns here exactly when a 2.2 run
/// would refuse its output. `path` gives the extension: a file of no known
/// language isn't checked.
pub fn parses(
    language: &str,
    path: &Path,
    input: &str,
    output: &str,
    file: Option<String>,
) -> Option<Finding> {
    let problem =
        codemod_sandbox::new_syntax_error(Some(language), &path.to_string_lossy(), input, output)?;
    let problem = problem
        .strip_prefix("edit produced a ")
        .unwrap_or(&problem)
        .to_string();
    Some(Finding {
        property: Property::Parses,
        file,
        message: format!("output has a new {problem}"),
        changed_lines: None,
        diff: None,
    })
}

fn short_diff(diff: &TextDiff<'_, '_, '_, str>) -> String {
    let mut lines = Vec::new();
    for group in diff.grouped_ops(1) {
        for op in &group {
            for change in diff.iter_changes(op) {
                let sign = match change.tag() {
                    ChangeTag::Delete => '-',
                    ChangeTag::Insert => '+',
                    ChangeTag::Equal => ' ',
                };
                lines.push(format!("{sign}{}", change.value().trim_end_matches('\n')));
            }
        }
    }
    if lines.len() > DIFF_LINES {
        let more = lines.len() - DIFF_LINES;
        lines.truncate(DIFF_LINES);
        lines.push(format!("… {more} more lines"));
    }
    lines.join("\n")
}

/// Findings by fixture root, until the fixture ends.
pub type SharedFindings = Arc<Mutex<HashMap<PathBuf, Vec<Finding>>>>;

pub fn record(
    findings: &SharedFindings,
    case_root: &Path,
    found: impl IntoIterator<Item = Finding>,
) {
    let found: Vec<Finding> = found.into_iter().collect();
    if found.is_empty() {
        return;
    }
    if let Ok(mut findings) = findings.lock() {
        findings
            .entry(case_root.to_path_buf())
            .or_default()
            .extend(found);
    }
}

/// A finding with the fixture it was found in: `fixtures/<name>`, the test
/// directory's last part and the fixture's name.
#[derive(Debug, Clone)]
pub struct Warning {
    pub fixture: String,
    pub finding: Finding,
}

impl Warning {
    pub fn render(&self) -> String {
        let mut text = format!("⚠ {}", self.fixture);
        if let Some(file) = &self.finding.file {
            text.push_str(&format!(" ({file})"));
        }
        text.push_str(&format!(": {}", self.finding.message));
        if let Some(diff) = &self.finding.diff {
            for line in diff.lines() {
                text.push_str(&format!("\n    {line}"));
            }
        }
        text
    }

    /// The jsonl event `--reporter json` prints for it.
    pub fn event(&self, strict: bool) -> serde_json::Value {
        serde_json::json!({
            "type": "property",
            "property": self.finding.property,
            "level": if strict { "error" } else { "warning" },
            "fixture": self.fixture,
            "file": self.finding.file,
            "message": self.finding.message,
            "changed_lines": self.finding.changed_lines,
            "diff": self.finding.diff,
        })
    }
}

/// What a fixture found, once it ends: with `strict`, assertions of the
/// fixture that fail (`<case>: idempotent`); otherwise nothing to assert, and
/// the findings wait in `warnings` to be printed after the results.
pub fn take_case(
    findings: &SharedFindings,
    case: &CaseEnd,
    suite: &str,
    warnings: &Mutex<Vec<Warning>>,
    strict: bool,
) -> Vec<(String, anyhow::Result<()>)> {
    let found = findings
        .lock()
        .ok()
        .and_then(|mut findings| findings.remove(&case.root))
        .unwrap_or_default();
    let fixture = if suite.is_empty() {
        case.name.clone()
    } else {
        format!("{suite}/{}", case.name)
    };
    let found: Vec<Warning> = found
        .into_iter()
        .map(|finding| Warning {
            fixture: fixture.clone(),
            finding,
        })
        .collect();
    if let Ok(mut warnings) = warnings.lock() {
        warnings.extend(found.iter().cloned());
    }
    if !strict {
        return Vec::new();
    }
    found
        .into_iter()
        .map(|warning| {
            let mut name = format!("{}: {}", case.name, warning.finding.property.name());
            if let Some(file) = &warning.finding.file {
                name.push_str(&format!(" ({file})"));
            }
            (name, Err(anyhow::anyhow!("{}", warning.render())))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_run_that_edits_again_is_not_idempotent() {
        let first = "import { t } from \"i18n\";\nt(\"a\");\n";
        let second = "import { t, t } from \"i18n\";\nt(\"a\");\n";
        let finding = idempotence(first, second, None).unwrap();
        assert_eq!(finding.message, "not idempotent, second run changed 1 line");
        assert_eq!(
            finding.diff.as_deref(),
            Some("-import { t } from \"i18n\";\n+import { t, t } from \"i18n\";\n t(\"a\");")
        );
    }

    #[test]
    fn a_second_run_that_changes_nothing_is_idempotent() {
        assert_eq!(idempotence("a;\n", "a;\n", None), None);
    }

    #[test]
    fn a_long_diff_is_cut_short() {
        let first: String = (0..30).map(|i| format!("a{i}\n")).collect();
        let second: String = (0..30).map(|i| format!("b{i}\n")).collect();
        let finding = idempotence(&first, &second, None).unwrap();
        assert_eq!(finding.changed_lines, Some(30));
        let diff = finding.diff.unwrap();
        assert_eq!(diff.lines().count(), DIFF_LINES + 1);
        assert!(diff.ends_with("… 48 more lines"), "{diff}");
    }

    #[test]
    fn output_with_a_syntax_error_its_input_lacked_does_not_parse() {
        let finding = parses("typescript", Path::new("a.ts"), "f(a);\n", "f(a;\n", None).unwrap();
        assert_eq!(
            finding.message,
            "output has a new syntax error at 1:4 (missing \")\")"
        );
        // Errors the input already had are not the transform's.
        assert_eq!(
            parses("typescript", Path::new("a.ts"), "f(;\n", "g(;\n", None),
            None
        );
    }

    #[test]
    fn a_fixture_config_turns_off_one_check_and_keeps_the_other() {
        let mut config: PropertiesConfig = serde_json::from_str(r#"{ "parses": false }"#).unwrap();
        config.merge(&serde_json::from_str(r#"{ "idempotent": false }"#).unwrap());
        assert!(!config.checks(Property::Idempotent));
        assert!(!config.checks(Property::Parses));
        assert!(PropertiesConfig::default().checks(Property::Idempotent));
    }
}
