//! One runtime, and how far its code has come.

use std::cell::RefCell;
use std::rc::Rc;

use rquickjs::promise::PromiseState;
use rquickjs::{
    CatchResultExt, CaughtError, Context, Ctx, Function, Module, Object, Persistent, Runtime, Value,
};

use super::library::Shared;
use super::loader::Modules;
use super::value;

/// What the code is at. Dropped before the runtime, which these are values of.
#[derive(Default)]
struct State {
    exports: Option<Persistent<Object<'static>>>,
    function: Option<Persistent<Function<'static>>>,
    argument: Option<Persistent<Value<'static>>>,
    returned: Option<Persistent<Value<'static>>>,
}

pub(super) struct Session {
    state: RefCell<State>,
    shared: Rc<Shared>,
    context: Context,
    runtime: Runtime,
}

pub(super) enum Outcome {
    Waits,
    /// See `value`.
    Value(Vec<u8>),
}

/// What a step of the code gives, or its error as the engine writes it.
type Step<T> = Result<T, String>;

/// Why a module did not run.
pub(super) enum Unrun {
    Read(String),
    Run(String),
}

/// A step that was asked for before its time.
fn early() -> String {
    "internal error: there is nothing to go on with".to_string()
}

fn told(error: CaughtError<'_>) -> String {
    error.to_string()
}

impl Session {
    pub(super) fn new(modules: Modules) -> rquickjs::Result<Self> {
        let runtime = Runtime::new()?;
        let (names, sources) = modules.split();
        runtime.set_loader(names, sources);
        let context = Context::full(&runtime)?;
        let shared = Rc::new(Shared::default());
        context.with(|ctx| shared.keep_in(&ctx))?;
        Ok(Self {
            state: RefCell::default(),
            shared,
            context,
            runtime,
        })
    }

    fn with<T>(&self, step: impl for<'js> FnOnce(&Ctx<'js>, &mut State) -> Step<T>) -> Step<T> {
        self.context
            .with(|ctx| step(&ctx, &mut self.state.borrow_mut()))
    }

    /// Run one of the program's own modules.
    pub(super) fn prepare(&self, name: String) -> Step<()> {
        self.context.with(|ctx| {
            let run = Module::import(&ctx, name).and_then(|run| run.finish::<Value>());
            run.catch(&ctx).map(drop).map_err(told)
        })
    }

    /// Read a module and run it. What it throws only shows in what it did not
    /// get to export.
    pub(super) fn run(&self, name: String, source: &str) -> Result<(), Unrun> {
        self.context.with(|ctx| {
            let module = Module::declare(ctx.clone(), name, source).catch(&ctx);
            let module = module.map_err(|why| Unrun::Read(told(why)))?;
            let exports = module.eval().and_then(|(module, _)| module.namespace());
            let exports = exports.catch(&ctx).map_err(|why| Unrun::Run(told(why)))?;
            self.state.borrow_mut().exports = Some(Persistent::save(&ctx, exports));
            Ok(())
        })
    }

    pub(super) fn run_jobs(&self) {
        self.context.with(|ctx| while ctx.execute_pending_job() {});
    }

    pub(super) fn function(&self, name: &str) -> Step<()> {
        self.with(|ctx, state| {
            let exports = state.exports.clone().ok_or_else(early)?;
            let found = exports.restore(ctx).and_then(|all| all.get(name));
            let function: Function = found.catch(ctx).map_err(told)?;
            state.function = Some(Persistent::save(ctx, function));
            Ok(())
        })
    }

    pub(super) fn argument(&self, json: &str) -> Step<()> {
        self.with(|ctx, state| {
            let value = ctx.json_parse(json).catch(ctx).map_err(told)?;
            state.argument = Some(Persistent::save(ctx, value));
            Ok(())
        })
    }

    pub(super) fn call(&self) -> Step<()> {
        let (function, argument) = {
            let mut state = self.state.borrow_mut();
            let function = state.function.take().ok_or_else(early)?;
            (function, state.argument.take().ok_or_else(early)?)
        };
        self.context.with(|ctx| {
            let argument = argument.restore(&ctx);
            let called = function
                .restore(&ctx)
                .and_then(|function| function.call::<_, Value>((argument?,)));
            let returned = called.catch(&ctx).map_err(told)?;
            self.state.borrow_mut().returned = Some(Persistent::save(&ctx, returned));
            Ok(())
        })
    }

    /// Answer the call of this number that the code made to the page.
    pub(super) fn wake(&self, call: f64, worked: bool, said: &str) -> Step<()> {
        self.context.with(|ctx| {
            let wake = self.shared.waker().ok_or_else(early)?;
            wake.restore(&ctx)
                .and_then(|wake| wake.call::<_, ()>((call, worked, said)))
                .catch(&ctx)
                .map_err(told)
        })
    }

    pub(super) fn outcome(&self) -> Step<Outcome> {
        self.with(|ctx, state| {
            let returned = state.returned.clone().ok_or_else(early)?;
            let returned = returned.restore(ctx).catch(ctx).map_err(told)?;
            let value = match returned.as_promise() {
                Some(promise) if promise.state() == PromiseState::Pending => {
                    return Ok(Outcome::Waits)
                }
                Some(promise) => match promise.result::<Value>() {
                    Some(settled) => settled.catch(ctx).map_err(told)?,
                    None => return Ok(Outcome::Waits),
                },
                None => returned,
            };
            let mut out = Vec::new();
            value::write(&value, &mut out)?;
            Ok(Outcome::Value(out))
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.state.take();
        self.shared.let_go();
        // What still waits is freed with the runtime.
        self.runtime.run_gc();
    }
}
