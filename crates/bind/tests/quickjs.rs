//! One class, bound once, driven from QuickJS.

use std::sync::Arc;

use codemod_bind::quickjs::QuickJs;
use codemod_bind::{Call, Engine, Env, Error, JsValue, Result};
use rquickjs::{Context, Ctx, Object, Runtime, Value};

#[codemod_bind::class(name = "Counter")]
#[derive(Clone)]
struct Counter {
    start: u32,
    label: Arc<String>,
}

#[derive(codemod_bind::Object, Debug, Clone, PartialEq)]
struct Span {
    start_pos: u32,
    end_pos: u32,
    #[bind(rename = "text")]
    inserted: Option<String>,
}

#[codemod_bind::methods]
impl Counter {
    #[bind(constructor)]
    fn new(start: Option<u32>) -> Result<Self> {
        match start {
            Some(13) => Err(Error::range_error("unlucky")),
            start => Ok(Counter {
                start: start.unwrap_or(0),
                label: Arc::new("made in JavaScript".into()),
            }),
        }
    }

    fn next(&self, by: Option<u32>) -> u32 {
        self.start + by.unwrap_or(1)
    }

    #[bind(getter)]
    fn label(&self) -> String {
        self.label.to_string()
    }

    fn spans(&self, spans: Vec<Span>) -> Vec<Span> {
        spans
            .into_iter()
            .map(|span| Span {
                end_pos: span.end_pos + self.start,
                ..span
            })
            .collect()
    }

    fn json(&self, value: serde_json::Value) -> serde_json::Value {
        serde_json::json!({ "got": value })
    }

    fn fail(&self) -> Result<()> {
        Err(Error::type_error("not today"))
    }

    fn engine<E: Engine>(&self, env: Env<'_, '_, E>) -> &'static str {
        env.engine()
    }

    fn child(&self, start: u32) -> Option<Counter> {
        (start > self.start).then(|| Counter {
            start,
            label: Arc::clone(&self.label),
        })
    }

    fn sum(&self, other: Counter) -> u32 {
        self.start + other.start
    }

    /// Calls back into JavaScript; what it throws propagates.
    fn text_of<E: Engine>(&self, value: JsValue<'_, E>) -> Result<String> {
        value.call_method("text", &[])
    }

    #[bind(name = "_hidden")]
    fn hidden(&self) -> bool {
        true
    }

    #[bind(skip)]
    #[allow(dead_code)]
    fn helper() -> u32 {
        7
    }

    #[bind(raw = "quickjs")]
    fn this_back<'e>(&self, call: Call<'_, 'e, QuickJs>) -> Result<Value<'e>> {
        Ok(call.this.clone())
    }
}

#[codemod_bind::function(name = "makeCounter")]
fn make_counter(start: u32) -> Counter {
    Counter {
        start,
        label: Arc::new("made in Rust".into()),
    }
}

fn with_ctx(f: impl FnOnce(Ctx<'_>)) {
    let runtime = Runtime::new().unwrap();
    let context = Context::full(&runtime).unwrap();
    context.with(|ctx| {
        let globals = ctx.globals();
        codemod_bind::quickjs::define::<Counter>(&globals).unwrap();
        globals
            .set(
                "makeCounter",
                codemod_bind::quickjs::function::<make_counter>(&ctx).unwrap(),
            )
            .unwrap();
        f(ctx)
    });
}

fn eval<T: for<'js> rquickjs::FromJs<'js>>(ctx: &Ctx<'_>, code: &str) -> T {
    match ctx.eval::<T, _>(code) {
        Ok(value) => value,
        Err(rquickjs::Error::Exception) => {
            let exception = ctx.catch();
            panic!("{code}: threw {exception:?}");
        }
        Err(error) => panic!("{code}: {error}"),
    }
}

#[test]
fn methods_getters_and_conversions() {
    with_ctx(|ctx| {
        assert_eq!(eval::<u32>(&ctx, "makeCounter(4).next()"), 5);
        assert_eq!(eval::<u32>(&ctx, "makeCounter(4).next(10)"), 14);
        assert_eq!(eval::<String>(&ctx, "makeCounter(1).label"), "made in Rust");
        assert!(eval::<bool>(&ctx, "makeCounter(1)._hidden()"));
        assert!(eval::<bool>(&ctx, "makeCounter(1).helper === undefined"));
        assert_eq!(eval::<String>(&ctx, "makeCounter(1).engine()"), "quickjs");
        assert_eq!(
            eval::<String>(
                &ctx,
                "JSON.stringify(makeCounter(2).spans([{ startPos: 1, endPos: 3, text: 'x' }, { startPos: 0, endPos: 0 }]))"
            ),
            r#"[{"startPos":1,"endPos":5,"text":"x"},{"startPos":0,"endPos":2,"text":null}]"#
        );
        assert_eq!(
            eval::<String>(
                &ctx,
                "JSON.stringify(makeCounter(0).json({ a: [1, 2.5, 'x', null, undefined], f() {}, u: undefined }))"
            ),
            r#"{"got":{"a":[1,2.5,"x",null,null]}}"#
        );
        assert!(eval::<bool>(&ctx, "makeCounter(3).child(2) === null"));
        assert_eq!(eval::<u32>(&ctx, "makeCounter(3).child(9).next()"), 10);
        assert_eq!(eval::<u32>(&ctx, "makeCounter(3).sum(makeCounter(4))"), 7);
        assert_eq!(
            eval::<String>(&ctx, "makeCounter(3).textOf({ text() { return 'hi' } })"),
            "hi"
        );
        assert!(eval::<bool>(
            &ctx,
            "const c = makeCounter(1); c.thisBack() === c"
        ));
        assert!(eval::<bool>(&ctx, "makeCounter(1) instanceof Counter"));
    });
}

#[test]
fn errors_throw_the_right_kind() {
    with_ctx(|ctx| {
        let thrown = |code: &str| {
            eval::<String>(
                &ctx,
                &format!("try {{ {code}; 'no error' }} catch (e) {{ e.constructor.name + ': ' + e.message }}"),
            )
        };
        assert_eq!(thrown("makeCounter(1).fail()"), "TypeError: not today");
        assert_eq!(thrown("new Counter(13)"), "RangeError: unlucky");
        assert_eq!(
            thrown("makeCounter('x')"),
            "TypeError: expected a number, got string"
        );
        assert_eq!(
            thrown("makeCounter(1).spans([{ startPos: 'a' }])"),
            "TypeError: startPos: expected a number, got string"
        );
        assert_eq!(
            thrown("makeCounter(1).sum({})"),
            "TypeError: expected a Counter, got object"
        );
        assert_eq!(
            thrown("makeCounter(1).textOf({ text() { throw new SyntaxError('mine') } })"),
            "SyntaxError: mine"
        );
        assert_eq!(
            thrown("Counter.prototype.next.call({})"),
            "TypeError: this is not a Counter"
        );
    });
}

#[test]
fn constructor_and_rust_side_values() {
    with_ctx(|ctx| {
        assert_eq!(eval::<u32>(&ctx, "new Counter(2).next()"), 3);
        assert_eq!(
            eval::<String>(&ctx, "new Counter().label"),
            "made in JavaScript"
        );

        // Classes are rquickjs values too, both ways.
        let counter: Counter = eval(&ctx, "makeCounter(8)");
        assert_eq!(counter.start, 8);
        let globals: Object = ctx.globals();
        globals.set("fromRust", make_counter(20)).unwrap();
        assert_eq!(eval::<u32>(&ctx, "fromRust.next(1)"), 21);
        assert_eq!(
            codemod_bind::quickjs::with_instance::<Counter, _>(
                &globals.get::<_, Value>("fromRust").unwrap(),
                |counter| counter.start
            ),
            Some(20)
        );
    });
}
