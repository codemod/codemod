//! A function on a stack of its own, which stops in the middle and goes on
//! when it is resumed, always on the thread that made it.

use std::cell::Cell;
use std::marker::PhantomData;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

/// Room for deep recursion in JavaScript, above QuickJS's own limit. Pages
/// that are never used take no memory.
const STACK: usize = 8 * 1024 * 1024;

type Body = Box<dyn FnOnce(&Pause)>;

struct Shared {
    inside: Cell<platform::Context>,
    outside: Cell<platform::Context>,
    body: Cell<Option<Body>>,
    over: Cell<bool>,
}

pub(crate) struct Coroutine {
    shared: Rc<Shared>,
    stack: Option<platform::Stack>,
}

/// What the function stops with.
#[derive(Clone)]
pub(crate) struct Pause {
    shared: Rc<Shared>,
    /// It stays on its thread.
    _thread: PhantomData<*const ()>,
}

impl Coroutine {
    pub(crate) fn new(body: impl FnOnce(&Pause) + 'static) -> std::io::Result<Self> {
        let shared = Rc::new(Shared {
            inside: Cell::default(),
            outside: Cell::default(),
            body: Cell::new(Some(Box::new(body))),
            over: Cell::new(false),
        });
        let (stack, context) = platform::prepare(STACK, run, Rc::as_ptr(&shared).cast())?;
        shared.inside.set(context);
        Ok(Self {
            shared,
            stack: Some(stack),
        })
    }

    /// Run until the function stops again. False once it has returned.
    pub(crate) fn resume(&self) -> bool {
        if self.shared.over.get() {
            return false;
        }
        // SAFETY: `inside` is where the function stopped, on a stack that
        // `self` keeps, and it is not running: it would not be resumed.
        unsafe { platform::switch(&self.shared.outside, self.shared.inside.get()) };
        !self.shared.over.get()
    }
}

impl Drop for Coroutine {
    fn drop(&mut self) {
        if !self.shared.over.get() {
            // What lives on the stack is still in use: leaking it is safe,
            // unmapping it is not.
            std::mem::forget(self.stack.take());
        }
    }
}

impl Pause {
    pub(crate) fn pause(&self) {
        // SAFETY: this runs on the coroutine's stack, so `outside` is where
        // `resume` waits.
        unsafe { platform::switch(&self.shared.inside, self.shared.outside.get()) };
    }
}

extern "C" fn run(shared: *const ()) -> ! {
    // SAFETY: `Coroutine::resume` borrows the `Rc` this pointer came from
    // while the function runs.
    let shared = unsafe {
        Rc::increment_strong_count(shared.cast::<Shared>());
        Rc::from_raw(shared.cast::<Shared>())
    };
    let pause = Pause {
        shared,
        _thread: PhantomData,
    };
    if let Some(body) = pause.shared.body.take() {
        // Unwinding must not leave this stack. Whoever gave the body says
        // what a panic means; here it only ends the function.
        let _ = catch_unwind(AssertUnwindSafe(|| body(&pause)));
    }
    pause.shared.over.set(true);
    let shared = Rc::as_ptr(&pause.shared);
    drop(pause);
    // SAFETY: the coroutine being resumed keeps `shared`.
    unsafe { platform::switch(&(*shared).inside, (*shared).outside.get()) };
    unreachable!("a coroutine that is over was resumed")
}

#[cfg(unix)]
mod platform {
    use std::arch::naked_asm;
    use std::cell::Cell;

    /// A stack pointer, below which the registers of a stopped function are.
    pub(super) type Context = usize;
    type Entry = extern "C" fn(*const ()) -> !;

    pub(super) struct Stack {
        base: *mut libc::c_void,
        size: usize,
    }

    impl Drop for Stack {
        fn drop(&mut self) {
            // SAFETY: `prepare` mapped exactly this.
            unsafe { libc::munmap(self.base, self.size) };
        }
    }

    #[cfg(target_arch = "aarch64")]
    const FRAME: usize = 176;
    #[cfg(target_arch = "x86_64")]
    const FRAME: usize = 64;

    pub(super) fn prepare(
        size: usize,
        entry: Entry,
        argument: *const (),
    ) -> std::io::Result<(Stack, Context)> {
        // SAFETY: a new private mapping; the first page is made inaccessible,
        // so an overflow stops the process instead of writing elsewhere.
        let (base, guard) = unsafe {
            let guard = libc::sysconf(libc::_SC_PAGESIZE) as usize;
            let base = libc::mmap(
                std::ptr::null_mut(),
                size + guard,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANON,
                -1,
                0,
            );
            if base == libc::MAP_FAILED {
                return Err(std::io::Error::last_os_error());
            }
            (base, guard)
        };
        let stack = Stack {
            base,
            size: size + guard,
        };
        // SAFETY: the page is in the mapping, and the frame at its other end.
        unsafe {
            if libc::mprotect(base, guard, libc::PROT_NONE) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let frame = (base as usize + stack.size - FRAME) & !15;
            let registers = frame as *mut usize;
            #[cfg(target_arch = "aarch64")]
            {
                registers.write(argument as usize); // x19
                registers.add(1).write(entry as usize); // x20
                registers.add(11).write(start as *const () as usize); // x30
            }
            #[cfg(target_arch = "x86_64")]
            {
                // The control words a thread starts with.
                registers.cast::<u32>().write(0x1f80);
                registers.cast::<u32>().add(1).write(0x037f);
                registers.add(1).write(argument as usize); // r12
                registers.add(2).write(entry as usize); // r13
                registers.add(7).write(start as *const () as usize); // return address
            }
            Ok((stack, frame))
        }
    }

    /// Keep where this function is in `from`, and go on at `to`.
    ///
    /// # Safety
    /// `to` comes from `prepare`, or from a switch that has not been resumed.
    pub(super) unsafe fn switch(from: &Cell<Context>, to: Context) {
        swap(from.as_ptr(), to);
    }

    #[cfg(target_arch = "aarch64")]
    #[unsafe(naked)]
    unsafe extern "C" fn swap(from: *mut usize, to: usize) {
        naked_asm!(
            "sub sp, sp, #176",
            "stp x19, x20, [sp, #0]",
            "stp x21, x22, [sp, #16]",
            "stp x23, x24, [sp, #32]",
            "stp x25, x26, [sp, #48]",
            "stp x27, x28, [sp, #64]",
            "stp x29, x30, [sp, #80]",
            "stp d8, d9, [sp, #96]",
            "stp d10, d11, [sp, #112]",
            "stp d12, d13, [sp, #128]",
            "stp d14, d15, [sp, #144]",
            "mov x9, sp",
            "str x9, [x0]",
            "mov sp, x1",
            "ldp x19, x20, [sp, #0]",
            "ldp x21, x22, [sp, #16]",
            "ldp x23, x24, [sp, #32]",
            "ldp x25, x26, [sp, #48]",
            "ldp x27, x28, [sp, #64]",
            "ldp x29, x30, [sp, #80]",
            "ldp d8, d9, [sp, #96]",
            "ldp d10, d11, [sp, #112]",
            "ldp d12, d13, [sp, #128]",
            "ldp d14, d15, [sp, #144]",
            "add sp, sp, #176",
            "ret",
        )
    }

    #[cfg(target_arch = "aarch64")]
    #[unsafe(naked)]
    unsafe extern "C" fn start() {
        naked_asm!("mov x0, x19", "blr x20", "brk #1")
    }

    #[cfg(target_arch = "x86_64")]
    #[unsafe(naked)]
    unsafe extern "C" fn swap(from: *mut usize, to: usize) {
        naked_asm!(
            "push rbp",
            "push rbx",
            "push r15",
            "push r14",
            "push r13",
            "push r12",
            "sub rsp, 8",
            "stmxcsr [rsp]",
            "fnstcw [rsp + 4]",
            "mov [rdi], rsp",
            "mov rsp, rsi",
            "ldmxcsr [rsp]",
            "fldcw [rsp + 4]",
            "add rsp, 8",
            "pop r12",
            "pop r13",
            "pop r14",
            "pop r15",
            "pop rbx",
            "pop rbp",
            "ret",
        )
    }

    #[cfg(target_arch = "x86_64")]
    #[unsafe(naked)]
    unsafe extern "C" fn start() {
        naked_asm!("mov rdi, r12", "call r13", "ud2")
    }
}

#[cfg(windows)]
mod platform {
    //! Windows checks the stack a thread is on, so its own fibers do this.
    use std::cell::Cell;
    use windows_sys::Win32::System::Threading::{
        ConvertThreadToFiber, CreateFiberEx, DeleteFiber, SwitchToFiber,
    };

    thread_local! {
        /// The fiber this thread runs, once it is one.
        static RUNNING: Cell<Context> = const { Cell::new(0) };
    }

    pub(super) type Context = usize;
    type Entry = extern "C" fn(*const ()) -> !;

    pub(super) struct Stack {
        fiber: *mut core::ffi::c_void,
        start: *mut (Entry, *const ()),
    }

    impl Drop for Stack {
        fn drop(&mut self) {
            // SAFETY: `prepare` made both, and the fiber is not running.
            unsafe {
                DeleteFiber(self.fiber);
                drop(Box::from_raw(self.start));
            }
        }
    }

    unsafe extern "system" fn begin(start: *mut core::ffi::c_void) {
        let (entry, argument) = *start.cast::<(Entry, *const ())>();
        entry(argument)
    }

    pub(super) fn prepare(
        size: usize,
        entry: Entry,
        argument: *const (),
    ) -> std::io::Result<(Stack, Context)> {
        let start = Box::into_raw(Box::new((entry, argument)));
        // SAFETY: `start` lives as long as the fiber.
        let fiber = unsafe { CreateFiberEx(0, size, 0, Some(begin), start.cast()) };
        if fiber.is_null() {
            // SAFETY: nobody else has it.
            drop(unsafe { Box::from_raw(start) });
            return Err(std::io::Error::last_os_error());
        }
        Ok((Stack { fiber, start }, fiber as usize))
    }

    /// # Safety
    /// `to` comes from `prepare`, or from a switch that has not been resumed.
    pub(super) unsafe fn switch(from: &Cell<Context>, to: Context) {
        if RUNNING.get() == 0 {
            RUNNING.set(ConvertThreadToFiber(std::ptr::null()) as usize);
        }
        from.set(RUNNING.replace(to));
        SwitchToFiber(to as *const _);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn it_stops_and_goes_on_where_it_was() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let inside = Rc::clone(&seen);
        let coroutine = Coroutine::new(move |pause| {
            for step in 0..3 {
                inside.borrow_mut().push(step);
                pause.pause();
            }
        })
        .unwrap();
        for steps in 1..=3 {
            assert!(coroutine.resume());
            assert_eq!(seen.borrow().len(), steps);
        }
        assert!(!coroutine.resume());
        assert!(!coroutine.resume());
    }

    #[test]
    fn one_can_run_another() {
        let coroutine = Coroutine::new(|pause| {
            let inner = Coroutine::new(|pause| pause.pause()).unwrap();
            assert!(inner.resume());
            pause.pause();
            assert!(!inner.resume());
        })
        .unwrap();
        assert!(coroutine.resume());
        assert!(!coroutine.resume());
    }

    #[test]
    fn a_panic_ends_it_and_nothing_else() {
        let coroutine = Coroutine::new(|_| panic!("expected by the test")).unwrap();
        assert!(!coroutine.resume());
    }
}
