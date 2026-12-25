//! Exercise native inquire input through real Unix ptys. Keep exactly
//! one master descriptor so closing it actually hangs up the tty.
#![cfg(unix)]

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, Once};
use std::time::{Duration, Instant};

const REPORT: &str = "View results in the browser?";
const WAIT: Duration = Duration::from_secs(8);
// Serialize openpty/fcntl against spawn so no test inherits another's master.
static SPAWN: Mutex<()> = Mutex::new(());

struct Pty {
    master: File,
    slave: File,
}

impl Pty {
    fn open() -> Self {
        let _guard = SPAWN.lock().unwrap_or_else(|e| e.into_inner());
        let (mut master, mut slave) = (-1, -1);
        let mut size = libc::winsize {
            ws_row: 24,
            ws_col: 100,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: openpty initializes the two descriptors; size is valid.
        #[allow(clippy::unnecessary_mut_passed)]
        let rc = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        };
        assert_eq!(rc, 0, "{}", io::Error::last_os_error());
        // SAFETY: both descriptors are new and owned by this test.
        let pty = unsafe {
            Self {
                master: File::from_raw_fd(master),
                slave: File::from_raw_fd(slave),
            }
        };
        for fd in [&pty.master, &pty.slave] {
            // SAFETY: mark only our pty descriptors close-on-exec.
            assert_ne!(
                unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) },
                -1
            );
        }
        pty
    }
}

fn termios(tty: &File) -> libc::termios {
    let mut attrs = std::mem::MaybeUninit::uninit();
    // SAFETY: tcgetattr initializes attrs on success.
    assert_eq!(
        unsafe { libc::tcgetattr(tty.as_raw_fd(), attrs.as_mut_ptr()) },
        0
    );
    unsafe { attrs.assume_init() }
}

struct Run {
    child: Child,
    master: Option<File>,
}

// Darwin's poll() can miss readable pty masters. Keep draining even after
// the prompt, since a small tty output buffer can otherwise block exit.
fn drain(master: &mut File, output: &mut Vec<u8>) {
    let fd = master.as_raw_fd();
    assert!((fd as usize) < libc::FD_SETSIZE);
    let mut timeout = libc::timeval {
        tv_sec: 0,
        tv_usec: 20_000,
    };
    // SAFETY: fd fits in the initialized set and select only borrows it.
    let ready = unsafe {
        let mut read: libc::fd_set = std::mem::zeroed();
        libc::FD_SET(fd, &mut read);
        libc::select(
            fd + 1,
            &mut read,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut timeout,
        )
    };
    if ready > 0 {
        let mut buffer = [0; 8192];
        match master.read(&mut buffer) {
            Ok(count) => output.extend_from_slice(&buffer[..count]),
            // A pty may report EIO instead of EOF as its owner exits.
            Err(error) if error.raw_os_error() == Some(libc::EIO) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => panic!("reading pty: {error}"),
        }
    } else if ready < 0 {
        assert_eq!(
            io::Error::last_os_error().kind(),
            io::ErrorKind::Interrupted
        );
    }
}

impl Run {
    fn master(&mut self) -> &mut File {
        self.master.as_mut().expect("the pty is still open")
    }

    fn hangup(&mut self) {
        drop(self.master.take());
    }

    fn expect_prompt(&mut self, question: &str) {
        let deadline = Instant::now() + WAIT;
        let mut output = Vec::new();
        while !String::from_utf8_lossy(&output).contains(question) {
            assert!(
                Instant::now() < deadline,
                "waiting for {question}: {}",
                String::from_utf8_lossy(&output)
            );
            drain(self.master(), &mut output);
        }
        // Reaching the output happens just before crossterm starts reading.
        // Don't close earlier: the old backend sometimes returned an error
        // during initialization instead of hitting the read loop.
        std::thread::sleep(Duration::from_millis(200));
    }

    fn signal(&self, signal: libc::c_int) {
        // SAFETY: signal only the owned, unreaped test child.
        assert_eq!(unsafe { libc::kill(self.child.id() as _, signal) }, 0);
    }

    fn expect_exit(&mut self, status: i32, scenario: &str) -> Vec<u8> {
        let mut output = Vec::new();
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(result) = self.child.try_wait().unwrap() {
                assert_eq!(result.code(), Some(status), "{scenario}: {result}");
                return output;
            }
            assert!(Instant::now() < deadline, "{scenario}: CLI didn't exit");
            if let Some(fd) = &mut self.master {
                drain(fd, &mut output);
            } else {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        // macOS can block exit on buffered tty output. Close the master even
        // when an assertion failed before we could drain it.
        self.hangup();
        // The child leads its own process group (setsid): end what it started
        // too, so that a failure leaves nothing behind.
        // SAFETY: the group is this test's.
        unsafe { libc::kill(-(self.child.id() as libc::pid_t), libc::SIGKILL) };
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Fixture {
    root: tempfile::TempDir,
    target: PathBuf,
}

impl Fixture {
    fn new(source: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("a.ts"), "const a = 1;\n").unwrap();
        fs::write(root.path().join("workflow.ts"), source).unwrap();
        let fixture = Self { root, target };
        // macOS may verify a newly linked executable on its first launch.
        // Keep this outside every prompt and shutdown deadline.
        static WARM_UP: Once = Once::new();
        WARM_UP.call_once(|| {
            let output = fixture.command().arg("--version").output().unwrap();
            assert!(output.status.success(), "{output:?}");
        });
        fixture
    }

    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_codemod"));
        cmd.current_dir(self.root.path())
            .env("HOME", self.root.path())
            .env("XDG_CONFIG_HOME", self.root.path().join(".config"))
            .env("CODEMOD_RUN_STORE_DIR", self.root.path().join("runs"))
            .env("CODEMOD_NO_AUTO_UPDATE", "1")
            .env("DISABLE_ANALYTICS", "true")
            .env("TERM", "xterm-256color")
            .env_remove("CODEMOD_LAUNCHER")
            .env_remove("CI");
        cmd
    }

    fn workflow(&self) -> Command {
        let mut cmd = self.command();
        cmd.args([
            "workflow",
            "run",
            "--allow-dirty",
            "-w",
            "workflow.ts",
            "--target",
            "target",
        ]);
        cmd
    }

    fn pid(&self, path: &str) -> libc::pid_t {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(pid) = fs::read_to_string(self.root.path().join(path))
                .ok()
                .and_then(|pid| pid.trim().parse().ok())
            {
                return pid;
            }
            assert!(Instant::now() < deadline, "{path} was not written");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn pid_of(&self, run: &mut Run, path: &str) -> libc::pid_t {
        let deadline = Instant::now() + WAIT;
        while !fs::read_to_string(self.root.path().join(path)).is_ok_and(|s| s.ends_with('\n')) {
            assert!(Instant::now() < deadline, "{path} was not written");
            drain(run.master(), &mut Vec::new());
        }
        self.pid(path)
    }

    fn text(&self) -> String {
        fs::read_to_string(self.target.join("a.ts")).unwrap()
    }
}

fn assert_reaped(pid: libc::pid_t) {
    // SAFETY: signal 0 probes the PID recorded by this test without
    // delivering a signal.
    assert_eq!(
        unsafe { libc::kill(pid, 0) },
        -1,
        "child {pid} is still running"
    );
    assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
}

fn spawn(
    mut command: Command,
    input: Option<&File>,
    output: &File,
    master: File,
    controlling_tty: bool,
    ignore_hangup: bool,
) -> Run {
    let _guard = SPAWN.lock().unwrap_or_else(|e| e.into_inner());
    let stderr = Stdio::from(output.try_clone().unwrap());
    command
        .stdin(input.map_or_else(Stdio::null, |fd| fd.try_clone().unwrap().into()))
        .stdout(output.try_clone().unwrap())
        .stderr(stderr);
    // SAFETY: only async-signal-safe operations in the forked child.
    unsafe {
        command.pre_exec(move || {
            if libc::setsid() == -1
                || controlling_tty
                    && libc::ioctl(libc::STDERR_FILENO, libc::TIOCSCTTY as _, 0) == -1
                || ignore_hangup && libc::signal(libc::SIGHUP, libc::SIG_IGN) == libc::SIG_ERR
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Run {
        child: command.spawn().unwrap(),
        master: Some(master),
    }
}

const WRITE: &str = r#"
import { step, forEachFile } from "codemod/workflow";
export default async function main() {
  await step("Write", forEachFile("*.ts", file => file.write(file.text + "// edited\n")));
}
"#;

#[test]
fn closing_the_report_terminal_keeps_the_completed_status() {
    for (controlling, ignore, split) in [
        (true, false, false),
        (true, true, false),
        (false, false, false),
        (false, false, true),
    ] {
        let fixture = Fixture::new(WRITE);
        let Pty { master, slave } = Pty::open();
        let input = split.then(Pty::open);
        let stdin = input.as_ref().map_or(&slave, |p| &p.slave);
        let mut run = spawn(
            fixture.workflow(),
            Some(stdin),
            &slave,
            master,
            controlling,
            ignore,
        );
        run.expect_prompt(REPORT);
        assert!(fixture.text().ends_with("// edited\n"));
        if split {
            // Stdin hangs up while stdout and stderr are still a terminal.
            drop(input);
            run.expect_exit(0, "stdin-only hangup");
            assert!(termios(run.master()).c_lflag & libc::ICANON != 0);
        } else {
            run.hangup();
            run.expect_exit(
                0,
                &format!("hangup: controlling={controlling}, ignored={ignore}"),
            );
        }
    }
}

#[test]
fn report_signals_restore_the_terminal_and_keep_the_completed_status() {
    for signal in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT] {
        let fixture = Fixture::new(WRITE);
        let Pty { master, slave } = Pty::open();
        let original = termios(&master);
        let mut run = spawn(
            fixture.workflow(),
            Some(&slave),
            &slave,
            master,
            true,
            false,
        );
        run.expect_prompt(REPORT);
        assert_eq!(termios(run.master()).c_lflag & libc::ICANON, 0);
        run.signal(signal);
        run.expect_exit(0, &format!("report signal {signal}"));
        let restored = termios(run.master());
        assert_eq!(restored.c_lflag, original.c_lflag);
        assert_eq!(restored.c_iflag, original.c_iflag);
        assert_eq!(restored.c_oflag, original.c_oflag);
        assert_eq!(restored.c_cc, original.c_cc);
    }
}

#[test]
fn stdin_at_eof_does_not_ask_even_with_terminal_output() {
    let fixture = Fixture::new(WRITE);
    let Pty { master, slave } = Pty::open();
    let mut run = spawn(fixture.workflow(), None, &slave, master, true, false);
    let mut log = run.expect_exit(0, "stdin is /dev/null");
    drop(slave);
    // A pty can end with EIO rather than EOF.
    let _ = run.master().read_to_end(&mut log);
    assert!(!String::from_utf8_lossy(&log).contains(REPORT));
    assert!(fixture.text().ends_with("// edited\n"));
}

#[test]
fn interrupted_workflow_approval_never_runs_the_next_step() {
    let source = WRITE
        .replace(
            r#"  await step("Write""#,
            r#"  await step(approval("May this workflow write?"));
  await step("Write""#,
        )
        .replace("{ step, forEachFile }", "{ step, approval, forEachFile }");
    for signal in [None, Some(libc::SIGTERM), Some(libc::SIGINT)] {
        let fixture = Fixture::new(&source);
        let Pty { master, slave } = Pty::open();
        let original = termios(&master);
        let mut run = spawn(
            fixture.workflow(),
            Some(&slave),
            &slave,
            master,
            false,
            false,
        );
        run.expect_prompt("May this workflow write?");
        if let Some(signal) = signal {
            run.signal(signal);
            run.expect_exit(130, "signal at an approval");
            assert_eq!(termios(run.master()).c_lflag, original.c_lflag);
        } else {
            run.hangup();
            run.expect_exit(130, "hangup at an approval");
        }
        assert_eq!(fixture.text(), "const a = 1;\n");
    }
}

#[test]
fn closing_an_approval_stops_a_command_already_running_in_parallel() {
    let fixture = Fixture::new(
        r#"
import { step, shell, approval } from "codemod/workflow";
export default async function main() {
  const busy = step("Busy", shell("echo $$ > busy.pid; exec sleep 20"));
  await step("Wait for the command", shell("i=0; while test \"$i\" -lt 100; do test -s busy.pid && exit 0; i=$((i + 1)); sleep 0.02; done; exit 1"));
  await step(approval("May the workflow continue?"));
  await busy;
  await step("Unexpected write", shell("touch unexpectedly-approved"));
}
"#,
    );
    let Pty { master, slave } = Pty::open();
    let mut command = fixture.workflow();
    command.arg("--approve=shell");
    let mut run = spawn(command, Some(&slave), &slave, master, false, false);
    run.expect_prompt("May the workflow continue?");
    let pid = fixture.pid_of(&mut run, "target/busy.pid");
    run.hangup();
    run.expect_exit(130, "hangup with a parallel command");
    assert!(!fixture.target.join("unexpectedly-approved").exists());
    assert_reaped(pid);
}

#[test]
fn answering_a_live_prompt_still_works() {
    let fixture = Fixture::new(WRITE);
    let Pty { master, slave } = Pty::open();
    let original = termios(&master);
    let mut run = spawn(
        fixture.workflow(),
        Some(&slave),
        &slave,
        master,
        true,
        false,
    );
    run.expect_prompt(REPORT);
    run.master().write_all(b"n\r").unwrap();
    run.expect_exit(0, "no to the report");
    assert_eq!(termios(run.master()).c_lflag, original.c_lflag);
}

#[derive(Clone, Copy, Debug)]
enum Loss {
    Close,
    /// Not the process's controlling terminal, so no SIGHUP comes with it.
    CloseWithoutHangup,
    Signal(libc::c_int),
}

const LOSSES: [Loss; 5] = [
    Loss::Close,
    Loss::CloseWithoutHangup,
    Loss::Signal(libc::SIGHUP),
    Loss::Signal(libc::SIGTERM),
    Loss::Signal(libc::SIGINT),
];

fn start(command: Command, controlling_tty: bool) -> Run {
    let Pty { master, slave } = Pty::open();
    spawn(
        command,
        Some(&slave),
        &slave,
        master,
        controlling_tty,
        false,
    )
}

impl Loss {
    fn start(self, command: Command) -> Run {
        start(command, !matches!(self, Loss::CloseWithoutHangup))
    }

    fn happen(self, run: &mut Run) {
        match self {
            Loss::Close | Loss::CloseWithoutHangup => run.hangup(),
            Loss::Signal(signal) => run.signal(signal),
        }
    }
}

/// Make the target a repository with uncommitted changes, which is asked
/// about without `--allow-dirty`.
fn make_dirty(fixture: &Fixture) {
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&fixture.target)
        .status();
    assert!(init.unwrap().success());
}

/// `workflow run` of the fixture, without a key any AI prompt could use.
fn run_of(fixture: &Fixture, args: &[&str]) -> Command {
    let mut command = fixture.command();
    command
        .args(["workflow", "run", "-w", "workflow.ts", "--target", "target"])
        .args(args);
    for key in ["TYPESAFE_API_KEY", "DECISION_API_KEY", "OPENAI_API_KEY"] {
        command.env_remove(key);
    }
    command
}

fn workflow_of(body: &str) -> String {
    format!(
        r#"
import {{ step, choose, approval, shell, forEachFile }} from "codemod/workflow";
import {{ ask, yesNo }} from "codemod/ai";
export default async function main() {{
  {body}
}}
"#
    )
}

const CHOOSE: &str = r#"const picked = await step("Ask", choose("Which one?", ["a", "b", "zebra"], { default: "zebra" }));"#;
const WRITE_STEP: &str =
    r#"await step(forEachFile("*.ts", file => file.write(file.text + "// edited\n")));"#;
const ASK_STEP: &str =
    r#"await step(forEachFile("*.ts", file => ask(file, { questions: { ok: yesNo("ok?") } })));"#;

/// Losing the person at `question` cancels the run, and nothing after it
/// runs.
fn cancels_the_run(body: &str, question: &str, args: &[&str]) {
    for loss in LOSSES {
        let fixture = Fixture::new(&workflow_of(&format!("{body}\n  {WRITE_STEP}")));
        make_dirty(&fixture);
        let mut run = loss.start(run_of(&fixture, args));
        run.expect_prompt(question);
        loss.happen(&mut run);
        run.expect_exit(130, &format!("{question} {loss:?}"));
        assert_eq!(fixture.text(), "const a = 1;\n", "{question} {loss:?}");
    }
}

#[test]
fn losing_the_person_at_choose_cancels_the_run() {
    cancels_the_run(CHOOSE, "Which one?", &["--allow-dirty"]);
}

#[test]
fn losing_the_person_at_an_approval_cancels_the_run() {
    cancels_the_run(
        r#"await step(approval("May it go on?"));"#,
        "May it go on?",
        &["--allow-dirty"],
    );
}

#[test]
fn losing_the_person_at_a_command_confirmation_cancels_the_run() {
    cancels_the_run(
        r#"await step(shell("echo ran-it"));"#,
        "ran-it",
        &["--allow-dirty"],
    );
}

#[test]
fn losing_the_person_at_the_dirty_target_question_cancels_the_run() {
    cancels_the_run("", "proceed", &[]);
}

#[test]
fn losing_the_person_at_the_ai_consent_cancels_the_run() {
    cancels_the_run(ASK_STEP, "Allow it?", &["--allow-dirty"]);
}

#[test]
fn losing_the_person_at_the_ai_key_cancels_the_run() {
    cancels_the_run(ASK_STEP, "API key:", &["--allow-dirty", "--allow-ai"]);
}

/// Get past the launcher's setup screen, whose last row starts the run.
fn start_from_launcher(run: &mut Run) {
    run.expect_prompt("Start run");
    for _ in 0..8 {
        run.master().write_all(b"\x1b[B").unwrap();
        drain(run.master(), &mut Vec::new());
    }
    run.master().write_all(b"\r").unwrap();
}

#[test]
fn losing_the_person_in_the_launcher_cancels_the_run() {
    for loss in LOSSES {
        let fixture = Fixture::new(&workflow_of(CHOOSE));
        let mut command = run_of(&fixture, &["--allow-dirty"]);
        command.env("CODEMOD_LAUNCHER", "1");
        let mut run = loss.start(command);
        start_from_launcher(&mut run);
        run.expect_prompt("zebra");
        loss.happen(&mut run);
        run.expect_exit(130, &format!("launcher {loss:?}"));
    }
}

/// A step that has changed a file, so that a run may offer its report.
fn edits_then(body: &str) -> String {
    workflow_of(&format!("{WRITE_STEP}\n  {body}"))
}

fn in_launcher(fixture: &Fixture) -> Command {
    let mut command = run_of(fixture, &["--allow-dirty"]);
    command.env("CODEMOD_LAUNCHER", "1");
    command
}

/// The rest of what the CLI wrote before it exited with `status`.
fn last_words(run: &mut Run, status: i32, scenario: &str) -> String {
    let mut output = run.expect_exit(status, scenario);
    if run.master.is_some() {
        for _ in 0..3 {
            drain(run.master(), &mut output);
        }
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn assert_ended_without_asking(output: &str, loss: Loss, scenario: &str) {
    assert!(!output.contains(REPORT), "{scenario}: {output}");
    if matches!(loss, Loss::Signal(_)) {
        assert!(
            output.contains("workflow resume --id"),
            "{scenario}: {output}"
        );
    }
}

/// Files were changed, but whoever stopped the run this way is not there to
/// say whether to open its report.
#[test]
fn a_run_stopped_in_the_launcher_does_not_offer_its_report() {
    for loss in LOSSES {
        let scenario = format!("launcher, {loss:?}");
        let fixture = Fixture::new(&edits_then(CHOOSE));
        let mut run = loss.start(in_launcher(&fixture));
        start_from_launcher(&mut run);
        run.expect_prompt("zebra");
        assert!(fixture.text().ends_with("// edited\n"));
        loss.happen(&mut run);
        let output = last_words(&mut run, 130, &scenario);
        assert_ended_without_asking(&output, loss, &scenario);
    }
}

#[test]
fn a_second_signal_in_the_launcher_changes_nothing() {
    for signal in [libc::SIGTERM, libc::SIGHUP] {
        let fixture = Fixture::new(&edits_then(CHOOSE));
        let mut run = start(in_launcher(&fixture), true);
        start_from_launcher(&mut run);
        run.expect_prompt("zebra");
        run.signal(signal);
        std::thread::sleep(Duration::from_secs(1));
        // Not reaped yet, so this can't reach another process.
        run.signal(signal);
        let scenario = format!("launcher, twice {signal}");
        let output = last_words(&mut run, 130, &scenario);
        assert_ended_without_asking(&output, Loss::Signal(signal), &scenario);
    }
}

/// The same without the launcher, while a step runs. `--report` must not
/// start its server either: that would wait for one more signal.
#[test]
fn a_run_stopped_during_a_step_does_not_offer_its_report() {
    let source = edits_then(r#"await step(shell("echo $$ > busy.pid; exec sleep 20"));"#);
    for report in [&[][..], &["--report"][..]] {
        for loss in [
            Loss::Close,
            Loss::Signal(libc::SIGHUP),
            Loss::Signal(libc::SIGTERM),
        ] {
            let scenario = format!("during a step, {report:?} {loss:?}");
            let fixture = Fixture::new(&source);
            let mut command = run_of(&fixture, &["--allow-dirty", "--approve=shell"]);
            // Nothing may open a browser, should the server start.
            command.args(report).env("PATH", "/usr/bin:/bin");
            let mut run = loss.start(command);
            let pid = fixture.pid_of(&mut run, "target/busy.pid");
            loss.happen(&mut run);
            let output = last_words(&mut run, 130, &scenario);
            assert_ended_without_asking(&output, loss, &scenario);
            assert_reaped(pid);
        }
    }
}

/// Once the run has finished there is nothing to stop but the launcher: it
/// closes at the first signal, with the run's own status.
#[test]
fn losing_the_person_at_the_finished_launcher_closes_it() {
    let ends = [
        ("", " done ", 0),
        (r#"throw new Error("no");"#, " failed ", 1),
    ];
    for (body, shown, status) in ends {
        for loss in LOSSES {
            let scenario = format!("finished launcher,{shown}{loss:?}");
            let fixture = Fixture::new(&edits_then(body));
            let mut run = loss.start(in_launcher(&fixture));
            start_from_launcher(&mut run);
            run.expect_prompt(shown);
            loss.happen(&mut run);
            let output = last_words(&mut run, status, &scenario);
            assert!(!output.contains(REPORT), "{scenario}: {output}");
        }
    }
}

/// A person who is there is still asked: after a normal end, and after a
/// stop they made themselves.
#[test]
fn a_person_is_still_offered_the_report() {
    let fixture = Fixture::new(&edits_then(""));
    let mut run = start(in_launcher(&fixture), true);
    start_from_launcher(&mut run);
    run.expect_prompt(" done ");
    run.master().write_all(b"q").unwrap();
    run.expect_prompt(REPORT);
    run.master().write_all(b"n\r").unwrap();
    run.expect_exit(0, "launcher, normal end");

    let fixture = Fixture::new(&edits_then(CHOOSE));
    let mut run = start(in_launcher(&fixture), true);
    start_from_launcher(&mut run);
    run.expect_prompt("zebra");
    run.master().write_all(b"\x03").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    run.master().write_all(b"y").unwrap();
    run.expect_prompt(REPORT);
    run.master().write_all(b"n\r").unwrap();
    run.expect_exit(130, "launcher, confirmed Ctrl-C");

    // Ctrl-C during a step; a second one ends the question.
    let fixture = Fixture::new(&edits_then(
        r#"await step(shell("echo $$ > busy.pid; exec sleep 20"));"#,
    ));
    let mut run = start(
        run_of(&fixture, &["--allow-dirty", "--approve=shell"]),
        true,
    );
    fixture.pid_of(&mut run, "target/busy.pid");
    run.master().write_all(b"\x03").unwrap();
    run.expect_prompt(REPORT);
    run.master().write_all(b"\x03").unwrap();
    run.expect_exit(130, "Ctrl-C during a step, then at the question");
}

/// Outside a run there is nothing to stop: a signal ends the process as
/// usual, and so must a terminal that closes without one.
#[test]
fn prompts_outside_a_run_end_with_the_terminal() {
    let jssg = ["jssg", "run", "transform.ts", "--language", "ts"];
    let jssg = [&jssg[..], &["--target", "target"]].concat();
    let capability = [&jssg[..], &["--allow-dirty", "--allow-child-process"]].concat();
    let kinds: [(&[&str], &str); 4] = [
        (&[], "What would you like to do?"),
        (&["init"], "Project directory:"),
        (&jssg, "proceed"),
        (&capability, "Security Notice"),
    ];
    for (args, question) in kinds {
        for loss in LOSSES {
            let fixture = Fixture::new(WRITE);
            make_dirty(&fixture);
            fs::write(
                fixture.root.path().join("transform.ts"),
                "export default () => null;\n",
            )
            .unwrap();
            let mut command = fixture.command();
            command.args(args);
            let mut run = loss.start(command);
            run.expect_prompt(question);
            loss.happen(&mut run);
            let deadline = Instant::now() + WAIT;
            let status = loop {
                if let Some(status) = run.child.try_wait().unwrap() {
                    break status;
                }
                assert!(
                    Instant::now() < deadline,
                    "{question} {loss:?}: CLI didn't exit"
                );
                if run.master.is_some() {
                    drain(run.master(), &mut Vec::new());
                }
                std::thread::sleep(Duration::from_millis(20));
            };
            assert!(!status.success(), "{question} {loss:?}: {status}");
        }
    }
}

#[test]
fn closing_the_terminal_during_a_step_cancels_the_run() {
    let fixture = Fixture::new(&workflow_of(
        r#"await step(shell("echo $$ > busy.pid; exec sleep 20"));"#,
    ));
    // Without a hangup the step goes on, as under nohup.
    for loss in LOSSES
        .into_iter()
        .filter(|loss| !matches!(loss, Loss::CloseWithoutHangup))
    {
        let _ = fs::remove_file(fixture.target.join("busy.pid"));
        let mut run = loss.start(run_of(&fixture, &["--allow-dirty", "--approve=shell"]));
        let pid = fixture.pid_of(&mut run, "target/busy.pid");
        loss.happen(&mut run);
        run.expect_exit(130, &format!("during a step: {loss:?}"));
        assert_reaped(pid);
    }
}

/// Asking whether to open the report listens for these signals, which then
/// no longer end the process by themselves.
#[cfg(target_os = "linux")]
#[test]
fn signals_stop_the_report_server_after_the_prompt() {
    use std::os::unix::fs::PermissionsExt;
    for signal in [libc::SIGHUP, libc::SIGTERM, libc::SIGINT] {
        let fixture = Fixture::new(WRITE);
        fs::write(
            fixture.root.path().join("transform.ts"),
            "export default (root) => root.root().text() + \"// edited\\n\";\n",
        )
        .unwrap();
        // In place of what would open a browser.
        let bin = fixture.root.path().join("bin");
        fs::create_dir(&bin).unwrap();
        for name in ["xdg-open", "gio", "gnome-open", "kde-open", "wslview"] {
            fs::write(bin.join(name), "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        let mut command = fixture.command();
        command
            .args(["jssg", "run", "transform.ts", "--language", "ts"])
            .args(["--target", "target", "--allow-dirty"])
            .env("PATH", path);
        let mut run = start(command, true);
        run.expect_prompt(REPORT);
        run.master().write_all(b"y\r").unwrap();
        run.expect_prompt("Report available at");
        run.signal(signal);
        run.expect_exit(0, &format!("report server, signal {signal}"));
    }
}

/// `npx codemod` puts a Node.js process in front of the native binary. Only
/// that one gets the signal here.
#[test]
fn the_npm_wrapper_ends_with_its_terminal() {
    // Its real path: a version manager's shim needs the real home folder.
    let node = Command::new("node")
        .args(["-p", "process.execPath"])
        .output();
    let Some(node) = node.ok().filter(|node| node.status.success()) else {
        return;
    };
    let node = String::from_utf8(node.stdout).unwrap();
    for loss in LOSSES {
        let fixture = Fixture::new(&workflow_of(CHOOSE));
        // As in a checkout, where the wrapper runs target/debug.
        let checkout = fixture.root.path().join("checkout");
        let npm = checkout.join("crates/cli/npm");
        let libc_stub = npm.join("node_modules/detect-libc");
        fs::create_dir_all(&libc_stub).unwrap();
        fs::create_dir_all(checkout.join("target/debug")).unwrap();
        fs::write(
            libc_stub.join("index.js"),
            "module.exports = { MUSL: 'musl', familySync: () => 'glibc' };\n",
        )
        .unwrap();
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("npm");
        for file in ["codemod.js", "package.json"] {
            fs::copy(source.join(file), npm.join(file)).unwrap();
        }
        std::os::unix::fs::symlink(
            env!("CARGO_BIN_EXE_codemod"),
            checkout.join("target/debug/codemod"),
        )
        .unwrap();

        let native = run_of(&fixture, &["--allow-dirty"]);
        let mut command = Command::new(node.trim());
        command
            .arg(npm.join("codemod.js"))
            .args(native.get_args())
            .current_dir(fixture.root.path());
        for (key, value) in native.get_envs() {
            match value {
                Some(value) => command.env(key, value),
                None => command.env_remove(key),
            };
        }
        let mut run = loss.start(command);
        run.expect_prompt("Which one?");
        loss.happen(&mut run);
        run.expect_exit(130, &format!("npm wrapper {loss:?}"));
    }
}

const ENTER: &str = "\r";
const UP_ENTER: &str = "\x1b[A\r";
const DOWN_ENTER: &str = "\x1b[B\r";
const CTRL_C: &str = "\x03";
const CTRL_D: &str = "\x04";
const ESC: &str = "\x1b";

/// Answer `question` with `keys`; returns what the run printed after that.
fn answer(body: &str, question: &str, args: &[&str], keys: &str, status: i32) -> String {
    let fixture = Fixture::new(&workflow_of(body));
    make_dirty(&fixture);
    let mut run = start(run_of(&fixture, args), true);
    run.expect_prompt(question);
    // One key at a time, as they are typed.
    let mut rest = keys;
    while !rest.is_empty() {
        let (key, next) = rest.split_at(if rest.starts_with('\x1b') { 3 } else { 1 });
        run.master().write_all(key.as_bytes()).unwrap();
        rest = next;
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut output = run.expect_exit(status, &format!("{question} {keys:?}"));
    // The last lines can still be in the pty.
    for _ in 0..3 {
        drain(run.master(), &mut output);
    }
    String::from_utf8_lossy(&output).into_owned()
}

/// The answer is the run's output, in quotes, which the prompt doesn't use.
fn assert_picked(output: &str, option: &str, keys: &str) {
    assert!(
        output.contains(&format!("\"{option}\"")),
        "{keys:?} should pick {option}: {output}"
    );
}

#[test]
fn choose_starts_on_the_default() {
    let body = format!("{CHOOSE} return picked;");
    for (keys, option) in [
        (ENTER, "zebra"),
        // The list wraps around.
        (DOWN_ENTER, "a"),
        (UP_ENTER, "b"),
        // Typing filters the list, which then starts on its first match.
        ("b\r", "b"),
        ("z\r", "zebra"),
    ] {
        let output = answer(&body, "Which one?", &["--allow-dirty"], keys, 0);
        assert_picked(&output, option, keys);
        assert!(!output.contains("nobody answered"), "{output}");
    }
}

#[test]
fn choose_without_a_default_starts_on_the_first_option() {
    let body = r#"return await step("Ask", choose("Which one?", ["a", "b", "c"]));"#;
    for (keys, option) in [(ENTER, "a"), (DOWN_ENTER, "b")] {
        let output = answer(body, "Which one?", &["--allow-dirty"], keys, 0);
        assert_picked(&output, option, keys);
    }
}

#[test]
fn choose_scrolls_a_long_list_to_the_default() {
    let body = r#"const options = Array.from({ length: 40 }, (_, i) => `option-${i}`);
  return await step("Ask", choose("Which one?", options, { default: "option-31" }));"#;
    // The default is on screen before a key is pressed.
    for (keys, option) in [(ENTER, "option-31"), (UP_ENTER, "option-30")] {
        let output = answer(body, "option-31", &["--allow-dirty"], keys, 0);
        assert_picked(&output, option, keys);
    }
}

#[test]
fn choose_refuses_a_default_that_is_not_an_option() {
    let fixture = Fixture::new(&workflow_of(
        r#"await step("Ask", choose("Which one?", ["a", "b"], { default: "c" }));"#,
    ));
    let mut run = start(run_of(&fixture, &["--allow-dirty"]), true);
    let output = run.expect_exit(1, "a default that is not an option");
    let output = String::from_utf8_lossy(&output);
    assert!(output.contains("is not one of the options"), "{output}");
    assert!(!output.contains("to move, enter to select"), "{output}");
}

#[test]
fn the_launcher_starts_choose_on_the_default() {
    let fixture = Fixture::new(&workflow_of(&format!("{CHOOSE} return picked;")));
    for (keys, option) in [(ENTER, "zebra"), (UP_ENTER, "b")] {
        let mut command = run_of(&fixture, &["--allow-dirty"]);
        command.env("CODEMOD_LAUNCHER", "1");
        let mut run = start(command, true);
        start_from_launcher(&mut run);
        run.expect_prompt("zebra");
        run.master().write_all(keys.as_bytes()).unwrap();
        // The finished run stays on screen until it is left, and is then
        // printed below.
        let shown = Instant::now() + Duration::from_secs(1);
        while Instant::now() < shown {
            drain(run.master(), &mut Vec::new());
        }
        run.master().write_all(b"q").unwrap();
        let mut output = run.expect_exit(0, "choose in the launcher");
        for _ in 0..3 {
            drain(run.master(), &mut output);
        }
        assert_picked(&String::from_utf8_lossy(&output), option, keys);
    }
}

#[test]
fn questions_that_approve_something_still_need_a_yes() {
    const MANUAL: &str = r#"await step(approval("May it go on?"));"#;
    const SHELL: &str = r#"await step(shell("echo ran-it"));"#;
    let dirty = &["--allow-dirty"];
    for keys in [ENTER, CTRL_C, CTRL_D] {
        // Decide later: the run waits to be resumed.
        answer(MANUAL, "May it go on?", dirty, keys, 3);
    }
    answer(MANUAL, "May it go on?", dirty, DOWN_ENTER, 0);
    for keys in [ENTER, DOWN_ENTER, CTRL_C, CTRL_D] {
        answer(SHELL, "ran-it", dirty, keys, 1);
        answer(WRITE_STEP, "proceed", &[], keys, 1);
        answer(ASK_STEP, "Allow it?", dirty, keys, 1);
        let ai = &["--allow-dirty", "--allow-ai"];
        answer(ASK_STEP, "API key:", ai, keys, 1);
    }
    answer(SHELL, "ran-it", dirty, "y\r", 0);
}

/// Resume the fixture's only run in a terminal, with plain prompts.
fn resume(fixture: &Fixture, args: &[&str]) -> Run {
    let list = fixture
        .command()
        .args(["workflow", "list", "--format", "json"])
        .output()
        .unwrap();
    let runs: serde_json::Value = serde_json::from_slice(&list.stdout).unwrap();
    assert_eq!(runs.as_array().map(Vec::len), Some(1), "{runs}");
    let mut command = fixture.command();
    command
        .args(["workflow", "resume", "--allow-dirty", "--id"])
        .arg(runs[0]["id"].as_str().unwrap())
        .args(args);
    start(command, true)
}

/// Nobody answered, so nothing may be recorded as the answer: what follows
/// the question doesn't run, and a resume asks it again before anything else.
#[test]
fn a_choice_cut_off_is_asked_again_on_resume() {
    let source = workflow_of(&format!(
        r#"{CHOOSE}
  console.log("GOT " + picked);
  await step("Use", shell(`echo ${{picked}} > used`));"#
    ));
    for launcher in [false, true] {
        for loss in LOSSES {
            let scenario = format!("launcher={launcher} {loss:?}");
            let fixture = Fixture::new(&source);
            let used = fixture.target.join("used");
            let args = ["--allow-dirty", "--approve=shell"];
            let mut command = run_of(&fixture, &args);
            if launcher {
                command.env("CODEMOD_LAUNCHER", "1");
            }
            let mut run = loss.start(command);
            if launcher {
                start_from_launcher(&mut run);
            }
            run.expect_prompt("zebra");
            loss.happen(&mut run);
            let mut output = run.expect_exit(130, &scenario);
            if run.master.is_some() {
                for _ in 0..3 {
                    drain(run.master(), &mut output);
                }
            }
            let output = String::from_utf8_lossy(&output);
            assert!(!output.contains("nobody answered"), "{scenario}: {output}");
            assert!(!output.contains("GOT"), "{scenario}: {output}");
            assert!(!used.exists(), "{scenario}");

            let mut run = resume(&fixture, &["--approve=shell"]);
            run.expect_prompt("Which one?");
            assert!(!used.exists(), "{scenario}: resumed past the question");
            // Not the default: the answer given now is the one used.
            run.master().write_all(UP_ENTER.as_bytes()).unwrap();
            run.expect_exit(0, &format!("resumed after {scenario}"));
            assert_eq!(fs::read_to_string(&used).unwrap(), "b\n", "{scenario}");
        }
    }
}

/// A function step can catch `ask()` being refused. When that is because the
/// run was stopped, what it then returns is not the step's result.
#[test]
fn an_ai_question_cut_off_is_asked_again_on_resume() {
    let source = workflow_of(
        r#"const answer = await step("Ask", async () => {
    try {
      await ask("a.ts", { questions: { ok: yesNo("ok?") } });
      return "asked";
    } catch {
      return "refused";
    }
  });
  await step("Use", shell(`echo ${answer} > used`));"#,
    );
    for (question, ai) in [("Allow it?", None), ("API key:", Some("--allow-ai"))] {
        for loss in LOSSES {
            let scenario = format!("{question} {loss:?}");
            let fixture = Fixture::new(&source);
            let used = fixture.target.join("used");
            let mut args = vec!["--allow-dirty", "--approve=shell"];
            args.extend(ai);
            let mut run = loss.start(run_of(&fixture, &args));
            run.expect_prompt(question);
            loss.happen(&mut run);
            run.expect_exit(130, &scenario);

            let mut args = vec!["--approve=shell"];
            args.extend(ai);
            let mut run = resume(&fixture, &args);
            run.expect_prompt(question);
            assert!(!used.exists(), "{scenario}: resumed past the question");
            // A person's no is still the step's to catch.
            run.master().write_all(ENTER.as_bytes()).unwrap();
            run.expect_exit(0, &format!("resumed after {scenario}"));
            assert_eq!(
                fs::read_to_string(&used).unwrap(),
                "refused\n",
                "{scenario}"
            );
        }
    }
}

/// Stopped while asking which coding agent to use, the step has not run.
#[test]
fn an_agent_choice_cut_off_is_asked_again_on_resume() {
    use std::os::unix::fs::PermissionsExt;
    const WHICH: &str = "Which coding agent should run this step?";
    let source = r#"
import { step, shell } from "codemod/workflow";
import { agent } from "codemod/ai";
export default async function main() {
  await step("Agent", agent("Say hello"));
  await step("Use", shell("touch used"));
}
"#;
    for loss in LOSSES {
        let fixture = Fixture::new(source);
        let bin = fixture.root.path().join("bin");
        fs::create_dir(&bin).unwrap();
        fs::write(bin.join("claude"), "#!/bin/sh\nexit 1\n").unwrap();
        fs::set_permissions(bin.join("claude"), fs::Permissions::from_mode(0o755)).unwrap();
        // Only this agent, and no sign of one running these tests.
        let alone = |mut command: Command| {
            command
                .env_clear()
                .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
                .env("HOME", fixture.root.path())
                .env("XDG_CONFIG_HOME", fixture.root.path().join(".config"))
                .env("CODEMOD_RUN_STORE_DIR", fixture.root.path().join("runs"))
                .env("CODEMOD_NO_AUTO_UPDATE", "1")
                .env("DISABLE_ANALYTICS", "true")
                .env("TERM", "xterm-256color");
            command
        };
        let args = ["--allow-dirty", "--approve=shell"];
        let mut run = loss.start(alone(run_of(&fixture, &args)));
        run.expect_prompt(WHICH);
        loss.happen(&mut run);
        run.expect_exit(130, &format!("{WHICH} {loss:?}"));
        assert!(!fixture.target.join("used").exists(), "{loss:?}");

        let list = fixture
            .command()
            .args(["workflow", "list", "--format", "json"])
            .output()
            .unwrap();
        let runs: serde_json::Value = serde_json::from_slice(&list.stdout).unwrap();
        let mut command = fixture.command();
        command
            .args(["workflow", "resume", "--allow-dirty", "--approve=shell"])
            .arg("--id")
            .arg(runs[0]["id"].as_str().unwrap());
        let mut run = start(alone(command), true);
        run.expect_prompt(WHICH);
        assert!(!fixture.target.join("used").exists(), "{loss:?}");
    }
}

/// Wait for an exit, however the process ended, but not with success.
fn expect_end(run: &mut Run, scenario: &str) {
    let deadline = Instant::now() + WAIT;
    let status = loop {
        if let Some(status) = run.child.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < deadline, "{scenario}: CLI didn't exit");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(!status.success(), "{scenario}: {status}");
}

/// A registry with one package, `@x/pro`, that may only be dry run.
fn pro_registry() -> String {
    use sha2::{Digest, Sha256};
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    for (path, content) in [
        ("codemod.yaml", "schema_version: '1.0'\nname: '@x/pro'\nversion: '1.0.0'\ndescription: d\nauthor: a\nlicense: MIT\nengine: '2.2'\nworkflow: workflow.ts\n"),
        ("workflow.ts", WRITE),
    ] {
        let mut header = tar::Header::new_gnu();
        header.set_size(content.len() as u64);
        header.set_mode(0o644);
        archive
            .append_data(&mut header, path, content.as_bytes())
            .unwrap();
    }
    let archive = archive.into_inner().unwrap().finish().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let base = url.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.windows(4).any(|end| end == b"\r\n\r\n") {
                match stream.read(&mut buffer) {
                    Ok(count) if count > 0 => request.extend_from_slice(&buffer[..count]),
                    _ => break,
                }
            }
            let request = String::from_utf8_lossy(&request);
            let path = request.split(' ').nth(1).unwrap_or_default();
            let body = if path.starts_with("/file") {
                archive.clone()
            } else if path.contains("/download") {
                serde_json::json!({
                    "download_url": format!("{base}/file.tgz"),
                    "expires_at": "2099-01-01T00:00:00Z",
                    "dry_run_only": true,
                })
                .to_string()
                .into_bytes()
            } else {
                let version = serde_json::json!({
                    "version": "1.0.0", "description": "d", "size": archive.len(),
                    "checksum": format!("{:x}", Sha256::digest(&archive)),
                });
                serde_json::json!({
                    "id": "1", "name": "pro", "scope": "@x", "is_legacy": false, "access": "pro",
                    "latest_version": "1.0.0", "versions": { "1.0.0": version },
                })
                .to_string()
                .into_bytes()
            };
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
    });
    url
}

/// "Press any key" waits for a key only while there is a keyboard.
#[test]
fn the_pro_notice_ends_with_the_terminal() {
    let registry = pro_registry();
    for loss in LOSSES {
        let fixture = Fixture::new(WRITE);
        let mut command = fixture.command();
        command
            .args(["@x/pro", "--target", "target", "--allow-dirty"])
            .env("CODEMOD_REGISTRY_URL", &registry)
            .env("NO_PROXY", "127.0.0.1");
        let mut run = loss.start(command);
        run.expect_prompt("Press any key");
        loss.happen(&mut run);
        expect_end(&mut run, &format!("the Pro notice, {loss:?}"));
        assert_eq!(fixture.text(), "const a = 1;\n");
    }
}

/// A question given up on because its step ran out of time still reads the
/// keyboard. Once the terminal is gone that read never blocks again, so the
/// run ends there instead of keeping a core busy to its end.
#[test]
fn a_question_past_its_step_timeout_ends_with_the_terminal() {
    let fixture = Fixture::new(&workflow_of(
        r#"await step("Ask", choose("Which one?", ["a", "b"]), { timeout: "500ms" });
  await step("Busy", shell("echo $$ > busy.pid; exec sleep 20"));"#,
    ));
    let mut run = start(
        run_of(&fixture, &["--allow-dirty", "--approve=shell"]),
        false,
    );
    run.expect_prompt("Which one?");
    run.expect_prompt("the question is closed");
    let pid = fixture.pid_of(&mut run, "target/busy.pid");
    run.hangup();
    run.expect_exit(130, "after a step timeout");
    assert_reaped(pid);
}

/// Leaving the question is not an answer: the run is paused, nothing after
/// the question runs, and a resume asks it again.
#[test]
fn leaving_choose_pauses_the_run() {
    let source = workflow_of(&format!(
        r#"{CHOOSE}
  console.log("GOT " + picked);
  await step("Use", shell(`echo ${{picked}} > used`));"#
    ));
    for keys in [CTRL_C, CTRL_D, ESC] {
        let fixture = Fixture::new(&source);
        let used = fixture.target.join("used");
        let args = ["--allow-dirty", "--approve=shell"];
        let mut run = start(run_of(&fixture, &args), true);
        run.expect_prompt("Which one?");
        run.master().write_all(keys.as_bytes()).unwrap();
        let mut output = run.expect_exit(130, &format!("choose, {keys:?}"));
        for _ in 0..3 {
            drain(run.master(), &mut output);
        }
        let output = String::from_utf8_lossy(&output);
        assert!(output.contains("workflow resume --id"), "{output}");
        assert!(!output.contains("nobody answered"), "{output}");
        assert!(!output.contains("GOT"), "{output}");
        assert!(!used.exists(), "{keys:?}");

        let mut run = resume(&fixture, &["--approve=shell"]);
        run.expect_prompt("Which one?");
        assert!(!used.exists(), "{keys:?}: resumed past the question");
        run.master().write_all(ENTER.as_bytes()).unwrap();
        run.expect_exit(0, &format!("resumed after {keys:?}"));
        assert_eq!(fs::read_to_string(&used).unwrap(), "zebra\n");
    }
}

/// After a question its step gave up on, nothing more can be asked in this
/// process. That is nobody answering, not somebody leaving: the run goes on.
#[test]
fn a_choice_that_cannot_be_asked_takes_the_default() {
    let fixture = Fixture::new(&workflow_of(
        r#"await step("First", choose("Which one?", ["a", "b"]), { timeout: "500ms" });
  return await step("Second", choose("And now?", ["c", "zebra"], { default: "zebra" }));"#,
    ));
    let mut run = start(run_of(&fixture, &["--allow-dirty"]), true);
    run.expect_prompt("Which one?");
    let mut output = run.expect_exit(0, "a choice after a step timeout");
    for _ in 0..3 {
        drain(run.master(), &mut output);
    }
    assert_picked(&String::from_utf8_lossy(&output), "zebra", "none");
}
