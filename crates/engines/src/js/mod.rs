//! JavaScript that the program runs a step at a time: see [`isolate`].
//!
//! `codemod_js_resume` runs an isolate until it stops, on the caller's own
//! thread, and what it stopped for is read with `codemod_js_said`. Isolates
//! stay on the thread that opened them; only canceling and waiting may happen
//! on others.

mod coroutine;
mod isolate;
mod llrt;
mod matcher;
mod modules;
mod nodes;
mod parses;
mod value;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use crate::language::Lang;
use serde::Deserialize;
use serde_json::json;

use crate::lock;
use crate::{bytes, message, read};
use isolate::{Control, Isolate, Stop};
use nodes::Tree;

static CONTROLS: LazyLock<Mutex<HashMap<u64, Arc<Control>>>> = LazyLock::new(Default::default);

thread_local! {
    static ISOLATES: RefCell<HashMap<u64, Rc<Isolate>>> = RefCell::default();
}

fn find(number: u64) -> Option<Rc<Isolate>> {
    ISOLATES.with_borrow(|isolates| isolates.get(&number).cloned())
}

/// Open an isolate, and return its number, or 0 when it cannot be made; see
/// `isolate::Opening`. Nothing runs before it is resumed.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_js_open(data: *const u8, len: usize) -> u64 {
    let Ok((opening, _)) = read(bytes(data, len)) else {
        return 0;
    };
    let control = Arc::new(Control::default());
    let Ok(isolate) = Isolate::new(opening, Arc::clone(&control)) else {
        return 0;
    };
    let number = crate::NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    lock(&CONTROLS).insert(number, control);
    ISOLATES.with_borrow_mut(|isolates| isolates.insert(number, Rc::new(isolate)));
    number
}

/// Go on with an answer, until the isolate stops again. The low 8 bits say
/// what for (`isolate::Stop`), the others how many bytes it said.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_js_resume(number: u64, data: *const u8, len: usize) -> u64 {
    let Some(isolate) = find(number) else {
        return Stop::Over as u64;
    };
    let stop = isolate.resume(bytes(data, len));
    let said = isolate.said().len() as u64;
    said << 8 | stop as u64
}

/// Copy what the isolate said when it stopped.
///
/// # Safety
/// `out` points to `len` writable bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_js_said(number: u64, out: *mut u8, len: usize) -> u64 {
    let Some(isolate) = find(number) else {
        return 0;
    };
    let said = isolate.said();
    let count = said.len().min(len);
    if count > 0 {
        std::ptr::copy_nonoverlapping(said.as_ptr(), out, count);
    }
    count as u64
}

/// Interrupt the isolate's code (1), or let it run again (0).
#[no_mangle]
pub extern "C" fn codemod_js_cancel(number: u64, canceled: u64) {
    if let Some(control) = lock(&CONTROLS).get(&number) {
        control.cancel(canceled != 0);
    }
}

/// Wait at most `wait_ms` until an idle isolate has something to run. Returns
/// 0 when it still has not.
#[no_mangle]
pub extern "C" fn codemod_js_wait(number: u64, wait_ms: u64) -> u64 {
    let control = lock(&CONTROLS).get(&number).cloned();
    control.map_or(1, |control| {
        u64::from(control.wait(Duration::from_millis(wait_ms)))
    })
}

#[derive(Deserialize)]
struct NewTree {
    language: String,
    path: Option<String>,
    relative: Option<String>,
}

/// Parse a text for the answer to the call that the isolate waits in. Returns
/// the tree's number, or all ones when the language is not known.
///
/// # Safety
/// `data` points to `len` bytes, or `len` is 0.
#[no_mangle]
pub unsafe extern "C" fn codemod_js_parse(number: u64, data: *const u8, len: usize) -> u64 {
    let parsed = || {
        let (asked, text) = read::<NewTree>(bytes(data, len)).ok()?;
        let text = std::str::from_utf8(text).ok()?;
        let language = Lang::from_str(&asked.language).ok()?;
        let tree = Tree::of_file(language, text, asked.path, asked.relative);
        Some(u64::from(find(number)?.roots().hold(tree)))
    };
    parsed().unwrap_or(u64::MAX)
}

/// Keep a tree, so that later answers can name it too.
#[no_mangle]
pub extern "C" fn codemod_js_keep(number: u64, tree: u64) {
    if let (Some(isolate), Ok(tree)) = (find(number), u32::try_from(tree)) {
        isolate.roots().keep(tree);
    }
}

/// Keep them no longer than the next answer.
#[no_mangle]
pub extern "C" fn codemod_js_let_go(number: u64) {
    if let Some(isolate) = find(number) {
        isolate.roots().let_go();
    }
}

/// What a tree is of: its language, path and path from the target, then its
/// text.
#[no_mangle]
pub extern "C" fn codemod_js_tree(number: u64, tree: u64) -> u64 {
    crate::answer(|| {
        let tree = find(number).and_then(|isolate| isolate.roots().get(u32::try_from(tree).ok()?));
        match tree {
            Some(tree) => message(
                &json!({
                    "language": tree.language().to_string(),
                    "path": tree.path(),
                    "relative": tree.relative(),
                }),
                tree.text().as_bytes(),
            ),
            None => crate::failure("there is no such tree"),
        }
    })
}

/// Stop the isolate's code, and free it.
#[no_mangle]
pub extern "C" fn codemod_js_close(number: u64) {
    let isolate = ISOLATES.with_borrow_mut(|isolates| isolates.remove(&number));
    drop(isolate);
    lock(&CONTROLS).remove(&number);
}
