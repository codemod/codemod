//! QuickJS, a step at a time: every call here runs code until there is
//! nothing left to run, and the program says what comes next.

mod library;
mod loader;
// Shared with the library of the CLI, which needs more of it.
mod matcher;
#[allow(dead_code)]
#[path = "../../../src/js/nodes.rs"]
mod nodes;
mod session;
mod value;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use serde::Deserialize;
use serde_json::json;

use crate::answers::{self, answer, bytes, failure, message, read};
use loader::Modules;
use session::{Outcome, Session, Unrun};

thread_local! {
    static SESSIONS: RefCell<HashMap<u64, Rc<Session>>> = RefCell::default();
}

fn find(number: u64) -> Result<Rc<Session>, String> {
    SESSIONS
        .with_borrow(|sessions| sessions.get(&number).cloned())
        .ok_or_else(|| "there is no such session".to_string())
}

/// Open a session: a runtime with [`Modules`], of which none has run. The
/// answer has its number as `session`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_js_open(data: *const u8, len: usize) -> u64 {
    let opened = read::<Modules>(bytes(data, len))
        .and_then(|(modules, _)| Session::new(modules).map_err(|e| e.to_string()));
    answer(match opened {
        Ok(session) => {
            let number = answers::next();
            SESSIONS.with_borrow_mut(|sessions| sessions.insert(number, Rc::new(session)));
            message(&json!({ "session": number }), &[])
        }
        Err(why) => failure(why),
    })
}

/// One step of a session.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Step {
    /// Run one of the program's own modules.
    Prepare(String),
    /// Run the body as a module of this name. When it cannot be read, that is
    /// `unread` in the answer.
    Run(String),
    /// Run the jobs that promises left.
    Jobs,
    /// Get an exported function.
    Function(String),
    /// Read the body, JSON, as its argument.
    Argument,
    Call,
    /// Wake the code that waits for the page, with what the body says.
    Wake {
        call: f64,
        worked: bool,
    },
    /// What became of the call: `{ waits: true }`, or its value as the body.
    Outcome,
}

/// Take a step. The answer has what went wrong as `thrown`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_js_step(number: u64, data: *const u8, len: usize) -> u64 {
    let done = find(number).and_then(|session| {
        let (step, body) = read::<Step>(bytes(data, len))?;
        let done = match step {
            Step::Prepare(name) => session.prepare(name),
            Step::Run(name) => match session.run(name, body) {
                Err(Unrun::Read(why)) => return Ok(message(&json!({ "unread": why }), &[])),
                Err(Unrun::Run(why)) => Err(why),
                Ok(()) => Ok(()),
            },
            Step::Jobs => {
                session.run_jobs();
                Ok(())
            }
            Step::Function(name) => session.function(&name),
            Step::Argument => session.argument(body),
            Step::Call => session.call(),
            Step::Wake { call, worked } => session.wake(call, worked, body),
            Step::Outcome => {
                return Ok(match session.outcome() {
                    Ok(Outcome::Waits) => message(&json!({ "waits": true }), &[]),
                    Ok(Outcome::Value(value)) => message(&json!({}), &value),
                    Err(thrown) => message(&json!({ "thrown": thrown }), &[]),
                })
            }
        };
        Ok(match done {
            Ok(()) => message(&json!({}), &[]),
            Err(thrown) => message(&json!({ "thrown": thrown }), &[]),
        })
    });
    answer(done.unwrap_or_else(failure))
}

#[no_mangle]
pub extern "C" fn codemod_web_js_close(number: u64) {
    let session = SESSIONS.with_borrow_mut(|sessions| sessions.remove(&number));
    drop(session);
}
