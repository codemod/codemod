//! Node.js and Bun, through Node-API.
//!
//! Classes are defined in each environment the first time it needs them,
//! from the class's member list, and cached per environment. An instance
//! owns its Rust value (`napi_wrap`, dropped by the finalizer) and carries a
//! type tag, so a method called on the wrong object throws instead of
//! reading another type.
//!
//! Export what JavaScript should see from the addon's module init:
//! [`export_class`] and [`export_function`].

use std::any::TypeId;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ffi::{c_void, CString};
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

use napi::sys;

use crate::{Call, Class, Engine, Error, ErrorKind, HostFunction, Kind, MemberKind, MethodFn};

/// The Node-API engine.
pub struct Napi;

/// The environment a call runs in.
#[derive(Clone, Copy)]
pub struct NapiCx<'e> {
    env: sys::napi_env,
    _call: PhantomData<&'e ()>,
}

impl<'e> NapiCx<'e> {
    /// # Safety
    /// `env` is the environment of the call in progress.
    pub unsafe fn new(env: sys::napi_env) -> Self {
        NapiCx {
            env,
            _call: PhantomData,
        }
    }

    pub fn raw(&self) -> sys::napi_env {
        self.env
    }
}

/// A JavaScript value, valid for the call in progress.
#[derive(Clone, Copy)]
pub struct NapiValue<'e> {
    raw: sys::napi_value,
    _call: PhantomData<&'e ()>,
}

impl<'e> NapiValue<'e> {
    /// # Safety
    /// `raw` is a value of the call in progress.
    pub unsafe fn new(raw: sys::napi_value) -> Self {
        NapiValue {
            raw,
            _call: PhantomData,
        }
    }

    pub fn raw(&self) -> sys::napi_value {
        self.raw
    }
}

impl From<Error> for napi::Error {
    fn from(error: Error) -> Self {
        napi::Error::from_reason(error.to_string())
    }
}

/// The result of a Node-API call: [`Error::Pending`] when it left an
/// exception pending.
fn check(env: sys::napi_env, status: sys::napi_status) -> crate::Result<()> {
    if status == sys::Status::napi_ok {
        return Ok(());
    }
    let mut info: *const sys::napi_extended_error_info = ptr::null();
    let message = unsafe {
        if sys::napi_get_last_error_info(env, &mut info) == sys::Status::napi_ok
            && !info.is_null()
            && !(*info).error_message.is_null()
        {
            std::ffi::CStr::from_ptr((*info).error_message)
                .to_string_lossy()
                .into_owned()
        } else {
            format!("Node-API status {status}")
        }
    };
    let mut pending = false;
    unsafe { sys::napi_is_exception_pending(env, &mut pending) };
    if pending || status == sys::Status::napi_pending_exception {
        return Err(Error::Pending);
    }
    Err(Error::new(message))
}

fn cstring(text: &str) -> CString {
    CString::new(text.replace('\0', "\u{fffd}")).expect("NUL bytes were replaced")
}

/// Throw `error` in `env`, unless it is already pending.
fn throw(env: sys::napi_env, error: Error) {
    let Error::Throw { kind, message } = error else {
        return;
    };
    let message = cstring(&message);
    unsafe {
        match kind {
            ErrorKind::Error => sys::napi_throw_error(env, ptr::null(), message.as_ptr()),
            ErrorKind::TypeError => sys::napi_throw_type_error(env, ptr::null(), message.as_ptr()),
            ErrorKind::RangeError => {
                sys::napi_throw_range_error(env, ptr::null(), message.as_ptr())
            }
        };
    }
}

/// Run a callback's body: errors and panics thrown as JavaScript errors.
fn guard(
    env: sys::napi_env,
    body: impl FnOnce() -> crate::Result<sys::napi_value>,
) -> sys::napi_value {
    let result = catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(|panic| {
        let message = panic
            .downcast_ref::<&str>()
            .map(|text| text.to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".to_string());
        Err(Error::new(format!("panic in native code: {message}")))
    });
    match result {
        Ok(value) => value,
        Err(error) => {
            throw(env, error);
            ptr::null_mut()
        }
    }
}

fn string_value(env: sys::napi_env, text: &str) -> crate::Result<sys::napi_value> {
    let mut value = ptr::null_mut();
    check(env, unsafe {
        sys::napi_create_string_utf8(env, text.as_ptr().cast(), text.len() as isize, &mut value)
    })?;
    Ok(value)
}

fn read_string(env: sys::napi_env, value: sys::napi_value) -> crate::Result<String> {
    let mut len = 0;
    check(env, unsafe {
        sys::napi_get_value_string_utf8(env, value, ptr::null_mut(), 0, &mut len)
    })?;
    let mut buffer = vec![0u8; len + 1];
    let mut written = 0;
    check(env, unsafe {
        sys::napi_get_value_string_utf8(
            env,
            value,
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            &mut written,
        )
    })?;
    buffer.truncate(written);
    Ok(String::from_utf8(buffer)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned()))
}

fn type_of(env: sys::napi_env, value: sys::napi_value) -> sys::napi_valuetype {
    let mut kind = sys::ValueType::napi_undefined;
    unsafe { sys::napi_typeof(env, value, &mut kind) };
    kind
}

impl Engine for Napi {
    type Cx<'e> = NapiCx<'e>;
    type Value<'e> = NapiValue<'e>;

    const NAME: &'static str = "napi";

    fn kind<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> Kind {
        match type_of(cx.env, value.raw) {
            sys::ValueType::napi_undefined => Kind::Undefined,
            sys::ValueType::napi_null => Kind::Null,
            sys::ValueType::napi_boolean => Kind::Bool,
            sys::ValueType::napi_number => Kind::Number,
            sys::ValueType::napi_string => Kind::String,
            sys::ValueType::napi_function => Kind::Function,
            sys::ValueType::napi_object => {
                let mut is_array = false;
                unsafe { sys::napi_is_array(cx.env, value.raw, &mut is_array) };
                if is_array {
                    Kind::Array
                } else {
                    Kind::Object
                }
            }
            _ => Kind::Other,
        }
    }

    fn to_bool<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<bool> {
        let mut result = false;
        check(cx.env, unsafe {
            sys::napi_get_value_bool(cx.env, value.raw, &mut result)
        })?;
        Ok(result)
    }

    fn to_number<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<f64> {
        let mut result = 0.0;
        check(cx.env, unsafe {
            sys::napi_get_value_double(cx.env, value.raw, &mut result)
        })?;
        Ok(result)
    }

    fn to_string<'e>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<String> {
        read_string(cx.env, value.raw)
    }

    fn array_len<'e>(cx: &Self::Cx<'e>, array: &Self::Value<'e>) -> crate::Result<u32> {
        let mut len = 0;
        check(cx.env, unsafe {
            sys::napi_get_array_length(cx.env, array.raw, &mut len)
        })?;
        Ok(len)
    }

    fn array_get<'e>(
        cx: &Self::Cx<'e>,
        array: &Self::Value<'e>,
        index: u32,
    ) -> crate::Result<Self::Value<'e>> {
        let mut item = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_get_element(cx.env, array.raw, index, &mut item)
        })?;
        Ok(unsafe { NapiValue::new(item) })
    }

    fn keys<'e>(cx: &Self::Cx<'e>, object: &Self::Value<'e>) -> crate::Result<Vec<String>> {
        let mut names = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_get_all_property_names(
                cx.env,
                object.raw,
                sys::KeyCollectionMode::own_only,
                sys::KeyFilter::enumerable | sys::KeyFilter::skip_symbols,
                sys::KeyConversion::numbers_to_strings,
                &mut names,
            )
        })?;
        let names = unsafe { NapiValue::new(names) };
        let len = Self::array_len(cx, &names)?;
        (0..len)
            .map(|index| read_string(cx.env, Self::array_get(cx, &names, index)?.raw))
            .collect()
    }

    fn get<'e>(
        cx: &Self::Cx<'e>,
        object: &Self::Value<'e>,
        key: &str,
    ) -> crate::Result<Self::Value<'e>> {
        let key = string_value(cx.env, key)?;
        let mut value = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_get_property(cx.env, object.raw, key, &mut value)
        })?;
        Ok(unsafe { NapiValue::new(value) })
    }

    fn call_method<'e>(
        cx: &Self::Cx<'e>,
        object: &Self::Value<'e>,
        name: &str,
        args: &[Self::Value<'e>],
    ) -> crate::Result<Self::Value<'e>> {
        let method = Self::get(cx, object, name)?;
        if type_of(cx.env, method.raw) != sys::ValueType::napi_function {
            return Err(Error::type_error(format!("{name} is not a function")));
        }
        let argv: Vec<sys::napi_value> = args.iter().map(|arg| arg.raw).collect();
        let mut result = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_call_function(
                cx.env,
                object.raw,
                method.raw,
                argv.len(),
                argv.as_ptr(),
                &mut result,
            )
        })?;
        Ok(unsafe { NapiValue::new(result) })
    }

    fn undefined<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        let mut value = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_get_undefined(cx.env, &mut value)
        })?;
        Ok(unsafe { NapiValue::new(value) })
    }

    fn null<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        let mut value = ptr::null_mut();
        check(cx.env, unsafe { sys::napi_get_null(cx.env, &mut value) })?;
        Ok(unsafe { NapiValue::new(value) })
    }

    fn bool<'e>(cx: &Self::Cx<'e>, value: bool) -> crate::Result<Self::Value<'e>> {
        let mut result = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_get_boolean(cx.env, value, &mut result)
        })?;
        Ok(unsafe { NapiValue::new(result) })
    }

    fn number<'e>(cx: &Self::Cx<'e>, value: f64) -> crate::Result<Self::Value<'e>> {
        let mut result = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_create_double(cx.env, value, &mut result)
        })?;
        Ok(unsafe { NapiValue::new(result) })
    }

    fn string<'e>(cx: &Self::Cx<'e>, value: &str) -> crate::Result<Self::Value<'e>> {
        Ok(unsafe { NapiValue::new(string_value(cx.env, value)?) })
    }

    fn array<'e>(cx: &Self::Cx<'e>, items: Vec<Self::Value<'e>>) -> crate::Result<Self::Value<'e>> {
        let mut array = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_create_array_with_length(cx.env, items.len(), &mut array)
        })?;
        for (index, item) in items.into_iter().enumerate() {
            check(cx.env, unsafe {
                sys::napi_set_element(cx.env, array, index as u32, item.raw)
            })?;
        }
        Ok(unsafe { NapiValue::new(array) })
    }

    fn object<'e>(cx: &Self::Cx<'e>) -> crate::Result<Self::Value<'e>> {
        let mut object = ptr::null_mut();
        check(cx.env, unsafe {
            sys::napi_create_object(cx.env, &mut object)
        })?;
        Ok(unsafe { NapiValue::new(object) })
    }

    fn set<'e>(
        cx: &Self::Cx<'e>,
        object: &Self::Value<'e>,
        key: &str,
        value: Self::Value<'e>,
    ) -> crate::Result<()> {
        let key = string_value(cx.env, key)?;
        check(cx.env, unsafe {
            sys::napi_set_property(cx.env, object.raw, key, value.raw)
        })
    }

    fn wrap<'e, T: Class>(cx: &Self::Cx<'e>, value: T) -> crate::Result<Self::Value<'e>> {
        let constructor = constructor::<T>(cx.env)?;
        let mut instance = ptr::null_mut();
        CONSTRUCTING.with(|constructing| constructing.set(true));
        let status =
            unsafe { sys::napi_new_instance(cx.env, constructor, 0, ptr::null(), &mut instance) };
        CONSTRUCTING.with(|constructing| constructing.set(false));
        check(cx.env, status)?;
        attach(cx.env, instance, value)?;
        Ok(unsafe { NapiValue::new(instance) })
    }

    fn unwrap<'e, T: Class>(cx: &Self::Cx<'e>, value: &Self::Value<'e>) -> crate::Result<T> {
        with_unwrapped(cx.env, value.raw, T::clone)
    }
}

thread_local! {
    /// Set while [`Napi::wrap`] makes an instance, so the class's
    /// constructor callback leaves `this` for it to fill.
    static CONSTRUCTING: Cell<bool> = const { Cell::new(false) };
    /// Each environment's class constructors, by class.
    static CLASSES: RefCell<HashMap<(usize, TypeId), sys::napi_ref>> = RefCell::new(HashMap::new());
    /// Environments with a cleanup hook that forgets their classes.
    static HOOKED: RefCell<HashSet<usize>> = RefCell::new(HashSet::new());
}

/// The type tag instances of `T` carry.
fn tag<T: 'static>() -> sys::napi_type_tag {
    let half = |salt: u8| {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (salt, TypeId::of::<T>()).hash(&mut hasher);
        hasher.finish()
    };
    sys::napi_type_tag {
        lower: half(0),
        upper: half(1),
    }
}

unsafe extern "C" fn finalize<T>(_env: sys::napi_env, data: *mut c_void, _hint: *mut c_void) {
    drop(Box::from_raw(data.cast::<T>()));
}

/// Make `object` hold `value`.
fn attach<T: Class>(env: sys::napi_env, object: sys::napi_value, value: T) -> crate::Result<()> {
    let data = Box::into_raw(Box::new(value));
    let status = unsafe {
        sys::napi_wrap(
            env,
            object,
            data.cast(),
            Some(finalize::<T>),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    if let Err(error) = check(env, status) {
        drop(unsafe { Box::from_raw(data) });
        return Err(error);
    }
    check(env, unsafe {
        sys::napi_type_tag_object(env, object, &tag::<T>())
    })
}

/// `f` of the `T` that `object` holds; a type error for any other value.
fn with_unwrapped<T: Class, R>(
    env: sys::napi_env,
    object: sys::napi_value,
    f: impl FnOnce(&T) -> R,
) -> crate::Result<R> {
    let not_instance = || Error::type_error(format!("expected a {}", T::NAME));
    if type_of(env, object) != sys::ValueType::napi_object {
        return Err(not_instance());
    }
    let mut tagged = false;
    check(env, unsafe {
        sys::napi_check_object_type_tag(env, object, &tag::<T>(), &mut tagged)
    })?;
    if !tagged {
        return Err(not_instance());
    }
    let mut data = ptr::null_mut();
    check(env, unsafe { sys::napi_unwrap(env, object, &mut data) })?;
    if data.is_null() {
        return Err(not_instance());
    }
    // SAFETY: the type tag says `object` was wrapped by `attach::<T>`, and
    // the object, so the box, lives for the call.
    Ok(f(unsafe { &*data.cast::<T>() }))
}

/// `this`, the arguments and the callback data of a call.
unsafe fn call_info(
    env: sys::napi_env,
    info: sys::napi_callback_info,
) -> crate::Result<(sys::napi_value, Vec<sys::napi_value>, *mut c_void)> {
    let mut argc = 8;
    let mut argv = vec![ptr::null_mut(); argc];
    let mut this = ptr::null_mut();
    let mut data = ptr::null_mut();
    check(
        env,
        sys::napi_get_cb_info(
            env,
            info,
            &mut argc,
            argv.as_mut_ptr(),
            &mut this,
            &mut data,
        ),
    )?;
    if argc > argv.len() {
        argv = vec![ptr::null_mut(); argc];
        check(
            env,
            sys::napi_get_cb_info(
                env,
                info,
                &mut argc,
                argv.as_mut_ptr(),
                &mut this,
                &mut data,
            ),
        )?;
    }
    argv.truncate(argc);
    Ok((this, argv, data))
}

fn values<'e>(raw: &[sys::napi_value]) -> Vec<NapiValue<'e>> {
    raw.iter()
        .map(|&value| unsafe { NapiValue::new(value) })
        .collect()
}

unsafe extern "C" fn member_callback<T: Class>(
    env: sys::napi_env,
    info: sys::napi_callback_info,
) -> sys::napi_value {
    guard(env, || {
        let (this, args, data) = call_info(env, info)?;
        // SAFETY: `define` gave this property a boxed `MethodFn<T, Napi>`.
        let call = *data.cast::<MethodFn<T, Napi>>();
        let cx = NapiCx::new(env);
        let this_value = NapiValue::new(this);
        let args = values(&args);
        let result = with_unwrapped::<T, _>(env, this, |instance| {
            call(
                instance,
                Call {
                    cx: &cx,
                    this: &this_value,
                    args: &args,
                },
            )
        })??;
        Ok(result.raw)
    })
}

unsafe extern "C" fn constructor_callback<T: Class>(
    env: sys::napi_env,
    info: sys::napi_callback_info,
) -> sys::napi_value {
    guard(env, || {
        let (this, args, _) = call_info(env, info)?;
        if CONSTRUCTING.with(Cell::get) {
            return Ok(this);
        }
        let Some(construct) = T::constructor::<Napi>() else {
            return Err(Error::type_error(format!(
                "'{}' is not constructible",
                T::NAME
            )));
        };
        let cx = NapiCx::new(env);
        let this_value = NapiValue::new(this);
        let args = values(&args);
        let value = construct(Call {
            cx: &cx,
            this: &this_value,
            args: &args,
        })?;
        attach(env, this, value)?;
        Ok(this)
    })
}

unsafe extern "C" fn function_callback<F: HostFunction>(
    env: sys::napi_env,
    info: sys::napi_callback_info,
) -> sys::napi_value {
    guard(env, || {
        let (this, args, _) = call_info(env, info)?;
        let cx = NapiCx::new(env);
        let this_value = NapiValue::new(this);
        let args = values(&args);
        Ok(F::call::<Napi>(Call {
            cx: &cx,
            this: &this_value,
            args: &args,
        })?
        .raw)
    })
}

unsafe extern "C" fn forget_classes(env: *mut c_void) {
    let env = env as usize;
    CLASSES.with(|classes| classes.borrow_mut().retain(|(owner, _), _| *owner != env));
    HOOKED.with(|hooked| hooked.borrow_mut().remove(&env));
}

/// Class `T`'s constructor in `env`, defined the first time.
fn constructor<T: Class>(env: sys::napi_env) -> crate::Result<sys::napi_value> {
    let key = (env as usize, TypeId::of::<T>());
    if let Some(reference) = CLASSES.with(|classes| classes.borrow().get(&key).copied()) {
        let mut constructor = ptr::null_mut();
        check(env, unsafe {
            sys::napi_get_reference_value(env, reference, &mut constructor)
        })?;
        return Ok(constructor);
    }

    let members = T::members::<Napi>();
    let names: Vec<CString> = members.iter().map(|member| cstring(member.name)).collect();
    let descriptors: Vec<sys::napi_property_descriptor> = members
        .iter()
        .zip(&names)
        .map(|(member, name)| {
            let (call, method, getter, attributes) = match member.kind {
                MemberKind::Method(call) => (
                    call,
                    Some(member_callback::<T> as unsafe extern "C" fn(_, _) -> _),
                    None,
                    sys::PropertyAttributes::writable | sys::PropertyAttributes::configurable,
                ),
                MemberKind::Getter(call) => (
                    call,
                    None,
                    Some(member_callback::<T> as unsafe extern "C" fn(_, _) -> _),
                    sys::PropertyAttributes::configurable,
                ),
            };
            sys::napi_property_descriptor {
                utf8name: name.as_ptr(),
                name: ptr::null_mut(),
                method,
                getter,
                setter: None,
                value: ptr::null_mut(),
                attributes,
                // Lives as long as the class: the environment.
                data: Box::into_raw(Box::new(call)).cast(),
            }
        })
        .collect();

    let class_name = cstring(T::NAME);
    let mut constructor = ptr::null_mut();
    check(env, unsafe {
        sys::napi_define_class(
            env,
            class_name.as_ptr(),
            T::NAME.len() as isize,
            Some(constructor_callback::<T>),
            ptr::null_mut(),
            descriptors.len(),
            descriptors.as_ptr(),
            &mut constructor,
        )
    })?;
    let mut reference = ptr::null_mut();
    check(env, unsafe {
        sys::napi_create_reference(env, constructor, 1, &mut reference)
    })?;
    CLASSES.with(|classes| classes.borrow_mut().insert(key, reference));
    if HOOKED.with(|hooked| hooked.borrow_mut().insert(env as usize)) {
        check(env, unsafe {
            sys::napi_add_env_cleanup_hook(env, Some(forget_classes), env.cast())
        })?;
    }
    Ok(constructor)
}

/// Put class `T`'s constructor on `exports`, as `exports[T::NAME]`.
///
/// # Safety
/// `env` is a live environment on this thread and `exports` an object in it.
pub unsafe fn export_class<T: Class>(
    env: sys::napi_env,
    exports: sys::napi_value,
) -> crate::Result<()> {
    let constructor = constructor::<T>(env)?;
    let name = string_value(env, T::NAME)?;
    check(env, sys::napi_set_property(env, exports, name, constructor))
}

/// Put function `F` on `exports`, as `exports[F::NAME]`.
///
/// # Safety
/// `env` is a live environment on this thread and `exports` an object in it.
pub unsafe fn export_function<F: HostFunction>(
    env: sys::napi_env,
    exports: sys::napi_value,
) -> crate::Result<()> {
    let name = cstring(F::NAME);
    let mut function = ptr::null_mut();
    check(
        env,
        sys::napi_create_function(
            env,
            name.as_ptr(),
            F::NAME.len() as isize,
            Some(function_callback::<F>),
            ptr::null_mut(),
            &mut function,
        ),
    )?;
    let key = string_value(env, F::NAME)?;
    check(env, sys::napi_set_property(env, exports, key, function))
}
