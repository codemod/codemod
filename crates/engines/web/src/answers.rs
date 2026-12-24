//! Messages, and how they get out of this library.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::json;

thread_local! {
    static ANSWERS: RefCell<HashMap<u64, Vec<u8>>> = RefCell::default();
    static NEXT: Cell<u64> = const { Cell::new(1) };
    /// Bytes on their way between the page, the program and this library:
    /// whoever they are for takes them before anything else is called.
    static HANDED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn message(head: &impl Serialize, body: &[u8]) -> Vec<u8> {
    let mut out = serde_json::to_vec(head).unwrap_or_else(|_| b"{}".to_vec());
    out.push(b'\n');
    out.extend_from_slice(body);
    out
}

pub(crate) fn failure(error: impl ToString) -> Vec<u8> {
    message(&json!({ "error": error.to_string() }), &[])
}

pub(crate) fn read<T: DeserializeOwned>(input: &[u8]) -> Result<(T, &str), String> {
    let end = input
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or("the message has no line break")?;
    let head = serde_json::from_slice(&input[..end]).map_err(|e| e.to_string())?;
    let body = std::str::from_utf8(&input[end + 1..]).map_err(|e| e.to_string())?;
    Ok((head, body))
}

pub(crate) fn answer(answer: Vec<u8>) -> u64 {
    let handle = next();
    ANSWERS.with_borrow_mut(|answers| answers.insert(handle, answer));
    handle
}

/// A number that nothing has yet.
pub(crate) fn next() -> u64 {
    let number = NEXT.get();
    NEXT.set(number + 1);
    number
}

/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
pub(crate) unsafe fn bytes<'a>(data: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(data, len)
    }
}

pub(crate) fn handed() -> Vec<u8> {
    HANDED.take()
}

#[no_mangle]
pub extern "C" fn codemod_web_answer_size(handle: u64) -> u64 {
    ANSWERS.with_borrow(|answers| answers.get(&handle).map_or(0, Vec::len) as u64)
}

/// Copy an answer into `out`, which has its size, and forget it.
///
/// # Safety
/// `out` points to `len` writable bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_answer_take(handle: u64, out: *mut u8, len: usize) {
    let answer = ANSWERS.with_borrow_mut(|answers| answers.remove(&handle));
    if let Some(answer) = answer {
        let count = answer.len().min(len);
        if count > 0 {
            std::ptr::copy_nonoverlapping(answer.as_ptr(), out, count);
        }
    }
}

/// Room for `len` bytes that the page gives this library, as an address.
#[no_mangle]
pub extern "C" fn codemod_web_room(len: u64) -> u64 {
    HANDED.with_borrow_mut(|handed| {
        handed.clear();
        handed.resize(len as usize, 0);
        handed.as_mut_ptr() as u64
    })
}

/// Keep what the program says, for the page or this library to read. Returns
/// its address in the upper half, and its size in the lower one.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_web_hand(data: *const u8, len: usize) -> u64 {
    HANDED.with_borrow_mut(|handed| {
        handed.clear();
        handed.extend_from_slice(bytes(data, len));
        (handed.as_ptr() as u64) << 32 | len as u64
    })
}
