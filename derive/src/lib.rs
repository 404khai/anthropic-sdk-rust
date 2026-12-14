// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The derive macros of this SDK's generated types. They are private to the SDK: each one reads
//! the `#[wire(…)]` attributes of a type and calls the matching macro in the SDK's `wire` module.

#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{ToTokens, format_ident, quote};
use syn::{
    Attribute, Data, DeriveInput, Error, GenericArgument, Ident, LitStr, PathArguments, Result,
    Token, Type, Variant, parenthesized,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
};

/// Gives a struct its JSON form.
///
/// On the struct: the role (`reply`, `request`, `both`, `sent` or `upload`), `tag`, `fixed_tag` or
/// `optional_tag` for the value of `type`, `constant("key" = "value")`, `optional_constant(…)`
/// and `ignore = "key"`.
///
/// On a field: `rename`, `default` and `only` (JSON text), `secret`, `base64` and `beside` (not
/// part of the JSON). An `Option` or a `Nullable` accepts a missing field and null. `nullable`
/// marks an `Option` for which the API accepts null, so that conversions keep a null. `None` is
/// written as null with `required` and left out otherwise. A field that was read as missing or
/// null is written back that way.
///
/// With the role `reply` or `both`, each field gets a getter on `Unvalidated`. It returns the
/// field's type without `Box`. `lazy` leaves the inner type unvalidated, `getter(Type)` sets the
/// type, `getter_name` the name, and `no_getter` leaves it out.
#[proc_macro_derive(Object, attributes(wire))]
pub fn object(input: TokenStream) -> TokenStream {
    expand(input, object_call)
}

/// Gives an enum of strings its JSON form. A variant that holds an `OtherValue` means that the API
/// allows other strings.
#[proc_macro_derive(StringEnum)]
pub fn string_enum(input: TokenStream) -> TokenStream {
    expand(input, string_enum_call)
}

/// Gives a union its JSON form.
///
/// On the enum: the role, `by = "key"` for the tag field, and `order(A, B)` if the variants are
/// tried in another order than they are declared in. On a variant: its tag values, or the string
/// of a unit variant, `getter_name` and `no_getter`.
#[proc_macro_derive(Union, attributes(wire))]
pub fn union(input: TokenStream) -> TokenStream {
    expand(input, union_call)
}

fn expand(input: TokenStream, call: fn(&DeriveInput) -> Result<Tokens>) -> TokenStream {
    let expanded = syn::parse(input).and_then(|input| call(&input));
    expanded.unwrap_or_else(Error::into_compile_error).into()
}

fn object_call(input: &DeriveInput) -> Result<Tokens> {
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(&input.ident, "expected a struct"));
    };
    let (name, mut args) = (&input.ident, Args::of(&input.attrs)?);
    let role = args.role(name)?;
    let ignoring = args.text("ignore").map(|key| quote!(ignoring #key));
    let constants = args.0.iter().map(constant).collect::<Result<Vec<_>>>()?;
    let constants = (!constants.is_empty()).then(|| quote!([#(#constants),*]));

    let (mut fields, mut beside) = (Vec::new(), Vec::new());
    for field in &data.fields {
        let Some(name) = field.ident.as_ref().filter(|name| *name != "rest") else {
            continue;
        };
        let mut args = Args::of(&field.attrs)?;
        if args.flag("beside") {
            let optional = is_in(&field.ty, "Option").then(|| quote!(optional));
            let secret = args.flag("secret").then(|| quote!(secret));
            let colon = (optional.is_some() || secret.is_some()).then(|| quote!(:));
            beside.push(quote!(#name #colon #optional #secret));
        } else {
            let facts = facts(&mut args, &field.ty);
            let getter = getter(&mut args, &field.ty)?.filter(|_| is_read(&role));
            fields.push(quote!(#name: #facts #getter));
        }
        args.finish()?;
    }
    let beside = (!beside.is_empty()).then(|| quote!(beside { #(#beside),* }));
    Ok(quote! {
        crate::wire::object! { #role #name #constants { #(#fields),* } #beside #ignoring }
    })
}

fn constant(arg: &Arg) -> Result<Tokens> {
    match arg {
        Arg::Value(name, value) if name == "tag" => Ok(quote!("type" = #value)),
        Arg::Value(name, value) if name == "fixed_tag" => Ok(quote!("type": fixed = #value)),
        Arg::Value(name, value) if name == "optional_tag" => Ok(quote!("type": optional = #value)),
        Arg::List(name, pair) if name == "constant" || name == "optional_constant" => {
            let Pair(key, value) = syn::parse2(pair.clone())?;
            let optional = (name != "constant").then(|| quote!(: optional));
            Ok(quote!(#key #optional = #value))
        }
        other => Err(other.unknown()),
    }
}

fn facts(args: &mut Args, field: &Type) -> Tokens {
    let (is_option, is_nullable) = (is_in(field, "Option"), is_in(field, "Nullable"));
    let takes_null = is_nullable || (is_option && args.flag("nullable"));
    let presence = if !is_option && !is_nullable {
        quote!(required)
    } else if is_option && args.flag("required") {
        // What the macro calls a required field that may be null.
        quote!(nullable)
    } else {
        quote!(optional)
    };
    let rename = args.text("rename").map(|name| quote!(.named(#name)));
    let default = args.text("default").map(|json| quote!(.or(#json)));
    let only = args.text("only").map(|json| quote!(.only(#json)));
    let or_null = takes_null.then(|| quote!(.or_null()));
    let secret = args.flag("secret").then(|| quote!(.secret()));
    let base64 = args.flag("base64").then(|| quote!(.base64()));
    quote!(#presence #rename #default #only #or_null #secret #base64)
}

fn getter(args: &mut Args, field: &Type) -> Result<Option<Tokens>> {
    let returned = returned(field, args.flag("lazy"));
    let returned = args.list("getter").unwrap_or(returned);
    let name = args.name("getter_name")?.map(|name| quote!(; as #name));
    Ok((!args.flag("no_getter")).then(|| quote!(=> #returned #name)))
}

/// The field's type without `Box`. If `lazy`, with the innermost type in `Unvalidated`.
fn returned(field: &Type, lazy: bool) -> Tokens {
    let mut whole = field.clone();
    match held_mut(&mut whole) {
        Some((outer, inner)) if outer == "Box" => returned(inner, lazy),
        Some((_, inner)) => {
            *inner = Type::Verbatim(returned(inner, lazy));
            whole.into_token_stream()
        }
        None if lazy => quote!(crate::Unvalidated<#field>),
        None => whole.into_token_stream(),
    }
}

fn string_enum_call(input: &DeriveInput) -> Result<Tokens> {
    let variants = variants(input)?;
    let mut payloads = variants.iter().flat_map(|variant| &variant.fields);
    let is_open =
        payloads.any(|payload| name_of(&payload.ty).is_some_and(|name| name == "OtherValue"));
    let (name, open) = (&input.ident, is_open.then(|| quote!(open)));
    Ok(quote!(crate::wire::string_enum!(#open #name);))
}

fn union_call(input: &DeriveInput) -> Result<Tokens> {
    let (name, mut args) = (&input.ident, Args::of(&input.attrs)?);
    let role = args.role(name)?;
    let by = args.text("by").map(|tag| quote!(by #tag));
    let mut variants = variants(input)?;
    if let Some(order) = args.list("order") {
        let order = Punctuated::<Ident, Token![,]>::parse_terminated.parse2(order)?;
        let place = |name| order.iter().position(|one| one == name);
        variants.sort_by_key(|variant| place(&variant.ident).unwrap_or(order.len()));
    }
    args.finish()?;

    let (mut kinds, mut words) = (Vec::new(), Vec::new());
    for variant in variants.into_iter().filter(|one| one.ident != "Unknown") {
        let (name, mut args) = (&variant.ident, Args::of(&variant.attrs)?);
        let texts = args.texts();
        if let Some(payload) = variant.fields.iter().next() {
            let payload = returned(&payload.ty, false);
            let getter = args.name("getter_name")?.unwrap_or_else(|| getter_of(name));
            let has_getter = !args.flag("no_getter") && by.is_some() && is_read(&role);
            let own = has_getter.then(|| quote!((#payload, #getter)));
            let tags = by.is_some().then(|| quote!(= #(#texts)|*));
            kinds.push(quote!(#name #own #tags));
        } else {
            words.push(quote!(#name = #(#texts)*));
        }
        args.finish()?;
    }
    let words = (!words.is_empty()).then(|| quote!(words { #(#words),* }));
    Ok(quote!(
        crate::wire::union_enum! { #role #name #by { #(#kinds),* } #words }
    ))
}

fn variants(input: &DeriveInput) -> Result<Vec<&Variant>> {
    match &input.data {
        Data::Enum(data) => Ok(data.variants.iter().collect()),
        _ => Err(Error::new_spanned(&input.ident, "expected an enum")),
    }
}

/// `as_tool_use` for `ToolUse`.
fn getter_of(variant: &Ident) -> Ident {
    let mut name = String::from("as");
    for letter in variant.to_string().chars() {
        if letter.is_ascii_uppercase() {
            name.push('_');
        }
        name.push(letter.to_ascii_lowercase());
    }
    format_ident!("{name}", span = variant.span())
}

fn is_read(role: &Ident) -> bool {
    role == "reply" || role == "both"
}

fn name_of(whole: &Type) -> Option<&Ident> {
    let Type::Path(path) = whole else { return None };
    Some(&path.path.segments.last()?.ident)
}

/// Whether the type is `outer<…>`.
fn is_in(whole: &Type, outer: &str) -> bool {
    held_mut(&mut whole.clone()).is_some_and(|(name, _)| name == outer)
}

/// `Outer` and `T` of `Outer<…, T>`.
fn held_mut(whole: &mut Type) -> Option<(&Ident, &mut Type)> {
    let Type::Path(path) = whole else { return None };
    let last = path.path.segments.last_mut()?;
    let PathArguments::AngleBracketed(arguments) = &mut last.arguments else {
        return None;
    };
    match arguments.args.last_mut()? {
        GenericArgument::Type(inner) => Some((&last.ident, inner)),
        _ => None,
    }
}

/// `"key" = "value"`.
struct Pair(LitStr, LitStr);

impl Parse for Pair {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let key = input.parse()?;
        input.parse::<Token![=]>()?;
        Ok(Self(key, input.parse()?))
    }
}

/// One item of `#[wire(…)]`.
enum Arg {
    Text(LitStr),
    Flag(Ident),
    Value(Ident, LitStr),
    List(Ident, Tokens),
}

impl Parse for Arg {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        if input.peek(LitStr) {
            return input.parse().map(Self::Text);
        }
        let name = input.parse()?;
        if input.parse::<Option<Token![=]>>()?.is_some() {
            Ok(Self::Value(name, input.parse()?))
        } else if input.peek(syn::token::Paren) {
            let list;
            parenthesized!(list in input);
            Ok(Self::List(name, list.parse()?))
        } else {
            Ok(Self::Flag(name))
        }
    }
}

impl Arg {
    fn unknown(&self) -> Error {
        match self {
            Self::Text(text) => Error::new(text.span(), "unexpected string"),
            Self::Flag(name) | Self::Value(name, _) | Self::List(name, _) => {
                Error::new(name.span(), format!("unexpected `{name}`"))
            }
        }
    }
}

/// The items that were not read yet.
struct Args(Vec<Arg>);

impl Args {
    fn of(attributes: &[Attribute]) -> Result<Self> {
        let mut args = Vec::new();
        for attribute in attributes.iter().filter(|one| one.path().is_ident("wire")) {
            args.extend(attribute.parse_args_with(Punctuated::<_, Token![,]>::parse_terminated)?);
        }
        Ok(Self(args))
    }

    /// Removes the first item that `read` accepts.
    fn take<T>(&mut self, read: impl Fn(&Arg) -> Option<T>) -> Option<T> {
        let mut items = self.0.iter().enumerate();
        let (at, value) = items.find_map(|(at, arg)| Some((at, read(arg)?)))?;
        self.0.remove(at);
        Some(value)
    }

    fn role(&mut self, of: &Ident) -> Result<Ident> {
        match (!self.0.is_empty()).then(|| self.0.remove(0)) {
            Some(Arg::Flag(role)) => Ok(role),
            _ => Err(Error::new_spanned(of, "expected a role first")),
        }
    }

    fn flag(&mut self, wanted: &str) -> bool {
        let is_wanted = |arg: &Arg| matches!(arg, Arg::Flag(name) if name == wanted);
        self.take(|arg| is_wanted(arg).then_some(())).is_some()
    }

    fn text(&mut self, wanted: &str) -> Option<LitStr> {
        self.take(|arg| match arg {
            Arg::Value(name, text) if name == wanted => Some(text.clone()),
            _ => None,
        })
    }

    fn name(&mut self, wanted: &str) -> Result<Option<Ident>> {
        self.text(wanted).map(|text| text.parse()).transpose()
    }

    fn list(&mut self, wanted: &str) -> Option<Tokens> {
        self.take(|arg| match arg {
            Arg::List(name, list) if name == wanted => Some(list.clone()),
            _ => None,
        })
    }

    fn texts(&mut self) -> Vec<LitStr> {
        let text = |arg: &Arg| match arg {
            Arg::Text(text) => Some(text.clone()),
            _ => None,
        };
        std::iter::from_fn(|| self.take(text)).collect()
    }

    fn finish(self) -> Result<()> {
        self.0.first().map_or(Ok(()), |arg| Err(arg.unknown()))
    }
}
