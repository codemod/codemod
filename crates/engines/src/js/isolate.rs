//! One QuickJS runtime with LLRT's modules, which leaves everything else to
//! the program: which module an import means, what its source is, and what
//! every function that is not JavaScript's or ast-grep's does.
//!
//! It runs as a [`Coroutine`]. When its code calls the program, or has
//! nothing left to run, it stops, and [`Isolate::resume`] returns what for.

use std::cell::{Cell, RefCell};
use std::future::{poll_fn, Future};
use std::pin::pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, PoisonError};
use std::task::{Context as Waiting, Poll, Wake, Waker};
use std::time::Duration;

use rquickjs::function::Rest;
use rquickjs::promise::MaybePromise;
use rquickjs::{
    async_with, AsyncContext, AsyncRuntime, CatchResultExt, Ctx, Exception, Function, Module,
    Object, Result, Value,
};
use serde::Deserialize;

use super::coroutine::{Coroutine, Pause};
use super::nodes::Roots;
use super::{llrt, modules, value};
use crate::lock;

#[derive(Deserialize)]
pub(crate) struct Opening {
    /// The module to run: it exports `run()`, and `wake(value)` for what the
    /// program says while nothing else runs.
    main: String,
    /// LLRT's modules that the code gets; see `llrt`.
    modules: Vec<String>,
    /// How long work that `run()` left behind may take to finish.
    #[serde(default)]
    grace_ms: u64,
}

/// Why an isolate stopped.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stop {
    /// It is over: null, or what went wrong as a string.
    Over = 0,
    /// It called the program: the call's name, and the arguments as an array.
    Call = 1,
    /// Nothing can run until the program or a timer wakes it.
    Idle = 2,
}

/// What other threads may do to an isolate.
#[derive(Default)]
pub(crate) struct Control {
    canceled: AtomicBool,
    awake: Mutex<bool>,
    changed: Condvar,
}

impl Control {
    /// Interrupt the code, or no longer.
    pub(crate) fn cancel(&self, canceled: bool) {
        self.canceled.store(canceled, Ordering::SeqCst);
        self.wake_up();
    }

    fn wake_up(&self) {
        *lock(&self.awake) = true;
        self.changed.notify_all();
    }

    /// Wait until something can run again, but not longer than this.
    pub(crate) fn wait(&self, at_most: Duration) -> bool {
        let (awake, _) = self
            .changed
            .wait_timeout_while(lock(&self.awake), at_most, |awake| !*awake)
            .unwrap_or_else(PoisonError::into_inner);
        *awake
    }
}

impl Wake for Control {
    fn wake(self: Arc<Self>) {
        self.wake_up();
    }
}

/// What both sides of an isolate see.
pub(super) struct Shared {
    pause: RefCell<Option<Pause>>,
    stop: Cell<Stop>,
    said: RefCell<Vec<u8>>,
    answer: RefCell<Vec<u8>>,
    /// The program will not answer any more.
    closing: Cell<bool>,
    pub(super) roots: Roots,
    control: Arc<Control>,
}

/// LLRT's timers and requests. They only need its threads: isolates are
/// polled where they are resumed.
static TOKIO: LazyLock<tokio::runtime::Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("codemod-js")
        .enable_all()
        .build()
        .expect("threads for timers and requests")
});

pub(crate) struct Isolate {
    coroutine: Coroutine,
    shared: Rc<Shared>,
}

const GONE: &str = "the program that runs this code has stopped";

impl Isolate {
    pub(crate) fn new(opening: Opening, control: Arc<Control>) -> std::io::Result<Self> {
        let shared = Rc::new(Shared {
            pause: RefCell::default(),
            stop: Cell::new(Stop::Over),
            said: RefCell::default(),
            answer: RefCell::default(),
            closing: Cell::new(false),
            roots: Roots::default(),
            control,
        });
        let inside = Rc::clone(&shared);
        let coroutine = Coroutine::new(move |pause| {
            *inside.pause.borrow_mut() = Some(pause.clone());
            // Until the end is known: a panic has no other way to say so.
            let mut end = End {
                shared: &inside,
                why: Some("internal error: the isolate panicked".to_string()),
            };
            end.why = inside.drive(run(&inside, &opening)).err();
        })?;
        Ok(Self { coroutine, shared })
    }

    pub(crate) fn roots(&self) -> &Roots {
        &self.shared.roots
    }

    /// Go on with the answer to what the isolate stopped for.
    pub(crate) fn resume(&self, answer: &[u8]) -> Stop {
        let mut kept = self.shared.answer.borrow_mut();
        kept.clear();
        kept.extend_from_slice(answer);
        drop(kept);
        // Isolates that run inside another's calls leave before it goes on.
        let _tokio = TOKIO.enter();
        self.coroutine.resume();
        self.shared.stop.get()
    }

    /// What the isolate said when it stopped.
    pub(crate) fn said(&self) -> std::cell::Ref<'_, Vec<u8>> {
        self.shared.said.borrow()
    }
}

impl Drop for Isolate {
    fn drop(&mut self) {
        self.shared.closing.set(true);
        self.shared.control.cancel(true);
        // Every call and wait now ends at once, so the code does too.
        let _tokio = TOKIO.enter();
        while self.coroutine.resume() {
            if self.shared.stop.get() == Stop::Idle {
                self.shared.control.wait(Duration::from_millis(10));
            }
        }
    }
}

/// Says how the isolate ended, however it does.
struct End<'s> {
    shared: &'s Shared,
    why: Option<String>,
}

impl Drop for End<'_> {
    fn drop(&mut self) {
        // The coroutine holds the isolate's state, and that the coroutine.
        self.shared.pause.borrow_mut().take();
        self.shared.stop.set(Stop::Over);
        let mut said = self.shared.said.borrow_mut();
        said.clear();
        value::string_or_null(&mut said, self.why.as_deref());
    }
}

impl Shared {
    fn stop(&self, why: Stop) {
        self.stop.set(why);
        let pause = self.pause.borrow().clone();
        if let Some(pause) = pause {
            pause.pause();
        }
    }

    /// Call the program. `arguments` writes them, and gives their number.
    pub(super) fn call<'js>(
        &self,
        ctx: &Ctx<'js>,
        name: &str,
        arguments: impl FnOnce(&mut Vec<u8>) -> Result<()>,
    ) -> Result<Value<'js>> {
        // Reading an argument can run code that calls too, so the message is
        // made apart from the one being kept.
        let mut message = std::mem::take(&mut *self.said.borrow_mut());
        message.clear();
        value::text(&mut message, name);
        arguments(&mut message)?;
        if self.closing.get() {
            return Err(Exception::throw_message(ctx, GONE));
        }
        *self.said.borrow_mut() = message;
        self.stop(Stop::Call);
        if self.closing.get() {
            return Err(Exception::throw_message(ctx, GONE));
        }
        let mut answer = std::mem::take(&mut *self.answer.borrow_mut());
        let read = if answer.is_empty() {
            Ok(Value::new_undefined(ctx.clone()))
        } else {
            value::Reader::new(&answer).read(ctx, &self.roots)
        };
        self.roots.release();
        // What is left here would be news to `listen`.
        answer.clear();
        *self.answer.borrow_mut() = answer;
        read
    }

    /// Run a future on this stack, stopping whenever it has to wait.
    fn drive<T>(&self, future: impl Future<Output = T>) -> T {
        let mut future = pin!(future);
        let waker = Waker::from(Arc::clone(&self.control));
        let mut waiting = Waiting::from_waker(&waker);
        loop {
            *lock(&self.control.awake) = false;
            if let Poll::Ready(value) = future.as_mut().poll(&mut waiting) {
                return value;
            }
            self.answer.borrow_mut().clear();
            self.said.borrow_mut().clear();
            self.stop(Stop::Idle);
        }
    }

    /// What the program woke the isolate with, if it said anything.
    fn news<'js>(&self, ctx: &Ctx<'js>) -> Option<Result<Value<'js>>> {
        let news = std::mem::take(&mut *self.answer.borrow_mut());
        if news.is_empty() {
            return None;
        }
        let read = value::Reader::new(&news).read(ctx, &self.roots);
        self.roots.release();
        Some(read)
    }
}

/// Clears the timers that the code left, whose callbacks LLRT keeps outside
/// the runtime: QuickJS aborts the process when a runtime is freed while
/// something still holds its values.
const TRACK_TIMERS: &str = include_str!("track_timers.js");

async fn run(shared: &Rc<Shared>, opening: &Opening) -> std::result::Result<(), String> {
    let runtime = AsyncRuntime::new().map_err(|e| e.to_string())?;
    let control = Arc::clone(&shared.control);
    let interrupted = move || control.canceled.load(Ordering::SeqCst);
    runtime
        .set_interrupt_handler(Some(Box::new(interrupted)))
        .await;
    let (names, sources, globals) = llrt::modules(&opening.modules)?.build();
    let (names, sources) = modules::asking(shared, names, sources);
    runtime.set_loader(names, sources).await;
    let context = AsyncContext::full(&runtime)
        .await
        .map_err(|e| e.to_string())?;

    let ended = async_with!(context => |ctx| {
        let code = async {
            globals.attach(&ctx)?;
            ctx.eval::<(), _>(TRACK_TIMERS)?;
            let main: Object = listen(&ctx, shared, None, Module::import(&ctx, opening.main.as_str())?.into_future()).await?;
            let wake: Function = main.get("wake")?;
            let run: Function = main.get("run")?;
            let running: MaybePromise = run.call(())?;
            listen::<Value>(&ctx, shared, Some(&wake), running.into_future()).await
        };
        code.await.catch(&ctx).map(drop).map_err(|e| e.to_string())
    })
    .await;
    shut_down(&runtime, &context, Duration::from_millis(opening.grace_ms)).await;
    ended
}

/// Wait for a promise, and hand `wake` what the program says meanwhile.
async fn listen<'js, T>(
    ctx: &Ctx<'js>,
    shared: &Shared,
    wake: Option<&Function<'js>>,
    settled: impl Future<Output = Result<T>>,
) -> Result<T> {
    let mut settled = pin!(settled);
    poll_fn(|waiting| loop {
        if shared.closing.get() {
            return Poll::Ready(Err(Exception::throw_message(ctx, GONE)));
        }
        if let Poll::Ready(settled) = settled.as_mut().poll(waiting) {
            return Poll::Ready(settled);
        }
        let Some(news) = shared.news(ctx) else {
            return Poll::Pending;
        };
        let told = news.and_then(|news| match wake {
            Some(wake) => wake.call::<_, ()>((news,)),
            None => Ok(()),
        });
        if let Err(error) = told {
            return Poll::Ready(Err(error));
        }
    })
    .await
}

/// Let work that the code left behind finish for a while, and clear its
/// timers as it goes, which it may start more of. What is pending after that
/// is freed with the runtime.
///
/// `AsyncRuntime::idle` is not for this: when a job throws, as every job of
/// interrupted code does, it prints, and frees a context that it does not own.
async fn shut_down(runtime: &AsyncRuntime, context: &AsyncContext, grace: Duration) {
    let deadline = tokio::time::Instant::now() + grace;
    let mut slice = Duration::from_millis(1);
    clear_timers(context).await;
    while runtime.is_job_pending().await && tokio::time::Instant::now() < deadline {
        async_with!(context => |_ctx| { tokio::time::sleep(slice).await }).await;
        slice = (slice * 2).min(Duration::from_millis(50));
        clear_timers(context).await;
    }
}

async fn clear_timers(context: &AsyncContext) {
    async_with!(context => |ctx| {
        if ctx.eval::<(), _>(r#"globalThis[Symbol.for("codemod.clearTimers")]?.()"#).is_err() {
            ctx.catch();
        }
    })
    .await;
}

/// `host(name, ...arguments)`, which calls the program.
pub(super) fn host<'js>(ctx: &Ctx<'js>, shared: &Rc<Shared>) -> Result<Function<'js>> {
    let shared = Rc::downgrade(shared);
    let call = move |ctx: Ctx<'js>, name: String, arguments: Rest<Value<'js>>| {
        let Some(shared) = shared.upgrade() else {
            return Err(Exception::throw_message(&ctx, GONE));
        };
        shared.call(&ctx, &name, |message| {
            value::items(message, arguments.0.len());
            for argument in &arguments.0 {
                value::write(&ctx, &shared.roots, argument, message)?;
            }
            Ok(())
        })
    };
    Function::new(ctx.clone(), call)
}
