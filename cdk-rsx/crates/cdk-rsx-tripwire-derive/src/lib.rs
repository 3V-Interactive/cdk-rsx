//! Compile-time named accessors and borrowed builders for Tripwire messages.
use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as Tokens};
use quote::{format_ident, quote};
use syn::{
    Expr, Fields, GenericArgument, ItemStruct, Lit, Path, PathArguments, Token, Type,
    parse::{Parse, ParseStream},
    parse_quote,
    spanned::Spanned,
};

/// Declare a compact fixed-area Tripwire message without Serde or framing.
///
/// The declaration produces `Name<'msg>` with named fixed/payload getters and a
/// `NameArgs<'input>` borrowed client builder. Supported fields are fixed-width
/// integers, bool, inline byte arrays, `Text<MAX>`, `Bytes<MAX>`,
/// `Nested<Child>` and `List<Child, MAX>`. Child paths name generated messages
/// without lifetime/type arguments. Bounds must be integer literals. Use
/// `crate = path` when the runtime dependency is renamed.
#[proc_macro_attribute]
pub fn message(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand(attr.into(), item.into(), parse_quote!(::cdk_rsx_tripwire))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// SDK facade entrypoint; use its public `tripwire::message` reexport.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn message_sdk(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand(attr.into(), item.into(), parse_quote!(::cdk_rsx::tripwire))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

struct RuntimePath(Path);
impl Parse for RuntimePath {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        input.parse::<Token![crate]>()?;
        input.parse::<Token![=]>()?;
        let path = input.parse()?;
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(input.error("expected only `crate = path`"));
        }
        Ok(Self(path))
    }
}

enum Kind {
    Scalar {
        ty: Type,
        width: usize,
        name: String,
    },
    Bytes(usize),
    Text(usize),
    Message {
        contract: Type,
        name: &'static str,
        list: Option<(Type, usize)>,
        cap: Option<usize>,
    },
}
impl Kind {
    fn width(&self) -> usize {
        match self {
            Self::Scalar { width, .. } => *width,
            Self::Bytes(_) | Self::Text(_) | Self::Message { .. } => 4,
        }
    }
    fn wire_name(&self) -> &str {
        match self {
            Self::Scalar { name, .. } => name,
            Self::Bytes(_) => "bytes",
            Self::Text(_) => "text",
            Self::Message { name, .. } => name,
        }
    }
    fn bound(&self) -> usize {
        match self {
            Self::Scalar { width, .. } => *width,
            Self::Bytes(max) | Self::Text(max) => *max,
            Self::Message { .. } => unreachable!("typed message bounds are compiled expressions"),
        }
    }
    fn bound_tokens(&self, runtime: &Path) -> Tokens {
        if let Self::Message { contract, cap, .. } = self {
            if let Some(cap) = cap {
                quote!({
                    let maximum = <#contract as #runtime::Message>::MAX_ENCODED_LEN;
                    if maximum < #cap { maximum } else { #cap }
                })
            } else {
                quote!(<#contract as #runtime::Message>::MAX_ENCODED_LEN)
            }
        } else {
            let bound = self.bound();
            quote!(#bound)
        }
    }
    fn fixed_tokens(&self, runtime: &Path) -> Tokens {
        match self {
            Self::Message { contract, .. } => {
                quote!(<#contract as #runtime::Message>::FIXED_ENCODED_LEN)
            }
            Self::Bytes(0) | Self::Text(0) => quote!(::core::option::Option::Some(0)),
            _ => quote!(::core::option::Option::None),
        }
    }
    fn borrowed(&self) -> bool {
        !matches!(self, Self::Scalar { .. })
    }
}

fn literal_bound(expr: &Expr) -> syn::Result<usize> {
    let Expr::Lit(expr) = expr else {
        return Err(syn::Error::new(
            expr.span(),
            "Tripwire bounds must be integer literals",
        ));
    };
    let Lit::Int(value) = &expr.lit else {
        return Err(syn::Error::new(
            expr.span(),
            "Tripwire bounds must be integer literals",
        ));
    };
    let value = value.base10_parse::<u64>()?;
    if value > u64::from(u32::MAX) {
        return Err(syn::Error::new(expr.span(), "Tripwire bounds must fit u32"));
    }
    Ok(value as usize)
}

fn field_kind(ty: &Type, runtime: &Path) -> syn::Result<Kind> {
    if let Type::Array(array) = ty {
        let Type::Path(element) = &*array.elem else {
            return Err(syn::Error::new(
                ty.span(),
                "only inline [u8; N] arrays are supported",
            ));
        };
        if !element.path.is_ident("u8") {
            return Err(syn::Error::new(
                ty.span(),
                "only inline [u8; N] arrays are supported",
            ));
        }
        let width = literal_bound(&array.len)?;
        return Ok(Kind::Scalar {
            ty: parse_quote!([::core::primitive::u8; #width]),
            width,
            name: format!("[u8;{width}]"),
        });
    }
    if let Type::Path(path) = ty {
        if path.qself.is_none() {
            if let Some(segment) = path.path.segments.last() {
                let name = segment.ident.to_string();
                if matches!(name.as_str(), "Nested" | "List") {
                    let PathArguments::AngleBracketed(args) = &segment.arguments else {
                        return Err(syn::Error::new(
                            ty.span(),
                            "expected Nested<Message[, MAX_BYTES]> or List<Message, MAX_COUNT>",
                        ));
                    };
                    if (name == "Nested" && !matches!(args.args.len(), 1 | 2))
                        || (name == "List" && args.args.len() != 2)
                    {
                        return Err(syn::Error::new(
                            ty.span(),
                            "expected Nested<Message[, MAX_BYTES]> or List<Message, MAX_COUNT>",
                        ));
                    }
                    let Some(GenericArgument::Type(Type::Path(child))) = args.args.first() else {
                        return Err(syn::Error::new(
                            ty.span(),
                            "typed children require a generated #[message] path",
                        ));
                    };
                    if child.qself.is_some()
                        || child
                            .path
                            .segments
                            .iter()
                            .any(|s| !matches!(s.arguments, PathArguments::None))
                    {
                        return Err(syn::Error::new(
                            child.span(),
                            "use a generated #[message] child path without lifetime or type arguments",
                        ));
                    }
                    let mut contract = child.clone();
                    let child_name = contract.path.segments.last_mut().expect("child path");
                    if matches!(
                        child_name.ident.to_string().as_str(),
                        "u8" | "u16"
                            | "u32"
                            | "u64"
                            | "u128"
                            | "i8"
                            | "i16"
                            | "i32"
                            | "i64"
                            | "i128"
                            | "bool"
                            | "usize"
                            | "isize"
                            | "Self"
                    ) {
                        return Err(syn::Error::new(
                            child.span(),
                            "typed children require a generated #[message] record, not a primitive or Self",
                        ));
                    }
                    child_name.arguments = PathArguments::AngleBracketed(parse_quote!(<'static>));
                    let child_contract = Type::Path(contract);
                    let cap = if name == "Nested" && args.args.len() == 2 {
                        let Some(GenericArgument::Const(max)) = args.args.iter().nth(1) else {
                            return Err(syn::Error::new(
                                ty.span(),
                                "Nested byte bounds must be integer literals",
                            ));
                        };
                        Some(literal_bound(max)?)
                    } else {
                        None
                    };
                    let (contract, list): (Type, _) = if name == "List" {
                        let Some(GenericArgument::Const(max)) = args.args.iter().nth(1) else {
                            return Err(syn::Error::new(
                                ty.span(),
                                "List count bounds must be integer literals",
                            ));
                        };
                        let max = literal_bound(max)?;
                        (
                            parse_quote!(#runtime::List<#child_contract, #max>),
                            Some((child_contract, max)),
                        )
                    } else {
                        (child_contract, None)
                    };
                    return Ok(Kind::Message {
                        contract,
                        name: if name == "List" { "list" } else { "nested" },
                        list,
                        cap,
                    });
                }
                if matches!(name.as_str(), "Text" | "Bytes") {
                    if let PathArguments::AngleBracketed(args) = &segment.arguments {
                        if args.args.len() == 1 {
                            if let Some(GenericArgument::Const(bound)) = args.args.first() {
                                let bound = literal_bound(bound)?;
                                return Ok(if name == "Text" {
                                    Kind::Text(bound)
                                } else {
                                    Kind::Bytes(bound)
                                });
                            }
                            return Err(syn::Error::new(
                                ty.span(),
                                "Tripwire bounds must be integer literals",
                            ));
                        }
                    }
                    return Err(syn::Error::new(
                        ty.span(),
                        "expected Text<MAX> or Bytes<MAX> with one literal bound",
                    ));
                }
                if path.path.segments.len() == 1 && matches!(segment.arguments, PathArguments::None)
                {
                    let width = match name.as_str() {
                        "u8" | "i8" | "bool" => 1,
                        "u16" | "i16" => 2,
                        "u32" | "i32" => 4,
                        "u64" | "i64" => 8,
                        "u128" | "i128" => 16,
                        _ => {
                            return Err(syn::Error::new(
                                ty.span(),
                                "unsupported Tripwire field; use a fixed-width scalar, [u8; N], Text<MAX>, Bytes<MAX>, Nested<Message> or List<Message, MAX>",
                            ));
                        }
                    };
                    let primitive = &segment.ident;
                    return Ok(Kind::Scalar {
                        ty: parse_quote!(::core::primitive::#primitive),
                        width,
                        name,
                    });
                }
            }
        }
    }
    Err(syn::Error::new(
        ty.span(),
        "unsupported Tripwire field; use a fixed-width scalar, [u8; N], Text<MAX>, Bytes<MAX>, Nested<Message> or List<Message, MAX>",
    ))
}

// Unsuffixed constants infer usize for runtime locations and u32 in native
// metadata; omitted boundaries stay explicit in both generated surfaces.
fn optional_offset(offset: Option<usize>) -> Tokens {
    match offset {
        Some(value) => {
            let value = syn::LitInt::new(&value.to_string(), Span::call_site());
            quote!(::core::option::Option::Some(#value))
        }
        None => quote!(::core::option::Option::None),
    }
}

fn expand(attr: Tokens, item: Tokens, default_runtime: Path) -> syn::Result<Tokens> {
    let runtime = if attr.is_empty() {
        default_runtime
    } else {
        syn::parse2::<RuntimePath>(attr)?.0
    };
    let item: ItemStruct = syn::parse2(item)?;
    if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
        return Err(syn::Error::new(
            item.generics.span(),
            "Tripwire declarations cannot have generics or a where clause",
        ));
    }
    if let Some(attr) = item.attrs.iter().find(|attr| !attr.path().is_ident("doc")) {
        return Err(syn::Error::new(
            attr.span(),
            "only documentation attributes are supported on Tripwire declarations",
        ));
    }
    let Fields::Named(fields) = &item.fields else {
        return Err(syn::Error::new(
            item.fields.span(),
            "Tripwire messages require named fields",
        ));
    };
    let mut parsed = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for field in &fields.named {
        if let Some(attr) = field.attrs.iter().find(|attr| !attr.path().is_ident("doc")) {
            return Err(syn::Error::new(
                attr.span(),
                "only documentation attributes are supported on Tripwire fields",
            ));
        }
        let name = field.ident.as_ref().expect("named field");
        let name_string = name.to_string().trim_start_matches("r#").to_owned();
        if matches!(
            name_string.as_str(),
            "with_source"
                | "with_slice"
                | "with_current"
                | "FIXED_LEN"
                | "SCHEMA"
                | "DESCRIPTOR"
                | "FIELDS"
                | "SCALAR_OFFSETS"
                | "visit_schemas"
        ) {
            return Err(syn::Error::new(
                name.span(),
                "field name is reserved by the Tripwire message API",
            ));
        }
        if !names.insert(name_string.clone()) {
            return Err(syn::Error::new(name.span(), "duplicate Tripwire field"));
        }
        parsed.push((
            field,
            name_string,
            field_kind(&field.ty, &runtime)?,
            None,
            None,
        ));
    }
    let mut remaining_variables = parsed
        .iter()
        .filter(|(_, _, kind, _, _)| kind.borrowed())
        .count();
    let mut offset = 0_usize;
    let mut previous_boundary = None;
    for (field, _, kind, start, previous) in &mut parsed {
        let width = if kind.borrowed() {
            *previous = previous_boundary;
            remaining_variables -= 1;
            if remaining_variables == 0 {
                0
            } else {
                kind.width()
            }
        } else {
            kind.width()
        };
        // A final variable field occupies no fixed bytes, even when scalars
        // follow it in the declaration. Payloads still append in field order.
        if !kind.borrowed() || remaining_variables != 0 {
            *start = Some(offset);
        }
        if kind.borrowed() {
            previous_boundary = *start;
        }
        offset = offset
            .checked_add(width)
            .ok_or_else(|| syn::Error::new(field.span(), "Tripwire fixed area length overflow"))?;
        if offset > 2048 {
            return Err(syn::Error::new(
                field.span(),
                "Tripwire fixed area exceeds the 2048-byte cap",
            ));
        }
    }
    let name = &item.ident;
    let args_name = format_ident!("{}Args", name);
    let visibility = &item.vis;
    let docs = &item.attrs;
    let fixed_len = offset;
    let has_typed = parsed
        .iter()
        .any(|(_, _, kind, _, _)| matches!(kind, Kind::Message { .. }));
    let metadata = if has_typed {
        let text = |value: String| {
            let value = syn::LitStr::new(&value, Span::call_site());
            quote!(#runtime::metadata::Part::Text(#value))
        };
        let mut parts = vec![text(format!(
            "{{\"format\":\"tripwire-compact-1\",\"name\":\"{name}\",\"fixed_len\":{fixed_len},\"fields\":["
        ))];
        for (index, (_, field, kind, offset, _)) in parsed.iter().enumerate() {
            let location = if kind.borrowed() {
                format!(
                    "\"boundary_offset\":{}",
                    offset.map_or_else(|| "null".to_owned(), |value| value.to_string())
                )
            } else {
                format!("\"offset\":{}", offset.expect("scalar offset"))
            };
            let comma = if index == 0 { "" } else { "," };
            parts.push(text(format!(
                "{comma}{{\"name\":\"{field}\",\"kind\":\"{}\",{location},\"bound\":",
                kind.wire_name()
            )));
            let bound = kind.bound_tokens(&runtime);
            parts.push(quote!(#runtime::metadata::Part::Number(#bound)));
            if let Kind::Message { contract, list, .. } = kind {
                parts.push(text(",\"schema\":\"".to_owned()));
                parts.push(quote!(#runtime::metadata::Part::Schema(<#contract as #runtime::Message>::SCHEMA)));
                parts.push(text("\"".to_owned()));
                if let Some((child, count)) = list {
                    if *count == 0 {
                        parts.push(text(
                            ",\"item_schema\":null,\"max_count\":0,\"item_fixed_len\":null"
                                .to_owned(),
                        ));
                    } else {
                        parts.push(text(",\"item_schema\":\"".to_owned()));
                        parts.push(quote!(#runtime::metadata::Part::Schema(<#child as #runtime::Message>::SCHEMA)));
                        parts.push(text(format!("\",\"max_count\":{count}")));
                        parts.push(text(",\"item_fixed_len\":".to_owned()));
                        parts.push(quote!(match <#child as #runtime::Message>::FIXED_ENCODED_LEN {
                            ::core::option::Option::Some(width) => #runtime::metadata::Part::Number(width),
                            ::core::option::Option::None => #runtime::metadata::Part::Text("null"),
                        }));
                    }
                }
            }
            parts.push(text("}".to_owned()));
        }
        parts.push(text("]}".to_owned()));
        quote! {
            /// Native-only descriptor with flat child schema references.
            #[cfg(not(target_family = "wasm"))]
            pub const DESCRIPTOR: &'static ::core::primitive::str = {
                const PARTS: &[#runtime::metadata::Part] = &[#(#parts),*];
                const SIZE: ::core::primitive::usize = #runtime::metadata::len(PARTS);
                const BYTES: [::core::primitive::u8; SIZE] = #runtime::metadata::build(PARTS);
                match ::core::str::from_utf8(&BYTES) {
                    ::core::result::Result::Ok(value) => value,
                    ::core::result::Result::Err(_) => ::core::panic!("compiled Tripwire descriptor UTF-8"),
                }
            };
            #[cfg(not(target_family = "wasm"))]
            pub const SCHEMA: [::core::primitive::u8; 16] = #runtime::metadata::schema(Self::DESCRIPTOR.as_bytes());
        }
    } else {
        let field_descriptors = parsed
            .iter()
            .map(|(_, field, kind, offset, _)| {
                let location = if kind.borrowed() {
                    format!(
                        "\"boundary_offset\":{}",
                        offset.map_or_else(|| "null".to_owned(), |value| value.to_string())
                    )
                } else {
                    format!("\"offset\":{}", offset.expect("scalar offset"))
                };
                format!(
                    "{{\"name\":\"{field}\",\"kind\":\"{}\",{location},\"bound\":{}}}",
                    kind.wire_name(),
                    kind.bound()
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        let descriptor = format!(
            "{{\"format\":\"tripwire-compact-1\",\"name\":\"{name}\",\"fixed_len\":{fixed_len},\"fields\":[{field_descriptors}]}}"
        );
        let digest = cdk_rsx_const_sha256::Sha256::new()
            .update(b"cdk-rsx-tripwire-compact-message-v1\0")
            .update(descriptor.as_bytes())
            .finalize();
        let schema = &digest[..16];
        let descriptor = syn::LitStr::new(&descriptor, Span::call_site());
        quote! {
            /// Build/client contract identity; never transmitted and absent from Wasm.
            #[cfg(not(target_family = "wasm"))]
            pub const SCHEMA: [::core::primitive::u8; 16] = [#(#schema),*];
            #[cfg(not(target_family = "wasm"))]
            pub const DESCRIPTOR: &'static ::core::primitive::str = #descriptor;
        }
    };
    let borrowed = parsed.iter().any(|(_, _, kind, _, _)| kind.borrowed());
    let args_generics = if borrowed { quote!(<'input>) } else { quote!() };
    let args_impl_generics = args_generics.clone();
    let mut getters = Vec::new();
    let mut args_fields = Vec::new();
    let mut checks = Vec::new();
    let mut writes = Vec::new();
    let mut descriptors = Vec::new();
    let mut scalar_offsets = Vec::new();
    for (field, field_name, kind, start, previous) in &parsed {
        let ident = field.ident.as_ref().expect("named field");
        let docs = &field.attrs;
        let wire_name = kind.wire_name();
        let bound = kind.bound_tokens(&runtime);
        let location = optional_offset(*start);
        let previous = optional_offset(*previous);
        let (scalar_offset, boundary_offset) = if kind.borrowed() {
            (quote!(::core::option::Option::None), location.clone())
        } else {
            (location.clone(), quote!(::core::option::Option::None))
        };
        scalar_offsets.push(scalar_offset.clone());
        descriptors
            .push(quote!((#field_name, #wire_name, #scalar_offset, #boundary_offset, (#bound) as ::core::primitive::u32)));
        let (return_ty, getter, input_ty, write) = match kind {
            Kind::Scalar { ty, name, .. } => {
                let start = start.expect("scalar offset");
                (
                    quote!(#ty),
                    if name == "bool" {
                        quote!(self.__tripwire_request.scalar::<#ty>(#start))
                    } else {
                        quote!(self.__tripwire_request.fixed::<#ty, #start>())
                    },
                    quote!(#ty),
                    quote!(builder.scalar(#start, self.#ident)?;),
                )
            }
            Kind::Bytes(max) => {
                checks.push(quote! {
                    if self.#ident.len() > #max { return Err(#runtime::Error::Limit); }
                    length = length.checked_add(self.#ident.len()).ok_or(#runtime::Error::Limit)?;
                });
                (
                    quote!(#runtime::BytesView<'msg, #max>),
                    quote!(self.__tripwire_request.bytes::<#max>(#previous, #location)),
                    quote!(&'input [::core::primitive::u8]),
                    quote!(builder.bytes::<#max>(#location, self.#ident)?;),
                )
            }
            Kind::Text(max) => {
                checks.push(quote! {
                    if self.#ident.len() > #max { return Err(#runtime::Error::Limit); }
                    length = length.checked_add(self.#ident.len()).ok_or(#runtime::Error::Limit)?;
                });
                (
                    quote!(#runtime::TextView<'msg, #max>),
                    quote!(self.__tripwire_request.text::<#max>(#previous, #location)),
                    quote!(&'input ::core::primitive::str),
                    quote!(builder.text::<#max>(#location, self.#ident)?;),
                )
            }
            Kind::Message { contract, .. } => {
                let maximum = kind.bound_tokens(&runtime);
                checks.push(quote! {
                    let size = <#contract as #runtime::Message>::encoded_len(&self.#ident)?;
                    if size > #maximum { return ::core::result::Result::Err(#runtime::Error::Limit); }
                    length = length.checked_add(size).ok_or(#runtime::Error::Limit)?;
                });
                (
                    quote!(<#contract as #runtime::Message>::View<'msg>),
                    quote!({
                        let field = self.__tripwire_request.bytes::<{ #maximum }>(#previous, #location)?;
                        <#contract as #runtime::Message>::open_window(field.window(), #maximum)
                    }),
                    quote!(<#contract as #runtime::Message>::Args<'input>),
                    quote! {
                        builder.write_encoded::<{ #maximum }>(#location, |output| {
                            <#contract as #runtime::Message>::encode_direct(&self.#ident, output)
                        })?;
                    },
                )
            }
        };
        if matches!(kind, Kind::Scalar { name, .. } if name != "bool") {
            getters.push(quote! {
                #(#docs)*
                #[inline]
                pub fn #ident(&self) -> #return_ty { #getter }
            });
        } else {
            getters.push(quote! {
                #(#docs)*
                #[inline]
                pub fn #ident(&self) -> ::core::result::Result<#return_ty, #runtime::Error> { #getter }
            });
        }
        args_fields.push(quote!(#(#docs)* pub #ident: #input_ty));
        writes.push(write);
    }
    let mut structure_checks = Vec::new();
    let mut previous_end = None;
    for (_, _, kind, offset, _) in &parsed {
        if !kind.borrowed() {
            continue;
        }
        let Some(offset) = offset else { continue };
        let end = format_ident!("__tripwire_payload_end_{}", structure_checks.len());
        structure_checks.push(quote! {
            let #end = request.fixed::<::core::primitive::u32, #offset>() as ::core::primitive::usize;
        });
        if let Some(previous) = previous_end {
            structure_checks.push(quote! {
                if #previous > #end { return ::core::result::Result::Err(#runtime::Error::Bounds); }
            });
        }
        previous_end = Some(end);
    }
    if let Some(last) = previous_end {
        // Ordered ends bounded by the final payload end prove the complete
        // partition, including intervals the handler will never select. No
        // payload read, dynamic layout table or unchecked getter is required.
        structure_checks.push(quote! {
            if #last > request.message_len() - #fixed_len {
                return ::core::result::Result::Err(#runtime::Error::Bounds);
            }
        });
    }
    let payload_maxima = parsed
        .iter()
        .filter(|(_, _, kind, _, _)| kind.borrowed())
        .map(|(_, _, kind, _, _)| kind.bound_tokens(&runtime))
        .collect::<Vec<_>>();
    let payload_fixed = parsed
        .iter()
        .filter(|(_, _, kind, _, _)| kind.borrowed())
        .map(|(_, _, kind, _, _)| kind.fixed_tokens(&runtime))
        .collect::<Vec<_>>();
    let contract_checks = parsed.iter().filter_map(|(_, _, kind, _, _)| {
        let Kind::Message { contract, .. } = kind else { return None };
        let bound = kind.bound_tokens(&runtime);
        Some(quote! {
            const _: () = {
                ::core::assert!(<#contract as #runtime::Message>::MAX_ENCODED_LEN <= ::core::primitive::u32::MAX as ::core::primitive::usize, "Tripwire child maximum must fit u32");
                if let ::core::option::Option::Some(width) = <#contract as #runtime::Message>::FIXED_ENCODED_LEN {
                    ::core::assert!(width <= <#contract as #runtime::Message>::MAX_ENCODED_LEN, "Tripwire fixed child exceeds maximum");
                    ::core::assert!(width <= #bound, "Tripwire fixed child exceeds its field byte cap");
                }
            };
        })
    }).collect::<Vec<_>>();
    let message_args = if borrowed {
        quote!(#args_name<'input>)
    } else {
        quote!(#args_name)
    };
    let child_visits = parsed
        .iter()
        .filter_map(|(_, _, kind, _, _)| {
            let Kind::Message { contract, list, .. } = kind else {
                return None;
            };
            if matches!(list, Some((_, 0))) {
                return None;
            }
            Some(quote!(<#contract as #runtime::Message>::visit_schemas(visitor);))
        })
        .collect::<Vec<_>>();
    let finish = if has_typed {
        quote! {
            if encoded.len() != length { return ::core::result::Result::Err(#runtime::Error::Bounds); }
            ::core::result::Result::Ok(encoded)
        }
    } else {
        quote!(::core::result::Result::Ok(encoded))
    };
    let owned_write = if has_typed {
        quote! {
            let expected = output.len();
            if self.encode_direct(&mut output)?.len() != expected { return ::core::result::Result::Err(#runtime::Error::Bounds); }
        }
    } else {
        quote!(self.encode_direct(&mut output)?;)
    };
    let field_count = parsed.len();
    Ok(quote! {
        #(#contract_checks)*
        #(#docs)*
        #visibility struct #name<'msg> {
            __tripwire_request: #runtime::Request<'msg, #fixed_len>,
        }
        impl<'msg> #name<'msg> {
            pub const FIXED_LEN: ::core::primitive::usize = #fixed_len;
            /// Scalar positions in declaration order; payload fields have no scalar position.
            /// Constant evaluation can bind selected positions without runtime metadata.
            pub const SCALAR_OFFSETS: [::core::option::Option<::core::primitive::usize>; #field_count] = [#(#scalar_offsets),*];
            #metadata
            /// Named fields: (name, wire kind, scalar offset, payload-end boundary offset, byte bound).
            #[cfg(not(target_family = "wasm"))]
            pub const FIELDS: &'static [(&'static ::core::primitive::str, &'static ::core::primitive::str, ::core::option::Option<::core::primitive::u32>, ::core::option::Option<::core::primitive::u32>, ::core::primitive::u32)] = &[#(#descriptors),*];
            /// Visit native descriptors for this record and its typed children.
            #[cfg(not(target_family = "wasm"))]
            pub fn visit_schemas(visitor: &mut impl ::core::ops::FnMut([::core::primitive::u8; 16], &'static ::core::primitive::str) -> ::core::primitive::bool) {
                <Self as #runtime::Message>::visit_schemas(visitor);
            }
            /// Lend this fixed area and selected payload fields for one synchronous scope.
            pub fn with_source<R>(
                source: &dyn #runtime::Source,
                max_bytes: ::core::primitive::usize,
                consume: impl for<'call> ::core::ops::FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                let request = <Self as #runtime::Message>::open_window(#runtime::SourceWindow::from_source(source), max_bytes)?;
                Ok(consume(request))
            }
            /// Lend already-owned bytes through their scoped slice source.
            #[inline]
            pub fn with_slice<R>(
                bytes: &[::core::primitive::u8],
                max_bytes: ::core::primitive::usize,
                consume: impl for<'call> ::core::ops::FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                let source = #runtime::SliceSource::new(bytes);
                Self::with_source(&source, max_bytes, consume)
            }
            /// Borrow current IC arguments without copying the complete payload.
            pub fn with_current<R>(
                max_bytes: ::core::primitive::usize,
                consume: impl for<'call> ::core::ops::FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                #runtime::with_current(max_bytes, |source| Self::with_source(source, max_bytes, consume))
            }
            #(#getters)*
        }
        impl<'definition> #runtime::Message for #name<'definition> {
            type View<'message> = #name<'message>;
            type Args<'input> = #message_args;
            const MAX_ENCODED_LEN: ::core::primitive::usize = #runtime::max_encoded_len(#fixed_len, &[#(#payload_maxima),*]);
            const FIXED_ENCODED_LEN: ::core::option::Option<::core::primitive::usize> = #runtime::fixed_encoded_len(#fixed_len, &[#(#payload_fixed),*]);
            #[cfg(not(target_family = "wasm"))]
            const SCHEMA: [::core::primitive::u8; 16] = <#name<'definition>>::SCHEMA;
            #[cfg(not(target_family = "wasm"))]
            fn visit_schemas(visitor: &mut impl ::core::ops::FnMut([::core::primitive::u8; 16], &'static ::core::primitive::str) -> ::core::primitive::bool) {
                if !visitor(Self::SCHEMA, Self::DESCRIPTOR) { return; }
                #(#child_visits)*
            }
            fn open_window<'message>(
                window: #runtime::SourceWindow<'message>,
                max_bytes: ::core::primitive::usize,
            ) -> ::core::result::Result<Self::View<'message>, #runtime::Error> {
                let request = #runtime::Request::open_window(window, max_bytes)?;
                #(#structure_checks)*
                ::core::result::Result::Ok(#name { __tripwire_request: request })
            }
            fn encoded_len<'input>(args: &Self::Args<'input>) -> ::core::result::Result<::core::primitive::usize, #runtime::Error> {
                args.encoded_len()
            }
            fn encode_into<'input, 'output>(args: &Self::Args<'input>, output: &'output mut [::core::primitive::u8]) -> ::core::result::Result<&'output [::core::primitive::u8], #runtime::Error> {
                args.encode_into(output)
            }
            fn encode_direct<'input, 'output>(args: &Self::Args<'input>, output: &'output mut [::core::primitive::u8]) -> ::core::result::Result<&'output [::core::primitive::u8], #runtime::Error> {
                args.encode_direct(output)
            }
        }
        /// Borrowed client values for the generated compact message.
        #visibility struct #args_name #args_generics {
            #(#args_fields),*
        }
        impl #args_impl_generics #args_name #args_generics {
            /// Exact output length, with declared field bounds checked first.
            pub fn encoded_len(&self) -> ::core::result::Result<::core::primitive::usize, #runtime::Error> {
                #[allow(unused_mut)]
                let mut length: ::core::primitive::usize = #fixed_len;
                #(#checks)*
                if length > ::core::primitive::u32::MAX as ::core::primitive::usize { return Err(#runtime::Error::Limit); }
                Ok(length)
            }
            #[doc(hidden)]
            pub fn encode_direct<'out>(&self, output: &'out mut [::core::primitive::u8]) -> ::core::result::Result<&'out [::core::primitive::u8], #runtime::Error> {
                let mut builder = #runtime::Builder::<#fixed_len>::new(output)?;
                #(#writes)*
                ::core::result::Result::Ok(builder.finish())
            }
            /// Write into caller storage; publish only the returned successful slice.
            pub fn encode_into<'out>(&self, storage: &'out mut [::core::primitive::u8]) -> ::core::result::Result<&'out [::core::primitive::u8], #runtime::Error> {
                let length = self.encoded_len()?;
                let output = storage.get_mut(..length).ok_or(#runtime::Error::BufferTooSmall)?;
                let encoded = self.encode_direct(output)?;
                #finish
            }
            /// Own an exact encoded prefix without allocating heap output.
            /// The capacity must fit the compiled fixed area; dynamic payloads
            /// exceeding it return BufferTooSmall through the checked encoder.
            pub fn encode_stack<const CAPACITY: ::core::primitive::usize>(&self) -> ::core::result::Result<#runtime::StackEncoded<CAPACITY>, #runtime::Error> {
                const {
                    ::core::assert!(CAPACITY >= #fixed_len, "Tripwire stack capacity is smaller than its fixed area");
                }
                #runtime::StackEncoded::encode_with(|output| self.encode_into(output))
            }
            /// Allocate a complete message fallibly, borrowing every input field.
            pub fn encode(&self) -> ::core::result::Result<#runtime::Encoded, #runtime::Error> {
                let mut output = #runtime::allocate(self.encoded_len()?)?;
                #owned_write
                Ok(output)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reject(input: Tokens, expected: &str) {
        let error = expand(Tokens::new(), input, parse_quote!(::cdk_rsx_tripwire)).unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }

    #[test]
    fn rejects_unbounded_or_ambiguous_declarations() {
        reject(
            quote!(
                struct Bad {
                    values: Vec<u64>,
                }
            ),
            "unsupported Tripwire field",
        );
        reject(
            quote!(
                struct Bad {
                    text: String,
                }
            ),
            "unsupported Tripwire field",
        );
        reject(
            quote!(
                struct Bad {
                    value: usize,
                }
            ),
            "unsupported Tripwire field",
        );
        reject(
            quote!(
                struct Bad {
                    value: Text<MAX>,
                }
            ),
            "integer literals",
        );
        reject(
            quote!(
                struct Bad {
                    value: Bytes<4294967296>,
                }
            ),
            "fit u32",
        );
        reject(
            quote!(
                struct Bad {
                    value: [u16; 2],
                }
            ),
            "only inline [u8; N]",
        );
        reject(
            quote!(
                struct Bad<T> {
                    value: T,
                }
            ),
            "cannot have generics",
        );
        reject(
            quote!(
                struct Bad(u64);
            ),
            "named fields",
        );
        reject(
            quote!(
                struct Bad {
                    value: [u8; 2049],
                }
            ),
            "2048-byte cap",
        );
        reject(
            quote!(
                struct Bad {
                    with_source: u64,
                }
            ),
            "reserved",
        );
        reject(
            quote!(
                struct Bad {
                    #[serde(default)]
                    value: u64,
                }
            ),
            "documentation attributes",
        );
    }

    #[test]
    fn emits_bounded_named_api_and_accepts_explicit_runtime_path() {
        let output = expand(
            quote!(crate = ::my_tripwire),
            quote!(
                pub struct Submit {
                    user_id: u64,
                    title: Text<128>,
                    body: Bytes<1048576>,
                }
            ),
            parse_quote!(::cdk_rsx_tripwire),
        )
        .unwrap();
        syn::parse2::<syn::File>(output).unwrap();
    }

    #[test]
    fn typed_declarations_require_explicit_generated_children_and_literal_caps() {
        reject(
            quote!(
                struct Bad {
                    child: Child,
                }
            ),
            "unsupported Tripwire field",
        );
        reject(
            quote!(
                struct Bad {
                    child: Nested<u64>,
                }
            ),
            "not a primitive or Self",
        );
        reject(
            quote!(
                struct Bad {
                    child: Nested<Child<'static>>,
                }
            ),
            "without lifetime or type arguments",
        );
        reject(
            quote!(
                struct Bad {
                    child: Nested<Child, MAX>,
                }
            ),
            "integer literals",
        );
        reject(
            quote!(
                struct Bad {
                    children: List<Child, MAX>,
                }
            ),
            "integer literals",
        );
        reject(
            quote!(
                struct Bad {
                    children: List<Child, 4294967296>,
                }
            ),
            "fit u32",
        );
        reject(
            quote!(
                struct Bad {
                    child: Option<Child>,
                }
            ),
            "unsupported Tripwire field",
        );
        reject(
            quote!(
                struct Bad {
                    visit_schemas: u64,
                }
            ),
            "reserved",
        );
        reject(
            quote!(
                struct Bad {
                    SCALAR_OFFSETS: u64,
                }
            ),
            "reserved",
        );
        let output = expand(
            quote!(crate = ::my_tripwire),
            quote!(
                pub struct Order {
                    address: Nested<contacts::Address, 1024>,
                    items: List<catalog::Item, 128>,
                }
            ),
            parse_quote!(::cdk_rsx_tripwire),
        )
        .unwrap();
        syn::parse2::<syn::File>(output).unwrap();
    }
}
