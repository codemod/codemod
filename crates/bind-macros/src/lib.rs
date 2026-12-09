//! The macros of `codemod-bind`. They write the glue each engine needs from
//! one Rust definition; see that crate for how to use them.

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::{
    parse_macro_input, spanned::Spanned, Attribute, Data, DeriveInput, Error, Fields, FnArg,
    GenericParam, Generics, Ident, ImplItem, ImplItemFn, ItemFn, ItemImpl, ItemStruct, LitStr,
    ReturnType, Signature, Type,
};

/// `snake_case` to `camelCase`, keeping leading underscores.
fn camel_case(name: &str) -> String {
    let trimmed = name.trim_start_matches('_');
    let mut out = "_".repeat(name.len() - trimmed.len());
    let mut upper = false;
    for ch in trimmed.chars() {
        if ch == '_' {
            upper = true;
        } else if upper {
            out.extend(ch.to_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

/// `name = "..."` from an attribute's arguments, if given.
fn parse_name(args: TokenStream) -> syn::Result<Option<String>> {
    let mut name = None;
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("name") {
            name = Some(meta.value()?.parse::<LitStr>()?.value());
            Ok(())
        } else {
            Err(meta.error("expected `name = \"...\"`"))
        }
    });
    syn::parse::Parser::parse(parser, args)?;
    Ok(name)
}

fn no_generics(generics: &Generics, what: &str) -> syn::Result<()> {
    if generics.params.is_empty() {
        Ok(())
    } else {
        Err(Error::new(
            generics.span(),
            format!("codemod_bind: {what} cannot be generic"),
        ))
    }
}

/// The impls every bound type gets for QuickJS's own conversion traits, so
/// the rest of an rquickjs host passes it around as usual.
fn quickjs_conversions(ident: &Ident) -> TokenStream2 {
    quote! {
        ::codemod_bind::__quickjs! {
            impl<'js> ::codemod_bind::rquickjs::IntoJs<'js> for #ident {
                fn into_js(
                    self,
                    ctx: &::codemod_bind::rquickjs::Ctx<'js>,
                ) -> ::codemod_bind::rquickjs::Result<::codemod_bind::rquickjs::Value<'js>> {
                    ::codemod_bind::quickjs::into_js(ctx, self)
                }
            }

            impl<'js> ::codemod_bind::rquickjs::FromJs<'js> for #ident {
                fn from_js(
                    ctx: &::codemod_bind::rquickjs::Ctx<'js>,
                    value: ::codemod_bind::rquickjs::Value<'js>,
                ) -> ::codemod_bind::rquickjs::Result<Self> {
                    ::codemod_bind::quickjs::from_js(ctx, value)
                }
            }
        }
    }
}

/// A Rust type JavaScript holds instances of: `#[codemod_bind::class(name =
/// "SgNode")]` on a struct that is `Clone`. Its members come from one
/// `#[codemod_bind::methods]` impl block.
#[proc_macro_attribute]
pub fn class(args: TokenStream, input: TokenStream) -> TokenStream {
    let name = match parse_name(args) {
        Ok(name) => name,
        Err(error) => return error.to_compile_error().into(),
    };
    let item = parse_macro_input!(input as ItemStruct);
    if let Err(error) = no_generics(&item.generics, "a class") {
        return error.to_compile_error().into();
    }
    let ident = &item.ident;
    let name = name.unwrap_or_else(|| ident.to_string());
    let conversions = quickjs_conversions(ident);
    quote! {
        #item

        impl ::codemod_bind::Class for #ident {
            const NAME: &'static str = #name;
        }

        impl<'__e, __E: ::codemod_bind::Engine> ::codemod_bind::FromJs<'__e, __E> for #ident {
            fn from_js(
                cx: &<__E as ::codemod_bind::Engine>::Cx<'__e>,
                value: <__E as ::codemod_bind::Engine>::Value<'__e>,
            ) -> ::codemod_bind::Result<Self> {
                <__E as ::codemod_bind::Engine>::unwrap::<Self>(cx, &value)
            }
        }

        impl<'__e, __E: ::codemod_bind::Engine> ::codemod_bind::IntoJs<'__e, __E> for #ident {
            fn into_js(
                self,
                cx: &<__E as ::codemod_bind::Engine>::Cx<'__e>,
            ) -> ::codemod_bind::Result<<__E as ::codemod_bind::Engine>::Value<'__e>> {
                <__E as ::codemod_bind::Engine>::wrap::<Self>(cx, self)
            }
        }

        #conversions
    }
    .into()
}

#[derive(Default)]
struct MemberOptions {
    name: Option<String>,
    getter: bool,
    constructor: bool,
    skip: bool,
    raw: Option<(String, Span)>,
}

/// Take the `#[bind(...)]` attributes off `attrs`.
fn take_options(attrs: &mut Vec<Attribute>) -> syn::Result<MemberOptions> {
    let mut options = MemberOptions::default();
    let mut error = None;
    attrs.retain(|attr| {
        if !attr.path().is_ident("bind") {
            return true;
        }
        let parsed = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("name") {
                options.name = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("getter") {
                options.getter = true;
            } else if meta.path.is_ident("constructor") {
                options.constructor = true;
            } else if meta.path.is_ident("skip") {
                options.skip = true;
            } else if meta.path.is_ident("raw") {
                let engine = meta.value()?.parse::<LitStr>()?;
                options.raw = Some((engine.value(), engine.span()));
            } else {
                return Err(meta.error(
                    "expected `name = \"...\"`, `getter`, `constructor`, `skip` or `raw = \"quickjs\" | \"napi\"`",
                ));
            }
            Ok(())
        });
        if let Err(parse_error) = parsed {
            error.get_or_insert(parse_error);
        }
        false
    });
    match error {
        Some(error) => Err(error),
        None => Ok(options),
    }
}

fn cfg_attrs(attrs: &[Attribute]) -> Vec<&Attribute> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"))
        .collect()
}

/// Whether a type is `Env<...>`, which the binding passes in itself.
fn is_env(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Env"),
        _ => false,
    }
}

/// Whether the function returns a `Result` (or an alias named `...Result`),
/// whose error throws.
fn returns_result(output: &ReturnType) -> bool {
    match output {
        ReturnType::Default => false,
        ReturnType::Type(_, ty) => match ty.as_ref() {
            Type::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident.to_string().ends_with("Result")),
            _ => false,
        },
    }
}

/// `::<__E>` when the function is generic over its engine.
fn engine_turbofish(sig: &Signature) -> syn::Result<TokenStream2> {
    let types: Vec<_> = sig
        .generics
        .params
        .iter()
        .filter(|param| !matches!(param, GenericParam::Lifetime(_)))
        .collect();
    match types.as_slice() {
        [] => Ok(quote! {}),
        [GenericParam::Type(_)] => Ok(quote! { ::<__E> }),
        _ => Err(Error::new(
            sig.generics.span(),
            "codemod_bind: a bound function may only be generic over its engine (`<E: Engine>`)",
        )),
    }
}

/// The arguments a thunk passes: `call.env()` for an `Env`, the next
/// JavaScript argument for anything else.
fn call_args(sig: &Signature) -> Vec<TokenStream2> {
    let mut index = 0usize;
    sig.inputs
        .iter()
        .filter_map(|input| match input {
            FnArg::Receiver(_) => None,
            FnArg::Typed(typed) if is_env(&typed.ty) => Some(quote! { call.env() }),
            FnArg::Typed(_) => {
                let arg = quote! { call.arg(#index)? };
                index += 1;
                Some(arg)
            }
        })
        .collect()
}

fn raw_engine(engine: &str, span: Span) -> syn::Result<(TokenStream2, TokenStream2)> {
    match engine {
        "quickjs" => Ok((
            quote! { ::codemod_bind::quickjs::QuickJs },
            quote! { ::codemod_bind::__quickjs! },
        )),
        "napi" => Ok((
            quote! { ::codemod_bind::napi::Napi },
            quote! { ::codemod_bind::__napi! },
        )),
        _ => Err(Error::new(
            span,
            "expected `raw = \"quickjs\"` or `raw = \"napi\"`",
        )),
    }
}

/// The members of a class: `#[codemod_bind::methods]` on its impl block.
///
/// Every function in the block is a method, named in camelCase, unless
/// marked:
///
/// - `#[bind(name = "...")]`: the JavaScript name.
/// - `#[bind(getter)]`: a getter, `obj.name`.
/// - `#[bind(constructor)]`: `new Class(...)`, a function returning `Self`
///   (or a `Result` of it). Without one, the class is not constructible.
/// - `#[bind(skip)]`: not bound.
/// - `#[bind(raw = "quickjs")]` (or `"napi"`): bound on that engine only,
///   with the signature `fn(&self, codemod_bind::Call<'_, 'e, Engine>) ->
///   codemod_bind::Result<Value<'e>>`.
///
/// Arguments and results convert through `FromJs` and `IntoJs`; an
/// `Env<'_, '_, E>` argument is the engine, and makes the method generic
/// over `E: Engine`. A `Result` return throws its error.
#[proc_macro_attribute]
pub fn methods(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return Error::new(
            Span::call_site(),
            "codemod_bind::methods takes no arguments",
        )
        .to_compile_error()
        .into();
    }
    let mut item = parse_macro_input!(input as ItemImpl);
    match expand_methods(&mut item) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand_methods(item: &mut ItemImpl) -> syn::Result<TokenStream2> {
    no_generics(&item.generics, "a methods block")?;
    if let Some((_, path, _)) = &item.trait_ {
        return Err(Error::new(
            path.span(),
            "codemod_bind::methods goes on an inherent impl block",
        ));
    }
    let self_ty = item.self_ty.clone();
    let mut thunks = Vec::new();
    let mut pushes = Vec::new();
    let mut constructor = None;

    for impl_item in &mut item.items {
        let ImplItem::Fn(method) = impl_item else {
            continue;
        };
        let options = take_options(&mut method.attrs)?;
        if options.skip {
            continue;
        }
        let ImplItemFn { attrs, sig, .. } = &*method;
        let ident = &sig.ident;
        let cfgs = cfg_attrs(attrs);
        let name = options
            .name
            .clone()
            .unwrap_or_else(|| camel_case(&ident.to_string()));
        let has_receiver = sig.receiver().is_some();

        if let Some((engine, span)) = &options.raw {
            let (engine, gate) = raw_engine(engine, *span)?;
            let make = if options.getter {
                quote! { ::codemod_bind::Member::<Self, #engine>::getter }
            } else {
                quote! { ::codemod_bind::Member::<Self, #engine>::method }
            };
            let thunk = format_ident!("__bind_{}", ident);
            // The engine's value type, named through `Engine` so the thunk
            // coerces to `MethodFn`; inside, it is the engine's own type.
            thunks.push(quote! {
                #gate {
                    #(#cfgs)*
                    #[doc(hidden)]
                    #[allow(non_snake_case, clippy::all)]
                    fn #thunk<'__a, '__e>(
                        this: &Self,
                        call: ::codemod_bind::Call<'__a, '__e, #engine>,
                    ) -> ::codemod_bind::Result<<#engine as ::codemod_bind::Engine>::Value<'__e>> {
                        Self::#ident(this, call)
                    }
                }
            });
            pushes.push(quote! {
                #(#cfgs)*
                #gate {
                    if let Some(member) = ::codemod_bind::only::<__E, #engine, Self>(
                        #make(#name, Self::#thunk),
                    ) {
                        members.push(member);
                    }
                }
            });
            continue;
        }

        let turbofish = engine_turbofish(sig)?;
        let args = call_args(sig);
        let unwrap = if returns_result(&sig.output) {
            quote! { let __ret = __ret?; }
        } else {
            quote! {}
        };
        let thunk = format_ident!("__bind_{}", ident);

        if options.constructor {
            if has_receiver {
                return Err(Error::new(
                    sig.span(),
                    "codemod_bind: a constructor takes no `self`",
                ));
            }
            if constructor.is_some() {
                return Err(Error::new(
                    sig.span(),
                    "codemod_bind: one constructor per class",
                ));
            }
            thunks.push(quote! {
                #(#cfgs)*
                #[doc(hidden)]
                #[allow(non_snake_case, clippy::all)]
                fn #thunk<'__a, '__e, __E: ::codemod_bind::Engine>(
                    call: ::codemod_bind::Call<'__a, '__e, __E>,
                ) -> ::codemod_bind::Result<Self> {
                    let __ret = Self::#ident #turbofish (#(#args),*);
                    #unwrap
                    Ok(__ret)
                }
            });
            constructor = Some(quote! {
                #(#cfgs)*
                fn constructor<__E: ::codemod_bind::Engine>(
                ) -> Option<::codemod_bind::ConstructorFn<Self, __E>> {
                    Some(Self::#thunk::<__E>)
                }
            });
            continue;
        }

        if !has_receiver {
            return Err(Error::new(
                sig.span(),
                "codemod_bind: methods and getters take `&self`; mark constructors `#[bind(constructor)]` and leave helpers out with `#[bind(skip)]`",
            ));
        }
        thunks.push(quote! {
            #(#cfgs)*
            #[doc(hidden)]
            #[allow(non_snake_case, clippy::all)]
            fn #thunk<'__a, '__e, __E: ::codemod_bind::Engine>(
                this: &Self,
                call: ::codemod_bind::Call<'__a, '__e, __E>,
            ) -> ::codemod_bind::Result<<__E as ::codemod_bind::Engine>::Value<'__e>> {
                let __ret = Self::#ident #turbofish (this, #(#args),*);
                #unwrap
                <_ as ::codemod_bind::IntoJs<'__e, __E>>::into_js(__ret, call.cx)
            }
        });
        let make = if options.getter {
            quote! { ::codemod_bind::Member::getter }
        } else {
            quote! { ::codemod_bind::Member::method }
        };
        pushes.push(quote! {
            #(#cfgs)*
            members.push(#make(#name, Self::#thunk::<__E>));
        });
    }

    Ok(quote! {
        #item

        impl #self_ty {
            #(#thunks)*
        }

        impl ::codemod_bind::Methods for #self_ty {
            fn members<__E: ::codemod_bind::Engine>(
            ) -> ::std::vec::Vec<::codemod_bind::Member<Self, __E>> {
                #[allow(unused_mut)]
                let mut members = ::std::vec::Vec::new();
                #(#pushes)*
                members
            }

            #constructor
        }
    })
}

/// A function: `#[codemod_bind::function(name = "parse")]` on a free
/// function. Arguments and results convert as for methods. It adds a type
/// named as the function, which engines export it by:
/// `codemod_bind::quickjs::function::<parse>(ctx)`,
/// `codemod_bind::napi::export_function::<parse>(env, exports)`.
#[proc_macro_attribute]
pub fn function(args: TokenStream, input: TokenStream) -> TokenStream {
    let name = match parse_name(args) {
        Ok(name) => name,
        Err(error) => return error.to_compile_error().into(),
    };
    let item = parse_macro_input!(input as ItemFn);
    match expand_function(&item, name) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand_function(item: &ItemFn, name: Option<String>) -> syn::Result<TokenStream2> {
    let sig = &item.sig;
    if sig.receiver().is_some() {
        return Err(Error::new(
            sig.span(),
            "codemod_bind::function goes on a free function; put methods in a #[codemod_bind::methods] block",
        ));
    }
    let ident = &sig.ident;
    let vis = &item.vis;
    let cfgs = cfg_attrs(&item.attrs);
    let name = name.unwrap_or_else(|| camel_case(&ident.to_string()));
    let turbofish = engine_turbofish(sig)?;
    let args = call_args(sig);
    let unwrap = if returns_result(&sig.output) {
        quote! { let __ret = __ret?; }
    } else {
        quote! {}
    };
    Ok(quote! {
        #item

        #(#cfgs)*
        #[doc = concat!("The binding of [`", stringify!(#ident), "()`].")]
        #[allow(non_camel_case_types)]
        #vis struct #ident {}

        #(#cfgs)*
        impl ::codemod_bind::HostFunction for #ident {
            const NAME: &'static str = #name;

            fn call<'__a, '__e, __E: ::codemod_bind::Engine>(
                call: ::codemod_bind::Call<'__a, '__e, __E>,
            ) -> ::codemod_bind::Result<<__E as ::codemod_bind::Engine>::Value<'__e>> {
                let __ret = #ident #turbofish (#(#args),*);
                #unwrap
                <_ as ::codemod_bind::IntoJs<'__e, __E>>::into_js(__ret, call.cx)
            }
        }
    })
}

/// A plain JavaScript object: `#[derive(codemod_bind::Object)]` on a struct
/// with named fields, which convert to and from properties named in
/// camelCase (or `#[bind(rename = "...")]`).
#[proc_macro_derive(Object, attributes(bind))]
pub fn derive_object(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_object(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand_object(input: &DeriveInput) -> syn::Result<TokenStream2> {
    no_generics(&input.generics, "an object")?;
    let ident = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(
            input.span(),
            "codemod_bind::Object derives on a struct",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new(
            data.fields.span(),
            "codemod_bind::Object needs named fields",
        ));
    };

    let mut reads = Vec::new();
    let mut writes = Vec::new();
    for field in &fields.named {
        let field_ident = field.ident.as_ref().expect("named field");
        let ty = &field.ty;
        let mut key = camel_case(&field_ident.to_string());
        for attr in &field.attrs {
            if attr.path().is_ident("bind") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        key = meta.value()?.parse::<LitStr>()?.value();
                        Ok(())
                    } else {
                        Err(meta.error("expected `rename = \"...\"`"))
                    }
                })?;
            }
        }
        reads.push(quote! {
            #field_ident: <#ty as ::codemod_bind::FromJs<'__e, __E>>::from_js(
                cx,
                <__E as ::codemod_bind::Engine>::get(cx, &value, #key)?,
            )
            .map_err(|error| ::codemod_bind::field_error(error, #key))?
        });
        writes.push(quote! {
            <__E as ::codemod_bind::Engine>::set(
                cx,
                &object,
                #key,
                <#ty as ::codemod_bind::IntoJs<'__e, __E>>::into_js(self.#field_ident, cx)?,
            )?;
        });
    }
    let type_name = ident.to_string();
    let conversions = quickjs_conversions(ident);

    Ok(quote! {
        impl<'__e, __E: ::codemod_bind::Engine> ::codemod_bind::FromJs<'__e, __E> for #ident {
            fn from_js(
                cx: &<__E as ::codemod_bind::Engine>::Cx<'__e>,
                value: <__E as ::codemod_bind::Engine>::Value<'__e>,
            ) -> ::codemod_bind::Result<Self> {
                let kind = <__E as ::codemod_bind::Engine>::kind(cx, &value);
                if !kind.is_object() {
                    return Err(::codemod_bind::Error::type_error(format!(
                        "expected an object for {}, got {}",
                        #type_name,
                        kind.name(),
                    )));
                }
                Ok(Self { #(#reads,)* })
            }
        }

        impl<'__e, __E: ::codemod_bind::Engine> ::codemod_bind::IntoJs<'__e, __E> for #ident {
            fn into_js(
                self,
                cx: &<__E as ::codemod_bind::Engine>::Cx<'__e>,
            ) -> ::codemod_bind::Result<<__E as ::codemod_bind::Engine>::Value<'__e>> {
                let object = <__E as ::codemod_bind::Engine>::object(cx)?;
                #(#writes)*
                Ok(object)
            }
        }

        #conversions
    })
}
