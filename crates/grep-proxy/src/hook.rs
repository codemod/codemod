//! Decides, for a coding agent's tool call, what the mirror must hold before the call runs, so that
//! the agent's own tools (shell commands, file reads, searches) work on the mirror as they are.
//!
//! The names and fields of each agent harness's tools are read here, so the harnesses differ only
//! in how they hand over the call and take back the answer.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::backend::Query;
use crate::mirror::Mirror;
use crate::shell::{self, SimpleCommand};
use crate::tools::{parse, Invocation, Need};

#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Fill the mirror for each of these, in order, then let the call run unchanged.
    Fill(Vec<Fill>),
    /// The call would change the mirror, which only the proxy writes.
    Deny(String),
    /// The call does not touch the mirror.
    Pass,
}

#[derive(Debug, PartialEq)]
pub struct Fill {
    pub cwd: PathBuf,
    /// The program, or `builtin:<tool>` for an agent's own tool, whose call this serves.
    pub tool: String,
    pub invocation: Invocation,
    /// Operands that the shell will expand as wildcards. Their directories are listed by the fills
    /// before this one, so [`expand_globs`] can then find the paths they stand for.
    pub globs: Vec<String>,
}

impl Fill {
    fn new(cwd: &Path, tool: &str, invocation: Invocation) -> Self {
        Self {
            cwd: cwd.to_path_buf(),
            tool: tool.into(),
            invocation,
            globs: Vec::new(),
        }
    }
}

/// Shell commands that read the paths they are given.
const SHELL_TOOLS: &[&str] = &[
    "grep", "egrep", "fgrep", "rgrep", "rg", "ripgrep", "ast-grep", "sg", "ls", "find", "tree",
    "cat", "head", "tail", "less", "more", "bat", "nl", "wc", "file", "sed", "awk", "sort", "uniq",
    "diff", "cmp", "jq", "od", "xxd", "hexdump", "strings",
];

const READ_ONLY: &str = "This path is in the read-only Codemod Grep mirror: its files are fetched \
                         from the index on demand and may be replaced at any time. Copy what you \
                         need to change into your own working directory and change it there.";

pub fn decide(mirror: &Mirror, home: &Path, tool: &str, input: &Value, cwd: &Path) -> Verdict {
    let builtin = format!("builtin:{tool}");
    let fills = match tool.to_ascii_lowercase().as_str() {
        "bash" | "shell" | "local_shell" | "shell_command" | "exec_command"
        | "run_shell_command" => match shell_fills(mirror, input, cwd, home) {
            Ok(fills) => fills,
            Err(deny) => return deny,
        },
        "read" | "read_file" | "view" => text(input, PATH_FIELDS)
            .map(|path| Fill::new(cwd, &builtin, parse("cat", &[path])))
            .into_iter()
            .collect(),
        "read_many_files" => vec![Fill::new(
            cwd,
            &builtin,
            parse("cat", &strings(input.get("paths"))),
        )],
        "ls" | "list" | "list_directory" => {
            vec![Fill::new(
                cwd,
                &builtin,
                parse("ls", &[path_or_current(input)]),
            )]
        }
        "grep" | "search_file_content" | "grep_search" => grep_call(input)
            .map(|invocation| Fill::new(cwd, &builtin, invocation))
            .into_iter()
            .collect(),
        "glob" => vec![Fill::new(cwd, &builtin, glob_call(input))],
        "edit" | "write" | "multiedit" | "notebookedit" | "write_file" | "replace" | "patch"
        | "apply_patch" | "delete" => {
            // Codex passes a patch, which names its files inside, in `command`; OpenCode in
            // `patchText`.
            let mut paths: Vec<String> = text(input, PATH_FIELDS).into_iter().collect();
            paths.extend(patch_paths(text(
                input,
                &["command", "patchText", "input", "patch"],
            )));
            return match writes_mirror(mirror, cwd, paths) {
                true => Verdict::Deny(READ_ONLY.into()),
                false => Verdict::Pass,
            };
        }
        _ => return Verdict::Pass,
    };
    let fills: Vec<Fill> = fills
        .into_iter()
        .filter(|fill| mirror.covers(&fill.cwd, &fill.invocation))
        .collect();
    if fills.is_empty() {
        Verdict::Pass
    } else {
        Verdict::Fill(fills)
    }
}

/// Replaces each wildcard operand with the paths it now matches on disk, as the shell will.
pub fn expand_globs(fill: &mut Fill) {
    if fill.globs.is_empty() {
        return;
    }
    let mut operands = Vec::new();
    for operand in std::mem::take(&mut fill.invocation.operands) {
        let matches: Vec<String> = fill
            .globs
            .contains(&operand)
            .then(|| glob::glob(&fill.cwd.join(&operand).to_string_lossy()).ok())
            .flatten()
            .map(|paths| {
                paths
                    .flatten()
                    .map(|path| path.to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        if matches.is_empty() {
            operands.push(operand);
        } else {
            operands.extend(matches);
        }
    }
    fill.invocation.operands = operands;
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

fn shell_fills(
    mirror: &Mirror,
    input: &Value,
    cwd: &Path,
    home: &Path,
) -> Result<Vec<Fill>, Verdict> {
    let cwd = text(input, &["workdir", "cwd", "dir_path", "directory"])
        .map(|dir| cwd.join(dir))
        .unwrap_or_else(|| cwd.to_path_buf());
    let command = input.get("command").or_else(|| input.get("cmd"));
    let commands = match command {
        Some(Value::String(script)) => shell::commands(script, &cwd, home),
        // An argument vector: `["bash", "-lc", "<script>"]`, or a program and its arguments.
        Some(Value::Array(_)) => {
            let argv = strings(command);
            match argv.as_slice() {
                [shell, flag, script]
                    if matches!(base(shell), "sh" | "bash" | "zsh" | "dash")
                        && matches!(flag.as_str(), "-c" | "-lc" | "-ic") =>
                {
                    shell::commands(script, &cwd, home)
                }
                [] => return Ok(Vec::new()),
                _ => vec![SimpleCommand {
                    cwd: cwd.clone(),
                    words: argv,
                    ..SimpleCommand::default()
                }],
            }
        }
        _ => return Ok(Vec::new()),
    };
    let mut fills = Vec::new();
    for command in commands {
        let mut writes = command.writes.clone();
        writes.extend(shell_writes(&command.words));
        if writes_mirror(mirror, &command.cwd, writes) {
            return Err(Verdict::Deny(READ_ONLY.into()));
        }
        let program = command
            .words
            .first()
            .map(|program| base(program))
            .unwrap_or("cat");
        for read in &command.reads {
            fills.push(Fill::new(
                &command.cwd,
                program,
                parse("cat", std::slice::from_ref(read)),
            ));
        }
        let Some((_, args)) = command.words.split_first() else {
            continue;
        };
        if matches!(program, "cp" | "rsync" | "scp") {
            fills.push(Fill::new(&command.cwd, program, copy_sources(args)));
            continue;
        }
        if !SHELL_TOOLS.contains(&program) {
            continue;
        }
        for glob in &command.globs {
            if let Some(listing) = glob_listing(glob) {
                fills.push(Fill::new(&command.cwd, program, listing));
            }
        }
        let mut invocation = parse(program, args);
        widen(&mut invocation, &command.vague);
        let mut fill = Fill::new(&command.cwd, program, invocation);
        fill.globs = command.globs.clone();
        fills.push(fill);
    }
    Ok(fills)
}

/// Makes `invocation` read at least what it can, given words the parser could not fully expand,
/// such as a loop variable: an operand is somewhere below the directory its known part names,
/// and a language or pattern that is not known could be any.
fn widen(invocation: &mut Invocation, vague: &[(String, String)]) {
    let mut unknown = 0_usize;
    for (text, known) in vague {
        let mut placed = false;
        for operand in invocation
            .operands
            .iter_mut()
            .filter(|operand| *operand == text)
        {
            *operand = match known.rfind('/') {
                Some(0) => "/".into(),
                Some(end) => known[..end].into(),
                None => ".".into(),
            };
            placed = true;
        }
        if !placed {
            unknown += 1;
        }
    }
    if let Need::Search(Query::Rule { languages, .. }) = &mut invocation.need {
        if languages
            .as_ref()
            .is_some_and(|languages| languages.iter().any(|language| language.contains('$')))
        {
            *languages = None;
            unknown = unknown.saturating_sub(1);
        }
    }
    if unknown > 0 && matches!(invocation.need, Need::Search(_)) {
        invocation.need = Need::Everything;
    }
}

fn base(program: &str) -> &str {
    program.rsplit('/').next().unwrap_or(program)
}

/// The listing that holds what a wildcard operand can match: the directory before its first
/// wildcard, recursively when a wildcard is above the last path segment.
fn glob_listing(glob: &str) -> Option<Invocation> {
    let segments: Vec<&str> = glob.split('/').collect();
    let first = segments
        .iter()
        .position(|segment| segment.contains(['*', '?', '[']))?;
    let directory = match segments[..first].join("/") {
        prefix if prefix.is_empty() && glob.starts_with('/') => "/".to_string(),
        prefix if prefix.is_empty() => ".".to_string(),
        prefix => prefix,
    };
    Some(match first + 1 == segments.len() {
        true => parse("ls", &[directory]),
        false => parse("find", &[directory]),
    })
}

/// What a copy reads: every operand but the last, with all of their files when it copies
/// directories.
fn copy_sources(args: &[String]) -> Invocation {
    let mut sources: Vec<String> = args
        .iter()
        .filter(|arg| !arg.starts_with('-'))
        .cloned()
        .collect();
    sources.pop();
    let recursive = args.iter().any(|arg| {
        matches!(arg.as_str(), "--recursive" | "--archive")
            || (arg.starts_with('-') && !arg.starts_with("--") && arg.contains(['r', 'R', 'a']))
    });
    Invocation {
        need: if recursive {
            Need::Everything
        } else {
            Need::Operands
        },
        operands: sources,
    }
}

/// The paths a shell command changes, for the commands that change files.
fn shell_writes(words: &[String]) -> Vec<String> {
    let Some((program, args)) = words.split_first() else {
        return Vec::new();
    };
    let operands = || -> Vec<String> {
        args.iter()
            .filter(|arg| !arg.starts_with('-'))
            .cloned()
            .collect()
    };
    let has = |flags: &[&str]| {
        args.iter().any(|arg| {
            flags
                .iter()
                .any(|flag| arg == flag || arg.starts_with(&format!("{flag}=")))
        })
    };
    match base(program) {
        "rm" | "rmdir" | "unlink" | "touch" | "mkdir" | "chmod" | "chown" | "chgrp"
        | "truncate" | "shred" | "ln" | "tee" | "mv" | "install" | "patch" => operands(),
        "cp" | "rsync" | "scp" => operands().pop().into_iter().collect(),
        "sed" | "perl" if args.iter().any(|arg| arg.starts_with("-i")) || has(&["--in-place"]) => {
            operands()
        }
        "find"
            if has(&[
                "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf",
                "-fls",
            ]) =>
        {
            args.iter()
                .take_while(|arg| !arg.starts_with('-') && !matches!(arg.as_str(), "(" | "!"))
                .cloned()
                .collect()
        }
        "ast-grep" | "sg" if has(&["-U", "--update-all", "-i", "--interactive"]) => operands(),
        "dd" => args
            .iter()
            .filter_map(|arg| arg.strip_prefix("of="))
            .map(String::from)
            .collect(),
        _ => Vec::new(),
    }
}

/// An agent's search tool, read as the ripgrep command that searches the same files.
fn grep_call(input: &Value) -> Option<Invocation> {
    let pattern = text(input, &["pattern", "query", "regex"])?;
    let mut args = vec!["-e".to_string(), pattern];
    if input.get("-i").and_then(Value::as_bool) == Some(true) {
        args.push("-i".into());
    }
    if input.get("multiline").and_then(Value::as_bool) == Some(true) {
        args.push("-U".into());
    }
    args.push("--".into());
    args.push(path_or_current(input));
    Some(parse("rg", &args))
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

/// The files that a Codex or OpenCode patch adds, changes, deletes or moves to.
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

fn writes_mirror(mirror: &Mirror, cwd: &Path, paths: Vec<String>) -> bool {
    !paths.is_empty() && mirror.covers(cwd, &parse("cat", &paths))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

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

    #[test]
    fn output_redirected_through_a_variable_from_inside_the_mirror_is_not_a_write_to_it() {
        for command in [
            "S=/tmp/s; cd ~/cgcode/github.com/acme && ast-grep run -p 'a' . > $S/hits 2>$S/err",
            "cd ~/cgcode/github.com/acme && rg a . > $OUT/hits",
        ] {
            assert!(
                matches!(
                    verdict("Bash", json!({ "command": command })),
                    Verdict::Fill(_)
                ),
                "{command}"
            );
        }
    }

    #[test]
    fn a_loop_over_repositories_searches_every_repository_of_the_owner_in_every_language() {
        let command = "cd ~/cgcode/github.com/acme && for r in */; do for l in ts js; do \
            n=$(ast-grep run -p 'console.log($$$)' -l $l \"$PWD/$r\" | wc -l); done; done";
        let Verdict::Fill(fills) = verdict("Bash", json!({ "command": command })) else {
            panic!("{command}");
        };
        let search = fills
            .iter()
            .find(|fill| fill.tool == "ast-grep")
            .expect("the ast-grep inside the loop is filled");
        assert_eq!(
            search.invocation.operands,
            ["/home/me/cgcode/github.com/acme"]
        );
        assert!(matches!(
            &search.invocation.need,
            Need::Search(Query::Rule {
                languages: None,
                ..
            })
        ));
    }

    #[test]
    fn a_pattern_held_in_a_variable_fetches_every_file() {
        let Verdict::Fill(fills) = verdict(
            "Bash",
            json!({ "command": "rg \"$PATTERN\" ~/cgcode/github.com/acme/web" }),
        ) else {
            panic!();
        };
        assert_eq!(fills[0].invocation.need, Need::Everything);
    }

    #[test]
    fn shell_commands_that_change_the_mirror_are_denied() {
        for command in [
            "rm -rf ~/cgcode/github.com/acme/web",
            "sed -i s/a/b/ ~/cgcode/github.com/acme/web/a.ts",
            "find ~/cgcode/github.com/acme -name '*.ts' -delete",
            "ast-grep -p 'a' -r 'b' -U ~/cgcode/github.com/acme/web",
            "cp a.ts ~/cgcode/github.com/acme/web/a.ts",
            "echo x > ~/cgcode/github.com/acme/web/a.ts",
        ] {
            assert!(
                matches!(
                    verdict("Bash", json!({ "command": command })),
                    Verdict::Deny(_)
                ),
                "{command}"
            );
        }
        assert!(matches!(
            verdict(
                "Bash",
                json!({"command": "cp ~/cgcode/github.com/acme/web/a.ts ./a.ts && sed -i s/a/b/ a.ts"})
            ),
            Verdict::Fill(_)
        ));
    }

    #[test]
    fn a_shell_wildcard_lists_its_directory_before_the_command() {
        let fills = filled(verdict(
            "Bash",
            json!({"command": "cat ~/cgcode/github.com/acme/web/src/*.ts"}),
        ));
        assert_eq!(fills[0].1, ["/home/me/cgcode/github.com/acme/web/src"]);
        assert_eq!(fills[1].1, ["/home/me/cgcode/github.com/acme/web/src/*.ts"]);
    }

    #[test]
    fn expanding_a_wildcard_reads_the_paths_it_matches() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a.ts", "b.ts", "c.md"] {
            std::fs::write(dir.path().join(name), "").unwrap();
        }
        let mut fill = Fill::new(dir.path(), "cat", parse("cat", &["*.ts".into()]));
        fill.globs = vec!["*.ts".into()];
        expand_globs(&mut fill);
        let names: Vec<_> = fill
            .invocation
            .operands
            .iter()
            .map(|path| {
                Path::new(path)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, ["a.ts", "b.ts"]);
    }

    #[test]
    fn input_redirections_are_reads() {
        let fills = filled(verdict(
            "Bash",
            json!({"command": "wc -l < ~/cgcode/github.com/acme/web/a.ts"}),
        ));
        assert_eq!(fills[0].1, ["/home/me/cgcode/github.com/acme/web/a.ts"]);
    }

    #[test]
    fn opencode_patches_to_the_mirror_are_denied() {
        assert!(matches!(
            verdict(
                "apply_patch",
                json!({"patchText": "*** Begin Patch\n*** Add File: /home/me/cgcode/github.com/acme/web/b.ts\n+x\n*** End Patch"})
            ),
            Verdict::Deny(_)
        ));
    }

    #[test]
    fn fills_name_the_program_or_the_agent_tool() {
        let Verdict::Fill(fills) = verdict(
            "Bash",
            json!({"command": "rg x ~/cgcode/github.com/acme/web"}),
        ) else {
            panic!("expected a fill")
        };
        assert_eq!(fills[0].tool, "rg");
        let Verdict::Fill(fills) = verdict(
            "Read",
            json!({"file_path": "/home/me/cgcode/github.com/acme/web/a.ts"}),
        ) else {
            panic!("expected a fill")
        };
        assert_eq!(fills[0].tool, "builtin:Read");
    }
}
