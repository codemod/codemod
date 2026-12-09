//! One binding interface for the JavaScript engines Codemod runs Rust in.
//!
//! A class or function is written once, in plain Rust, and each engine
//! exports it:
//!
//! ```ignore
//! use codemod_bind::{Engine, Env, Result};
//!
//! #[codemod_bind::class(name = "Counter")]
//! #[derive(Clone)]
//! pub struct Counter { start: u32 }
//!
//! #[codemod_bind::methods]
//! impl Counter {
//!     // `counter.next(by)`: arguments and results convert on their own.
//!     pub fn next(&self, by: Option<u32>) -> u32 { self.start + by.unwrap_or(1) }
//!
//!     // `counter.label`, a getter.
//!     #[bind(getter)]
//!     pub fn label(&self) -> String { format!("from {}", self.start) }
//!
//!     // Methods that need the engine take an `Env`, and are generic over it.
//!     pub fn engine<E: Engine>(&self, env: Env<'_, '_, E>) -> &'static str { env.engine() }
//! }
//!
//! #[codemod_bind::function(name = "counter")]
//! pub fn counter(start: u32) -> Result<Counter> { Ok(Counter { start }) }
//! ```
//!
//! QuickJS takes `Counter` and `counter` as rquickjs values
//! ([`quickjs::define`], [`quickjs::function`], or any rquickjs API, since
//! classes implement rquickjs's `IntoJs` and `FromJs`); the Node.js addon
//! exports them with [`napi::export_class`] and [`napi::export_function`].
//!
//! The engines meet at [`Engine`], a handful of primitives (read a string,
//! make an object, call a method, wrap a class instance). Everything else,
//! the conversions of options, arrays, JSON and plain objects included, is
//! written once over those primitives. A member that only one engine can
//! have is marked `#[bind(raw = "quickjs")]` (or `"napi"`) and takes that
//! engine's [`Call`] directly.

use std::any::TypeId;
use std::fmt;

pub use codemod_bind_macros::{class, function, methods, Object};

#[cfg(feature = "napi")]
pub mod napi;
#[cfg(feature = "quickjs")]
pub mod quickjs;

#[cfg(feature = "quickjs")]
#[doc(hidden)]
pub use rquickjs;

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// Which JavaScript error an [`Error`] throws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    Error,
    TypeError,
    RangeError,
}

/// An error a binding throws into JavaScript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Throw a new error with this message.
    Throw { kind: ErrorKind, message: String },
    /// The engine already has an exception pending, thrown by JavaScript the
    /// binding called; it propagates as it is.
    Pending,
}

impl Error {
    /// An `Error`.
    pub fn new(message: impl Into<String>) -> Self {
        Error::Throw {
            kind: ErrorKind::Error,
            message: message.into(),
        }
    }

    /// A `TypeError`.
    pub fn type_error(message: impl Into<String>) -> Self {
        Error::Throw {
            kind: ErrorKind::TypeError,
            message: message.into(),
        }
    }

    /// A `RangeError`.
    pub fn range_error(message: impl Into<String>) -> Self {
        Error::Throw {
            kind: ErrorKind::RangeError,
            message: message.into(),
        }
    }

    /// The message, empty for [`Error::Pending`].
    pub fn message(&self) -> &str {
        match self {
            Error::Throw { message, .. } => message,
            Error::Pending => "",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Throw { message, .. } => f.write_str(message),
            Error::Pending => f.write_str("a JavaScript exception is pending"),
        }
    }
}

impl std::error::Error for Error {}

impl From<String> for Error {
    fn from(message: String) -> Self {
        Error::new(message)
    }
}

impl From<&str> for Error {
    fn from(message: &str) -> Self {
        Error::new(message)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

// ---------------------------------------------------------------------------
// Engines
// ---------------------------------------------------------------------------

/// What a JavaScript value is, as far as conversions care.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Undefined,
    Null,
    Bool,
    Number,
    String,
    Array,
    /// Any other object, class instances included.
    Object,
    Function,
    /// Symbols, BigInts and the like, which no conversion takes.
    Other,
}

impl Kind {
    /// The name error messages give it (`got number`).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Undefined => "undefined",
            Kind::Null => "null",
            Kind::Bool => "boolean",
            Kind::Number => "number",
            Kind::String => "string",
            Kind::Array => "array",
            Kind::Object => "object",
            Kind::Function => "function",
            Kind::Other => "value",
        }
    }

    /// `undefined` or `null`.
    pub fn is_nullish(self) -> bool {
        matches!(self, Kind::Undefined | Kind::Null)
    }

    /// Anything property access works on: objects, arrays and functions.
    pub fn is_object(self) -> bool {
        matches!(self, Kind::Object | Kind::Array | Kind::Function)
    }
}

/// A JavaScript engine: the primitives every conversion and class is
/// written over. `Cx` is what a call runs in (a QuickJS `Ctx`, a Node-API
/// `napi_env`); `Value` a JavaScript value, valid for the call's `'e`.
pub trait Engine: Sized + 'static {
    type Cx<'e>: Clone;
    type Value<'e>: Clone;

    /// `"quickjs"` or `"napi"`.
    const NAME: &'static str;

    fn kind<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Kind;
    fn to_bool<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Result<bool>;
    fn to_number<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Result<f64>;
    fn to_string<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Result<String>;
    fn array_len<'e>(cx: &Self::Cx<'e>, array: &Self::Value<'e>) -> Result<u32>;
    fn array_get<'e>(
        cx: &Self::Cx<'e>,
        array: &Self::Value<'e>,
        index: u32,
    ) -> Result<Self::Value<'e>>;
    /// The object's own enumerable string keys.
    fn keys<'e>(cx: &Self::Cx<'e>, object: &Self::Value<'e>) -> Result<Vec<String>>;
    fn get<'e>(cx: &Self::Cx<'e>, object: &Self::Value<'e>, key: &str) -> Result<Self::Value<'e>>;
    /// `object[name](...args)`; a type error when `object[name]` is not a
    /// function, [`Error::Pending`] when it throws.
    fn call_method<'e>(
        cx: &Self::Cx<'e>,
        object: &Self::Value<'e>,
        name: &str,
        args: &[Self::Value<'e>],
    ) -> Result<Self::Value<'e>>;

    fn undefined<'e>(cx: &Self::Cx<'e>) -> Result<Self::Value<'e>>;
    fn null<'e>(cx: &Self::Cx<'e>) -> Result<Self::Value<'e>>;
    fn bool<'e>(cx: &Self::Cx<'e>, value: bool) -> Result<Self::Value<'e>>;
    fn number<'e>(cx: &Self::Cx<'e>, value: f64) -> Result<Self::Value<'e>>;
    fn string<'e>(cx: &Self::Cx<'e>, value: &str) -> Result<Self::Value<'e>>;
    fn array<'e>(cx: &Self::Cx<'e>, items: Vec<Self::Value<'e>>) -> Result<Self::Value<'e>>;
    fn object<'e>(cx: &Self::Cx<'e>) -> Result<Self::Value<'e>>;
    fn set<'e>(
        cx: &Self::Cx<'e>,
        object: &Self::Value<'e>,
        key: &str,
        value: Self::Value<'e>,
    ) -> Result<()>;

    /// A new JavaScript instance of class `T` holding `value`.
    fn wrap<'e, T: Class>(cx: &Self::Cx<'e>, value: T) -> Result<Self::Value<'e>>;
    /// The `T` a JavaScript instance holds, cloned; a type error for any
    /// other value.
    fn unwrap<'e, T: Class>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Result<T>;

    /// The QuickJS context, when this is QuickJS: for the host state only
    /// QuickJS runtimes keep (userdata).
    #[cfg(feature = "quickjs")]
    fn as_quickjs<'a, 'e>(cx: &'a Self::Cx<'e>) -> Option<&'a rquickjs::Ctx<'e>> {
        let _ = cx;
        None
    }
}

// ---------------------------------------------------------------------------
// Conversions
// ---------------------------------------------------------------------------

/// A Rust value from a JavaScript one. Written once, over [`Engine`].
pub trait FromJs<'e, E: Engine>: Sized {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self>;
}

/// A JavaScript value from a Rust one. Written once, over [`Engine`].
pub trait IntoJs<'e, E: Engine> {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>>;
}

fn expected<'e, E: Engine>(cx: &E::Cx<'e>, value: &E::Value<'e>, what: &str) -> Error {
    Error::type_error(format!(
        "expected {what}, got {}",
        E::kind(cx, value).name()
    ))
}

impl<'e, E: Engine> FromJs<'e, E> for bool {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        match E::kind(cx, &value) {
            Kind::Bool => E::to_bool(cx, &value),
            _ => Err(expected::<E>(cx, &value, "a boolean")),
        }
    }
}

impl<'e, E: Engine> FromJs<'e, E> for f64 {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        match E::kind(cx, &value) {
            Kind::Number => E::to_number(cx, &value),
            _ => Err(expected::<E>(cx, &value, "a number")),
        }
    }
}

macro_rules! numbers {
    ($($ty:ty),*) => {$(
        impl<'e, E: Engine> FromJs<'e, E> for $ty {
            /// A JavaScript number, truncated (and saturated) to the type.
            fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
                Ok(<f64 as FromJs<'e, E>>::from_js(cx, value)? as $ty)
            }
        }

        impl<'e, E: Engine> IntoJs<'e, E> for $ty {
            fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
                E::number(cx, self as f64)
            }
        }
    )*};
}

numbers!(f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl<'e, E: Engine> IntoJs<'e, E> for f64 {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        E::number(cx, self)
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for bool {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        E::bool(cx, self)
    }
}

impl<'e, E: Engine> FromJs<'e, E> for String {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        match E::kind(cx, &value) {
            Kind::String => E::to_string(cx, &value),
            _ => Err(expected::<E>(cx, &value, "a string")),
        }
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for String {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        E::string(cx, &self)
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for &str {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        E::string(cx, self)
    }
}

/// `undefined` (and anything else) in; `undefined` out.
impl<'e, E: Engine> FromJs<'e, E> for () {
    fn from_js(_cx: &E::Cx<'e>, _value: E::Value<'e>) -> Result<Self> {
        Ok(())
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for () {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        E::undefined(cx)
    }
}

/// `undefined` and `null` are `None`; `None` is `null`.
impl<'e, E: Engine, T: FromJs<'e, E>> FromJs<'e, E> for Option<T> {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        if E::kind(cx, &value).is_nullish() {
            Ok(None)
        } else {
            T::from_js(cx, value).map(Some)
        }
    }
}

impl<'e, E: Engine, T: IntoJs<'e, E>> IntoJs<'e, E> for Option<T> {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        match self {
            Some(value) => <T as IntoJs<'e, E>>::into_js(value, cx),
            None => E::null(cx),
        }
    }
}

impl<'e, E: Engine, T: FromJs<'e, E>> FromJs<'e, E> for Vec<T> {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        if E::kind(cx, &value) != Kind::Array {
            return Err(expected::<E>(cx, &value, "an array"));
        }
        let len = E::array_len(cx, &value)?;
        (0..len)
            .map(|index| T::from_js(cx, E::array_get(cx, &value, index)?))
            .collect()
    }
}

impl<'e, E: Engine, T: IntoJs<'e, E>> IntoJs<'e, E> for Vec<T> {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        let items = self
            .into_iter()
            .map(|item| <T as IntoJs<'e, E>>::into_js(item, cx))
            .collect::<Result<Vec<_>>>()?;
        E::array(cx, items)
    }
}

/// As `JSON.stringify` sees it: `undefined` and functions in objects are
/// left out, and are `null` in arrays and at the top.
impl<'e, E: Engine> FromJs<'e, E> for serde_json::Value {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        use serde_json::Value as Json;
        Ok(match E::kind(cx, &value) {
            Kind::Undefined | Kind::Null | Kind::Function | Kind::Other => Json::Null,
            Kind::Bool => Json::Bool(E::to_bool(cx, &value)?),
            Kind::Number => {
                let number = E::to_number(cx, &value)?;
                if number.fract() == 0.0 && number.abs() < 9_007_199_254_740_992.0 {
                    Json::Number((number as i64).into())
                } else {
                    serde_json::Number::from_f64(number)
                        .map(Json::Number)
                        .unwrap_or(Json::Null)
                }
            }
            Kind::String => Json::String(E::to_string(cx, &value)?),
            Kind::Array => {
                let len = E::array_len(cx, &value)?;
                let mut items = Vec::with_capacity(len as usize);
                for index in 0..len {
                    items.push(<Self as FromJs<'e, E>>::from_js(
                        cx,
                        E::array_get(cx, &value, index)?,
                    )?);
                }
                Json::Array(items)
            }
            Kind::Object => {
                let mut map = serde_json::Map::new();
                for key in E::keys(cx, &value)? {
                    let item = E::get(cx, &value, &key)?;
                    if matches!(E::kind(cx, &item), Kind::Undefined | Kind::Function) {
                        continue;
                    }
                    map.insert(key, <Self as FromJs<'e, E>>::from_js(cx, item)?);
                }
                Json::Object(map)
            }
        })
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for serde_json::Value {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        use serde_json::Value as Json;
        match self {
            Json::Null => E::null(cx),
            Json::Bool(value) => E::bool(cx, value),
            Json::Number(number) => E::number(cx, number.as_f64().unwrap_or(f64::NAN)),
            Json::String(value) => E::string(cx, &value),
            Json::Array(items) => <Vec<serde_json::Value> as IntoJs<'e, E>>::into_js(items, cx),
            Json::Object(map) => {
                let object = E::object(cx)?;
                for (key, item) in map {
                    E::set(
                        cx,
                        &object,
                        &key,
                        <serde_json::Value as IntoJs<'e, E>>::into_js(item, cx)?,
                    )?;
                }
                Ok(object)
            }
        }
    }
}

/// A result: its value, or its error thrown. (Bound functions that return a
/// `Result` throw its error themselves; this covers results inside values.)
impl<'e, E: Engine, T: IntoJs<'e, E>> IntoJs<'e, E> for Result<T> {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        self.and_then(|value| <T as IntoJs<'e, E>>::into_js(value, cx))
    }
}

/// One of two types: the first that converts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Either<A, B> {
    A(A),
    B(B),
}

impl<'e, E: Engine, A: FromJs<'e, E>, B: FromJs<'e, E>> FromJs<'e, E> for Either<A, B> {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        match A::from_js(cx, value.clone()) {
            Ok(a) => Ok(Either::A(a)),
            Err(Error::Pending) => Err(Error::Pending),
            Err(_) => B::from_js(cx, value).map(Either::B),
        }
    }
}

impl<'e, E: Engine, A: IntoJs<'e, E>, B: IntoJs<'e, E>> IntoJs<'e, E> for Either<A, B> {
    fn into_js(self, cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        match self {
            Either::A(a) => <A as IntoJs<'e, E>>::into_js(a, cx),
            Either::B(b) => <B as IntoJs<'e, E>>::into_js(b, cx),
        }
    }
}

/// Any JavaScript value, as it is, for the call it came in.
pub struct JsValue<'e, E: Engine> {
    cx: E::Cx<'e>,
    value: E::Value<'e>,
}

impl<'e, E: Engine> Clone for JsValue<'e, E> {
    fn clone(&self) -> Self {
        JsValue {
            cx: self.cx.clone(),
            value: self.value.clone(),
        }
    }
}

impl<'e, E: Engine> JsValue<'e, E> {
    pub fn kind(&self) -> Kind {
        E::kind(&self.cx, &self.value)
    }

    /// The value as `T`.
    pub fn to<T: FromJs<'e, E>>(&self) -> Result<T> {
        T::from_js(&self.cx, self.value.clone())
    }

    /// The engine's own value.
    pub fn raw(&self) -> &E::Value<'e> {
        &self.value
    }

    /// The property `key`, as `T`.
    pub fn get<T: FromJs<'e, E>>(&self, key: &str) -> Result<T> {
        T::from_js(&self.cx, E::get(&self.cx, &self.value, key)?)
    }

    /// `value[name](...args)`, as `T`.
    pub fn call_method<T: FromJs<'e, E>>(&self, name: &str, args: &[E::Value<'e>]) -> Result<T> {
        T::from_js(&self.cx, E::call_method(&self.cx, &self.value, name, args)?)
    }
}

impl<'e, E: Engine> FromJs<'e, E> for JsValue<'e, E> {
    fn from_js(cx: &E::Cx<'e>, value: E::Value<'e>) -> Result<Self> {
        Ok(JsValue {
            cx: cx.clone(),
            value,
        })
    }
}

impl<'e, E: Engine> IntoJs<'e, E> for JsValue<'e, E> {
    fn into_js(self, _cx: &E::Cx<'e>) -> Result<E::Value<'e>> {
        Ok(self.value)
    }
}

// ---------------------------------------------------------------------------
// Calls, classes and functions
// ---------------------------------------------------------------------------

/// A call into Rust: the context, `this` and the arguments.
pub struct Call<'a, 'e, E: Engine> {
    pub cx: &'a E::Cx<'e>,
    pub this: &'a E::Value<'e>,
    pub args: &'a [E::Value<'e>],
}

impl<'a, 'e, E: Engine> Clone for Call<'a, 'e, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, 'e, E: Engine> Copy for Call<'a, 'e, E> {}

impl<'a, 'e, E: Engine> Call<'a, 'e, E> {
    /// Argument `index` as `T`; a missing argument is `undefined`.
    pub fn arg<T: FromJs<'e, E>>(&self, index: usize) -> Result<T> {
        match self.args.get(index) {
            Some(value) => T::from_js(self.cx, value.clone()),
            None => T::from_js(self.cx, E::undefined(self.cx)?),
        }
    }

    pub fn env(&self) -> Env<'a, 'e, E> {
        Env { cx: self.cx }
    }
}

/// What a binding can ask of the engine it runs in.
pub struct Env<'a, 'e, E: Engine> {
    cx: &'a E::Cx<'e>,
}

impl<'a, 'e, E: Engine> Clone for Env<'a, 'e, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<'a, 'e, E: Engine> Copy for Env<'a, 'e, E> {}

impl<'a, 'e, E: Engine> Env<'a, 'e, E> {
    /// The engine's context.
    pub fn cx(&self) -> &'a E::Cx<'e> {
        self.cx
    }

    /// `"quickjs"` or `"napi"`.
    pub fn engine(&self) -> &'static str {
        E::NAME
    }

    /// The QuickJS context, when this is QuickJS.
    #[cfg(feature = "quickjs")]
    pub fn quickjs(&self) -> Option<&'a rquickjs::Ctx<'e>> {
        E::as_quickjs(self.cx)
    }
}

/// A method or getter, called with `this` already unwrapped to the class.
pub type MethodFn<T, E> = for<'a, 'e> fn(&T, Call<'a, 'e, E>) -> Result<<E as Engine>::Value<'e>>;

/// A constructor, `new Class(...)`.
pub type ConstructorFn<T, E> = for<'a, 'e> fn(Call<'a, 'e, E>) -> Result<T>;

/// A function, `fn(...)`.
pub type FunctionFn<E> = for<'a, 'e> fn(Call<'a, 'e, E>) -> Result<<E as Engine>::Value<'e>>;

pub enum MemberKind<T, E: Engine> {
    Method(MethodFn<T, E>),
    Getter(MethodFn<T, E>),
}

impl<T, E: Engine> Clone for MemberKind<T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, E: Engine> Copy for MemberKind<T, E> {}

/// A property on a class's prototype.
pub struct Member<T, E: Engine> {
    pub name: &'static str,
    pub kind: MemberKind<T, E>,
}

impl<T, E: Engine> Clone for Member<T, E> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, E: Engine> Copy for Member<T, E> {}

impl<T, E: Engine> Member<T, E> {
    pub fn method(name: &'static str, call: MethodFn<T, E>) -> Self {
        Member {
            name,
            kind: MemberKind::Method(call),
        }
    }

    pub fn getter(name: &'static str, call: MethodFn<T, E>) -> Self {
        Member {
            name,
            kind: MemberKind::Getter(call),
        }
    }
}

/// The members of a class; `#[codemod_bind::methods]` implements it.
pub trait Methods: Sized + 'static {
    fn members<E: Engine>() -> Vec<Member<Self, E>>;

    /// `new Class(...)`; `None` makes the class not constructible from
    /// JavaScript.
    fn constructor<E: Engine>() -> Option<ConstructorFn<Self, E>> {
        None
    }
}

/// A Rust type JavaScript holds instances of; `#[codemod_bind::class]`
/// implements it. Instances are cloned out of JavaScript when passed back in
/// as arguments, so keep a class cheap to clone (an `Arc` inside).
pub trait Class: Methods + Clone {
    const NAME: &'static str;
}

/// A function; `#[codemod_bind::function]` implements it on a type named
/// as the function.
pub trait HostFunction: 'static {
    const NAME: &'static str;
    fn call<'a, 'e, E: Engine>(call: Call<'a, 'e, E>) -> Result<E::Value<'e>>;
}

/// A field's conversion error, saying which field.
#[doc(hidden)]
pub fn field_error(error: Error, key: &str) -> Error {
    match error {
        Error::Throw { kind, message } => Error::Throw {
            kind,
            message: format!("{key}: {message}"),
        },
        Error::Pending => Error::Pending,
    }
}

/// `member` when `E` is `F`: how a raw member, written for one engine,
/// joins the generic member list.
#[doc(hidden)]
pub fn only<E: Engine, F: Engine, T: 'static>(member: Member<T, F>) -> Option<Member<T, E>> {
    if TypeId::of::<E>() == TypeId::of::<F>() {
        // SAFETY: `E` and `F` are the same type, so these are too.
        Some(unsafe { std::mem::transmute_copy::<Member<T, F>, Member<T, E>>(&member) })
    } else {
        None
    }
}

/// Expand to the tokens when `codemod-bind` is built with QuickJS.
#[cfg(feature = "quickjs")]
#[macro_export]
#[doc(hidden)]
macro_rules! __quickjs {
    ($($tokens:tt)*) => { $($tokens)* };
}

#[cfg(not(feature = "quickjs"))]
#[macro_export]
#[doc(hidden)]
macro_rules! __quickjs {
    ($($tokens:tt)*) => {};
}

/// Expand to the tokens when `codemod-bind` is built with Node-API.
#[cfg(feature = "napi")]
#[macro_export]
#[doc(hidden)]
macro_rules! __napi {
    ($($tokens:tt)*) => { $($tokens)* };
}

#[cfg(not(feature = "napi"))]
#[macro_export]
#[doc(hidden)]
macro_rules! __napi {
    ($($tokens:tt)*) => {};
}
