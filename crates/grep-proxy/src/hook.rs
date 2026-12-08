//! Decides, for a coding agent's tool call, what the mirror must hold before the call runs, so that
//! the agent's own tools (shell commands, file reads, searches) work on the mirror as they are.
//!
//! The names and fields of each agent harness's tools are read here, so the harnesses differ only
//! in how they hand over the call and take back the answer.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::mirror::Mirror;
use crate::shell;
use crate::tools::{parse, Invocation};

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Fill the mirror for each of these, then let the call run unchanged.
    Fill(Vec<Fill>),
    /// The call would change the mirror, which only the proxy writes.
    Deny(String),
    /// The call does not touch the mirror.
    Pass,
}

#[derive(Debug, PartialEq)]
pub struct Fill {
    pub cwd: PathBuf,
    pub invocation: Invocation,
}

/// Shell commands that only read the paths they are given.
const SHELL_TOOLS: &[&str] = &[
    "grep", "egrep", "fgrep", "rgrep", "rg", "ripgrep", "ast-grep", "sg", "ls", "find", "tree",
    "cat", "head", "tail", "less", "more", "bat", "nl", "wc", "file", "sed", "awk", "sort", "uniq",
    "diff", "cmp", "jq", "od", "xxd", "hexdump", "strings",
];

pub fn decide(mirror: &Mirror, home: &Path, tool: &str, input: &Value, cwd: &Path) -> Verdict {
    let tool = tool.to_ascii_lowercase();
    let calls = match tool.as_str() {
        "bash" | "shell" | "local_shell" | "shell_command" | "exec_command"
        | "run_shell_command" => shell_calls(input, cwd, home),
        "read" | "read_file" | "view" => single(text(input, PATH_FIELDS), cwd, "cat"),
        "read_many_files" => vec![(
            cwd.to_path_buf(),
            parse("cat", &strings(input.get("paths"))),
        )],
        "ls" | "list" | "list_directory" => {
            vec![(cwd.to_path_buf(), parse("ls", &[path_or_current(input)]))]
        }
        "grep" | "search_file_content" | "grep_search" => grep_call(input, cwd),
        "glob" => vec![(cwd.to_path_buf(), glob_call(input))],
        "edit" | "write" | "multiedit" | "notebookedit" | "write_file" | "replace" | "patch"
        | "apply_patch" | "delete" => {
            // Codex passes a patch, which names its files inside, in `command`.
            let mut paths: Vec<String> = text(input, PATH_FIELDS).into_iter().collect();
            paths.extend(patch_paths(text(input, &["command", "input", "patch"])));
            return deny_writes(mirror, cwd, paths);
        }
        _ => return Verdict::Pass,
    };
    let fills: Vec<Fill> = calls
        .into_iter()
        .filter(|(cwd, invocation)| mirror.covers(cwd, invocation))
        .map(|(cwd, invocation)| Fill { cwd, invocation })
        .collect();
    if fills.is_empty() {
        Verdict::Pass
    } else {
        Verdict::Fill(fills)
    }
}

const PATH_FIELDS: &[&str] = &[
    "file_path",
    "filePath",
    "absolute_path",
    "notebook_path",
    "target_file",
    "path",
];

fn text(input: &Value, fields: &[&str]) -> Option<String> {
    fields
        .iter()
        .find_map(|field| input.get(*field)?.as_str())
        .filter(|value| !value.is_empty())
        .map(String::from)
}

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

fn path_or_current(input: &Value) -> String {
    text(input, &["path", "dir_path", "directory"]).unwrap_or_else(|| ".".into())
}

fn single(path: Option<String>, cwd: &Path, tool: &str) -> Vec<(PathBuf, Invocation)> {
    path.map(|path| (cwd.to_path_buf(), parse(tool, &[path])))
        .into_iter()
        .collect()
}

fn shell_calls(input: &Value, cwd: &Path, home: &Path) -> Vec<(PathBuf, Invocation)> {
    let cwd = text(input, &["workdir", "cwd", "dir_path", "directory"])
        .map(|dir| cwd.join(dir))
        .unwrap_or_else(|| cwd.to_path_buf());
    let command = input.get("command").or_else(|| input.get("cmd"));
    let script = match command {
        Some(Value::String(script)) => script.clone(),
        // An argument vector: `["bash", "-lc", "<script>"]`, or a program and its arguments.
        Some(Value::Array(_)) => {
            let argv = strings(command);
            match argv.as_slice() {
                [shell, flag, script]
                    if matches!(base(shell), "sh" | "bash" | "zsh" | "dash")
                        && matches!(flag.as_str(), "-c" | "-lc" | "-ic") =>
                {
                    script.clone()
                }
                [program, args @ ..] => {
                    return vec![(cwd, parse(program, args))]
                        .into_iter()
                        .filter(|_| SHELL_TOOLS.contains(&base(program)))
                        .collect();
                }
                [] => return Vec::new(),
            }
        }
        _ => return Vec::new(),
    };
    shell::commands(&script, &cwd, home)
        .into_iter()
        .filter_map(|command| {
            let (program, args) = command.words.split_first()?;
            SHELL_TOOLS
                .contains(&base(program))
                .then(|| (command.cwd, parse(program, args)))
        })
        .collect()
}

fn base(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// An agent's search tool, read as the ripgrep command that searches the same files.
fn grep_call(input: &Value, cwd: &Path) -> Vec<(PathBuf, Invocation)> {
    let Some(pattern) = text(input, &["pattern", "query", "regex"]) else {
        return Vec::new();
    };
    let mut args = vec!["-e".to_string(), pattern];
    if input.get("-i").and_then(Value::as_bool) == Some(true) {
        args.push("-i".into());
    }
    if input.get("multiline").and_then(Value::as_bool) == Some(true) {
        args.push("-U".into());
    }
    args.push("--".into());
    args.push(path_or_current(input));
    vec![(cwd.to_path_buf(), parse("rg", &args))]
}

/// A glob tool lists names below the directories that the pattern names before its first
/// wildcard, so `github.com/acme/web/**/*.ts` lists one repository, not the whole mirror.
fn glob_call(input: &Value) -> Invocation {
    let pattern = text(input, &["pattern"]).unwrap_or_default();
    let mut directory = PathBuf::from(path_or_current(input));
    let segments: Vec<&str> = pattern.split('/').collect();
    for (index, segment) in segments.iter().enumerate() {
        let last = index + 1 == segments.len();
        if last || segment.contains(['*', '?', '[', '{']) {
            break;
        }
        if segment.is_empty() && index == 0 {
            directory = PathBuf::from("/");
        } else {
            directory.push(segment);
        }
    }
    parse("find", &[directory.to_string_lossy().into_owned()])
}

/// The files that a Codex patch adds, changes, deletes or moves to.
fn patch_paths(patch: Option<String>) -> Vec<String> {
    let markers = [
        "*** Add File: ",
        "*** Update File: ",
        "*** Delete File: ",
        "*** Move to: ",
    ];
    patch
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            markers
                .iter()
                .find_map(|marker| line.strip_prefix(marker))
                .map(|path| path.trim().to_string())
        })
        .collect()
}

fn deny_writes(mirror: &Mirror, cwd: &Path, paths: Vec<String>) -> Verdict {
    if paths.is_empty() || !mirror.covers(cwd, &parse("cat", &paths)) {
        return Verdict::Pass;
    }
    Verdict::Deny(
        "This path is in the read-only Codemod Grep mirror: its files are fetched from the \
         index on demand and may be replaced at any time. Copy what you need to change into \
         your own working directory and edit it there."
            .into(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tools::Need;

    fn mirror() -> Mirror {
        Mirror::new("/home/me/cgcode".into(), "/state".into())
    }

    fn verdict(tool: &str, input: Value) -> Verdict {
        decide(
            &mirror(),
            Path::new("/home/me"),
            tool,
            &input,
            Path::new("/home/me/project"),
        )
    }

    fn filled(verdict: Verdict) -> Vec<(String, Vec<String>)> {
        match verdict {
            Verdict::Fill(fills) => fills
                .into_iter()
                .map(|fill| {
                    (
                        fill.cwd.to_string_lossy().into_owned(),
                        fill.invocation.operands,
                    )
                })
                .collect(),
            other => panic!("expected a fill, got {other:?}"),
        }
    }

    #[test]
    fn shell_searches_of_the_mirror_are_filled_and_others_pass() {
        let fills = filled(verdict(
            "Bash",
            json!({"command": "rg -n useState ~/cgcode/github.com/acme/web | head -20 && rg x src"}),
        ));
        assert_eq!(
            fills,
            [(
                "/home/me/project".to_string(),
                vec!["/home/me/cgcode/github.com/acme/web".to_string()]
            )]
        );
        assert_eq!(
            verdict("Bash", json!({"command": "rg x src"})),
            Verdict::Pass
        );
    }

    #[test]
    fn a_cd_into_the_mirror_applies_to_the_commands_after_it() {
        let fills = filled(verdict(
            "Bash",
            json!({"command": "cd \"$HOME/cgcode/github.com/acme/web\" && grep -rn TODO . 2>/dev/null"}),
        ));
        assert_eq!(
            fills,
            [(
                "/home/me/cgcode/github.com/acme/web".to_string(),
                vec![".".to_string()]
            )]
        );
    }

    #[test]
    fn a_cd_in_a_subshell_ends_with_it() {
        let fills = filled(verdict(
            "Bash",
            json!({"command": "(cd ~/cgcode/github.com/acme/web && ls) ; cat ~/cgcode/github.com/acme/web/README.md"}),
        ));
        assert_eq!(fills[1].0, "/home/me/project");
    }

    #[test]
    fn codex_argument_vectors_are_read_as_scripts() {
        let fills = filled(verdict(
            "shell",
            json!({"command": ["bash", "-lc", "cat README.md"], "workdir": "/home/me/cgcode/github.com/acme/web"}),
        ));
        assert_eq!(fills[0].1, ["README.md"]);
    }

    #[test]
    fn file_reads_of_the_mirror_are_filled() {
        let fills = filled(verdict(
            "Read",
            json!({"file_path": "/home/me/cgcode/github.com/acme/web/src/app.ts"}),
        ));
        assert_eq!(
            fills[0].1,
            ["/home/me/cgcode/github.com/acme/web/src/app.ts"]
        );
        assert_eq!(
            verdict("read", json!({"filePath": "/home/me/project/a.ts"})),
            Verdict::Pass
        );
    }

    #[test]
    fn a_search_tool_is_read_as_ripgrep() {
        let Verdict::Fill(fills) = verdict(
            "Grep",
            json!({"pattern": "use(State|Effect)", "path": "/home/me/cgcode/github.com/acme/web", "-i": true}),
        ) else {
            panic!("expected a fill")
        };
        assert!(matches!(fills[0].invocation.need, Need::Search(_)));
    }

    #[test]
    fn a_glob_lists_only_below_its_literal_prefix() {
        let fills = filled(verdict(
            "Glob",
            json!({"pattern": "github.com/acme/web/src/**/*.ts", "path": "/home/me/cgcode"}),
        ));
        assert_eq!(fills[0].1, ["/home/me/cgcode/github.com/acme/web/src"]);
    }

    #[test]
    fn writes_to_the_mirror_are_denied() {
        assert!(matches!(
            verdict(
                "Edit",
                json!({"file_path": "/home/me/cgcode/github.com/acme/web/a.ts"})
            ),
            Verdict::Deny(_)
        ));
        assert!(matches!(
            verdict(
                "apply_patch",
                json!({"command": "*** Begin Patch\n*** Update File: /home/me/cgcode/github.com/acme/web/a.ts\n@@\n-a\n+b\n*** End Patch"})
            ),
            Verdict::Deny(_)
        ));
        assert_eq!(
            verdict("Write", json!({"file_path": "/home/me/project/a.ts"})),
            Verdict::Pass
        );
    }
}
