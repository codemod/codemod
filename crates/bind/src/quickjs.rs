//! QuickJS, through rquickjs.
//!
//! Classes are rquickjs classes ([`Instance<T>`]), built from the class's
//! member list the first time a context needs the prototype. Every class and
//! [`Object`](crate::Object) also implements rquickjs's own `IntoJs` and
//! `FromJs`, so the rest of an rquickjs host passes them around as usual.

use rquickjs::{
    class::{JsClass, Readable, Trace, Tracer},
    function::{Constructor, Rest, This},
    object::Accessor,
    Array, Class as QClass, Ctx, Exception, Function, JsLifetime, Object, Type, Value,
};

use crate::{
    Call, Class, Engine, Error, ErrorKind, FromJs, HostFunction, IntoJs, Kind, MemberKind,
};

/// The QuickJS engine.
pub struct QuickJs;

impl From<rquickjs::Error> for Error {
    fn from(error: rquickjs::Error) -> Self {
        match error {
            rquickjs::Error::Exception => Error::Pending,
            error @ (rquickjs::Error::FromJs { .. } | rquickjs::Error::IntoJs { .. }) => {
                Error::type_error(error.to_string())
            }
            error => Error::new(error.to_string()),
        }
    }
}

/// `error`, thrown in `ctx`.
pub fn throw(ctx: &Ctx<'_>, error: Error) -> rquickjs::Error {
    match error {
        Error::Pending => rquickjs::Error::Exception,
        Error::Throw { kind, message } => match kind {
            ErrorKind::Error => Exception::throw_message(ctx, &message),
            ErrorKind::TypeError => Exception::throw_type(ctx, &message),
            ErrorKind::RangeError => Exception::throw_range(ctx, &message),
        },
    }
}

fn object<'a, 'js>(value: &'a Value<'js>) -> crate::Result<&'a Object<'js>> {
    value
        .as_object()
        .ok_or_else(|| Error::type_error(format!("expected an object, got {}", value.type_name())))
}

impl Engine for QuickJs {
    type Cx<'e> = Ctx<'e>;
    type Value<'e> = Value<'e>;

    const NAME: &'static str = "quickjs";

    fn kind<'e>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Kind {
        match value.type_of() {
            Type::Uninitialized | Type::Undefined => Kind::Undefined,
            Type::Null => Kind::Null,
            Type::Bool => Kind::Bool,
            Type::Int | Type::Float => Kind::Number,
            Type::String => Kind::String,
            Type::Array => Kind::Array,
            Type::Function | Type::Constructor => Kind::Function,
            Type::Object | Type::Exception | Type::Promise | Type::Proxy => Kind::Object,
            Type::Symbol | Type::Module | Type::BigInt | Type::Unknown => Kind::Other,
        }
    }

    fn to_bool<'e>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<bool> {
        value.as_bool().ok_or_else(|| {
            Error::type_error(format!("expected a boolean, got {}", value.type_name()))
        })
    }

    fn to_number<'e>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<f64> {
        value.as_number().ok_or_else(|| {
            Error::type_error(format!("expected a number, got {}", value.type_name()))
        })
    }

    fn to_string<'e>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<String> {
        match value.as_string() {
            Some(string) => Ok(string.to_string()?),
            None => Err(Error::type_error(format!(
                "expected a string, got {}",
                value.type_name()
            ))),
        }
    }

    fn array_len<'e>(_cx: &Self::Cx<'e>, array: &Self::Value<'e>) -> crate::Result<u32> {
        match array.as_array() {
            Some(array) => Ok(array.len() as u32),
            None => Err(Error::type_error(format!(
                "expected an array, got {}",
                array.type_name()
            ))),
        }
    }

    fn array_get<'e>(
        _cx: &Self::Cx<'e>,
        array: &Self::Value<'e>,
        index: u32,
    ) -> crate::Result<Self::Value<'e>> {
        match array.as_array() {
            Some(array) => Ok(array.get(index as usize)?),
            None => Err(Error::type_error(format!(
                "expected an array, got {}",
                array.type_name()
            ))),
        }
    }

    fn keys<'e>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<Vec<String>> {
        Ok(object(value)?
            .keys::<String>()
            .collect::<rquickjs::Result<Vec<_>>>()?)
    }

    fn get<'e>(
        _cx: &Self::Cx<'e>,
        value: &Self::Value<'e>,
        key: &str,
    ) -> crate::Result<Self::Value<'e>> {
        Ok(object(value)?.get(key)?)
    }

    fn call_method<'e>(
        _cx: &Self::Cx<'e>,
        value: &Self::Value<'e>,
        name: &str,
        args: &[Self::Value<'e>],
    ) -> crate::Result<Self::Value<'e>> {
        let object = object(value)?;
        let method: Self::Value<'e> = object.get(name)?;
        let Some(method) = method.as_function() else {
            return Err(Error::type_error(format!("{name} is not a function")));
        };
        Ok(method.call((This(object.clone()), Rest(args.to_vec())))?)
    }

    fn undefined<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        Ok(Value::new_undefined(cx.clone()))
    }

    fn null<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        Ok(Value::new_null(cx.clone()))
    }

    fn bool<'e>(cx: &Self::Cx<'e>, value: bool) -> crate::Result<Self::Value<'e>> {
        Ok(Value::new_bool(cx.clone(), value))
    }

    fn number<'e>(cx: &Self::Cx<'e>, value: f64) -> crate::Result<Self::Value<'e>> {
        Ok(Value::new_number(cx.clone(), value))
    }

    fn string<'e>(cx: &Self::Cx<'e>, value: &str) -> crate::Result<Self::Value<'e>> {
        Ok(rquickjs::String::from_str(cx.clone(), value)?.into_value())
    }

    fn array<'e>(cx: &Self::Cx<'e>, items: Vec<Self::Value<'e>>) -> crate::Result<Self::Value<'e>> {
        let array = Array::new(cx.clone())?;
        for (index, item) in items.into_iter().enumerate() {
            array.set(index, item)?;
        }
        Ok(array.into_value())
    }

    fn object<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        Ok(Object::new(cx.clone())?.into_value())
    }

    fn set<'e>(
        _cx: &Self::Cx<'e>,
        value: &Self::Value<'e>,
        key: &str,
        item: Self::Value<'e>,
    ) -> crate::Result<()> {
        Ok(object(value)?.set(key, item)?)
    }

    fn wrap<'e, T: Class>(cx: &Self::Cx<'e>, value: T) -> crate::Result<Self::Value<'e>> {
        Ok(QClass::instance(cx.clone(), Instance(value))?.into_value())
    }

    fn unwrap<'e, T: Class>(_cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<T> {
        match value
            .as_object()
            .and_then(QClass::<Instance<T>>::from_object)
        {
            Some(class) => Ok(class.borrow().0.clone()),
            None => Err(Error::type_error(format!(
                "expected a {}, got {}",
                T::NAME,
                value.type_name()
            ))),
        }
    }

    fn as_quickjs<'a, 'e>(cx: &'a Self::Cx<'e>) -> Option<&'a Ctx<'e>> {
        Some(cx)
    }
}

/// The rquickjs class behind a [`Class`] `T`.
pub struct Instance<T>(pub T);

// SAFETY: `T: 'static` holds no JavaScript values, so it is the same type in
// every context lifetime.
unsafe impl<'js, T: 'static> JsLifetime<'js> for Instance<T> {
    type Changed<'to> = Instance<T>;
}

impl<'js, T> Trace<'js> for Instance<T> {
    fn trace<'a>(&self, _tracer: Tracer<'a, 'js>) {}
}

impl<'js, T: Class> JsClass<'js> for Instance<T> {
    const NAME: &'static str = T::NAME;

    type Mutable = Readable;

    fn prototype(ctx: &Ctx<'js>) -> rquickjs::Result<Option<Object<'js>>> {
        let prototype = Object::new(ctx.clone())?;
        for member in T::members::<QuickJs>() {
            match member.kind {
                MemberKind::Method(call) => {
                    let function = Function::new(
                        ctx.clone(),
                        move |ctx: Ctx<'js>, this: This<Value<'js>>, args: Rest<Value<'js>>| {
                            call_member::<T>(call, &ctx, &this.0, &args.0)
                        },
                    )?
                    .with_name(member.name)?;
                    prototype.set(member.name, function)?;
                }
                MemberKind::Getter(call) => {
                    prototype.prop(
                        member.name,
                        Accessor::new_get(move |ctx: Ctx<'js>, this: This<Value<'js>>| {
                            call_member::<T>(call, &ctx, &this.0, &[])
                        }),
                    )?;
                }
            }
        }
        Ok(Some(prototype))
    }

    fn constructor(ctx: &Ctx<'js>) -> rquickjs::Result<Option<Constructor<'js>>> {
        let construct = T::constructor::<QuickJs>();
        Constructor::new_class::<Instance<T>, _, _>(
            ctx.clone(),
            move |ctx: Ctx<'js>,
                  args: Rest<Value<'js>>|
                  -> rquickjs::Result<QClass<'js, Instance<T>>> {
                let Some(construct) = construct else {
                    return Err(Exception::throw_type(
                        &ctx,
                        &format!("'{}' is not constructible", T::NAME),
                    ));
                };
                let this = Value::new_undefined(ctx.clone());
                let value = construct(Call {
                    cx: &ctx,
                    this: &this,
                    args: &args.0,
                })
                .map_err(|error| throw(&ctx, error))?;
                QClass::instance(ctx.clone(), Instance(value))
            },
        )
        .map(Some)
    }
}

fn call_member<'js, T: Class>(
    call: crate::MethodFn<T, QuickJs>,
    ctx: &Ctx<'js>,
    this: &Value<'js>,
    args: &[Value<'js>],
) -> rquickjs::Result<Value<'js>> {
    let Some(class) = this
        .as_object()
        .and_then(QClass::<Instance<T>>::from_object)
    else {
        return Err(Exception::throw_type(
            ctx,
            &format!("this is not a {}", T::NAME),
        ));
    };
    let instance = class.borrow();
    call(
        &instance.0,
        Call {
            cx: ctx,
            this,
            args,
        },
    )
    .map_err(|error| throw(ctx, error))
}

/// `value` as a QuickJS value: what classes' and objects' rquickjs `IntoJs`
/// does.
pub fn into_js<'js, T: IntoJs<'js, QuickJs>>(
    ctx: &Ctx<'js>,
    value: T,
) -> rquickjs::Result<Value<'js>> {
    value.into_js(ctx).map_err(|error| throw(ctx, error))
}

/// `T` from a QuickJS value: what classes' and objects' rquickjs `FromJs`
/// does.
pub fn from_js<'js, T: FromJs<'js, QuickJs>>(
    ctx: &Ctx<'js>,
    value: Value<'js>,
) -> rquickjs::Result<T> {
    T::from_js(ctx, value).map_err(|error| throw(ctx, error))
}

/// Class `T`'s prototype in `ctx`.
pub fn prototype<'js, T: Class>(ctx: &Ctx<'js>) -> rquickjs::Result<Object<'js>> {
    QClass::<Instance<T>>::prototype(ctx)?
        .ok_or_else(|| Exception::throw_message(ctx, &format!("{} has no prototype", T::NAME)))
}

/// Put class `T`'s constructor on `object`, as `object[T::NAME]`.
pub fn define<'js, T: Class>(object: &Object<'js>) -> rquickjs::Result<()> {
    QClass::<Instance<T>>::define(object)
}

/// The instance of `T` a value holds, borrowed for `f`.
pub fn with_instance<'js, T: Class, R>(value: &Value<'js>, f: impl FnOnce(&T) -> R) -> Option<R> {
    let class = value
        .as_object()
        .and_then(QClass::<Instance<T>>::from_object)?;
    let instance = class.borrow();
    Some(f(&instance.0))
}

/// Function `F` as a QuickJS function.
pub fn function<'js, F: HostFunction>(ctx: &Ctx<'js>) -> rquickjs::Result<Function<'js>> {
    Function::new(
        ctx.clone(),
        |ctx: Ctx<'js>, this: This<Value<'js>>, args: Rest<Value<'js>>| {
            F::call::<QuickJs>(Call {
                cx: &ctx,
                this: &this.0,
                args: &args.0,
            })
            .map_err(|error| throw(&ctx, error))
        },
    )?
    .with_name(F::NAME)
}
