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
    let pid = fixture.pid("target/busy.pid");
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
