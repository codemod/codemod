//! Runs a search tool on each page of files as the mirror fills, the way the tool would print
//! them while it walks a directory: output starts with the first page, and the fill stops once
//! nobody reads the output any more.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

use anyhow::{Context, Result};

use crate::mirror::Sink;
use crate::tools::{Filter, Stream};

/// grep and ripgrep exit with 1 for "no match" and 2 for trouble.
const EXIT_NO_MATCH: i32 = 1;
const EXIT_TROUBLE: i32 = 2;

pub struct Streamer {
    program: String,
    /// The tool's arguments without its operands.
    args: Vec<String>,
    stream: Stream,
    /// Each operand as the tool was given it, with the absolute path it names.
    operands: Vec<(String, PathBuf)>,
    /// The directory the tool searches when it was given no operand.
    cwd: PathBuf,
    running: Option<Child>,
    matched: bool,
    trouble: bool,
    /// Nobody reads the output any more.
    closed: bool,
}

impl Streamer {
    pub fn new(program: &str, args: &[String], stream: Stream, cwd: &Path) -> Self {
        let operands = stream
            .positions
            .iter()
            .filter_map(|&at| args.get(at))
            .map(|operand| (operand.clone(), normalize(&cwd.join(operand))))
            .collect();
        let args = args
            .iter()
            .enumerate()
            .filter(|(at, _)| !stream.positions.contains(at))
            .map(|(_, arg)| arg.clone())
            .collect();
        Self {
            program: program.to_owned(),
            args,
            stream,
            operands,
            cwd: cwd.to_path_buf(),
            running: None,
            matched: false,
            trouble: false,
            closed: false,
        }
    }

    /// Runs the tool on `paths`, written as it is to name them, once the run before has ended.
    /// Returns false, without running it, when the tool needs no more.
    pub fn run(&mut self, paths: Vec<String>) -> Result<bool> {
        if !self.wait()? {
            return Ok(false);
        }
        if paths.is_empty() {
            return Ok(true);
        }
        let mut args = self.stream.prefix.clone();
        args.extend(self.args.iter().cloned());
        if !self.args.iter().any(|arg| arg == "--") {
            args.push("--".into());
        }
        args.extend(paths);
        let child = Command::new(&self.program)
            .args(&args)
            .stdin(Stdio::null())
            .spawn()
            .with_context(|| format!("cannot run {}", self.program))?;
        self.running = Some(child);
        Ok(true)
    }

    /// Waits for the last run and returns the exit code of the whole search.
    pub fn finish(mut self) -> Result<i32> {
        self.wait()?;
        Ok(if self.trouble {
            EXIT_TROUBLE
        } else if self.matched {
            0
        } else {
            EXIT_NO_MATCH
        })
    }

    /// Waits for the running tool, if any. Returns whether it is worth running again.
    fn wait(&mut self) -> Result<bool> {
        if let Some(mut child) = self.running.take() {
            let status = child.wait()?;
            self.record(status);
        }
        self.closed = self.closed || stdout_closed();
        Ok(!self.closed && !(self.stream.quiet && self.matched))
    }

    fn record(&mut self, status: ExitStatus) {
        match status.code() {
            Some(0) => self.matched = true,
            Some(EXIT_NO_MATCH) => {}
            Some(_) => self.trouble = true,
            // grep dies of SIGPIPE when its reader goes away; ripgrep exits with 0.
            None => self.closed = true,
        }
    }

    /// The operand `path` is below and its path relative to it, or `None` below the current
    /// directory when the tool was given no operand.
    fn locate(&self, path: &Path) -> Option<(Option<usize>, String)> {
        let relative = |base: &Path| {
            let rest = path.strip_prefix(base).ok()?;
            rest.to_str().map(String::from)
        };
        if self.operands.is_empty() {
            return relative(&self.cwd).map(|rest| (None, rest));
        }
        self.operands
            .iter()
            .enumerate()
            .find_map(|(index, (_, base))| relative(base).map(|rest| (Some(index), rest)))
    }

    /// `relative` written as the tool would write it below `operand`.
    fn name(&self, operand: Option<usize>, relative: &str) -> String {
        let Some(index) = operand else {
            return if relative.is_empty() {
                ".".into()
            } else {
                relative.into()
            };
        };
        let given = &self.operands[index].0;
        if relative.is_empty() {
            given.clone()
        } else if given.ends_with('/') {
            format!("{given}{relative}")
        } else {
            format!("{given}/{relative}")
        }
    }

    /// The paths below one operand that the tool would search had it walked that directory.
    fn filter(&self, relatives: Vec<String>) -> Vec<String> {
        match &self.stream.filter {
            Filter::All => relatives,
            Filter::Visible => relatives
                .into_iter()
                .filter(|relative| !relative.split('/').any(|part| part.starts_with('.')))
                .collect(),
            Filter::Ripgrep(options) => match ripgrep_files(&self.program, options, &relatives) {
                Some(listed) => relatives
                    .into_iter()
                    .filter(|relative| listed.contains(relative))
                    .collect(),
                // Without the list, every file is searched: more output, never less.
                None => relatives,
            },
        }
    }
}

impl Sink for Streamer {
    fn found(&mut self, paths: &[PathBuf]) -> Result<bool> {
        let mut below: BTreeMap<Option<usize>, Vec<String>> = BTreeMap::new();
        let mut elsewhere = Vec::new();
        for path in paths {
            match self.locate(path) {
                Some((operand, relative)) => below.entry(operand).or_default().push(relative),
                None => elsewhere.push(path.display().to_string()),
            }
        }
        let mut names = elsewhere;
        for (operand, relatives) in below {
            for relative in self.filter(relatives) {
                names.push(self.name(operand, &relative));
            }
        }
        self.run(names)
    }

    fn operand(&mut self, path: &Path) -> Result<bool> {
        let name = match self.locate(path) {
            Some((operand, relative)) => self.name(operand, &relative),
            None => path.display().to_string(),
        };
        self.run(vec![name])
    }
}

/// Which of `relatives` `rg --files` with `options` lists, from empty files laid out the same way
/// in a scratch directory: ripgrep searches every file it is given, whatever its globs, types and
/// hidden-file rules say.
fn ripgrep_files(
    program: &str,
    options: &[String],
    relatives: &[String],
) -> Option<BTreeSet<String>> {
    let scratch = tempdir()?;
    let listed = (|| {
        for relative in relatives {
            let path = scratch.join(relative);
            fs::create_dir_all(path.parent()?).ok()?;
            fs::write(&path, b"").ok()?;
        }
        let output = Command::new(program)
            .args(["--files", "--no-config"])
            .args(options)
            .current_dir(&scratch)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        // 1 is ripgrep's "listed nothing".
        if !matches!(output.status.code(), Some(0 | 1)) {
            return None;
        }
        Some(
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|line| line.trim_start_matches("./").to_owned())
                .collect(),
        )
    })();
    fs::remove_dir_all(&scratch).ok();
    listed
}

fn tempdir() -> Option<PathBuf> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "codemod-proxy-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).ok()?;
    Some(path)
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether the reader of this process's output went away, as at the end of `| head`. ripgrep
/// exits successfully when that happens, so its exit code cannot tell.
#[cfg(unix)]
fn stdout_closed() -> bool {
    let mut descriptor = libc::pollfd {
        fd: libc::STDOUT_FILENO,
        events: libc::POLLOUT,
        revents: 0,
    };
    // SAFETY: one valid pollfd, and a zero timeout.
    let ready = unsafe { libc::poll(&mut descriptor, 1, 0) };
    // Linux reports a pipe without a reader as POLLERR, macOS as POLLHUP.
    ready > 0 && descriptor.revents & (libc::POLLERR | libc::POLLHUP) != 0
}

#[cfg(not(unix))]
fn stdout_closed() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn streamer(line: &str, cwd: &str) -> Streamer {
        let args: Vec<String> = line.split(' ').map(String::from).collect();
        let stream = crate::tools::stream("rg", &args).unwrap();
        Streamer::new("rg", &args, stream, Path::new(cwd))
    }

    #[test]
    fn files_are_named_as_the_tool_names_them_below_the_operand_it_was_given() {
        let streamer = streamer("-n foo /data/m/ ../m/b", "/home/u/w");
        let name = |path: &str| {
            let (operand, relative) = streamer.locate(Path::new(path)).unwrap();
            streamer.name(operand, &relative)
        };
        assert_eq!(name("/data/m/a/x.ts"), "/data/m/a/x.ts");
        assert_eq!(name("/home/u/m/b/y.ts"), "../m/b/y.ts");
        assert_eq!(name("/home/u/m/b"), "../m/b");
    }

    #[test]
    fn without_an_operand_files_are_named_from_the_current_directory() {
        let streamer = streamer("foo", "/m/github.com");
        let (operand, relative) = streamer
            .locate(Path::new("/m/github.com/a/b/x.ts"))
            .unwrap();
        assert_eq!(streamer.name(operand, &relative), "a/b/x.ts");
    }

    #[test]
    fn ripgrep_keeps_only_the_files_its_globs_types_and_hidden_rules_allow() {
        if Command::new("rg").arg("--version").output().is_err() {
            return;
        }
        let options: Vec<String> = ["-t", "ts", "-g", "!*.d.ts"].map(String::from).to_vec();
        let relatives: Vec<String> = ["a/x.ts", "a/x.d.ts", "a/y.js", "a/.github/z.ts"]
            .map(String::from)
            .to_vec();
        let listed = ripgrep_files("rg", &options, &relatives).unwrap();
        assert_eq!(listed, BTreeSet::from(["a/x.ts".to_owned()]));
    }
}
