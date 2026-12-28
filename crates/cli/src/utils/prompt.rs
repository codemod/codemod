//! Keep terminal prompts cancellable even when the terminal backend is stuck
//! in a blocking read (crossterm can retry EOF or a revoked tty indefinitely).

use std::io::{self, IsTerminal};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use codemod_workflow::StopHandle;
use inquire::error::{InquireError, InquireResult};
use tokio::runtime::Handle;

const CHECK_INTERVAL: Duration = Duration::from_millis(50);
/// 128 + SIGHUP: what a shell reports when the hangup signal of a closed
/// terminal ends a process.
const EXIT_HANGUP: i32 = 129;
static RUNTIME: OnceLock<Handle> = OnceLock::new();
static READER: Mutex<()> = Mutex::new(());
static ABANDONED: AtomicBool = AtomicBool::new(false);
static ASKED: AtomicBool = AtomicBool::new(false);
static SESSION_STOPPED: AtomicBool = AtomicBool::new(false);
static TERMINAL_LOST: AtomicBool = AtomicBool::new(false);
static WORKFLOW_STOP: Mutex<Option<StopHandle>> = Mutex::new(None);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn init() {
    let _ = RUNTIME.set(Handle::current());
}

/// The normal engine shutdown path still owns cleanup. Stop it before
/// returning the cancelled answer, so even optional answers can't start work.
pub(crate) struct WorkflowPromptScope;

impl WorkflowPromptScope {
    pub(crate) fn new(stop: StopHandle) -> Self {
        *lock(&WORKFLOW_STOP) = Some(stop);
        Self
    }
}

impl Drop for WorkflowPromptScope {
    fn drop(&mut self) {
        *lock(&WORKFLOW_STOP) = None;
    }
}

pub(crate) fn lost() -> bool {
    TERMINAL_LOST.load(Ordering::SeqCst)
}

pub(crate) fn cancelled() -> bool {
    SESSION_STOPPED.load(Ordering::SeqCst)
}

/// Resolves on Ctrl-C and, once a question has listened for them, on SIGTERM
/// and SIGHUP: those then no longer end the process by themselves. Without a
/// question (an unattended run) they keep doing what they did.
pub(crate) async fn stop_requested_after_asking() {
    if ASKED.load(Ordering::SeqCst) {
        crate::workflow_exec::stop_requested().await;
    } else {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// Nobody is there any more: stop the run, if one goes on, and ask nothing
/// from here on.
pub(crate) fn cancel_session(lost_terminal: bool) {
    SESSION_STOPPED.store(true, Ordering::SeqCst);
    TERMINAL_LOST.fetch_or(lost_terminal, Ordering::SeqCst);
    if let Some(stop) = &*lock(&WORKFLOW_STOP) {
        crate::workflow_exec::mark_interrupted();
        stop.stop();
    }
}

/// The person left a question that cannot be left unanswered: pause the run,
/// as a signal there does.
pub(crate) fn stop_run() {
    cancel_session(false);
}

fn terminal_lost() -> bool {
    // A revoked device can fail the tty ioctl as well as report a hangup.
    // Never look for a second input device (crossterm may open /dev/tty).
    if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        return true;
    }
    #[cfg(unix)]
    {
        // Darwin only installs its read filter when an input event is
        // requested. Ignore ordinary readiness; the prompt owns input.
        let mut fds = [libc::STDIN_FILENO, libc::STDERR_FILENO].map(|fd| libc::pollfd {
            fd,
            events: libc::POLLIN,
            revents: 0,
        });
        // SAFETY: fds is a valid array of two initialized pollfd values.
        let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, 0) };
        ready > 0
            && fds
                .iter()
                .any(|fd| fd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) != 0)
    }
    #[cfg(not(unix))]
    false
}

pub(crate) fn ask<T: Send + 'static>(
    prompt: impl FnOnce() -> InquireResult<T> + Send + 'static,
) -> InquireResult<T> {
    ask_until(prompt, || false).unwrap_or(Err(InquireError::OperationCanceled))
}

/// `None` means only this step stopped, not the session. A cancelled
/// session returns an error, never an answer (including a default yes).
pub(crate) fn ask_until<T: Send + 'static>(
    prompt: impl FnOnce() -> InquireResult<T> + Send + 'static,
    step_stopped: impl Fn() -> bool,
) -> Option<InquireResult<T>> {
    let _reader = lock(&READER);
    if step_stopped() {
        return None;
    }
    if cancelled() || ABANDONED.load(Ordering::SeqCst) {
        return Some(Err(InquireError::OperationCanceled));
    }
    if terminal_lost() {
        cancel_session(true);
        return Some(Err(InquireError::OperationCanceled));
    }

    // Install listeners before the prompt can switch the terminal to raw
    // mode. Engine callbacks may be on threads outside the CLI runtime.
    let runtime = RUNTIME.get().expect("CLI prompt runtime");
    let stopped = Arc::new(AtomicBool::new(false));
    let listener = {
        let _runtime = runtime.enter();
        crate::workflow_exec::stop_listener()
    };
    let listener = match listener {
        Ok(listener) => listener,
        Err(error) => return Some(Err(error.into())),
    };
    ASKED.store(true, Ordering::SeqCst);
    let signal = runtime.spawn({
        let stopped = Arc::clone(&stopped);
        async move {
            listener.await;
            stopped.store(true, Ordering::SeqCst);
        }
    });
    let (send, receive) = mpsc::sync_channel(1);
    // Not spawn_blocking: runtime shutdown would join a stuck reader.
    std::thread::spawn({
        let stopped = Arc::clone(&stopped);
        move || {
            if !stopped.load(Ordering::SeqCst) && !cancelled() && !terminal_lost() {
                let _ = send.send(prompt());
            }
        }
    });
    let result = loop {
        let result = receive.recv_timeout(CHECK_INTERVAL);
        let lost_terminal = terminal_lost();
        let stop = stopped.load(Ordering::SeqCst);
        let step_stopped = step_stopped();
        if lost_terminal || stop || step_stopped {
            if lost_terminal || stop {
                cancel_session(lost_terminal);
            }
            if matches!(result, Err(mpsc::RecvTimeoutError::Timeout)) {
                // A blocking read can't be recalled. Never start another
                // reader while it might still consume keystrokes.
                ABANDONED.store(true, Ordering::SeqCst);
                restore_abandoned();
                if !lost_terminal && !stop {
                    stop_once_terminal_is_lost();
                }
            }
            break if lost_terminal || stop {
                Some(Err(InquireError::OperationCanceled))
            } else {
                None
            };
        }
        match result {
            Ok(answer) => break Some(answer),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break Some(Err(InquireError::OperationCanceled));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    };
    signal.abort();
    result
}

/// The run goes on after a question its step gave up on, but the abandoned
/// reader keeps a core busy from the moment the terminal is gone, and nothing
/// can end it. Stop the run then, as at an open question.
fn stop_once_terminal_is_lost() {
    std::thread::spawn(|| {
        while !terminal_lost() {
            std::thread::sleep(CHECK_INTERVAL);
        }
        cancel_session(true);
    });
}

/// For prompts outside a workflow run (`init`, installing skills, the menu):
/// while this is held, the process exits once the terminal is gone, instead
/// of reading end of input for ever. Signals keep their default action here,
/// so unlike [`ask`] this leaves no handler behind.
pub(crate) struct ExitWithTerminal(Arc<AtomicBool>);

impl ExitWithTerminal {
    pub(crate) fn new() -> Self {
        let done = Arc::new(AtomicBool::new(false));
        if !terminal_lost() {
            let done = Arc::clone(&done);
            std::thread::spawn(move || {
                while !done.load(Ordering::SeqCst) {
                    if terminal_lost() {
                        std::process::exit(EXIT_HANGUP);
                    }
                    std::thread::sleep(CHECK_INTERVAL);
                }
            });
        }
        Self(done)
    }
}

impl Drop for ExitWithTerminal {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

pub(crate) fn restore_abandoned() {
    if ABANDONED.load(Ordering::SeqCst) {
        if io::stdin().is_terminal() {
            let _ = crossterm::terminal::disable_raw_mode();
        }
        if io::stderr().is_terminal() {
            let _ = crossterm::execute!(
                io::stderr(),
                crossterm::event::DisableBracketedPaste,
                crossterm::cursor::Show,
            );
        }
    }
}
