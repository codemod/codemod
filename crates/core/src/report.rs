use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Statistics about the codemod execution
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportStats {
    pub files_modified: usize,
    pub files_unmodified: usize,
    pub files_with_errors: usize,
    pub total_additions: usize,
    pub total_deletions: usize,
}

/// A single metric entry with cardinality dimensions and count
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportMetricEntry {
    pub cardinality: HashMap<String, String>,
    pub count: u64,
}

/// A file diff entry in the report
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportFileDiff {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff_text: Option<String>,
    pub additions: usize,
    pub deletions: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_name: Option<String>,
    /// Never share the diff text: see [`crate::diff::FileDiff::sensitive`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sensitive: bool,
}

/// A group of file diffs produced by a specific step
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportDiffGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    pub step_name: String,
    pub additions: usize,
    pub deletions: usize,
    pub diffs: Vec<ReportFileDiff>,
}

/// Aggregated diff payload used by the report
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportDiffs {
    pub consolidated: Vec<ReportFileDiff>,
    pub by_step: Vec<ReportDiffGroup>,
}

/// What to include when sharing a report
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ShareLevel {
    /// Only stats and metrics — no file list
    MetricsOnly,
    /// Stats, metrics, and file paths with +/- counts; diff text too when
    /// [`ShareOptions::include_code`] is set
    WithFiles,
}

/// How a report is shared: its [`ShareLevel`] and whether code changes go
/// with the file list.
#[derive(Clone, Debug, PartialEq)]
pub struct ShareOptions {
    pub level: ShareLevel,
    pub include_code: bool,
}

/// The most diff text one file keeps in a shared report; the rest is cut at
/// a line, with a note.
pub const SHARE_FILE_DIFF_LIMIT: usize = 256 * 1024;
/// The most diff text a shared report keeps in all; files past it keep their
/// path and counts, with a note in place of the diff.
pub const SHARE_TOTAL_DIFF_LIMIT: usize = 4 * 1024 * 1024;

/// Whether a file's diff is never shared: environment files, private keys,
/// keystores and credential files. Its path and counts still are.
pub fn is_sensitive_share_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/").to_ascii_lowercase();
    let name = normalized.rsplit('/').next().unwrap_or(&normalized);
    const NAMES: &[&str] = &[
        ".envrc",
        ".dev.vars",
        ".npmrc",
        ".yarnrc",
        ".yarnrc.yml",
        ".pypirc",
        ".netrc",
        ".pgpass",
        ".htpasswd",
        ".git-credentials",
        ".vault-token",
        ".s3cfg",
        ".dockercfg",
        "kubeconfig",
        "credentials",
        "credentials.json",
        "service-account.json",
    ];
    const KEY_PREFIXES: &[&str] = &["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519", "secrets."];
    const EXTENSIONS: &[&str] = &[
        ".pem",
        ".key",
        ".p8",
        ".p12",
        ".pfx",
        ".ppk",
        ".jks",
        ".keystore",
        ".asc",
        ".gpg",
        ".tfvars",
    ];
    // Anywhere in the name: `terraform.tfstate.backup`, `firebase-adminsdk-x.json`.
    const PARTS: &[&str] = &[".tfstate", "adminsdk"];
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".env")
        || NAMES.contains(&name)
        || KEY_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        || EXTENSIONS.iter().any(|ext| name.ends_with(ext))
        || PARTS.iter().any(|part| name.contains(part))
        || normalized.ends_with(".docker/config.json")
}

/// Well-known token formats, each with the marker that replaces it.
fn secret_patterns() -> &'static [(regex::Regex, &'static str)] {
    static PATTERNS: std::sync::OnceLock<Vec<(regex::Regex, &'static str)>> =
        std::sync::OnceLock::new();
    PATTERNS.get_or_init(|| {
        [
            (
                r"\b(?:AKIA|ASIA|ABIA|ACCA)[0-9A-Z]{16}\b",
                "aws-access-key-id",
            ),
            (
                r#"(?i)(aws_?secret_?(?:access_?)?key["']?\s*[:=]\s*["']?)[A-Za-z0-9/+=]{40}"#,
                "aws-secret-access-key",
            ),
            (r"\b(?:sk|rk)_live_[0-9A-Za-z]{10,}", "stripe-key"),
            (r"\bgh[pousr]_[A-Za-z0-9]{36,}", "github-token"),
            (r"\bgithub_pat_[A-Za-z0-9_]{22,}", "github-token"),
            (r"\bglpat-[A-Za-z0-9_-]{20,}", "gitlab-token"),
            (r"\bxox[abposr]-[A-Za-z0-9-]{10,}", "slack-token"),
            (
                r"\beyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
                "jwt",
            ),
        ]
        .into_iter()
        .map(|(pattern, name)| (regex::Regex::new(pattern).expect("valid pattern"), name))
        .collect()
    })
}

/// `text` (a diff) with well-known token formats and private key blocks
/// replaced by `[redacted:<kind>]`, and how many were replaced. A key
/// block's lines keep their diff prefix.
pub fn scrub_secrets(text: &str) -> (String, usize) {
    let mut count = 0;
    let mut out = String::with_capacity(text.len());
    let mut in_key = false;
    for line in text.split_inclusive('\n') {
        let (body, newline) = match line.strip_suffix('\n') {
            Some(body) => (body, "\n"),
            None => (line, ""),
        };
        let begins = body.contains("-----BEGIN") && body.contains("PRIVATE KEY");
        if in_key || begins {
            out.extend(body.chars().next().filter(|c| matches!(c, '+' | '-' | ' ')));
            out.push_str("[redacted:private-key]");
            out.push_str(newline);
            if begins {
                count += 1;
            }
            in_key = !(body.contains("-----END") && body.contains("PRIVATE KEY"));
            continue;
        }
        let mut line = std::borrow::Cow::Borrowed(body);
        for (pattern, name) in secret_patterns() {
            if !pattern.is_match(&line) {
                continue;
            }
            let replaced = pattern
                .replace_all(&line, |caps: &regex::Captures<'_>| {
                    count += 1;
                    // A key name kept in group 1 stays readable.
                    let kept = caps.get(1).map_or("", |m| m.as_str());
                    format!("{kept}[redacted:{name}]")
                })
                .into_owned();
            line = std::borrow::Cow::Owned(replaced);
        }
        out.push_str(&line);
        out.push_str(newline);
    }
    (out, count)
}

/// `diff_text` with `path` replaced by `relative` in its header lines
/// (`--- [before] /abs/path`), so no local folder is shared.
fn relativize_diff_headers(diff_text: &str, path: &str, relative: &str) -> String {
    if path == relative || !diff_text.contains(path) {
        return diff_text.to_string();
    }
    let mut out = String::with_capacity(diff_text.len());
    let mut in_header = true;
    for line in diff_text.split_inclusive('\n') {
        if line.starts_with("@@") {
            in_header = false;
        }
        if in_header
            && (line.starts_with("--- ") || line.starts_with("+++ ") || line.starts_with("diff "))
        {
            out.push_str(&line.replace(path, relative));
        } else {
            out.push_str(line);
        }
    }
    out
}

/// What a shared report names its codemod: a registry name as is, a local
/// file or folder by its last part only.
fn shared_codemod_name(name: &str) -> String {
    let registry_name = !name.contains('\\')
        && !name.starts_with('.')
        && !name.starts_with('/')
        && match name.strip_prefix('@') {
            Some(scoped) => scoped.matches('/').count() == 1,
            None => !name.contains('/'),
        };
    if registry_name {
        return name.to_string();
    }
    Path::new(&name.replace('\\', "/"))
        .file_name()
        .map(|file| file.to_string_lossy().into_owned())
        .unwrap_or_else(|| "local codemod".to_string())
}

const WITHHELD_NOTE: &str = "\\ Diff not shared: env, key or credentials file";
const WITHHELD_KEY_NOTE: &str =
    "\\ Diff not shared: the file holds a private key, or was renamed from or to an env, key or credentials file";

/// Shares diff text within [`SHARE_FILE_DIFF_LIMIT`] per file and
/// [`SHARE_TOTAL_DIFF_LIMIT`] in all.
struct ShareBudget<'r> {
    remaining: usize,
    redact: &'r dyn Fn(&str) -> String,
    /// What a diff became, by its text: a step group's copy of a file's
    /// diff is charged once.
    shared: HashMap<String, String>,
}

impl ShareBudget<'_> {
    /// What `diff` uploads, charged to the budget: every string either
    /// list uploads counts, notes and step-group copies included. When the
    /// budget can't take it, a note saying so; when it can't take that
    /// either, nothing.
    fn diff_text(&mut self, diff: &mut ReportFileDiff) -> Option<String> {
        let text = diff.diff_text.take()?;
        let out = if is_sensitive_share_path(&diff.path) {
            WITHHELD_NOTE.to_string()
        } else if diff.sensitive {
            WITHHELD_KEY_NOTE.to_string()
        } else {
            match self.shared.get(&text) {
                Some(prepared) => prepared.clone(),
                None => {
                    let prepared = self.prepare(&text);
                    self.shared.insert(text, prepared.clone());
                    prepared
                }
            }
        };
        if let Some(out) = self.charge(out) {
            return Some(out);
        }
        self.charge(format!(
            "\\ Diff not shared: the report reached its {} MiB code limit",
            SHARE_TOTAL_DIFF_LIMIT / (1024 * 1024)
        ))
    }

    fn charge(&mut self, text: String) -> Option<String> {
        if text.len() > self.remaining {
            return None;
        }
        self.remaining -= text.len();
        Some(text)
    }

    /// `text` redacted and cut, with its notes: at most
    /// [`SHARE_FILE_DIFF_LIMIT`] in all.
    fn prepare(&self, text: &str) -> String {
        let (text, scrubbed) = scrub_secrets(&redact_diff_text(text, self.redact));
        // Room for the notes under the text.
        let (kept, cut) = cut_at_line(&text, SHARE_FILE_DIFF_LIMIT - 256);
        let mut notes = Vec::new();
        if cut {
            notes.push(format!(
                "\\ Diff truncated for sharing: {} of {} KiB shown",
                kept.len() / 1024,
                text.len().div_ceil(1024)
            ));
        }
        if scrubbed > 0 {
            notes.push(format!(
                "\\ {scrubbed} secret{} redacted for sharing",
                if scrubbed == 1 { "" } else { "s" }
            ));
        }
        if notes.is_empty() {
            kept
        } else {
            format!("{}\n{}", kept.trim_end_matches('\n'), notes.join("\n"))
        }
    }
}

/// One name, path or label as shared: the run's known secrets and well-known
/// token formats replaced by their markers.
fn share_text(text: &str, redact: &dyn Fn(&str) -> String) -> String {
    scrub_secrets(&redact(text)).0
}

/// Redact displayed diff content without replacing syntax or joining lines.
fn redact_diff_text(text: &str, redact: &dyn Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let (line, newline) = line
            .strip_suffix('\n')
            .map_or((line, ""), |line| (line, "\n"));
        let prefix = ["--- [before] ", "+++ [after]  ", "Step: ", "+", "-", " "]
            .into_iter()
            .find(|prefix| line.starts_with(prefix))
            .unwrap_or("");
        out.push_str(prefix);
        // Our hunk headers contain only line positions and counts.
        if line.starts_with("@@ ") && line.ends_with(" @@") {
            out.push_str(line);
        } else {
            out.push_str(&redact(&line[prefix.len()..]));
        }
        out.push_str(newline);
    }
    out
}

/// `metrics` with names, label keys and label values redacted. Names
/// that become the same keep all their entries under it; label keys that
/// become the same keep the value of the first key in sorted order.
fn redact_metrics(
    metrics: &HashMap<String, Vec<ReportMetricEntry>>,
    redact: &dyn Fn(&str) -> String,
) -> HashMap<String, Vec<ReportMetricEntry>> {
    let mut names: Vec<_> = metrics.iter().collect();
    names.sort_by(|left, right| left.0.cmp(right.0));
    let mut shared: HashMap<String, Vec<ReportMetricEntry>> = HashMap::new();
    for (name, entries) in names {
        let entries = entries.iter().map(|entry| {
            let mut labels: Vec<_> = entry.cardinality.iter().collect();
            labels.sort();
            let mut cardinality = HashMap::new();
            for (key, value) in labels {
                cardinality
                    .entry(redact(key))
                    .or_insert_with(|| redact(value));
            }
            ReportMetricEntry {
                cardinality,
                count: entry.count,
            }
        });
        shared.entry(redact(name)).or_default().extend(entries);
    }
    shared
}

/// `text` up to `limit` bytes, cut after the last whole line that fits,
/// and whether it was cut.
fn cut_at_line(text: &str, limit: usize) -> (String, bool) {
    if text.len() <= limit {
        return (text.to_string(), false);
    }
    let mut end = limit;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind('\n').map(|i| i + 1).unwrap_or(end);
    (text[..end].to_string(), true)
}

/// The full execution report for a codemod run
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionReport {
    /// Schema version for future evolution
    pub version: u32,
    /// Unique report identifier
    pub id: String,
    /// Name of the codemod that was run
    pub codemod_name: String,
    /// Version of the codemod (if from registry)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codemod_version: Option<String>,
    /// ISO 8601 timestamp of execution
    pub executed_at: String,
    /// Execution duration in milliseconds
    pub duration_ms: f64,
    /// Whether this was a dry run
    pub dry_run: bool,
    /// Target path the codemod ran against
    pub target_path: String,
    /// CLI version
    pub cli_version: String,
    /// Operating system
    pub os: String,
    /// CPU architecture
    pub arch: String,
    /// Execution statistics
    pub stats: ReportStats,
    /// Transforms return data to their workflow instead, so this is empty
    /// except for what codemod 1.x's `codemod:metrics` counted in a
    /// `jssg run` in 2.1 compatibility mode. Kept because shared reports are
    /// read in this shape.
    pub metrics: HashMap<String, Vec<ReportMetricEntry>>,
    /// File diffs from the execution, consolidated by file path
    pub diffs: Vec<ReportFileDiff>,
    /// File diffs grouped by the step that produced them
    pub diff_groups: Vec<ReportDiffGroup>,
    /// Registry URL opened by the report UI Registry button
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_link_url: Option<String>,
    /// Set on a shared report: whether its diffs carry code changes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code_included: Option<bool>,
}

impl ExecutionReport {
    #[allow(clippy::too_many_arguments)]
    /// Build a new execution report
    pub fn build(
        codemod_name: String,
        codemod_version: Option<String>,
        duration_ms: f64,
        dry_run: bool,
        target_path: String,
        cli_version: String,
        files_modified: usize,
        files_unmodified: usize,
        files_with_errors: usize,
        report_diffs: ReportDiffs,
    ) -> Self {
        let total_additions: usize = report_diffs.consolidated.iter().map(|d| d.additions).sum();
        let total_deletions: usize = report_diffs.consolidated.iter().map(|d| d.deletions).sum();

        Self {
            version: 2,
            id: uuid::Uuid::new_v4().to_string(),
            codemod_name,
            codemod_version,
            executed_at: chrono::Utc::now().to_rfc3339(),
            duration_ms,
            dry_run,
            target_path,
            cli_version,
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            stats: ReportStats {
                files_modified,
                files_unmodified,
                files_with_errors,
                total_additions,
                total_deletions,
            },
            metrics: HashMap::new(),
            diffs: report_diffs.consolidated,
            diff_groups: report_diffs.by_step,
            registry_link_url: None,
            code_included: None,
        }
    }

    pub fn with_registry_link_url(mut self, registry_link_url: Option<String>) -> Self {
        self.registry_link_url = registry_link_url;
        self
    }

    /// A display copy for the local browser, with the run's known secrets
    /// removed. This does not apply the upload's path or code restrictions.
    pub fn redacted_for_display(&self, redact: &dyn Fn(&str) -> String) -> Self {
        let mut report = self.clone();
        report.redact_details(redact);
        for diff in report.all_diffs_mut() {
            if let Some(text) = &mut diff.diff_text {
                *text = redact_diff_text(text, redact);
            }
        }
        report
    }

    fn all_diffs_mut(&mut self) -> impl Iterator<Item = &mut ReportFileDiff> {
        self.diffs.iter_mut().chain(
            self.diff_groups
                .iter_mut()
                .flat_map(|group| &mut group.diffs),
        )
    }

    /// The human-provided text in this report (diff bodies are treated
    /// separately so the upload can withhold or truncate them).
    fn redact_details(&mut self, redact: &dyn Fn(&str) -> String) {
        self.metrics = redact_metrics(&self.metrics, redact);
        for text in [&mut self.codemod_name, &mut self.target_path]
            .into_iter()
            .chain(&mut self.codemod_version)
            .chain(&mut self.registry_link_url)
        {
            *text = redact(text);
        }
        for group in &mut self.diff_groups {
            for text in std::iter::once(&mut group.step_name).chain(&mut group.step_id) {
                *text = redact(text);
            }
        }
        for diff in self.all_diffs_mut() {
            for text in std::iter::once(&mut diff.path)
                .chain(&mut diff.step_id)
                .chain(&mut diff.step_name)
            {
                *text = redact(text);
            }
        }
    }

    /// Create a copy of this report stripped for sharing.
    ///
    /// - `MetricsOnly` removes the file list entirely.
    /// - `WithFiles` keeps file paths and +/- counts.
    /// - With `include_code`, `WithFiles` also keeps diff text and step groups, as the local
    ///   report shows them: passed through `redact` (the run's known secrets), withheld for
    ///   files that may hold secrets ([`is_sensitive_share_path`]), and cut to
    ///   [`SHARE_FILE_DIFF_LIMIT`] per file and [`SHARE_TOTAL_DIFF_LIMIT`] in all, with a note.
    /// - Without it, diff text is removed and the report is consolidated-only, so workflow
    ///   structure and step names aren't shared either.
    /// - `target_path` is cleared so local disk paths aren't shared.
    /// - Every name, path, label and link a run can put a secret in is redacted as the diff
    ///   text is, at every level.
    pub fn strip_for_sharing(
        &self,
        options: &ShareOptions,
        redact: &dyn Fn(&str) -> String,
    ) -> Self {
        let mut stripped = self.clone();

        // Never share local disk paths: not the target, nor a changed file's
        // absolute path (a `root.write()` outside the target).
        for diff in stripped.all_diffs_mut() {
            if let Some(shared) = shared_diff_path(&diff.path, &self.target_path) {
                diff.diff_text = diff
                    .diff_text
                    .as_deref()
                    .map(|text| text.replace(&diff.path, &shared));
                diff.path = shared;
            }
        }
        stripped.target_path = String::new();
        // Nor a registry's credentials: a report written by an older CLI
        // (or from a credential-bearing registry URL) may carry them.
        stripped.registry_link_url = stripped
            .registry_link_url
            .as_deref()
            .map(crate::registry::redact_url);
        stripped.code_included = Some(false);

        match options.level {
            ShareLevel::MetricsOnly => {
                stripped.diffs = Vec::new();
                stripped.diff_groups = Vec::new();
            }
            ShareLevel::WithFiles if options.include_code => {
                let mut budget = ShareBudget {
                    remaining: SHARE_TOTAL_DIFF_LIMIT,
                    redact,
                    shared: HashMap::new(),
                };
                // A file one step's diff marks is withheld in every step's
                // copy: another step's diff can show the same lines.
                let sensitive: std::collections::HashSet<String> = stripped
                    .diffs
                    .iter()
                    .chain(stripped.diff_groups.iter().flat_map(|group| &group.diffs))
                    .filter(|diff| diff.sensitive)
                    .map(|diff| diff.path.clone())
                    .collect();
                for diff in stripped.all_diffs_mut() {
                    diff.sensitive |= sensitive.contains(&diff.path);
                    diff.diff_text = budget.diff_text(diff);
                }
                stripped.code_included = Some(true);
            }
            ShareLevel::WithFiles => {
                stripped.diffs = stripped
                    .diffs
                    .into_iter()
                    .map(|d| ReportFileDiff {
                        path: d.path,
                        diff_text: None,
                        additions: d.additions,
                        deletions: d.deletions,
                        step_id: None,
                        step_name: None,
                        sensitive: d.sensitive,
                    })
                    .collect();
                stripped.diff_groups = Vec::new();
            }
        }

        // Step labels and file paths can hold a secret too. After the diff
        // text: whether a file is withheld is decided on the path it had.
        stripped.redact_details(&|text| share_text(text, redact));
        // Redacted first: a value with a `/` in it would be cut.
        stripped.codemod_name = shared_codemod_name(&stripped.codemod_name);

        stripped
    }
}

/// Convert a list of FileDiffs into report-compatible format.
///
/// Paths are made relative to `target_path` so absolute disk paths
/// are never stored in the report.
pub fn convert_diffs<'a>(
    diffs: impl IntoIterator<Item = &'a crate::diff::FileDiff>,
    target_path: &str,
) -> ReportDiffs {
    let base = Path::new(target_path);
    let mut consolidated: Vec<ReportFileDiff> = Vec::new();
    let mut consolidated_index: HashMap<String, usize> = HashMap::new();
    let mut by_step: Vec<ReportDiffGroup> = Vec::new();
    let mut group_index: HashMap<String, usize> = HashMap::new();

    for diff in diffs {
        let rel = normalize_report_diff_path(Path::new(&diff.path), base);
        let report_diff = ReportFileDiff {
            path: rel.clone(),
            diff_text: Some(relativize_diff_headers(&diff.diff_text, &diff.path, &rel)),
            additions: diff.additions,
            deletions: diff.deletions,
            step_id: diff.step_id.clone(),
            step_name: diff.step_name.clone(),
            sensitive: diff.sensitive,
        };

        if let Some(&index) = consolidated_index.get(&rel) {
            let existing: &mut ReportFileDiff = &mut consolidated[index];
            existing.additions += report_diff.additions;
            existing.deletions += report_diff.deletions;
            existing.sensitive |= report_diff.sensitive;
            existing.diff_text = Some(merge_diff_text(
                existing.diff_text.as_deref(),
                report_diff.diff_text.as_deref(),
                report_diff
                    .step_name
                    .as_deref()
                    .or(report_diff.step_id.as_deref()),
            ));
        } else {
            consolidated_index.insert(rel.clone(), consolidated.len());
            consolidated.push(ReportFileDiff {
                diff_text: Some(merge_diff_text(
                    None,
                    report_diff.diff_text.as_deref(),
                    report_diff
                        .step_name
                        .as_deref()
                        .or(report_diff.step_id.as_deref()),
                )),
                step_id: None,
                step_name: None,
                ..report_diff.clone()
            });
        }

        let group_step_id = normalize_optional_step_value(diff.parent_step_id.clone())
            .or_else(|| normalize_optional_step_value(diff.step_id.clone()));
        let group_step_name = normalize_optional_step_value(diff.parent_step_name.clone())
            .or_else(|| normalize_optional_step_value(diff.step_name.clone()));

        let step_key = group_step_id.clone().unwrap_or_else(|| {
            group_step_name
                .clone()
                .unwrap_or_else(|| "ungrouped".to_string())
        });
        let step_name = group_step_name
            .clone()
            .or(group_step_id.clone())
            .unwrap_or_else(|| "Ungrouped".to_string());

        if let Some(&index) = group_index.get(&step_key) {
            let group = &mut by_step[index];
            group.additions += report_diff.additions;
            group.deletions += report_diff.deletions;
            group.diffs.push(report_diff);
        } else {
            group_index.insert(step_key, by_step.len());
            by_step.push(ReportDiffGroup {
                step_id: group_step_id,
                step_name,
                additions: report_diff.additions,
                deletions: report_diff.deletions,
                diffs: vec![report_diff],
            });
        }
    }

    ReportDiffs {
        consolidated,
        by_step,
    }
}

fn merge_diff_text(existing: Option<&str>, next: Option<&str>, step_label: Option<&str>) -> String {
    let Some(next) = next else {
        return existing.unwrap_or_default().to_string();
    };
    let next_text = if let Some(step_label) = step_label {
        format!("Step: {step_label}\n{next}")
    } else {
        next.to_string()
    };

    match existing {
        Some(existing) if !existing.is_empty() => format!("{existing}\n\n{next_text}"),
        _ => next_text,
    }
}

fn normalize_optional_step_value(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else if trimmed.len() == value.len() {
            Some(value)
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn normalize_report_diff_path(diff_path: &Path, target_path: &Path) -> String {
    if let Ok(relative) = diff_path.strip_prefix(target_path) {
        return relative.display().to_string();
    }

    // The same folder spelled another way: through a symlink (macOS's
    // `/var` is `/private/var`) or relative to the working directory.
    if let Ok(canonical_target) = target_path.canonicalize() {
        let canonical_diff = diff_path
            .canonicalize()
            .unwrap_or_else(|_| diff_path.to_path_buf());
        if let Ok(relative) = canonical_diff.strip_prefix(&canonical_target) {
            return relative.display().to_string();
        }
    }

    if let Some(relative) = relativize_managed_worktree_path(diff_path) {
        return relative.display().to_string();
    }

    diff_path.display().to_string()
}

/// The path a shared report gives a changed file that is still absolute (a
/// file outside the target, say one `root.write()` changed): relative to the
/// target (`../lib/a.ts`) when they share a folder below the home folder,
/// else only its file name. `None` for a path that is already relative.
fn shared_diff_path(diff_path: &str, target_path: &str) -> Option<String> {
    let path = Path::new(diff_path);
    if !path.has_root() {
        return None;
    }
    // Through its nearest folder that exists: a file a dry run would
    // create isn't there yet.
    let canonical = |path: &Path| {
        let mut rest = Vec::new();
        let mut at = path;
        loop {
            if let Ok(found) = at.canonicalize() {
                return rest.iter().rev().fold(found, |path, name| path.join(name));
            }
            match (at.parent(), at.file_name()) {
                (Some(parent), Some(name)) => {
                    rest.push(name.to_os_string());
                    at = parent;
                }
                _ => return path.to_path_buf(),
            }
        }
    };
    let file_name = || {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    if target_path.is_empty() {
        return Some(file_name());
    }
    let (path, target) = (canonical(path), canonical(Path::new(target_path)));
    let common: PathBuf = path
        .components()
        .zip(target.components())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.as_os_str())
        .collect();
    let home = dirs::home_dir().map(|home| canonical(&home));
    // A folder shared only at the root, or at the home folder or above,
    // would name folders of the machine: send the file name only.
    let shallow =
        common.components().count() < 2 || home.is_some_and(|home| home.starts_with(&common));
    if !target.has_root() || shallow {
        return Some(file_name());
    }
    let (Ok(up), Ok(down)) = (target.strip_prefix(&common), path.strip_prefix(&common)) else {
        return Some(file_name());
    };
    let mut relative = PathBuf::new();
    for _ in up.components() {
        relative.push("..");
    }
    relative.push(down);
    Some(relative.to_string_lossy().replace('\\', "/"))
}

fn relativize_managed_worktree_path(diff_path: &Path) -> Option<PathBuf> {
    let components: Vec<Component<'_>> = diff_path.components().collect();
    let worktree_root_index = components.iter().position(|component| {
        component
            .as_os_str()
            .to_string_lossy()
            .ends_with(".codemod-worktrees")
    })?;

    let relative_components = components
        .into_iter()
        .skip(worktree_root_index + 2)
        .collect::<Vec<_>>();
    if relative_components.is_empty() {
        return None;
    }

    let mut relative_path = PathBuf::new();
    for component in relative_components {
        relative_path.push(component.as_os_str());
    }
    Some(relative_path)
}

#[cfg(test)]
mod tests {
    use super::{
        convert_diffs, is_sensitive_share_path, normalize_report_diff_path, scrub_secrets,
        shared_codemod_name, ExecutionReport, ReportDiffGroup, ReportDiffs, ReportFileDiff,
        ReportMetricEntry, ShareLevel, ShareOptions, SHARE_FILE_DIFF_LIMIT, SHARE_TOTAL_DIFF_LIMIT,
    };
    use crate::diff::FileDiff;
    use std::collections::HashMap;
    use std::path::Path;

    #[test]
    fn convert_diffs_keeps_paths_relative_to_target() {
        let diffs = vec![FileDiff {
            path: "/tmp/repo/src/app.ts".to_string(),
            diff_text: "@@".to_string(),
            additions: 1,
            deletions: 0,
            step_id: None,
            step_name: None,
            parent_step_id: None,
            parent_step_name: None,
            sensitive: false,
        }];

        let report_diffs = convert_diffs(&diffs, "/tmp/repo");
        assert_eq!(report_diffs.consolidated[0].path, "src/app.ts");
    }

    #[test]
    fn convert_diffs_relativizes_managed_worktree_paths() {
        let diffs = vec![FileDiff {
            path: "/Users/me/backstage.codemod-worktrees/codemod-123/src/plugins/catalog.ts"
                .to_string(),
            diff_text: "@@".to_string(),
            additions: 4,
            deletions: 2,
            step_id: None,
            step_name: None,
            parent_step_id: None,
            parent_step_name: None,
            sensitive: false,
        }];

        let report_diffs = convert_diffs(&diffs, "/Users/me/backstage");
        assert_eq!(report_diffs.consolidated[0].path, "src/plugins/catalog.ts");
    }

    #[test]
    fn convert_diffs_consolidates_repeated_paths_and_groups_by_step() {
        let diffs = vec![
            FileDiff {
                path: "/tmp/repo/src/app.ts".to_string(),
                diff_text: "@@ first".to_string(),
                additions: 1,
                deletions: 0,
                step_id: Some("step-1".to_string()),
                step_name: Some("First Step".to_string()),
                parent_step_id: None,
                parent_step_name: None,
                sensitive: false,
            },
            FileDiff {
                path: "/tmp/repo/src/app.ts".to_string(),
                diff_text: "@@ second".to_string(),
                additions: 2,
                deletions: 1,
                step_id: Some("step-2".to_string()),
                step_name: Some("Second Step".to_string()),
                parent_step_id: None,
                parent_step_name: None,
                sensitive: false,
            },
        ];

        let report_diffs = convert_diffs(&diffs, "/tmp/repo");

        assert_eq!(report_diffs.consolidated.len(), 1);
        assert_eq!(report_diffs.consolidated[0].path, "src/app.ts");
        assert_eq!(report_diffs.consolidated[0].additions, 3);
        assert_eq!(report_diffs.consolidated[0].deletions, 1);
        assert!(report_diffs.consolidated[0]
            .diff_text
            .as_deref()
            .is_some_and(|text| text.contains("Step: First Step")));
        assert_eq!(report_diffs.by_step.len(), 2);
        assert_eq!(report_diffs.by_step[0].step_name, "First Step");
        assert_eq!(report_diffs.by_step[1].step_name, "Second Step");
    }

    #[test]
    fn convert_diffs_does_not_collapse_distinct_steps_with_empty_step_ids() {
        let diffs = vec![
            FileDiff {
                path: "/tmp/repo/src/app.ts".to_string(),
                diff_text: "@@ first".to_string(),
                additions: 1,
                deletions: 0,
                step_id: Some(String::new()),
                step_name: Some("First Step".to_string()),
                parent_step_id: None,
                parent_step_name: None,
                sensitive: false,
            },
            FileDiff {
                path: "/tmp/repo/src/app.ts".to_string(),
                diff_text: "@@ second".to_string(),
                additions: 2,
                deletions: 1,
                step_id: Some("".to_string()),
                step_name: Some("Second Step".to_string()),
                parent_step_id: None,
                parent_step_name: None,
                sensitive: false,
            },
        ];

        let report_diffs = convert_diffs(&diffs, "/tmp/repo");

        assert_eq!(report_diffs.by_step.len(), 2);
        assert_eq!(report_diffs.by_step[0].step_name, "First Step");
        assert_eq!(report_diffs.by_step[1].step_name, "Second Step");
        assert_eq!(report_diffs.by_step[0].step_id, None);
        assert_eq!(report_diffs.by_step[1].step_id, None);
    }

    #[test]
    fn convert_diffs_groups_nested_codemod_changes_by_parent_step() {
        let diffs = vec![
            FileDiff {
                path: "/tmp/repo/src/app.ts".to_string(),
                diff_text: "@@ first".to_string(),
                additions: 1,
                deletions: 0,
                step_id: Some("nested-1".to_string()),
                step_name: Some("Nested Step One".to_string()),
                parent_step_id: Some("codemod-1".to_string()),
                parent_step_name: Some("Outer Codemod".to_string()),
                sensitive: false,
            },
            FileDiff {
                path: "/tmp/repo/src/other.ts".to_string(),
                diff_text: "@@ second".to_string(),
                additions: 2,
                deletions: 1,
                step_id: Some("nested-2".to_string()),
                step_name: Some("Nested Step Two".to_string()),
                parent_step_id: Some("codemod-1".to_string()),
                parent_step_name: Some("Outer Codemod".to_string()),
                sensitive: false,
            },
        ];

        let report_diffs = convert_diffs(&diffs, "/tmp/repo");

        assert_eq!(report_diffs.by_step.len(), 1);
        assert_eq!(
            report_diffs.by_step[0].step_id.as_deref(),
            Some("codemod-1")
        );
        assert_eq!(report_diffs.by_step[0].step_name, "Outer Codemod");
        assert_eq!(report_diffs.by_step[0].diffs.len(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn normalize_report_diff_path_sees_through_symlinked_targets() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real");
        std::fs::create_dir_all(real.join("src")).unwrap();
        std::fs::write(real.join("src/app.ts"), "").unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let canonical = real.canonicalize().unwrap().join("src/app.ts");
        assert_eq!(normalize_report_diff_path(&canonical, &link), "src/app.ts");
        assert_eq!(
            normalize_report_diff_path(&link.join("src/app.ts"), &real),
            "src/app.ts"
        );
    }

    #[test]
    fn shared_paths_outside_the_target_drop_the_local_folder() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("repo/app");
        std::fs::create_dir_all(&target).unwrap();
        let lib = dir.path().join("repo/lib/a.ts");
        assert_eq!(
            super::shared_diff_path(&lib.display().to_string(), &target.display().to_string())
                .as_deref(),
            Some("../lib/a.ts")
        );
        // Sharing only the root: the file name.
        assert_eq!(
            super::shared_diff_path("/outside/project/generated.txt", "/tmp/repo").as_deref(),
            Some("generated.txt")
        );
        assert_eq!(super::shared_diff_path("src/a.ts", "/tmp/repo"), None);
    }

    #[test]
    fn normalize_report_diff_path_preserves_unrelated_paths() {
        let path = Path::new("/outside/project/generated.txt");
        let target = Path::new("/tmp/repo");

        assert_eq!(
            normalize_report_diff_path(path, target),
            "/outside/project/generated.txt"
        );
    }

    #[test]
    fn build_preserves_workflow_files_modified_count() {
        let report = ExecutionReport::build(
            "demo".to_string(),
            None,
            12.0,
            true,
            "/tmp/repo".to_string(),
            "1.0.0".to_string(),
            4,
            2,
            1,
            ReportDiffs {
                consolidated: vec![ReportFileDiff {
                    path: "src/app.ts".to_string(),
                    diff_text: Some("@@".to_string()),
                    additions: 3,
                    deletions: 1,
                    step_id: None,
                    step_name: None,
                    sensitive: false,
                }],
                by_step: vec![ReportDiffGroup {
                    step_id: None,
                    step_name: "Step".to_string(),
                    additions: 3,
                    deletions: 1,
                    diffs: vec![],
                }],
            },
        );

        assert_eq!(report.stats.files_modified, 4);
        assert_eq!(report.stats.total_additions, 3);
        assert_eq!(report.stats.total_deletions, 1);
    }

    fn file(path: &str, diff_text: &str) -> ReportFileDiff {
        ReportFileDiff {
            path: path.to_string(),
            diff_text: Some(diff_text.to_string()),
            additions: 1,
            deletions: 1,
            step_id: Some("s".to_string()),
            step_name: Some("Step".to_string()),
            sensitive: false,
        }
    }

    fn report_with(diffs: Vec<ReportFileDiff>) -> ExecutionReport {
        ExecutionReport::build(
            "demo".to_string(),
            None,
            1.0,
            false,
            "/Users/me/repo".to_string(),
            "1.0.0".to_string(),
            diffs.len(),
            0,
            0,
            ReportDiffs {
                consolidated: diffs.clone(),
                by_step: vec![ReportDiffGroup {
                    step_id: Some("s".to_string()),
                    step_name: "Step".to_string(),
                    additions: 1,
                    deletions: 1,
                    diffs,
                }],
            },
        )
    }

    fn share(report: &ExecutionReport, level: ShareLevel, include_code: bool) -> ExecutionReport {
        report.strip_for_sharing(
            &ShareOptions {
                level,
                include_code,
            },
            &|text: &str| text.replace("tok_live_123", "[redacted:env.API_TOKEN]"),
        )
    }

    #[test]
    fn sharing_with_code_keeps_diffs_and_step_groups() {
        let report = report_with(vec![file("src/app.ts", "@@ -1 +1 @@\n-a\n+b\n")]);
        let shared = share(&report, ShareLevel::WithFiles, true);

        assert_eq!(shared.code_included, Some(true));
        assert_eq!(shared.target_path, "");
        assert_eq!(
            shared.diffs[0].diff_text.as_deref(),
            Some("@@ -1 +1 @@\n-a\n+b\n")
        );
        assert_eq!(shared.diff_groups.len(), 1);
        assert_eq!(
            shared.diff_groups[0].diffs[0].diff_text.as_deref(),
            Some("@@ -1 +1 @@\n-a\n+b\n")
        );
    }

    #[test]
    fn sharing_without_code_keeps_only_paths_and_counts() {
        let report = report_with(vec![file("src/app.ts", "@@ -1 +1 @@\n-a\n+b\n")]);
        let shared = share(&report, ShareLevel::WithFiles, false);

        assert_eq!(shared.code_included, Some(false));
        assert_eq!(shared.diffs[0].path, "src/app.ts");
        assert_eq!(shared.diffs[0].diff_text, None);
        assert_eq!(shared.diffs[0].step_name, None);
        assert!(shared.diff_groups.is_empty());

        let metrics_only = share(&report, ShareLevel::MetricsOnly, true);
        assert!(metrics_only.diffs.is_empty());
        assert_eq!(metrics_only.code_included, Some(false));
    }

    #[test]
    fn sharing_with_code_redacts_known_secrets_and_withholds_secret_files() {
        let report = report_with(vec![
            file("src/client.ts", "+const key = \"tok_live_123\";\n"),
            file("config/.env.production", "+API_TOKEN=tok_live_123\n"),
            file("deploy/server.key", "+-----BEGIN PRIVATE KEY-----\n"),
        ]);
        let shared = share(&report, ShareLevel::WithFiles, true);
        let texts: Vec<&str> = shared
            .diffs
            .iter()
            .chain(shared.diff_groups.iter().flat_map(|group| &group.diffs))
            .map(|diff| diff.diff_text.as_deref().unwrap())
            .collect();

        assert!(texts.iter().all(|text| !text.contains("tok_live_123")));
        assert!(texts[0].contains("[redacted:env.API_TOKEN]"));
        assert!(texts[1].starts_with("\\ Diff not shared: env, key"));
        assert!(texts[2].starts_with("\\ Diff not shared: env, key"));
        assert!(!texts[2].contains("PRIVATE KEY"));
        assert_eq!(shared.diffs[1].path, "config/.env.production");
    }

    /// Fake keys in well-known formats, built at run time so the source
    /// holds none.
    fn fake(prefix: &str, body: &str) -> String {
        format!("{prefix}{body}")
    }

    #[test]
    fn well_known_secret_formats_are_redacted_and_noted() {
        let stripe = fake("sk_live_", "51HxAbCdEfGhIjKlMnOpQrStUv");
        let restricted = fake("rk_live_", "51HxAbCdEfGhIjKlMnOp");
        let aws_id = fake("AKIA", "IOSFODNN7EXAMPLE");
        let aws_secret = fake("wJalrXUtnFEMI/K7MDENG/", "bPxRfiCYEXAMPLEKEY");
        let github = fake("ghp_", &"a1B2c3D4e5".repeat(4));
        let oauth = fake("gho_", &"Z9y8X7w6V5".repeat(4));
        let pat = fake(
            "github_pat_",
            "11ABCDEFG0123456789_abcdefghijklmnopqrstuvwxyz",
        );
        let slack = fake("xoxb-", "123456789012-1234567890123-AbCdEfGhIjKl");
        let diff = format!(
            "--- a/src/keys.ts\n+++ b/src/keys.ts\n@@ -1,12 +1,12 @@\n \
             export const STRIPE = \"{stripe}\";\n \
             export const RESTRICTED = \"{restricted}\";\n \
             export const AWS_ACCESS_KEY_ID = \"{aws_id}\";\n \
             aws_secret_access_key = \"{aws_secret}\"\n\
             -var old = 1;\n\
             +let old = 1;\n \
             const gh = [\"{github}\", \"{oauth}\", \"{pat}\"];\n \
             const slack = \"{slack}\";\n \
             const pem = `\n \
             -----BEGIN RSA PRIVATE KEY-----\n \
             MIIEowIBAAKCAQEA7exampleexampleexample\n \
             -----END RSA PRIVATE KEY-----`;\n"
        );

        let report = report_with(vec![file("src/keys.ts", &diff)]);
        let shared = share(&report, ShareLevel::WithFiles, true);
        let text = shared.diffs[0].diff_text.as_deref().unwrap();

        for secret in [
            &stripe,
            &restricted,
            &aws_id,
            &aws_secret,
            &github,
            &oauth,
            &pat,
            &slack,
        ] {
            assert!(!text.contains(secret.as_str()), "{secret} in:\n{text}");
        }
        assert!(!text.contains("MIIEowIBAAKCAQEA"), "{text}");
        for marker in [
            "\"[redacted:stripe-key]\"",
            "AWS_ACCESS_KEY_ID = \"[redacted:aws-access-key-id]\"",
            "aws_secret_access_key = \"[redacted:aws-secret-access-key]\"",
            "[\"[redacted:github-token]\", \"[redacted:github-token]\", \"[redacted:github-token]\"]",
            "\"[redacted:slack-token]\"",
            " [redacted:private-key]\n [redacted:private-key]\n [redacted:private-key]\n",
        ] {
            assert!(text.contains(marker), "{marker} missing in:\n{text}");
        }
        assert!(text.contains("-var old = 1;\n+let old = 1;"), "{text}");
        assert!(
            text.ends_with("\\ 9 secrets redacted for sharing"),
            "{text}"
        );
        // The step group's copy is the same.
        assert_eq!(
            shared.diff_groups[0].diffs[0].diff_text.as_deref(),
            Some(text)
        );
    }

    #[test]
    fn scrubbing_leaves_ordinary_code_alone() {
        let diff = "@@ -1 +1 @@\n-const skip = \"sk_test_value\";\n+const token = props.ghp;\n";
        assert_eq!(scrub_secrets(diff), (diff.to_string(), 0));
    }

    #[test]
    fn shared_diff_text_has_no_local_paths() {
        let diffs = vec![FileDiff {
            path: "/home/alice/work/repo/src/config.ts".to_string(),
            diff_text: "--- [before] /home/alice/work/repo/src/config.ts\n+++ [after]  /home/alice/work/repo/src/config.ts\n@@ -1 +1 @@\n-a /home/alice/work/repo/src/config.ts\n+b\n".to_string(),
            additions: 1,
            deletions: 1,
            step_id: None,
            step_name: None,
            parent_step_id: None,
            parent_step_name: None,
            sensitive: false,
        }];
        let report_diffs = convert_diffs(&diffs, "/home/alice/work/repo");
        let text = report_diffs.consolidated[0].diff_text.as_deref().unwrap();
        assert_eq!(
            text,
            "--- [before] src/config.ts\n+++ [after]  src/config.ts\n@@ -1 +1 @@\n-a /home/alice/work/repo/src/config.ts\n+b\n",
            "only the header lines are rewritten"
        );
    }

    #[test]
    fn a_shared_report_names_a_local_codemod_by_its_last_part() {
        for (name, shared) in [
            ("@codemod/pqc-audit", "@codemod/pqc-audit"),
            ("react-19", "react-19"),
            ("/home/alice/work/codemod.js", "codemod.js"),
            ("./my-codemod", "my-codemod"),
            ("../pkgs/x/", "x"),
            ("scripts/transform.ts", "transform.ts"),
            ("C:\\Users\\alice\\t.ts", "t.ts"),
        ] {
            assert_eq!(shared_codemod_name(name), shared, "{name}");
        }
        let mut report = report_with(vec![file("src/app.ts", "+a\n")]);
        report.codemod_name = "/home/alice/work/codemod.js".to_string();
        assert_eq!(
            share(&report, ShareLevel::WithFiles, false).codemod_name,
            "codemod.js"
        );
    }

    /// Every diff string uploaded counts toward the total, both lists'.
    fn uploaded_diff_text(report: &ExecutionReport) -> usize {
        report
            .diffs
            .iter()
            .chain(report.diff_groups.iter().flat_map(|group| &group.diffs))
            .map(|diff| diff.diff_text.as_deref().map_or(0, str::len))
            .sum()
    }

    #[test]
    fn step_group_copies_count_toward_the_total() {
        let line = format!("+{}\n", "x".repeat(1022));
        let big = line.repeat(SHARE_FILE_DIFF_LIMIT / 1024 - 1);
        // Over half the total in unique diffs: with their step-group copies
        // over the total.
        let files: Vec<_> = (0..SHARE_TOTAL_DIFF_LIMIT / SHARE_FILE_DIFF_LIMIT * 3 / 4)
            .map(|i| file(&format!("src/{i}.ts"), &format!("@@ {i} @@\n{big}")))
            .collect();
        let shared = share(&report_with(files), ShareLevel::WithFiles, true);
        assert!(uploaded_diff_text(&shared) <= SHARE_TOTAL_DIFF_LIMIT);
        // The file list comes first and is shared whole.
        for diff in &shared.diffs {
            let text = diff.diff_text.as_deref().unwrap();
            assert!(!text.starts_with("\\ Diff not shared"), "{}", diff.path);
        }
        let groups = &shared.diff_groups[0].diffs;
        assert!(groups.iter().any(|diff| diff
            .diff_text
            .as_deref()
            .is_some_and(|t| t.starts_with("\\ Diff not shared"))));
    }

    #[test]
    fn sensitive_share_paths() {
        for path in [
            ".env",
            "apps/web/.env.local",
            "prod.env",
            "C:\\repo\\.npmrc",
            "home/.ssh/id_ed25519",
            "certs/tls.pem",
            "infra/prod.tfvars",
            ".envrc",
            "worker/.dev.vars",
            "config/secrets.toml",
            "infra/terraform.tfstate.backup",
            "AuthKey_ABC123.p8",
            "server.ppk",
            ".yarnrc.yml",
            ".vault-token",
            ".s3cfg",
            "firebase-adminsdk-abc12.json",
            "home/.docker/config.json",
        ] {
            assert!(is_sensitive_share_path(path), "{path}");
        }
        for path in [
            "src/env.ts",
            "src/environment.rs",
            "docs/keys.md",
            "src/key.ts",
        ] {
            assert!(!is_sensitive_share_path(path), "{path}");
        }
    }

    #[test]
    fn sharing_with_code_caps_each_diff_and_the_total() {
        let line = format!("+{}\n", "x".repeat(1022));
        let big = line.repeat(SHARE_FILE_DIFF_LIMIT / 1024 + 10);
        let files: Vec<_> = (0..SHARE_TOTAL_DIFF_LIMIT / SHARE_FILE_DIFF_LIMIT + 2)
            .map(|i| file(&format!("src/{i}.ts"), &format!("@@ {i} @@\n{big}")))
            .collect();
        let shared = share(&report_with(files), ShareLevel::WithFiles, true);

        let first = shared.diffs[0].diff_text.as_deref().unwrap();
        // The note included.
        assert!(first.len() <= SHARE_FILE_DIFF_LIMIT);
        let (kept, note) = first.rsplit_once('\n').unwrap();
        assert!(kept.lines().skip(1).all(|l| l.len() == 1023));
        assert_eq!(note, "\\ Diff truncated for sharing: 255 of 267 KiB shown");

        let last = shared.diffs.last().unwrap().diff_text.as_deref().unwrap();
        assert_eq!(
            last,
            "\\ Diff not shared: the report reached its 4 MiB code limit"
        );
        // Step groups repeat these diffs; the copies count too.
        assert!(uploaded_diff_text(&shared) <= SHARE_TOTAL_DIFF_LIMIT);
    }

    fn pem(label: &str, lines: usize) -> String {
        let mut pem = format!("-----BEGIN {label}-----\n");
        for i in 0..lines {
            pem.push_str(&format!(
                "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC{i:04}KeyBodyLine\n"
            ));
        }
        pem.push_str(&format!("-----END {label}-----\n"));
        pem
    }

    fn shared_text_of(original: &str, modified: &str, path: &str) -> String {
        let diff = crate::diff::generate_unified_diff(
            Path::new(path),
            original,
            modified,
            &crate::diff::DiffConfig {
                color: false,
                ..Default::default()
            },
            crate::diff::DiffMetadata::default(),
        );
        let report = report_with(convert_diffs(&[diff], "/Users/me/repo").consolidated);
        let shared = share(&report, ShareLevel::WithFiles, true);
        shared.diffs[0].diff_text.clone().unwrap()
    }

    #[test]
    fn a_hunk_inside_a_private_key_is_not_shared() {
        // A key embedded in source; the change is far from both delimiters,
        // so the hunk shows key lines without BEGIN or END.
        let key = pem("RSA PRIVATE KEY", 30);
        let original = format!("const KEY = `\n{key}`;\n");
        let modified = original.replace(
            "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC0015KeyBodyLine",
            "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC0015KeyBodyLinX",
        );
        let text = shared_text_of(&original, &modified, "src/keys.ts");
        assert!(!text.contains("KeyBodyLine"), "{text}");
        assert!(text.starts_with("\\ Diff not shared"), "{text}");
    }

    #[test]
    fn a_rotated_private_key_is_not_shared() {
        // The old key's END comes before the new key's last line: a
        // line-by-line scrubber leaves key mode there.
        let original =
            "a\n-----BEGIN RSA PRIVATE KEY-----\nSharedBodyLine\n-----END RSA PRIVATE KEY-----\nb\n";
        let modified = "a\n-----BEGIN PRIVATE KEY-----\nSharedBodyLine\nNewKeyBodyLine\n-----END PRIVATE KEY-----\nb\n";
        let text = shared_text_of(original, modified, "config/app.txt");
        assert!(!text.contains("BodyLine"), "{text}");
    }

    #[test]
    fn a_rename_to_or_from_a_sensitive_file_is_not_shared() {
        let mut diff = file("config.txt", "-PASSWORD=hunter2\n+PASSWORD=hunter3\n");
        diff.sensitive = true;
        let shared = share(&report_with(vec![diff]), ShareLevel::WithFiles, true);
        for diff in shared
            .diffs
            .iter()
            .chain(shared.diff_groups.iter().flat_map(|group| &group.diffs))
        {
            let text = diff.diff_text.as_deref().unwrap();
            assert!(!text.contains("hunter"), "{text}");
        }
        // Another step's diff of that file is withheld too.
        let marked = {
            let mut diff = file("config.txt", "+x\n");
            diff.sensitive = true;
            diff
        };
        let other_step = file("config.txt", "-PASSWORD=hunter2\n+PASSWORD=hunter4\n");
        let mut report = report_with(vec![marked.clone()]);
        report.diff_groups[0].diffs = vec![other_step, marked];
        let shared = share(&report, ShareLevel::WithFiles, true);
        assert!(!serde_json::to_string(&shared).unwrap().contains("hunter"));
        // The bit survives the local report's JSON (shared later from it).
        let mut diff = file("config.txt", "+x\n");
        diff.sensitive = true;
        let json = serde_json::to_string(&report_with(vec![diff])).unwrap();
        let reloaded: ExecutionReport = serde_json::from_str(&json).unwrap();
        assert!(reloaded.diffs[0].sensitive);
    }

    #[test]
    fn a_registry_link_with_credentials_is_not_shared() {
        let report = report_with(vec![file("a.ts", "+x\n")]).with_registry_link_url(Some(
            "https://bob:s3cret@reg.example.com/registry?token=t0k#f".to_string(),
        ));
        for (level, include_code) in [
            (ShareLevel::MetricsOnly, false),
            (ShareLevel::WithFiles, false),
            (ShareLevel::WithFiles, true),
        ] {
            let shared = share(&report, level, include_code);
            assert_eq!(
                shared.registry_link_url.as_deref(),
                Some("https://reg.example.com/registry")
            );
            let json = serde_json::to_string(&shared).unwrap();
            assert!(!json.contains("s3cret") && !json.contains("t0k"), "{json}");
        }
    }

    #[test]
    fn metric_names_and_labels_are_redacted_at_every_level() {
        let mut report = report_with(vec![file("a.ts", "+x\n")]);
        report.metrics.insert(
            "calls tok_live_123".to_string(),
            vec![ReportMetricEntry {
                cardinality: HashMap::from([
                    ("key tok_live_123".to_string(), "tok_live_123".to_string()),
                    ("plain".to_string(), "ok".to_string()),
                ]),
                count: 2,
            }],
        );
        report.metrics.insert(
            "calls [redacted:env.API_TOKEN]".to_string(),
            vec![ReportMetricEntry {
                cardinality: HashMap::new(),
                count: 1,
            }],
        );
        for (level, include_code) in [
            (ShareLevel::MetricsOnly, false),
            (ShareLevel::WithFiles, false),
            (ShareLevel::WithFiles, true),
        ] {
            let shared = share(&report, level, include_code);
            let json = serde_json::to_string(&shared.metrics).unwrap();
            assert!(!json.contains("tok_live_123"), "{json}");
            // The two names became one: both entries are kept.
            let entries = &shared.metrics["calls [redacted:env.API_TOKEN]"];
            assert_eq!(entries.iter().map(|entry| entry.count).sum::<u64>(), 3);
            assert!(entries
                .iter()
                .any(|entry| entry.cardinality.get("plain").map(String::as_str) == Some("ok")));
        }
    }

    #[test]
    fn every_string_a_run_can_put_a_secret_in_is_redacted() {
        let mut diff = file("src/tok_live_123.ts", "+x\n");
        diff.step_id = Some("id tok_live_123".to_string());
        diff.step_name = Some("Deploy tok_live_123".to_string());
        let mut report = report_with(vec![diff]);
        report.diff_groups[0].step_id = Some("id tok_live_123".to_string());
        // A known token format is replaced without the run knowing it.
        let github = format!("ghp_{}", "a1B2c3D4e5".repeat(4));
        report.diff_groups[0].step_name = format!("Deploy tok_live_123 {github}");
        report.codemod_name = "codemod-tok_live_123".to_string();
        report.codemod_version = Some("1.0.0-tok_live_123".to_string());
        report.registry_link_url = Some("https://reg.example.com/tok_live_123".to_string());
        for (level, include_code) in [
            (ShareLevel::MetricsOnly, false),
            (ShareLevel::WithFiles, false),
            (ShareLevel::WithFiles, true),
        ] {
            let json = serde_json::to_string(&share(&report, level, include_code)).unwrap();
            assert!(!json.contains("tok_live_123"), "{json}");
            assert!(!json.contains(&github), "{json}");
        }
        let shared = share(&report, ShareLevel::WithFiles, true);
        assert_eq!(
            shared.diff_groups[0].step_name,
            "Deploy [redacted:env.API_TOKEN] [redacted:github-token]"
        );
        assert_eq!(shared.diffs[0].path, "src/[redacted:env.API_TOKEN].ts");
        // A group and its diffs keep the same id.
        let group = &shared.diff_groups[0];
        assert_eq!(
            group.step_id.as_deref(),
            Some("id [redacted:env.API_TOKEN]")
        );
        assert_eq!(group.diffs[0].step_id, group.step_id);
    }

    #[test]
    fn a_redacted_path_is_withheld_for_the_name_it_had() {
        // The whole name is the secret: its marker doesn't look sensitive.
        let report = report_with(vec![file("deploy/server.key", "+hunter2\n")]);
        let shared = report.strip_for_sharing(
            &ShareOptions {
                level: ShareLevel::WithFiles,
                include_code: true,
            },
            &|text: &str| text.replace("server.key", "[redacted:env.API_TOKEN]"),
        );
        assert_eq!(shared.diffs[0].path, "deploy/[redacted:env.API_TOKEN]");
        assert!(!serde_json::to_string(&shared).unwrap().contains("hunter2"));
    }

    #[test]
    fn notes_count_toward_the_total_limit() {
        // Diffs (and their step-group copies) that fill the limit exactly;
        // each one's redaction note would take it past.
        let token = format!("ghp_{}", "a1B2c3D4e5".repeat(4));
        let size = SHARE_TOTAL_DIFF_LIMIT / 32;
        let files: Vec<_> = (0..16)
            .map(|i| {
                let head = format!("@@ {i:02} @@\n+const k = \"{token}\";\n+");
                let text = format!("{head}{}\n", "x".repeat(size - head.len() - 1));
                assert_eq!(text.len(), size);
                file(&format!("src/{i:02}.ts"), &text)
            })
            .collect();
        let shared = share(&report_with(files), ShareLevel::WithFiles, true);
        let total = uploaded_diff_text(&shared);
        assert!(total <= SHARE_TOTAL_DIFF_LIMIT, "{total}");
        let last = shared.diff_groups[0].diffs[15].diff_text.as_deref();
        assert!(
            last.is_none_or(|text| text.starts_with("\\ Diff not shared: the report reached")),
            "{last:?}"
        );
    }

    #[test]
    fn private_key_detection() {
        use crate::diff::contains_private_key;
        assert!(contains_private_key(
            "-----BEGIN OPENSSH PRIVATE KEY-----\nabc"
        ));
        assert!(contains_private_key(
            "k = \"-----BEGIN PRIVATE KEY-----\\nMII\""
        ));
        assert!(!contains_private_key("-----BEGIN CERTIFICATE-----\nabc\n"));
        assert!(!contains_private_key(
            "-----BEGIN PUBLIC KEY-----\nPRIVATE KEY later\n"
        ));
    }
}
