//! What the page that runs this module does for it.

use std::sync::Once;

use crate::answers::handed;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "playground")]
extern "C" {
    /// Does what `name` says with some bytes. Returns 1 when it worked, and 0
    /// when not; the answer, or why not, is in the room that
    /// `codemod_web_room` gave it.
    #[link_name = "ask"]
    fn page_ask(name: *const u8, name_len: usize, data: *const u8, len: usize) -> u32;
}

/// The program's own tests have no page.
#[cfg(not(target_arch = "wasm32"))]
unsafe fn page_ask(_name: *const u8, _name_len: usize, _data: *const u8, _len: usize) -> u32 {
    0
}

pub(crate) fn ask(name: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    // SAFETY: the page reads both, and only writes to the room it asked for.
    let worked = unsafe { page_ask(name.as_ptr(), name.len(), data.as_ptr(), data.len()) };
    let answer = handed();
    if worked == 1 {
        Ok(answer)
    } else {
        Err(String::from_utf8_lossy(&answer).into_owned())
    }
}

/// What a panic says goes to the page, which throws it: a panic ends this
/// module, and "unreachable" would be all that is known about it.
pub(crate) fn tell_panics() {
    static TOLD: Once = Once::new();
    TOLD.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            let _ = ask("panic", info.to_string().as_bytes());
        }));
    });
}
