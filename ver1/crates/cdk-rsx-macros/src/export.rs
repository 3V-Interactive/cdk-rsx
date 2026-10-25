use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use std::fmt::Formatter;
use syn::spanned::Spanned;
use syn::{Error, FnArg, ItemFn, Pat, PatIdent, PatType, Path, ReturnType, Signature, Type};

#[derive(Default)]
struct ExportAttributes {
    name: Option<String>,
    guard: Vec<Path>,
    manual_reply: bool,
    composite: bool,
    raw: bool,
    max_arg_bytes: Option<syn::Expr>,
    request_limits: Option<syn::Expr>,
    response_limits: Option<syn::Expr>,
}
impl syn::parse::Parse for ExportAttributes {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        use syn::ext::IdentExt;
        let mut out = Self::default();
        let mut seen = std::collections::BTreeSet::new();
        while !input.is_empty() {
            let key = input.call(Ident::parse_any)?;
            let name = key.to_string();
            if name != "guard" && !seen.insert(name.clone()) {
                return Err(Error::new(key.span(), "duplicate endpoint option"));
            }
            match name.as_str() {
                "manual_reply" | "composite" | "raw" => {
                    let value = if input.peek(syn::Token![=]) {
                        input.parse::<syn::Token![=]>()?;
                        input.parse::<syn::LitBool>()?.value()
                    } else {
                        true
                    };
                    if name == "manual_reply" {
                        out.manual_reply = value;
                    } else if name == "raw" {
                        out.raw = value;
                    } else {
                        out.composite = value;
                    }
                }
                "request_limits" | "response_limits" => {
                    input.parse::<syn::Token![=]>()?;
                    let limits = Some(input.parse()?);
                    if name == "request_limits" {
                        out.request_limits = limits;
                    } else {
                        out.response_limits = limits;
                    }
                }
                "max_arg_bytes" => {
                    input.parse::<syn::Token![=]>()?;
                    out.max_arg_bytes = Some(input.parse()?);
                }
                "name" => {
                    input.parse::<syn::Token![=]>()?;
                    out.name = Some(input.parse::<syn::LitStr>()?.value());
                }
                "guard" => {
                    input.parse::<syn::Token![=]>()?;
                    if input.peek(syn::LitStr) {
                        return Err(input.error("expected a Rust path, without quotes"));
                    }
                    let path: Path = input.parse()?;
                    out.guard.push(path);
                }
                _ => return Err(Error::new(key.span(), "Unknown field in endpoint options")),
            }
            if input.is_empty() {
                break;
            }
            input.parse::<syn::Token![,]>()?;
        }
        Ok(out)
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum MethodType {
    Update,
    Query,
    Heartbeat,
    InspectMessage,
    OnLowWasmMemory,
}

impl MethodType {
    fn is_lifecycle(&self) -> bool {
        !matches!(self, Self::Update | Self::Query)
    }
    fn can_have_args(&self) -> bool {
        !self.is_lifecycle()
    }
    fn is_state_persistent(&self) -> bool {
        !matches!(self, Self::Query | Self::InspectMessage)
    }
}
impl std::fmt::Display for MethodType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Query => "query",
            Self::Update => "update",
            Self::Heartbeat => "heartbeat",
            Self::InspectMessage => "inspect_message",
            Self::OnLowWasmMemory => "on_low_wasm_memory",
        })
    }
}

fn get_args(method: MethodType, signature: &Signature) -> Result<Vec<(Ident, Box<Type>)>, Error> {
    // We only need the tuple of arguments, not their types. Magic of type inference.
    let mut args = vec![];
    for (i, arg) in signature.inputs.iter().enumerate() {
        let (ident, ty) = match arg {
            FnArg::Receiver(r) => {
                return Err(Error::new(
                    r.span(),
                    format!("#[{method}] cannot be above functions with `self` as a parameter."),
                ));
            }
            FnArg::Typed(PatType { pat, ty, .. }) => {
                let ident = if let Pat::Ident(PatIdent { ident, .. }) = pat.as_ref() {
                    // If the argument is named the same as the function, we need to rename it.
                    if ident == &signature.ident {
                        format_ident!("__arg_{}", ident, span = pat.span())
                    } else {
                        ident.clone()
                    }
                } else {
                    format_ident!("__unnamed_arg_{i}", span = pat.span())
                };
                (ident, ty.clone())
            }
        };

        args.push((ident, ty));
    }

    Ok(args)
}

fn dfn_macro(
    method: MethodType,
    attr: TokenStream,
    item: TokenStream,
) -> Result<TokenStream, Error> {
    let attr_span = attr.span();
    let attrs: ExportAttributes = syn::parse2(attr)?;
    if (attrs.raw || method.is_lifecycle())
        && (attrs.request_limits.is_some() || attrs.response_limits.is_some())
    {
        return Err(Error::new(
            attr_span,
            "Wire limits apply only to typed query/update endpoints",
        ));
    }
    if attrs.composite && method != MethodType::Query {
        return Err(Error::new(attr_span, "composite is only valid on queries"));
    }
    if attrs.manual_reply && method.is_lifecycle() {
        return Err(Error::new(
            attr_span,
            "manual_reply cannot be combined with lifecycle hooks",
        ));
    }
    if attrs.raw && (method.is_lifecycle() || attrs.manual_reply) {
        return Err(Error::new(
            attr_span,
            "raw endpoints cannot use lifecycle, manual_reply or typed codec options",
        ));
    }
    if attrs.raw != attrs.max_arg_bytes.is_some() {
        return Err(Error::new(
            attr_span,
            "raw endpoints require max_arg_bytes; max_arg_bytes is only valid with raw",
        ));
    }

    let fun: ItemFn = syn::parse2::<syn::ItemFn>(item.clone()).map_err(|e| {
        Error::new(
            item.span(),
            format!("#[{method}] must be above a function. \n{e}"),
        )
    })?;
    let signature = &fun.sig;
    if attrs.raw {
        let args = get_args(method, signature)?;
        let byte_vec = |ty: &Type| {
            match ty {
            Type::Path(path) => path.path.segments.last().is_some_and(|segment| {
                segment.ident == "Vec" && matches!(&segment.arguments, syn::PathArguments::AngleBracketed(args)
                    if args.args.len() == 1 && matches!(args.args.first(), Some(syn::GenericArgument::Type(Type::Path(t))) if t.path.is_ident("u8")))
            }),
            _ => false,
        }
        };
        if args.len() != 1
            || !byte_vec(&args[0].1)
            || !matches!(&signature.output, ReturnType::Type(_, ty) if byte_vec(ty))
        {
            return Err(Error::new(
                signature.span(),
                "raw endpoint signature must be exactly one Vec<u8> argument and a Vec<u8> return",
            ));
        }
    }
    let generics = &signature.generics;

    if !generics.params.is_empty() {
        return Err(Error::new(
            generics.span(),
            format!("#[{method}] must be above a function with no generic parameters."),
        ));
    }
    let cratename: Path = syn::parse_str("::cdk_rsx")?;

    // 1. function name(s)
    let name = &signature.ident;
    let outer_function_ident = format_ident!("__canister_method_{name}");
    let function_name = if let Some(custom_name) = attrs.name {
        if method.is_lifecycle() {
            return Err(Error::new(
                attr_span,
                format!("#[{method}] cannot have a custom name"),
            ));
        }
        if custom_name.starts_with("<cdk-rsx internal>") {
            return Err(Error::new(
                attr_span,
                "Functions starting with `<cdk-rsx internal>` are reserved for CDK internal use.",
            ));
        }
        custom_name
    } else {
        name.to_string()
    };
    let export_name = if method.is_lifecycle() {
        format!("canister_{method}")
    } else if method == MethodType::Query && attrs.composite {
        format!("canister_composite_query {function_name}",)
    } else {
        format!("canister_{method} {function_name}")
    };
    if attrs.raw && (function_name.contains(['\t', '\n', '\r']) || function_name.is_empty()) {
        return Err(Error::new(
            attr_span,
            "raw method names must be nonempty and contain no line separators",
        ));
    }

    // 2. guard(s)
    if !attrs.guard.is_empty() && method.is_lifecycle() {
        return Err(Error::new(
            attr_span,
            format!("#[{method}] cannot have guard function(s)."),
        ));
    }
    let guards = attrs
        .guard
        .iter()
        .map(|guard_name| -> Result<_, Error> {
            let guard_path = guard_name;
            Ok(quote! {
                let r: ::core::result::Result<(), ::std::string::String> = #guard_path ();
                if let ::core::result::Result::Err(e) = r {
                    #cratename::api::msg_reject(&e);
                    return;
                }
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let guard = quote! {
        #(#guards)*
    };

    let request_limits = attrs
        .request_limits
        .as_ref()
        .map(|x| quote!(#x))
        .unwrap_or_else(|| quote!(#cratename::wire::DEFAULT_LIMITS));
    let response_limits = attrs
        .response_limits
        .as_ref()
        .map(|x| quote!(#x))
        .unwrap_or_else(|| quote!(#cratename::wire::DEFAULT_LIMITS));
    // 3. decode arguments
    let (arg_tuple, _): (Vec<Ident>, Vec<Box<Type>>) =
        get_args(method, signature)?.iter().cloned().unzip();
    if !method.can_have_args() {
        if !arg_tuple.is_empty() {
            return Err(Error::new(
                Span::call_site(),
                format!("#[{method}] function cannot have arguments."),
            ));
        }
    }
    let arg_decode = if attrs.raw {
        let arg = &arg_tuple[0];
        let max = attrs.max_arg_bytes.as_ref().unwrap();
        quote! {
            const __CDK_RSX_MAX_ARG_BYTES: usize = #max;
            let #arg = #cratename::argument_bytes_with_limit(__CDK_RSX_MAX_ARG_BYTES);
        }
    } else if method.is_lifecycle() {
        quote! {}
    } else {
        quote! {
            const __CDK_RSX_REQUEST_LIMITS: #cratename::wire::Limits = #cratename::wire::assert_limits(#request_limits);
            let ( #( #arg_tuple, )* ) = #cratename::argument_with_limits(__CDK_RSX_REQUEST_LIMITS);
        }
    };

    // 4. function call
    let function_call = if signature.asyncness.is_some() {
        quote! { #name ( #(#arg_tuple),* ) .await }
    } else {
        quote! { #name ( #(#arg_tuple),* ) }
    };

    // 5. return
    let return_length = match &signature.output {
        ReturnType::Default => 0,
        ReturnType::Type(_, ty) => match ty.as_ref() {
            Type::Tuple(tuple) => tuple.elems.len(),
            _ => 1,
        },
    };
    if method.is_lifecycle() {
        if return_length > 0 {
            return Err(Error::new(
                Span::call_site(),
                format!("#[{method}] function cannot have a return value."),
            ));
        }
    }
    let return_encode = if attrs.raw {
        quote! { #cratename::api::msg_reply(result); }
    } else if method.is_lifecycle() || attrs.manual_reply {
        quote! {}
    } else {
        quote! {
            const __CDK_RSX_RESPONSE_LIMITS: #cratename::wire::Limits = #cratename::wire::assert_limits(#response_limits);
            #cratename::reply_with_limits(result, __CDK_RSX_RESPONSE_LIMITS)
                .unwrap_or_else(|error| #cratename::api::trap(format!("Wire reply rejected: {error}")));
        }
    };

    // 7. exported function body
    let async_context_name = if method.is_state_persistent() {
        format_ident!("in_executor_context")
    } else {
        format_ident!("in_query_executor_context")
    };
    let body = if signature.asyncness.is_some() {
        quote! {
            #cratename::futures::internals::#async_context_name(|| {
                #guard
                #[allow(clippy::disallowed_methods)]
                #cratename::futures::spawn(async {
                    #arg_decode
                    let result = #function_call;
                    #return_encode
                });
            });
        }
    } else {
        quote! {
            #cratename::futures::internals::#async_context_name(|| {
                #guard
                #arg_decode
                let result = #function_call;
                #return_encode
            });
        }
    };

    let cfg_attrs: Vec<_> = fun
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg") || a.path().is_ident("cfg_attr"))
        .collect();
    let descriptor = if attrs.raw {
        let section_ident = format_ident!("__CDK_RSX_RAW_METHOD_{name}");
        let mode = if method == MethodType::Query && attrs.composite {
            "composite_query"
        } else if method == MethodType::Query {
            "query"
        } else {
            "update"
        };
        let data =
            proc_macro2::Literal::byte_string(format!("{mode}\t{function_name}\n").as_bytes());
        let len = format!("{mode}\t{function_name}\n").len();
        quote! {
            #[cfg(target_family = "wasm")]
            #(#cfg_attrs)*
            #[used]
            #[unsafe(link_section = "cdk-rsx:raw-methods")]
            static #section_ident: [u8; #len] = *#data;
        }
    } else if method.is_lifecycle() {
        quote!()
    } else {
        let arg_types: Vec<_> = signature
            .inputs
            .iter()
            .filter_map(|arg| match arg {
                FnArg::Typed(arg) => Some(&arg.ty),
                _ => None,
            })
            .collect();
        let ret_type = match &signature.output {
            ReturnType::Default => quote!(()),
            ReturnType::Type(_, ty) => quote!(#ty),
        };
        let mode = if method == MethodType::Query {
            if attrs.composite {
                "composite_query"
            } else {
                "query"
            }
        } else {
            "update"
        };
        quote! {
            #[cfg(not(target_family = "wasm"))]
            #(#cfg_attrs)*
            #cratename::interface::inventory::submit! {
                #cratename::interface::Method {
                    package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
                    name: #function_name,
                    mode: #mode,
                    request_limits: #cratename::wire::assert_limits(#request_limits),
                    response_limits: #cratename::wire::assert_limits(#response_limits),
                    signature: |registry| {
                        let _ = #cratename::assert_arguments::<(#(#arg_types,)*)>;
                        (
                            <(#(#arg_types,)*) as #cratename::wire::WireType>::wire_type(registry),
                            <#ret_type as #cratename::wire::WireType>::wire_type(registry),
                        )
                    },
                }
            }
        }
    };
    Ok(quote! {
        #descriptor
        #[cfg(target_family = "wasm")]
        #(#cfg_attrs)*
        #[unsafe(export_name = #export_name)]
        fn #outer_function_ident() {
            #body
        }

        #[cfg(target_family = "wasm")]
        #item
    })
}

pub(crate) fn ic_query(attr: TokenStream, item: TokenStream) -> Result<TokenStream, Error> {
    dfn_macro(MethodType::Query, attr, item)
}

pub(crate) fn ic_update(attr: TokenStream, item: TokenStream) -> Result<TokenStream, Error> {
    dfn_macro(MethodType::Update, attr, item)
}

pub(crate) fn ic_heartbeat(attr: TokenStream, item: TokenStream) -> Result<TokenStream, Error> {
    dfn_macro(MethodType::Heartbeat, attr, item)
}

pub(crate) fn ic_inspect_message(
    attr: TokenStream,
    item: TokenStream,
) -> Result<TokenStream, Error> {
    dfn_macro(MethodType::InspectMessage, attr, item)
}

pub(crate) fn ic_on_low_wasm_memory(
    attr: TokenStream,
    item: TokenStream,
) -> Result<TokenStream, Error> {
    dfn_macro(MethodType::OnLowWasmMemory, attr, item)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_are_rust_syntax_and_contradictions_fail() {
        let item = quote!(
            fn endpoint(value: u64) -> u64 {
                value
            }
        );
        assert!(ic_update(quote!(guard = crate::guard), item.clone()).is_ok());
        assert!(
            ic_update(quote!(guard = "crate::guard"), item.clone())
                .unwrap_err()
                .to_string()
                .contains("without quotes")
        );
        assert!(ic_update(quote!(composite = true), item.clone()).is_err());
        assert!(
            ic_update(
                quote!(manual_reply = true, encode_with = crate::encode),
                item
            )
            .is_err()
        );
    }
    #[test]
    fn tuple_and_scalar_replies_use_declared_wire_type() {
        let scalar = ic_query(
            quote!(),
            quote!(
                fn f() -> u64 {
                    7
                }
            ),
        )
        .unwrap()
        .to_string();
        let singleton = ic_query(
            quote!(),
            quote!(
                fn f() -> (u64,) {
                    (7,)
                }
            ),
        )
        .unwrap()
        .to_string();
        let pair = ic_query(
            quote!(),
            quote!(
                fn f() -> (u64, bool) {
                    (7, true)
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(scalar.contains("reply_with_limits (result"));
        assert!(singleton.contains("reply_with_limits (result"));
        assert!(pair.contains("reply_with_limits (result"));
    }
    #[test]
    fn conditions_cover_the_export_and_native_descriptor() {
        let out = ic_query(
            quote!(),
            quote!(
                #[cfg(feature = "enabled")]
                fn f() -> u64 {
                    7
                }
            ),
        )
        .unwrap()
        .to_string();
        assert_eq!(out.matches("cfg (feature = \"enabled\")").count(), 3);
        assert!(out.contains("inventory :: submit"));
    }
    #[test]
    fn raw_endpoints_have_no_wire_descriptor_and_require_owned_bytes() {
        let item = quote!(
            fn wire(bytes: Vec<u8>) -> Vec<u8> {
                bytes
            }
        );
        let expanded = ic_update(quote!(raw, max_arg_bytes = crate::MAX), item.clone())
            .unwrap()
            .to_string();
        assert!(expanded.contains("argument_bytes_with_limit"));
        assert!(expanded.contains("cdk-rsx:raw-methods"));
        assert!(!expanded.contains("inventory"));
        assert!(!expanded.contains("encode_reply"));
        assert!(!expanded.contains(":: argument ()"));
        assert!(ic_query(quote!(raw, max_arg_bytes = 128), item).is_ok());
        for item in [
            quote!(
                fn bad() -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn bad(v: Vec<u8>) -> bool {
                    true
                }
            ),
            quote!(
                fn bad(v: &[u8]) -> Vec<u8> {
                    vec![]
                }
            ),
        ] {
            assert!(ic_update(quote!(raw, max_arg_bytes = 128), item).is_err());
        }
        assert!(
            ic_update(
                quote!(raw),
                quote!(
                    fn bad(v: Vec<u8>) -> Vec<u8> {
                        v
                    }
                )
            )
            .is_err()
        );
        assert!(
            ic_update(
                quote!(max_arg_bytes = 128),
                quote!(
                    fn bad() {}
                )
            )
            .is_err()
        );
    }
}
