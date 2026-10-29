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

/// Declare a fixed-header Tripwire message without Serde or a runtime schema.
///
/// The declaration produces `Name<'msg>` with named fixed/payload getters and a
/// `NameArgs<'input>` borrowed client builder. Supported fields are fixed-width
/// integers, bool, inline byte arrays, `Text<MAX>` and `Bytes<MAX>`. Bounds must
/// be integer literals. Use `crate = path` when the runtime dependency is renamed.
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
}
impl Kind {
    fn width(&self) -> usize {
        match self {
            Self::Scalar { width, .. } => *width,
            Self::Bytes(_) | Self::Text(_) => 8,
        }
    }
    fn wire_name(&self) -> &str {
        match self {
            Self::Scalar { name, .. } => name,
            Self::Bytes(_) => "bytes",
            Self::Text(_) => "text",
        }
    }
    fn bound(&self) -> usize {
        match self {
            Self::Scalar { width, .. } => *width,
            Self::Bytes(max) | Self::Text(max) => *max,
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

fn field_kind(ty: &Type) -> syn::Result<Kind> {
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
            ty: ty.clone(),
            width,
            name: format!("[u8;{width}]"),
        });
    }
    if let Type::Path(path) = ty {
        if path.qself.is_none() {
            if let Some(segment) = path.path.segments.last() {
                let name = segment.ident.to_string();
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
                                "unsupported Tripwire field; use a fixed-width scalar, [u8; N], Text<MAX> or Bytes<MAX>",
                            ));
                        }
                    };
                    return Ok(Kind::Scalar {
                        ty: ty.clone(),
                        width,
                        name,
                    });
                }
            }
        }
    }
    Err(syn::Error::new(
        ty.span(),
        "unsupported Tripwire field; use a fixed-width scalar, [u8; N], Text<MAX> or Bytes<MAX>",
    ))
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
    let mut offset = 24_usize;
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
                | "HEADER_LEN"
                | "SCHEMA"
                | "DESCRIPTOR"
                | "FIELDS"
        ) {
            return Err(syn::Error::new(
                name.span(),
                "field name is reserved by the Tripwire message API",
            ));
        }
        if !names.insert(name_string.clone()) {
            return Err(syn::Error::new(name.span(), "duplicate Tripwire field"));
        }
        let kind = field_kind(&field.ty)?;
        let start = offset;
        offset = offset
            .checked_add(kind.width())
            .ok_or_else(|| syn::Error::new(field.span(), "Tripwire header length overflow"))?;
        if offset > 2048 {
            return Err(syn::Error::new(
                field.span(),
                "Tripwire fixed header exceeds the 2048-byte cap",
            ));
        }
        parsed.push((field, name_string, kind, start));
    }
    let name = &item.ident;
    let args_name = format_ident!("{}Args", name);
    let visibility = &item.vis;
    let docs = &item.attrs;
    let header_len = offset;
    // This exact UTF-8 descriptor is the schema identity input, hashed only by
    // the host proc macro. There are no field IDs, runtime hashes or registries.
    let field_descriptors = parsed
        .iter()
        .map(|(_, field, kind, start)| {
            format!(
                "{{\"name\":\"{field}\",\"kind\":\"{}\",\"offset\":{start},\"bound\":{}}}",
                kind.wire_name(),
                kind.bound()
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let descriptor = format!(
        "{{\"format\":\"tripwire-1\",\"name\":\"{name}\",\"header_len\":{header_len},\"fields\":[{field_descriptors}]}}"
    );
    let digest = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-tripwire-message-v1\0")
        .update(descriptor.as_bytes())
        .finalize();
    let schema = &digest[..16];
    let schema_lo = u64::from_le_bytes(schema[..8].try_into().expect("SHA-256 schema word"));
    let schema_hi = u64::from_le_bytes(schema[8..].try_into().expect("SHA-256 schema word"));
    let descriptor = syn::LitStr::new(&descriptor, Span::call_site());
    let borrowed = parsed.iter().any(|(_, _, kind, _)| kind.borrowed());
    let args_generics = if borrowed { quote!(<'input>) } else { quote!() };
    let args_impl_generics = args_generics.clone();
    let mut getters = Vec::new();
    let mut args_fields = Vec::new();
    let mut checks = Vec::new();
    let mut writes = Vec::new();
    let mut descriptors = Vec::new();
    for (field, field_name, kind, start) in &parsed {
        let ident = field.ident.as_ref().expect("named field");
        let docs = &field.attrs;
        let wire_name = kind.wire_name();
        let bound = kind.bound() as u32;
        let start_u32 = *start as u32;
        descriptors.push(quote!((#field_name, #wire_name, #start_u32, #bound)));
        let (return_ty, getter, input_ty, write) = match kind {
            Kind::Scalar { ty, name, .. } => (
                quote!(#ty),
                if name == "bool" {
                    quote!(self.__tripwire_request.scalar::<#ty>(#start))
                } else {
                    quote!(self.__tripwire_request.fixed::<#ty, #start>())
                },
                quote!(#ty),
                quote!(builder.scalar(#start, self.#ident)?;),
            ),
            Kind::Bytes(max) => {
                checks.push(quote! {
                    if self.#ident.len() > #max { return Err(#runtime::Error::Limit); }
                    length = length.checked_add(self.#ident.len()).ok_or(#runtime::Error::Limit)?;
                });
                (
                    quote!(#runtime::BytesView<'msg, #max>),
                    quote!(self.__tripwire_request.bytes::<#max>(#start)),
                    quote!(&'input [u8]),
                    quote!(builder.bytes::<#max>(#start, self.#ident)?;),
                )
            }
            Kind::Text(max) => {
                checks.push(quote! {
                    if self.#ident.len() > #max { return Err(#runtime::Error::Limit); }
                    length = length.checked_add(self.#ident.len()).ok_or(#runtime::Error::Limit)?;
                });
                (
                    quote!(#runtime::TextView<'msg, #max>),
                    quote!(self.__tripwire_request.text::<#max>(#start)),
                    quote!(&'input str),
                    quote!(builder.text::<#max>(#start, self.#ident)?;),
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
    Ok(quote! {
        #(#docs)*
        #visibility struct #name<'msg> {
            __tripwire_request: #runtime::Request<'msg, #header_len>,
        }
        impl<'msg> #name<'msg> {
            pub const HEADER_LEN: usize = #header_len;
            pub const SCHEMA: [u8; 16] = [#(#schema),*];
            /// Canonical schema identity input for client tools; absent from Wasm.
            #[cfg(not(target_family = "wasm"))]
            pub const DESCRIPTOR: &'static str = #descriptor;
            /// Named fields: (name, wire kind, header offset, byte bound).
            #[cfg(not(target_family = "wasm"))]
            pub const FIELDS: &'static [(&'static str, &'static str, u32, u32)] = &[#(#descriptors),*];
            /// Lend this header and selected payload fields for one synchronous scope.
            pub fn with_source<R>(
                source: &dyn #runtime::Source,
                max_bytes: usize,
                consume: impl for<'call> FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                let request = #runtime::Request::open(source, Self::SCHEMA, max_bytes)?;
                Ok(consume(#name { __tripwire_request: request }))
            }
            /// Lend already-owned bytes through their scoped slice source.
            #[inline]
            pub fn with_slice<R>(
                bytes: &[u8],
                max_bytes: usize,
                consume: impl for<'call> FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                let source = #runtime::SliceSource::new(bytes);
                Self::with_source(&source, max_bytes, consume)
            }
            /// Borrow current IC arguments without copying the complete payload.
            pub fn with_current<R>(
                max_bytes: usize,
                consume: impl for<'call> FnOnce(#name<'call>) -> R,
            ) -> ::core::result::Result<R, #runtime::Error> {
                #runtime::with_current(max_bytes, |source| {
                    let request = #runtime::Request::open(source, Self::SCHEMA, max_bytes)?;
                    Ok(consume(#name { __tripwire_request: request }))
                })
            }
            #(#getters)*
        }
        /// Borrowed client values for the generated fixed-header message.
        #visibility struct #args_name #args_generics {
            #(#args_fields),*
        }
        impl #args_impl_generics #args_name #args_generics {
            /// Exact output length, with declared field bounds checked first.
            pub fn encoded_len(&self) -> ::core::result::Result<usize, #runtime::Error> {
                #[allow(unused_mut)]
                let mut length: usize = #header_len;
                #(#checks)*
                if length > u32::MAX as usize { return Err(#runtime::Error::Limit); }
                Ok(length)
            }
            /// Write into caller storage; publish only the returned successful slice.
            pub fn encode_into<'out>(&self, storage: &'out mut [u8]) -> ::core::result::Result<&'out [u8], #runtime::Error> {
                let length = self.encoded_len()?;
                let output = storage.get_mut(..length).ok_or(#runtime::Error::BufferTooSmall)?;
                let mut builder = #runtime::Builder::<#header_len>::new_static::<#schema_lo, #schema_hi>(output)?;
                #(#writes)*
                Ok(builder.finish())
            }
            /// Allocate a complete message fallibly, borrowing every input field.
            pub fn encode(&self) -> ::core::result::Result<#runtime::Encoded, #runtime::Error> {
                let mut output = #runtime::allocate(self.encoded_len()?)?;
                self.encode_into(&mut output)?;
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
                    value: [u8; 2025],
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
}
