//! `forEachFile(selector, astGrep(rules))`: apply ast-grep rules to the
//! selected files, in Rust, with no JavaScript per file. The workflow gives
//! the rules as JSON, written in the workflow or imported from a YAML file,
//! which the module loader reads as JSON.
//!
//! Besides the totals (`matches`, `changes`, `failures`), the result says per
//! rule what matched and what was fixed across the files (`matchesByRule`,
//! only the rules with either). `astGrep(rules, { byFile: true })` also says
//! it per file (`matchesByFile`), and `astGrep(rules, { findings: true })`
//! adds the matches themselves, capped at [`FINDINGS_LIMIT`]; a reducer
//! (`forEachFile(selector, astGrep(rules), reducer, initial)`) folds the
//! per-file counts in path order, in an isolate, as callback reducers do.
//! Per-file counts are only kept when one of those asks for them: a step
//! over many files records a result the size of its rules, not its files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use butterflow_core::execution::{language_globs, CodemodExecutionConfig};
use codemod_sandbox::sandbox::engine::language_data::get_extensions_for_language;
use codemod_sandbox::{
    scan_rules_as, with_combined_scan_of, LanguageScan, MatchOutcome, RuleMatch,
};
use serde::Deserialize;
use serde_json::{json, Map, Value};

use super::changes::{self, relative, PlannedChange};
use super::isolate::StepIsolates;
use super::reduce::{self, Fold, Reduce, Reduction};
use super::{Globs, TaskContext, TaskError, TaskOutcome, TaskResult};

/// The most findings records a step lists with `findings: true`: the first
/// ones in path order. The rest are counted in `omitted`.
pub(crate) const FINDINGS_LIMIT: usize = 1000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    /// The rules, each an object of the shape of an ast-grep YAML rule.
    rules: Vec<Value>,
    include: Option<Globs>,
    exclude: Option<Globs>,
    /// Only files whose text contains this string.
    containing: Option<String>,
    /// Passes over each file at most: the rules run again on the text the
    /// last pass fixed, until it no longer changes. One without.
    repeat: Option<usize>,
    /// `astGrep(rules, { findings: true })`: list the matches, capped.
    #[serde(default)]
    findings: bool,
    /// `astGrep(rules, { byFile: true })`: list each file's counts
    /// (`matchesByFile`). Without it, the result has the totals by rule.
    #[serde(default)]
    by_file: bool,
    /// `forEachFile(selector, astGrep(rules), reducer, initial)`: fold each
    /// file's `matchesByFile` entry. Hosts that run reducers in place (the
    /// Node.js host) fold themselves and leave this out.
    #[serde(default)]
    reduce: Option<Reduce>,
    /// Set by hosts that fold the reducer in place (the Node.js host):
    /// stage the edits for the step's position instead of committing them,
    /// and leave `changes` out. The host commits them (`commit_staged`)
    /// once its reducer is done, or drops them when it fails, so a failing
    /// reducer writes nothing, as with the CLI.
    #[serde(default)]
    stage: bool,
}

pub(crate) fn run(task: &TaskContext<'_>, request: Request) -> TaskResult {
    let run = task.run;
    if request.rules.is_empty() {
        return Err(TaskError::Failed("astGrep needs at least one rule".into()));
    }
    // The result counts by rule id, and findings name it: two rules with
    // one id would be counted as one.
    if let Some(id) = duplicate_id(&request.rules) {
        return Err(TaskError::Failed(format!(
            "astGrep: more than one rule has the id '{id}'; give each rule an id of its own, as the step's counts and findings are by rule id"
        )));
    }
    // JSON is YAML: one document per rule, as in a multi-rule file.
    let rules = request
        .rules
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n---\n");
    let options = ScanOptions {
        passes: request.repeat.unwrap_or(1).max(1),
        findings: request.findings,
        // A reducer folds each file's counts.
        by_file: request.by_file || request.reduce.is_some(),
    };

    let scanned = with_combined_scan_of(&rules, |scan| {
        let languages = scan
            .rule_refs
            .iter()
            .map(|rule| rule.language.to_string())
            .collect::<Vec<_>>();
        // Each language's rules run on the files with its extensions, parsed
        // as that language: a `typescript` rule selects `.js` files and runs
        // on them as TypeScript, as `forEachFile({ language: "typescript" })`
        // callbacks parse them. Files the include globs pick that no rule is
        // for (another language, or none) are skipped, as the default
        // selection (the rules' languages) would not have them.
        let scans = scan
            .by_language()
            .into_iter()
            .map(|scan| {
                let extensions = get_extensions_for_language(scan.language)
                    .into_iter()
                    .map(str::to_ascii_lowercase)
                    .collect();
                (scan, extensions)
            })
            .collect::<Vec<_>>();
        // As rules spell them: `javascript`, `typescript`, `tsx`.
        let names = scans
            .iter()
            .map(|(scan, _)| scan.language.to_string().to_ascii_lowercase())
            .collect::<Vec<_>>();
        let filter = Filter {
            scans: &scans,
            containing: request.containing.as_deref(),
        };
        let config = CodemodExecutionConfig {
            pre_run_callback: None,
            progress_callback: std::sync::Arc::new(None),
            target_path: Some(run.target.clone()),
            base_path: None,
            include_globs: request.include.clone().map(Globs::into_vec),
            explicit_files: None,
            exclude_globs: request.exclude.clone().map(Globs::into_vec),
            dry_run: true,
            languages: Some(languages),
            threads: None,
            capabilities: None,
        };
        // One walk (`execute` walks twice: once to count, once to visit),
        // then the files go to the threads in walk order.
        let mut files = config.try_collect_files()?;
        // In a dry run, the files earlier steps would have removed are gone,
        // and the ones they would have renamed into place are there.
        if let Some(overlay) = &run.overlay {
            files.retain(|file| match file.strip_prefix(&run.target) {
                Ok(path) => !overlay.is_gone(&path.to_string_lossy().replace('\\', "/")),
                Err(_) => true,
            });
            let include = match &request.include {
                Some(globs) => globs.clone().into_vec(),
                None => {
                    let mut globs = Vec::new();
                    for language in config.languages.iter().flatten() {
                        globs.extend(language_globs(language)?);
                    }
                    globs
                }
            };
            let exclude = request
                .exclude
                .clone()
                .map(Globs::into_vec)
                .unwrap_or_default();
            for path in overlay.created(&include, &exclude)? {
                files.push(changes::under(&run.target, &path));
            }
        }
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(12)
            .clamp(1, files.len().max(1));
        let next = AtomicUsize::new(0);
        let processed = AtomicUsize::new(0);
        let total = files.len();
        let every = (total / 100).max(1);
        let workers: Vec<Scanned> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    let (files, next, processed, filter, names, options) =
                        (&files, &next, &processed, &filter, &names, &options);
                    scope.spawn(move || {
                        let mut out = Scanned::default();
                        loop {
                            let index = next.fetch_add(1, Ordering::Relaxed);
                            let Some(path) = files.get(index) else { break };
                            if !task.canceled() {
                                scan_one(task, options, filter, names, path, &mut out);
                            }
                            let done = processed.fetch_add(1, Ordering::Relaxed) + 1;
                            if done == total || done.is_multiple_of(every) {
                                task.progress(done, total);
                            }
                        }
                        out
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| {
                    handle
                        .join()
                        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
                })
                .collect()
        });
        Ok(workers)
    })
    .map_err(|e| TaskError::Failed(format!("ast-grep failed: {e}")))?;

    let mut planned = Vec::new();
    let mut failures = Vec::new();
    let mut matches = 0;
    let mut unmodified = 0;
    let mut by_file = Vec::new();
    let mut by_rule = Counts::new();
    let mut findings = Findings::default();
    for worker in scanned {
        planned.extend(worker.planned);
        failures.extend(worker.failures);
        matches += worker.matches;
        unmodified += worker.unmodified;
        by_file.extend(worker.by_file);
        add_counts(&mut by_rule, worker.by_rule);
        findings.merge(worker.findings);
    }
    planned.sort_by(|a, b| a.path.cmp(&b.path));
    failures.sort();
    // In the order a reducer folds `forEachFile` outputs in.
    by_file.sort_by(|a, b| super::for_each_file::path_order(&a.0, &b.0));
    let total = planned.len() + unmodified + failures.len();
    let summary = &run.services.summary;
    summary.add_unmodified(unmodified);
    summary.add_errors(failures.len());
    task.log_failures(&failures);
    if !failures.is_empty() && failures.len() == total {
        return Err(TaskError::Failed(format!(
            "ast-grep failed on every file; first error: {}: {}",
            failures[0].0, failures[0].1
        )));
    }
    let matches_by_file = by_file
        .into_iter()
        .map(|(path, counts)| file_entry(path, counts))
        .collect::<Vec<_>>();
    if task.canceled() {
        return Err(TaskError::Canceled);
    }
    // A reducer that failed fails the step before anything is written, as
    // for callbacks.
    let reduced = match &request.reduce {
        Some(reduce) => {
            let (value, created, committed) = fold_counts(task, reduce, &matches_by_file)?;
            planned.extend(changes::plan(task, &created)?);
            planned.extend(super::merge::alone(
                "the reducer",
                committed,
                &super::merge::step_start(task),
            )?);
            Some(value)
        }
        None => None,
    };
    let failed = failures.len();
    let applied = if request.stage {
        run.staged.put(task.position, planned);
        Value::Null
    } else {
        changes::commit(task, &planned, run.dry_run)?
    };
    let mut result = json!({
        "changes": applied,
        "matches": matches,
        "failures": failures
            .iter()
            .map(|(path, error)| json!({ "path": path, "error": error }))
            .collect::<Vec<_>>(),
        "matchesByRule": rules_json(by_rule),
    });
    if request.by_file {
        result["matchesByFile"] = Value::Array(matches_by_file);
    }
    if request.findings {
        result["findings"] = findings.into_json();
    }
    if let Some(reduced) = reduced {
        result["reduced"] = reduced;
    }
    Ok(TaskOutcome::new(result).with_failures(failed, total))
}

/// Fold the `matchesByFile` entries, in their (path) order, with the
/// step's reducer, in an isolate of its own: the callback reducers' fold.
fn fold_counts(
    task: &TaskContext<'_>,
    reduce: &Reduce,
    entries: &[Value],
) -> Result<Reduction, String> {
    let isolates = StepIsolates::new(task)?;
    let fold = Fold::new(task, reduce, &isolates)?;
    let (sender, receiver) = std::sync::mpsc::sync_channel::<reduce::Entry>(64);
    let cancel = &*task.cancel;
    let reduced = std::thread::scope(|scope| {
        let folding = scope.spawn(move || fold.run(receiver, cancel));
        for entry in entries {
            let path = entry["path"].as_str().unwrap_or_default().to_string();
            // Fails once the fold has stopped: it has the reason.
            if sender.send((path, entry.to_string())).is_err() {
                break;
            }
        }
        drop(sender);
        folding
            .join()
            .unwrap_or_else(|_| Err("the reducer panicked".to_string()))
    });
    // Out of memory, even if the reducer caught it: its value is incomplete.
    match isolates.resource_failure() {
        Some(reason) => Err(format!("{reason}; nothing was written")),
        None => reduced,
    }
}

/// How a step scans each file.
struct ScanOptions {
    /// Passes over each file at most (`repeat`).
    passes: usize,
    /// Keep findings records (`findings: true`).
    findings: bool,
    /// Keep each file's counts (`byFile: true`, or a reducer to fold them).
    by_file: bool,
}

/// The id two of the rules share, if any.
fn duplicate_id(rules: &[Value]) -> Option<&str> {
    let mut seen = BTreeSet::new();
    rules
        .iter()
        .filter_map(|rule| rule.get("id")?.as_str())
        .find(|id| !seen.insert(*id))
}

/// One rule's counts on one file.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct RuleCounts {
    /// Matches on the first pass: fixed, detected, and skipped ones.
    matched: usize,
    /// Fixes applied (or, in a dry run, planned) across the passes that
    /// changed the file.
    fixed: usize,
}

/// A file's counts by rule id: only rules that matched or fixed something.
type Counts = BTreeMap<String, RuleCounts>;

/// Add `more` to `counts`, rule by rule.
fn add_counts(counts: &mut Counts, more: Counts) {
    for (rule, more) in more {
        let total = counts.entry(rule).or_default();
        total.matched += more.matched;
        total.fixed += more.fixed;
    }
}

/// `{ [ruleId]: { matched, fixed } }`.
fn rules_json(counts: Counts) -> Value {
    let rules = counts
        .into_iter()
        .map(|(rule, counts)| {
            (
                rule,
                json!({ "matched": counts.matched, "fixed": counts.fixed }),
            )
        })
        .collect::<Map<_, _>>();
    Value::Object(rules)
}

/// `{ path, rules: { [ruleId]: { matched, fixed } } }`.
fn file_entry(path: String, counts: Counts) -> Value {
    json!({ "path": path, "rules": rules_json(counts) })
}

/// What became of a match, as findings records say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Outcome {
    Fixed,
    Detected,
    /// The fix was not applied, and why.
    Skipped(&'static str),
}

/// One match of one pass, for `findings: true`. Ordered by path, pass,
/// language (in the order the rules name them), range, then rule.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Finding {
    path: String,
    pass: usize,
    /// Which language's rules, of the step's: they run one after another
    /// within a pass, each on the text the one before left.
    language: usize,
    start: usize,
    end: usize,
    rule: String,
    outcome: Outcome,
    language_name: String,
}

impl Finding {
    fn to_json(&self) -> Value {
        let mut record = json!({
            "path": self.path,
            "ruleId": self.rule,
            "pass": self.pass,
            "language": self.language_name,
            "range": { "start": self.start, "end": self.end },
        });
        let (outcome, reason) = match self.outcome {
            Outcome::Fixed => ("fixed", None),
            Outcome::Detected => ("detected", None),
            Outcome::Skipped(reason) => ("skipped", Some(reason)),
        };
        record["outcome"] = json!(outcome);
        if let Some(reason) = reason {
            record["reason"] = json!(reason);
        }
        record
    }
}

/// The first [`FINDINGS_LIMIT`] findings records, in order, and how many
/// there were: never more than the limit is held.
#[derive(Default)]
struct Findings {
    kept: BTreeSet<Finding>,
    total: usize,
}

impl Findings {
    fn insert(&mut self, finding: Finding) {
        if self.kept.len() >= FINDINGS_LIMIT
            && self.kept.last().is_some_and(|last| finding >= *last)
        {
            return;
        }
        self.kept.insert(finding);
        if self.kept.len() > FINDINGS_LIMIT {
            self.kept.pop_last();
        }
    }

    fn merge(&mut self, other: Findings) {
        self.total += other.total;
        for finding in other.kept {
            self.insert(finding);
        }
    }

    /// `{ records, omitted }`.
    fn into_json(self) -> Value {
        let omitted = self.total - self.kept.len();
        json!({
            "records": self.kept.iter().map(Finding::to_json).collect::<Vec<_>>(),
            "omitted": omitted,
        })
    }
}

/// One file's findings records: they come in order, so only the first
/// [`FINDINGS_LIMIT`] are kept; the rest are counted.
#[derive(Default)]
struct FileFindings {
    kept: Vec<Finding>,
    total: usize,
}

/// What one file came to.
#[derive(Default)]
struct FileScan {
    /// Matches, as the step's `matches` counts them: of one pass, every
    /// match; with `repeat`, the fixes of the passes that changed the text
    /// and the matches of the last.
    matches: usize,
    /// The new text, when the fixes changed the file.
    content: Option<String>,
    counts: Counts,
    findings: FileFindings,
}

impl FileScan {
    /// Count a pass that was applied, or the last one, which changed
    /// nothing (with `repeat`, what is left).
    fn record(
        &mut self,
        options: &ScanOptions,
        names: &[String],
        display: &str,
        number: usize,
        pass: &Pass<'_>,
    ) {
        for step in &pass.steps {
            for found in &step.matches {
                let outcome = match found.outcome {
                    // Fixes that left the text as it was changed nothing.
                    MatchOutcome::Fixed if step.changed => Outcome::Fixed,
                    MatchOutcome::Fixed => Outcome::Skipped("no-change"),
                    MatchOutcome::Detected => Outcome::Detected,
                    MatchOutcome::OverlappingEdit => Outcome::Skipped("overlapping-edit"),
                };
                if number == 1 || outcome == Outcome::Fixed {
                    // The id is copied once per file and rule, not per match.
                    if !self.counts.contains_key(found.rule) {
                        self.counts
                            .insert(found.rule.to_string(), RuleCounts::default());
                    }
                    if let Some(counts) = self.counts.get_mut(found.rule) {
                        if number == 1 {
                            counts.matched += 1;
                        }
                        if outcome == Outcome::Fixed {
                            counts.fixed += 1;
                        }
                    }
                }
                if options.findings {
                    self.findings.total += 1;
                    if self.findings.kept.len() < FINDINGS_LIMIT {
                        self.findings.kept.push(Finding {
                            path: display.to_string(),
                            pass: number,
                            language: step.language,
                            start: found.start,
                            end: found.end,
                            rule: found.rule.to_string(),
                            outcome,
                            language_name: names[step.language].clone(),
                        });
                    }
                }
            }
        }
    }
}

/// One pass of every covering language's rules over a file.
struct Pass<'r> {
    steps: Vec<Step<'r>>,
    /// The new text, when the pass changed it.
    content: Option<String>,
}

/// One language's rules within a pass.
struct Step<'r> {
    /// Its index among the step's languages.
    language: usize,
    matches: Vec<RuleMatch<'r>>,
    /// Its fixes changed the text it was given.
    changed: bool,
}

impl Pass<'_> {
    fn matches(&self) -> usize {
        self.steps.iter().map(|step| step.matches.len()).sum()
    }

    /// Fixes the edit selection applied, whether or not they changed the text.
    fn fixes(&self) -> usize {
        self.steps
            .iter()
            .flat_map(|step| &step.matches)
            .filter(|found| found.outcome == MatchOutcome::Fixed)
            .count()
    }
}

/// One pass of every language's rules that covers the file, one language
/// after another on the text the last one fixed.
fn run_pass<'r>(
    scans: &[(usize, &'r LanguageScan<'_>)],
    path: &Path,
    text: &str,
) -> Result<Pass<'r>, String> {
    let mut fixed: Option<String> = None;
    let mut steps = Vec::with_capacity(scans.len());
    for &(language, scan) in scans {
        let input = fixed.as_deref().unwrap_or(text);
        let pass = scan_rules_as(scan.language, path, input, &scan.combined_scan)
            .map_err(|error| error.to_string())?;
        steps.push(Step {
            language,
            matches: pass.matches,
            changed: pass.content.is_some(),
        });
        if let Some(next) = pass.content {
            fixed = Some(next);
        }
    }
    // One language's rules can undo another's: the text is back where it
    // started though rules changed it.
    if fixed.as_deref() == Some(text) && scans.len() > 1 {
        return Err("rules of different languages undo each other's fixes on this file, so it was left as it was".to_string());
    }
    Ok(Pass {
        steps,
        content: fixed.filter(|fixed| fixed != text),
    })
}

/// Scan a file's text with the rules of the languages that cover it.
fn scan_file(
    options: &ScanOptions,
    names: &[String],
    scans: &[(usize, &LanguageScan<'_>)],
    path: &Path,
    display: &str,
    text: &str,
) -> Result<FileScan, String> {
    let mut out = FileScan::default();
    if options.passes == 1 {
        let pass = run_pass(scans, path, text)?;
        out.matches = pass.matches();
        out.record(options, names, display, 1, &pass);
        out.content = pass.content;
        return Ok(out);
    }
    // Repeat: run the rules on the text the last pass fixed, in memory, so
    // a dry run ends with the same text. Of overlapping matches a pass
    // fixes the outer one; the next finds the inner. A pass that changes
    // the text counts the fixes it applied, the last one the matches left
    // (of rules without a fix).
    for number in 1..=options.passes {
        let input = out.content.as_deref().unwrap_or(text);
        let pass = run_pass(scans, path, input)?;
        out.record(options, names, display, number, &pass);
        let (found, fixes) = (pass.matches(), pass.fixes());
        match pass.content {
            None => {
                out.matches += found;
                return Ok(out);
            }
            Some(next) => {
                out.matches += fixes;
                out.content = Some(next);
            }
        }
    }
    // Every pass changed the text: one more says whether it is done. It is
    // not applied: if it would change the text, the file fails.
    let input = out.content.as_deref().unwrap_or(text);
    let last = run_pass(scans, path, input)?;
    if last.content.is_some() {
        return Err(format!(
            "the rules still change this file after {} passes, so it was left as it was; a fix may match its own output (give repeat a higher number, or change the rule)",
            options.passes
        ));
    }
    out.matches += last.matches();
    out.record(options, names, display, options.passes + 1, &last);
    Ok(out)
}

/// What one thread's files came to.
#[derive(Default)]
struct Scanned {
    planned: Vec<PlannedChange>,
    failures: Vec<(String, String)>,
    matches: usize,
    unmodified: usize,
    /// The files with counts: (path, counts by rule), when they are kept.
    by_file: Vec<(String, Counts)>,
    /// The counts of its files, by rule.
    by_rule: Counts,
    findings: Findings,
}

/// Which of the walked files are scanned, and with which rules.
struct Filter<'a, 'r> {
    /// Each language's rules, with its extensions (`.ts`, ...), lowercase.
    scans: &'a [(LanguageScan<'r>, Vec<String>)],
    containing: Option<&'a str>,
}

impl<'a, 'r> Filter<'a, 'r> {
    /// The rules of the languages whose extensions the file has, with their
    /// index among the step's languages.
    fn covering(&self, path: &Path) -> Vec<(usize, &'a LanguageScan<'r>)> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        self.scans
            .iter()
            .enumerate()
            .filter(|(_, (_, extensions))| {
                extensions
                    .iter()
                    .any(|extension| name.ends_with(extension.as_str()))
            })
            .map(|(index, (scan, _))| (index, scan))
            .collect()
    }
}

/// Scan one file the walk found (an absolute path under the target).
fn scan_one(
    task: &TaskContext<'_>,
    options: &ScanOptions,
    filter: &Filter<'_, '_>,
    names: &[String],
    path: &Path,
    out: &mut Scanned,
) {
    let scans = filter.covering(path);
    if scans.is_empty() {
        return;
    }
    let run = task.run;
    // The walker gives regular files (it follows no links) under the target
    // as the run spells it, so the relative path is a prefix away; `relative`
    // (which resolves both paths) is the fallback.
    let display = path
        .strip_prefix(&run.target)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .or_else(|| relative(&run.target, path));
    let Some(display) = display else {
        out.failures.push((
            path.display().to_string(),
            "the scan path must stay inside the target".into(),
        ));
        return;
    };
    // One read: the scan's input is also the original the commit checks.
    // In a dry run, the text earlier steps would have left.
    let read = match &run.overlay {
        Some(overlay) => overlay.read(&display, path),
        None => std::fs::read_to_string(path),
    };
    let original = match read {
        Ok(text) => text,
        // Gone since the walk: not a file now.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            // As `scan_file_with_combined_scan` reports it.
            out.failures.push((display, format!("IO error: {error}")));
            return;
        }
    };
    if filter
        .containing
        .is_some_and(|needle| !original.contains(needle))
    {
        return;
    }
    // A file that fails counts nothing: what its passes found and fixed is
    // discarded with it.
    match scan_file(options, names, &scans, path, &display, &original) {
        Ok(scanned) => {
            out.matches += scanned.matches;
            out.findings.total += scanned.findings.total;
            for finding in scanned.findings.kept {
                out.findings.insert(finding);
            }
            if options.by_file && !scanned.counts.is_empty() {
                add_counts(&mut out.by_rule, scanned.counts.clone());
                out.by_file.push((display.clone(), scanned.counts));
            } else {
                add_counts(&mut out.by_rule, scanned.counts);
            }
            match scanned.content {
                Some(content) => out
                    .planned
                    .push(PlannedChange::edit(display, original, content)),
                None => out.unmodified += 1,
            }
        }
        Err(error) => out.failures.push((display, error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(path: &str, pass: usize, start: usize) -> Finding {
        Finding {
            path: path.to_string(),
            pass,
            language: 0,
            start,
            end: start + 1,
            rule: "r".to_string(),
            outcome: Outcome::Detected,
            language_name: "javascript".to_string(),
        }
    }

    /// Whatever order workers find them in, the first records in path order
    /// are kept, never more than the limit, and the rest are counted.
    #[test]
    fn findings_keep_the_first_records_whatever_order_they_come_in() {
        let mut one = Findings::default();
        let mut two = Findings::default();
        for index in 0..FINDINGS_LIMIT {
            one.total += 1;
            one.insert(finding("b.js", 1, index));
            two.total += 1;
            two.insert(finding("a.js", 1, FINDINGS_LIMIT - index));
        }
        two.total += 1;
        two.insert(finding("a.js", 2, 0));
        let mut all = Findings::default();
        all.merge(one);
        all.merge(two);
        assert_eq!(all.kept.len(), FINDINGS_LIMIT);
        assert_eq!(all.total, 2 * FINDINGS_LIMIT + 1);
        let json = all.into_json();
        assert_eq!(json["omitted"], json!(FINDINGS_LIMIT + 1));
        let records = json["records"].as_array().unwrap();
        // a.js's pass 1 (1..=1000) fills it: a.js's pass 2 and b.js come after.
        assert_eq!(records[0]["range"]["start"], json!(1));
        assert_eq!(
            records[FINDINGS_LIMIT - 1]["range"]["start"],
            json!(FINDINGS_LIMIT)
        );
        assert!(records
            .iter()
            .all(|record| record["path"] == "a.js" && record["pass"] == 1));
    }
}
