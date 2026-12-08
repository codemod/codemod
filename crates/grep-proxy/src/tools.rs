//! Reads a tool's own command line to learn which files it is about to read.

use serde_json::json;

use crate::backend::Query;
use crate::pattern::{candidate_regex, Syntax};

/// What must be on disk before the tool runs.
#[derive(Debug, PartialEq)]
pub enum Need {
    /// The files below the operands that the index says can match.
    Search(Query),
    /// Every file below the operands, with its content.
    Everything,
    /// File and directory names below the operands; the files stay empty.
    Tree {
        recursive: bool,
    },
    /// The operands themselves: a file's content, a directory's direct children.
    Operands,
    Nothing,
}

#[derive(Debug, PartialEq)]
pub struct Invocation {
    pub need: Need,
    /// Paths as the tool was given them, relative ones still relative.
    pub operands: Vec<String>,
}

pub fn parse(tool: &str, args: &[String]) -> Invocation {
    let name = tool.rsplit('/').next().unwrap_or(tool);
    match name {
        "grep" | "egrep" | "fgrep" | "rgrep" => grep(name, args),
        "rg" | "ripgrep" => ripgrep(args),
        "ast-grep" | "sg" => ast_grep(args),
        "ls" => {
            let scanned = scan(args, "", &[]);
            let recursive = scanned.iter().any(|arg| matches!(arg, Arg::Short('R', _)));
            Invocation {
                need: Need::Tree { recursive },
                operands: or_current_directory(positionals(scanned)),
            }
        }
        "find" => Invocation {
            need: Need::Tree { recursive: true },
            operands: or_current_directory(
                args.iter()
                    .skip_while(|arg| matches!(arg.as_str(), "-H" | "-L" | "-P" | "-E" | "-X"))
                    .take_while(|arg| !arg.starts_with('-') && !matches!(arg.as_str(), "(" | "!"))
                    .cloned()
                    .collect(),
            ),
        },
        "tree" => Invocation {
            need: Need::Tree { recursive: true },
            operands: or_current_directory(positionals(scan(args, "", &[]))),
        },
        _ => Invocation {
            need: Need::Operands,
            operands: positionals(scan(args, "", &[])),
        },
    }
}

/// The options of each tool that take a value, long and short.
const GREP_LONG: &[&str] = &[
    "regexp",
    "file",
    "after-context",
    "before-context",
    "max-count",
    "label",
    "binary-files",
    "devices",
    "directories",
    "include",
    "exclude",
    "exclude-from",
    "exclude-dir",
    "include-dir",
    "group-separator",
];
const GREP_SHORT: &str = "efABCmdD";
const RG_LONG: &[&str] = &[
    "regexp",
    "file",
    "glob",
    "iglob",
    "type",
    "type-not",
    "type-add",
    "type-clear",
    "after-context",
    "before-context",
    "context",
    "max-count",
    "max-columns",
    "threads",
    "max-depth",
    "maxdepth",
    "encoding",
    "replace",
    "color",
    "colors",
    "sort",
    "sortr",
    "pre",
    "pre-glob",
    "engine",
    "context-separator",
    "field-context-separator",
    "field-match-separator",
    "path-separator",
    "max-filesize",
    "dfa-size-limit",
    "regex-size-limit",
    "ignore-file",
    "hostname-bin",
    "hyperlink-format",
    "generate",
];
const RG_SHORT: &str = "efgtTABCmMjdEr";
const SG_LONG: &[&str] = &[
    "pattern",
    "lang",
    "rewrite",
    "selector",
    "strictness",
    "globs",
    "threads",
    "after",
    "before",
    "context",
    "color",
    "inspect",
    "no-ignore",
    "rule",
    "config",
    "inline-rules",
    "filter",
    "format",
    "report-style",
    "error",
    "warning",
    "info",
    "hint",
    "off",
];
const SG_SHORT: &str = "plrjABCc";

enum Arg {
    Short(char, Option<String>),
    Long(String, Option<String>),
    Positional(String),
}

/// Splits a command line into options and positionals. `short_values` and `long_values` name the
/// options that take a value, so that the value is not read as a positional.
fn scan(args: &[String], short_values: &str, long_values: &[&str]) -> Vec<Arg> {
    scan_indexed(args, short_values, long_values)
        .into_iter()
        .map(|(_, arg)| arg)
        .collect()
}

/// [`scan`], with the index in `args` where each option or positional starts.
fn scan_indexed(args: &[String], short_values: &str, long_values: &[&str]) -> Vec<(usize, Arg)> {
    let mut out = Vec::new();
    let mut args = args.iter().enumerate();
    while let Some((at, arg)) = args.next() {
        if arg == "--" {
            out.extend(
                args.by_ref()
                    .map(|(at, arg)| (at, Arg::Positional(arg.clone()))),
            );
        } else if let Some(long) = arg.strip_prefix("--") {
            let option = match long.split_once('=') {
                Some((name, value)) => Arg::Long(name.into(), Some(value.into())),
                None if long_values.contains(&long) => {
                    Arg::Long(long.into(), args.next().map(|(_, value)| value.clone()))
                }
                None => Arg::Long(long.into(), None),
            };
            out.push((at, option));
        } else if arg.len() > 1 && arg.starts_with('-') {
            let cluster = &arg[1..];
            for (index, flag) in cluster.char_indices() {
                if short_values.contains(flag) {
                    let attached = &cluster[index + flag.len_utf8()..];
                    let value = if attached.is_empty() {
                        args.next().map(|(_, value)| value.clone())
                    } else {
                        Some(attached.to_owned())
                    };
                    out.push((at, Arg::Short(flag, value)));
                    break;
                }
                out.push((at, Arg::Short(flag, None)));
            }
        } else {
            out.push((at, Arg::Positional(arg.clone())));
        }
    }
    out
}

fn positionals(args: Vec<Arg>) -> Vec<String> {
    args.into_iter()
        .filter_map(|arg| match arg {
            Arg::Positional(value) => Some(value),
            _ => None,
        })
        .collect()
}

fn or_current_directory(operands: Vec<String>) -> Vec<String> {
    if operands.is_empty() {
        vec![".".into()]
    } else {
        operands
    }
}

/// The patterns in a pattern file. A relative path is the tool's to resolve, from a directory
/// that may not be this process's, so it reads as unknown and every file is fetched.
fn pattern_file(path: &str) -> Option<Vec<String>> {
    if !std::path::Path::new(path).is_absolute() {
        return None;
    }
    Some(
        std::fs::read_to_string(path)
            .ok()?
            .lines()
            .map(String::from)
            .collect(),
    )
}

/// The first positional is the pattern unless `-e` or `-f` gave one; the rest are paths.
fn split_pattern(
    mut positionals: Vec<String>,
    patterns: &mut Vec<String>,
    explicit: bool,
) -> Vec<String> {
    if !explicit && !positionals.is_empty() {
        patterns.push(positionals.remove(0));
    }
    positionals
}

fn search(patterns: &[String], syntax: Syntax, ignore_case: bool, everything: bool) -> Need {
    if everything {
        return Need::Everything;
    }
    match candidate_regex(patterns, syntax, ignore_case) {
        Some(regex) => Need::Search(Query::Regex(regex)),
        None => Need::Everything,
    }
}

fn grep(name: &str, args: &[String]) -> Invocation {
    let mut syntax = match name {
        "egrep" => Syntax::Extended,
        "fgrep" => Syntax::Fixed,
        _ => Syntax::Basic,
    };
    let mut recursive = name == "rgrep";
    let (mut patterns, mut explicit) = (Vec::new(), false);
    // Options that print something for files without a match need every file.
    let (mut ignore_case, mut everything) = (false, false);
    let mut paths = Vec::new();
    for arg in scan(args, GREP_SHORT, GREP_LONG) {
        match arg {
            Arg::Short('e', Some(value)) => {
                // grep reads a newline in a pattern as a separator between patterns.
                patterns.extend(value.split('\n').map(String::from));
                explicit = true;
            }
            Arg::Short('f', Some(path)) => {
                match pattern_file(&path) {
                    Some(lines) => patterns.extend(lines),
                    None => everything = true,
                }
                explicit = true;
            }
            Arg::Short('E', _) => syntax = Syntax::Extended,
            Arg::Short('F', _) => syntax = Syntax::Fixed,
            Arg::Short('G', _) => syntax = Syntax::Basic,
            Arg::Short('P', _) => syntax = Syntax::Rust,
            Arg::Short('i' | 'y', _) => ignore_case = true,
            Arg::Short('v' | 'L' | 'c' | 'z', _) => everything = true,
            Arg::Short('r' | 'R', _) => recursive = true,
            Arg::Short('d', Some(action)) => recursive = action == "recurse",
            Arg::Long(name, value) => match (name.as_str(), value) {
                ("regexp", Some(value)) => {
                    patterns.extend(value.split('\n').map(String::from));
                    explicit = true;
                }
                ("file", Some(path)) => {
                    match pattern_file(&path) {
                        Some(lines) => patterns.extend(lines),
                        None => everything = true,
                    }
                    explicit = true;
                }
                ("extended-regexp", _) => syntax = Syntax::Extended,
                ("fixed-strings", _) => syntax = Syntax::Fixed,
                ("basic-regexp", _) => syntax = Syntax::Basic,
                ("perl-regexp", _) => syntax = Syntax::Rust,
                ("ignore-case", _) => ignore_case = true,
                ("no-ignore-case", _) => ignore_case = false,
                ("invert-match" | "files-without-match" | "count" | "null-data", _) => {
                    everything = true
                }
                ("recursive" | "dereference-recursive", _) => recursive = true,
                ("directories", Some(action)) => recursive = action == "recurse",
                _ => {}
            },
            Arg::Positional(value) => paths.push(value),
            Arg::Short(..) => {}
        }
    }
    if !explicit {
        if let Some(pattern) = paths.first().cloned() {
            paths.remove(0);
            patterns.extend(pattern.split('\n').map(String::from));
        }
    }
    if patterns.is_empty() && !everything {
        return Invocation {
            need: Need::Nothing,
            operands: Vec::new(),
        };
    }
    if !recursive {
        // Without -r grep reads exactly the files it is given.
        return Invocation {
            need: Need::Operands,
            operands: paths,
        };
    }
    Invocation {
        need: search(&patterns, syntax, ignore_case, everything),
        operands: or_current_directory(paths),
    }
}

/// ripgrep reads more arguments from the file `RIPGREP_CONFIG_PATH` names, before its own.
fn with_ripgrep_config(args: &[String]) -> Vec<String> {
    let configured = std::env::var_os("RIPGREP_CONFIG_PATH")
        .filter(|_| !args.iter().any(|arg| arg == "--no-config"))
        .and_then(|path| std::fs::read_to_string(path).ok())
        .unwrap_or_default();
    configured
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .chain(args.iter().cloned())
        .collect()
}

fn ripgrep(args: &[String]) -> Invocation {
    let args = &with_ripgrep_config(args);
    let mut syntax = Syntax::Rust;
    let (mut patterns, mut explicit) = (Vec::new(), false);
    let (mut ignore_case, mut everything, mut files) = (false, false, false);
    let (mut dotall, mut crlf) = (false, false);
    let mut positionals = Vec::new();
    for arg in scan(args, RG_SHORT, RG_LONG) {
        match arg {
            Arg::Short('e', Some(value)) => {
                patterns.push(value);
                explicit = true;
            }
            Arg::Short('f', Some(path)) => {
                match pattern_file(&path) {
                    Some(lines) => patterns.extend(lines),
                    None => everything = true,
                }
                explicit = true;
            }
            Arg::Short('F', _) => syntax = Syntax::Fixed,
            // Smart case is at most as strict as ignoring case.
            Arg::Short('i' | 'S', _) => ignore_case = true,
            Arg::Short('s', _) => ignore_case = false,
            Arg::Short('v', _) => everything = true,
            Arg::Long(name, value) => match (name.as_str(), value) {
                ("regexp", Some(value)) => {
                    patterns.push(value);
                    explicit = true;
                }
                ("file", Some(path)) => {
                    match pattern_file(&path) {
                        Some(lines) => patterns.extend(lines),
                        None => everything = true,
                    }
                    explicit = true;
                }
                ("fixed-strings", _) => syntax = Syntax::Fixed,
                ("ignore-case" | "smart-case", _) => ignore_case = true,
                ("case-sensitive", _) => ignore_case = false,
                // Reports that name files without a match need every file.
                ("invert-match" | "files-without-match" | "pre" | "include-zero", _) => {
                    everything = true
                }
                ("multiline-dotall", _) => dotall = true,
                ("crlf", _) => crlf = true,
                ("no-crlf", _) => crlf = false,
                ("files", _) => files = true,
                _ => {}
            },
            Arg::Positional(value) => positionals.push(value),
            Arg::Short(..) => {}
        }
    }
    if files {
        return Invocation {
            need: Need::Tree { recursive: true },
            operands: or_current_directory(positionals),
        };
    }
    let paths = split_pattern(positionals, &mut patterns, explicit);
    if patterns.is_empty() && !everything {
        return Invocation {
            need: Need::Nothing,
            operands: Vec::new(),
        };
    }
    if dotall {
        patterns = patterns
            .into_iter()
            .map(|pattern| format!("(?s:{pattern})"))
            .collect();
    }
    // With --crlf, `$` also matches before `\r\n`, as it does in the regex's CRLF mode.
    if crlf && syntax == Syntax::Rust {
        patterns = patterns
            .into_iter()
            .map(|pattern| format!("(?R:{pattern})"))
            .collect();
    }
    Invocation {
        need: search(&patterns, syntax, ignore_case, everything),
        operands: or_current_directory(paths),
    }
}

fn ast_grep(args: &[String]) -> Invocation {
    let (command, args) = match args.first().map(String::as_str) {
        Some(command @ ("run" | "scan" | "test" | "new" | "lsp" | "completions" | "help")) => {
            (command, &args[1..])
        }
        _ => ("run", args),
    };
    let scanned = scan(args, SG_SHORT, SG_LONG);
    match command {
        "run" => {}
        // A rule file can ask for anything, so every file is fetched.
        "scan" => {
            return Invocation {
                need: Need::Everything,
                operands: or_current_directory(positionals(scanned)),
            }
        }
        _ => {
            return Invocation {
                need: Need::Nothing,
                operands: Vec::new(),
            }
        }
    }
    let (mut pattern, mut language, mut selector) = (None, None, None);
    let mut paths = Vec::new();
    for arg in scanned {
        match arg {
            Arg::Short('p', value) => pattern = value,
            Arg::Short('l', value) => language = value,
            Arg::Long(name, value) => match name.as_str() {
                "pattern" => pattern = value,
                "lang" => language = value,
                "selector" => selector = value,
                _ => {}
            },
            Arg::Positional(value) => paths.push(value),
            Arg::Short(..) => {}
        }
    }
    let Some(pattern) = pattern else {
        return Invocation {
            need: Need::Nothing,
            operands: Vec::new(),
        };
    };
    let pattern = match selector {
        Some(selector) => json!({ "context": pattern, "selector": selector }),
        None => json!(pattern),
    };
    Invocation {
        need: Need::Search(Query::Rule {
            rule: json!({ "rule": { "pattern": pattern } }),
            languages: language.map(|language| vec![grepkon_language(&language)]),
        }),
        operands: or_current_directory(paths),
    }
}

/// How a search tool can run on part of what it searches at a time, so that its output starts
/// before every file is fetched and stops the fetching when nobody reads it any more.
#[derive(Debug, PartialEq)]
pub struct Stream {
    /// Where the operands are in the tool's arguments; none when it searches the current
    /// directory.
    pub positions: Vec<usize>,
    /// Put before the tool's own arguments, so that every line names its file, as it does for
    /// files found below a directory.
    pub prefix: Vec<String>,
    /// The files found below a directory that the tool would search. Named on its command line
    /// instead, it searches each of them.
    pub filter: Filter,
    /// The tool stops at its first match.
    pub quiet: bool,
}

#[derive(Debug, PartialEq)]
pub enum Filter {
    All,
    /// Files with no part of their path, below the directory, starting with `.`.
    Visible,
    /// Those that `rg --files` with these options lists.
    Ripgrep(Vec<String>),
}

/// `None` when the tool's output depends on seeing every file at once, such as sorted output or
/// totals, or when the proxy cannot tell which of the files below a directory it would search.
pub fn stream(tool: &str, args: &[String]) -> Option<Stream> {
    match tool.rsplit('/').next().unwrap_or(tool) {
        "grep" | "egrep" | "fgrep" | "rgrep" => grep_stream(args),
        "rg" | "ripgrep" => ripgrep_stream(args),
        "ast-grep" | "sg" => ast_grep_stream(args),
        _ => None,
    }
}

fn grep_stream(args: &[String]) -> Option<Stream> {
    let (mut explicit, mut quiet) = (false, false);
    let mut positions = Vec::new();
    for (at, arg) in scan_indexed(args, GREP_SHORT, GREP_LONG) {
        match arg {
            Arg::Short('e' | 'f', _) => explicit = true,
            Arg::Short('q', _) => quiet = true,
            Arg::Long(name, _) => match name.as_str() {
                "regexp" | "file" => explicit = true,
                "quiet" | "silent" => quiet = true,
                // These skip directories while grep walks, never a file it is given.
                "exclude-dir" | "include-dir" => return None,
                _ => {}
            },
            Arg::Positional(_) => positions.push(at),
            Arg::Short(..) => {}
        }
    }
    if !explicit && !positions.is_empty() {
        positions.remove(0);
    }
    Some(Stream {
        positions,
        prefix: vec!["-H".into()],
        filter: Filter::All,
        quiet,
    })
}

fn ripgrep_stream(args: &[String]) -> Option<Stream> {
    let configured = with_ripgrep_config(args);
    let offset = configured.len() - args.len();
    let (mut explicit, mut quiet) = (false, false);
    let (mut positions, mut filters) = (Vec::new(), Vec::new());
    for (at, arg) in scan_indexed(&configured, RG_SHORT, RG_LONG) {
        match arg {
            Arg::Short('e' | 'f', _) => explicit = true,
            Arg::Short('q', _) => quiet = true,
            Arg::Short(flag @ ('g' | 't' | 'T' | 'd'), Some(value)) => {
                filters.extend([format!("-{flag}"), value]);
            }
            Arg::Short(flag @ ('.' | 'u' | 'L'), None) => filters.push(format!("-{flag}")),
            Arg::Long(name, value) => match (name.as_str(), value) {
                ("regexp" | "file", _) => explicit = true,
                ("quiet", _) => quiet = true,
                ("sort" | "sortr" | "json" | "stats", _) => return None,
                (
                    "glob" | "iglob" | "type" | "type-not" | "type-add" | "type-clear"
                    | "max-depth" | "maxdepth" | "ignore-file",
                    Some(value),
                ) => filters.extend([format!("--{name}"), value]),
                (
                    "hidden"
                    | "no-hidden"
                    | "glob-case-insensitive"
                    | "no-glob-case-insensitive"
                    | "follow"
                    | "no-follow"
                    | "unrestricted",
                    None,
                ) => filters.push(format!("--{name}")),
                (other, None) if other.starts_with("no-ignore") => {
                    filters.push(format!("--{name}"))
                }
                _ => {}
            },
            Arg::Positional(_) => positions.push(at),
            Arg::Short(..) => {}
        }
    }
    if !explicit && !positions.is_empty() {
        positions.remove(0);
    }
    Some(Stream {
        // A configuration file holds options, not paths.
        positions: positions
            .into_iter()
            .filter_map(|at| at.checked_sub(offset))
            .collect(),
        prefix: vec!["--with-filename".into()],
        filter: Filter::Ripgrep(filters),
        quiet,
    })
}

fn ast_grep_stream(args: &[String]) -> Option<Stream> {
    let (skipped, args) = match args.first().map(String::as_str) {
        Some("run") => (1, &args[1..]),
        Some("scan" | "test" | "new" | "lsp" | "completions" | "help") => return None,
        _ => (0, args),
    };
    let mut positions = Vec::new();
    let mut visible = true;
    for (at, arg) in scan_indexed(args, SG_SHORT, SG_LONG) {
        match arg {
            Arg::Short('i' | 'U', _) => return None,
            Arg::Long(name, value) => match (name.as_str(), value.as_deref()) {
                ("json", Some("stream")) => {}
                // One JSON document for every match, edits, or input from stdin.
                ("json" | "interactive" | "update-all" | "globs" | "stdin", _) => return None,
                ("no-ignore", Some("hidden")) => visible = false,
                _ => {}
            },
            Arg::Positional(_) => positions.push(at + skipped),
            Arg::Short(..) => {}
        }
    }
    Some(Stream {
        positions,
        prefix: Vec::new(),
        filter: if visible {
            Filter::Visible
        } else {
            Filter::All
        },
        quiet: false,
    })
}

fn grepkon_language(language: &str) -> String {
    let language = language.to_ascii_lowercase();
    match language.as_str() {
        "js" | "jsx" => "javascript",
        "ts" => "typescript",
        "rs" => "rust",
        "py" => "python",
        "rb" => "ruby",
        "golang" => "go",
        "kt" => "kotlin",
        "cs" => "csharp",
        "c++" | "cc" | "cxx" => "cpp",
        "sh" => "bash",
        "yml" => "yaml",
        other => other,
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tool: &str, line: &str) -> Invocation {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        parse(tool, &args)
    }

    fn regex(pattern: &str) -> Need {
        Need::Search(Query::Regex(pattern.into()))
    }

    #[test]
    fn ripgrep_reports_of_zero_counts_need_every_file() {
        assert_eq!(
            run("rg", "-c --include-zero foo src").need,
            Need::Everything
        );
    }

    #[test]
    fn ripgrep_crlf_mode_lets_line_ends_match_before_a_carriage_return() {
        let Need::Search(Query::Regex(candidate)) = run("rg", "--crlf foo$ src").need else {
            panic!("expected a search");
        };
        assert!(regex::Regex::new(&candidate)
            .unwrap()
            .is_match("foo\r\nbar"));
    }

    #[test]
    fn a_relative_pattern_file_needs_every_file() {
        assert_eq!(run("grep", "-r -f patterns.txt src").need, Need::Everything);
    }

    #[test]
    fn recursive_grep_searches_its_paths_for_its_pattern() {
        let invocation = run("grep", "-rnE -A3 foo|bar src lib");
        assert_eq!(invocation.need, regex("(?m)foo|bar"));
        assert_eq!(invocation.operands, ["src", "lib"]);
    }

    #[test]
    fn grep_without_a_path_searches_the_current_directory() {
        assert_eq!(run("grep", "-ri todo").operands, ["."]);
        assert_eq!(run("grep", "-ri todo").need, regex("(?mi)todo"));
    }

    #[test]
    fn grep_patterns_given_with_e_leave_every_positional_a_path() {
        let invocation = run("/usr/bin/grep", "-r -e foo -e bar src");
        assert_eq!(invocation.need, regex("(?m)(?:foo)|(?:bar)"));
        assert_eq!(invocation.operands, ["src"]);
    }

    #[test]
    fn grep_without_r_reads_only_the_files_it_names() {
        let invocation = run("grep", "-n foo a.rs b.rs");
        assert_eq!(invocation.need, Need::Operands);
        assert_eq!(invocation.operands, ["a.rs", "b.rs"]);
    }

    #[test]
    fn options_that_report_files_without_a_match_need_every_file() {
        assert_eq!(run("grep", "-rL foo src").need, Need::Everything);
        assert_eq!(run("grep", "-rv foo src").need, Need::Everything);
        assert_eq!(
            run("rg", "--files-without-match foo").need,
            Need::Everything
        );
    }

    #[test]
    fn ripgrep_skips_option_values_when_looking_for_the_pattern() {
        let invocation = run("rg", "-g *.rs -t rust --max-count 3 -C2 fn\\s+main crates");
        assert_eq!(invocation.need, regex(r"(?m)fn\s+main"));
        assert_eq!(invocation.operands, ["crates"]);
    }

    #[test]
    fn ripgrep_fixed_strings_are_escaped() {
        assert_eq!(run("rg", "-F a.b(").need, regex(r"(?m)a\.b\("));
    }

    #[test]
    fn ripgrep_files_lists_names_only() {
        let invocation = run("rg", "--files crates");
        assert_eq!(invocation.need, Need::Tree { recursive: true });
        assert_eq!(invocation.operands, ["crates"]);
    }

    #[test]
    fn everything_after_a_double_dash_is_positional() {
        let invocation = run("rg", "-n -- -foo src");
        assert_eq!(invocation.need, regex("(?m)-foo"));
        assert_eq!(invocation.operands, ["src"]);
    }

    #[test]
    fn ast_grep_run_becomes_a_rule_in_the_named_language() {
        let invocation = run("ast-grep", "run -p console.log($A) -l ts src");
        assert_eq!(
            invocation.need,
            Need::Search(Query::Rule {
                rule: json!({ "rule": { "pattern": "console.log($A)" } }),
                languages: Some(vec!["typescript".into()]),
            })
        );
        assert_eq!(invocation.operands, ["src"]);
    }

    #[test]
    fn ast_grep_defaults_to_run() {
        assert!(matches!(run("sg", "-p foo($A)").need, Need::Search(_)));
    }

    #[test]
    fn ls_lists_recursively_only_with_capital_r() {
        assert_eq!(run("ls", "-la src").need, Need::Tree { recursive: false });
        assert_eq!(run("ls", "-lR src").need, Need::Tree { recursive: true });
    }

    #[test]
    fn find_takes_its_paths_from_before_the_expression() {
        let invocation = run("find", "src lib -name *.rs -type f");
        assert_eq!(invocation.need, Need::Tree { recursive: true });
        assert_eq!(invocation.operands, ["src", "lib"]);
    }

    #[test]
    fn an_unknown_tool_reads_the_paths_it_names() {
        let invocation = run("head", "-n 5 src/main.rs");
        assert_eq!(invocation.need, Need::Operands);
        assert_eq!(invocation.operands, ["5", "src/main.rs"]);
    }

    #[test]
    fn a_tool_asked_for_its_version_needs_nothing() {
        assert_eq!(run("rg", "--version").need, Need::Nothing);
        assert_eq!(run("grep", "--help").need, Need::Nothing);
    }
    #[test]
    fn a_stream_drops_the_operands_and_keeps_the_pattern_and_the_options_that_pick_files() {
        let args: Vec<String> = "-n -t ts -g !*.d.ts createMiddleware /m/a /m/b"
            .split(' ')
            .map(String::from)
            .collect();
        assert_eq!(
            stream("rg", &args),
            Some(Stream {
                positions: vec![6, 7],
                prefix: vec!["--with-filename".into()],
                filter: Filter::Ripgrep(["-t", "ts", "-g", "!*.d.ts"].map(String::from).to_vec()),
                quiet: false,
            })
        );
    }

    #[test]
    fn output_that_needs_every_file_at_once_is_not_streamed() {
        for (tool, line) in [
            ("rg", "--sort path foo /m"),
            ("rg", "--json foo /m"),
            ("grep", "-r --exclude-dir=test foo /m"),
            ("ast-grep", "run -p foo() --json /m"),
            ("ast-grep", "scan /m"),
        ] {
            let args: Vec<String> = line.split(' ').map(String::from).collect();
            assert_eq!(stream(tool, &args), None, "{tool} {line}");
        }
    }

    #[test]
    fn a_grep_pattern_given_with_e_leaves_every_positional_an_operand() {
        let args: Vec<String> = "-rn -e foo /m/a /m/b"
            .split(' ')
            .map(String::from)
            .collect();
        assert_eq!(stream("grep", &args).unwrap().positions, vec![3, 4]);
    }
}
