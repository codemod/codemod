//! What the Blood port of the CLI (`blood/`) still needs from Rust, as a C
//! library: `blood/engines` is its only caller.
//!
//! Every call takes one message and gives back the handle of another. The
//! caller asks for the answer's size, then takes it into memory of its own,
//! so neither side frees what the other allocated. A message is a line of
//! JSON, and after its line break whatever bytes the call is about.
//!
//! No call waits for something outside the process: Blood runs its tasks on
//! as many threads as there are processors, and a call into C keeps its
//! thread. Such work happens on threads of this library, and its answer is
//! asked for until it is there.

mod bundle;
mod checker;
mod data;
mod facts;
mod http;
mod javascript;
mod js;
mod language;
mod matcher;
mod modules;
mod python;
mod resolver;
mod rules;
mod rust;
mod script;
mod syntax;
mod trees;
// Shared with the Rust sandbox for as long as there is one.
#[path = "../../codemod-sandbox/src/utils/transpiler.rs"]
mod transpiler;

use std::any::Any;
use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::de::DeserializeOwned;
use serde::Serialize;

/// `None` while the work goes on.
static ANSWERS: LazyLock<Mutex<HashMap<u64, Option<Vec<u8>>>>> = LazyLock::new(Default::default);
static ANSWERED: Condvar = Condvar::new();
static NEXT: AtomicU64 = AtomicU64::new(1);

/// The size of an answer that is not there yet.
const PENDING: u64 = u64::MAX;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn answers() -> MutexGuard<'static, HashMap<u64, Option<Vec<u8>>>> {
    lock(&ANSWERS)
}

/// A handle whose answer comes later, through [`settle`].
fn pending() -> u64 {
    let handle = NEXT.fetch_add(1, Ordering::Relaxed);
    answers().insert(handle, None);
    handle
}

/// Give the answer of a [`pending`] handle, unless nobody wants it any more.
fn settle(handle: u64, answer: Vec<u8>) {
    if let Some(slot) = answers().get_mut(&handle) {
        *slot = Some(answer);
        ANSWERED.notify_all();
    }
}

/// Why a call has no answer.
#[derive(Serialize)]
struct Failure {
    error: String,
}

fn message(head: &impl Serialize, body: &[u8]) -> Vec<u8> {
    let mut out = serde_json::to_vec(head).unwrap_or_else(|_| b"{}".to_vec());
    out.push(b'\n');
    out.extend_from_slice(body);
    out
}

fn failure(error: impl ToString) -> Vec<u8> {
    message(
        &Failure {
            error: error.to_string(),
        },
        &[],
    )
}

fn read<T: DeserializeOwned>(input: &[u8]) -> Result<(T, &[u8]), String> {
    let end = input
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or("the message has no line break")?;
    let head = serde_json::from_slice(&input[..end]).map_err(|e| e.to_string())?;
    Ok((head, &input[end + 1..]))
}

/// Run a call. A panic is an answer too: unwinding into the caller would end
/// the process, and one on a thread would leave its answer pending.
fn caught(run: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    catch_unwind(AssertUnwindSafe(run))
        .unwrap_or_else(|panic| failure(format!("internal error: {}", panicked(&*panic))))
}

/// What a panic said.
fn panicked(panic: &(dyn Any + Send)) -> String {
    panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("unknown panic")
        .to_string()
}

/// Run a call, and keep its answer.
fn answer(run: impl FnOnce() -> Vec<u8>) -> u64 {
    let answer = caught(run);
    let handle = NEXT.fetch_add(1, Ordering::Relaxed);
    answers().insert(handle, Some(answer));
    handle
}

/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
unsafe fn bytes<'a>(data: *const u8, len: usize) -> &'a [u8] {
    if len == 0 || data.is_null() {
        &[]
    } else {
        std::slice::from_raw_parts(data, len)
    }
}

/// The size of an answer, after waiting at most `wait_ms` for it: `PENDING`
/// when it is not there yet, 0 when there is none with this handle.
#[no_mangle]
pub extern "C" fn codemod_answer_size(handle: u64, wait_ms: u64) -> u64 {
    let (answers, _) = ANSWERED
        .wait_timeout_while(answers(), Duration::from_millis(wait_ms), |answers| {
            matches!(answers.get(&handle), Some(None))
        })
        .unwrap_or_else(PoisonError::into_inner);
    match answers.get(&handle) {
        Some(Some(answer)) => answer.len() as u64,
        Some(None) => PENDING,
        None => 0,
    }
}

/// Forget an answer, wanted no more.
#[no_mangle]
pub extern "C" fn codemod_answer_forget(handle: u64) {
    answers().remove(&handle);
}

/// Copy an answer into `out`, which has its size, and forget it. Returns how
/// many bytes were copied.
///
/// # Safety
/// `out` points to `len` writable bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_answer_take(handle: u64, out: *mut u8, len: usize) -> u64 {
    let Some(Some(answer)) = answers().remove(&handle) else {
        return 0;
    };
    let count = answer.len().min(len);
    if count > 0 && !out.is_null() {
        std::ptr::copy_nonoverlapping(answer.as_ptr(), out, count);
    }
    count as u64
}

/// Where telemetry goes, which release builds are given.
#[no_mangle]
pub extern "C" fn codemod_telemetry_keys() -> u64 {
    answer(|| {
        message(
            &serde_json::json!({
                "posthog": env!("POSTHOG_API_KEY"),
                "scarf": env!("SCARF_GATEWAY_URL"),
            }),
            &[],
        )
    })
}

/// Start an HTTP request; see `http::Request` and `http::Response`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_http_send(data: *const u8, len: usize) -> u64 {
    http::send(bytes(data, len))
}

/// Check an Ed25519 signature. The message is the public key (32 bytes), the
/// signature (64 bytes) and what was signed. Returns 0 when that is no key,
/// 1 when its owner did not sign this, and 2 when they did.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_signature(data: *const u8, len: usize) -> u64 {
    let Some((key, rest)) = bytes(data, len).split_first_chunk::<32>() else {
        return 0;
    };
    let Ok(key) = VerifyingKey::from_bytes(key) else {
        return 0;
    };
    let Some((signature, signed)) = rest.split_first_chunk::<64>() else {
        return 1;
    };
    match key.verify(signed, &Signature::from_bytes(signature)) {
        Ok(()) => 2,
        Err(_) => 1,
    }
}

/// Start bundling a script; see `bundle::Request`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_bundle(data: *const u8, len: usize) -> u64 {
    bundle::start(bytes(data, len))
}

/// Ask about the syntax of a text; see `syntax::Request`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_syntax(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| syntax::run(input))
}

/// Whether ast-grep has a language: `{}`, or why not as `unknown`. It is
/// `refused` when its parser could not be made ready.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_language(data: *const u8, len: usize) -> u64 {
    let name = String::from_utf8_lossy(bytes(data, len)).into_owned();
    answer(|| language::about(&name))
}

/// Load the parser of a language, or note why there is none; see
/// `language::Given`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_language_add(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| language::given(input))
}

/// Read ast-grep rules, and answer with their number; see `rules::Request`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_rules_open(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| rules::open(input))
}

/// What the rules of a language match in a text; see `rules::Text`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_rules_scan(number: u64, data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| rules::scan(number, input))
}

#[no_mangle]
pub extern "C" fn codemod_rules_close(number: u64) {
    rules::close(number);
}

/// What modules import and export, or the real path of a file.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_modules(data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| modules::run(input))
}

/// Make a module resolver; `data` is the path of its tsconfig.json, if it has
/// one of its own. See `resolver`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_resolver_open(data: *const u8, len: usize) -> u64 {
    resolver::open(&String::from_utf8_lossy(bytes(data, len)))
}

/// Find the file of a module specifier; see `resolver::Request`.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_resolver_find(number: u64, data: *const u8, len: usize) -> u64 {
    let input = bytes(data, len);
    answer(|| resolver::find(number, input))
}

#[no_mangle]
pub extern "C" fn codemod_resolver_close(number: u64) {
    resolver::close(number);
}

/// A file that is part of the program; see `data`. The message is its kind
/// and its name, with a space between.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_data(data: *const u8, len: usize) -> u64 {
    let asked = String::from_utf8_lossy(bytes(data, len)).into_owned();
    answer(|| {
        let found = asked
            .split_once(' ')
            .and_then(|(kind, language)| data::find(kind, language));
        match found {
            Some(json) => message(&serde_json::json!({}), json.as_bytes()),
            None => failure("there is none"),
        }
    })
}
