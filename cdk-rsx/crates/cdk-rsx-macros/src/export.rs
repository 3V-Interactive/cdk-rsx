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
    tripwire: bool,
    evolution: bool,
    evolve_reply: bool,
    evolution_scratch: Option<syn::Expr>,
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
                "manual_reply" | "composite" | "raw" | "tripwire" | "evolution"
                | "evolve_reply" => {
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
                    } else if name == "tripwire" {
                        out.tripwire = value;
                    } else if name == "evolution" {
                        out.evolution = value;
                    } else if name == "evolve_reply" {
                        out.evolve_reply = value;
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
                "evolution_scratch" => {
                    input.parse::<syn::Token![=]>()?;
                    out.evolution_scratch = Some(input.parse()?);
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
    let raw_protocol = attrs.raw || attrs.tripwire;
    if attrs.raw && attrs.tripwire {
        return Err(Error::new(
            attr_span,
            "raw and tripwire are mutually exclusive",
        ));
    }
    if (raw_protocol || method.is_lifecycle())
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
    if raw_protocol && (method.is_lifecycle() || attrs.manual_reply) {
        return Err(Error::new(
            attr_span,
            "raw and tripwire endpoints cannot use lifecycle, manual_reply or typed codec options",
        ));
    }
    if attrs.evolution && (raw_protocol || method.is_lifecycle() || attrs.manual_reply) {
        return Err(Error::new(
            attr_span,
            "evolution requires an automatically replied typed query/update endpoint",
        ));
    }
    if !attrs.evolution && (attrs.evolve_reply || attrs.evolution_scratch.is_some()) {
        return Err(Error::new(
            attr_span,
            "evolve_reply and evolution_scratch require evolution",
        ));
    }
    if raw_protocol != attrs.max_arg_bytes.is_some() {
        return Err(Error::new(
            attr_span,
            "raw and tripwire endpoints require max_arg_bytes; max_arg_bytes is only valid with raw or tripwire",
        ));
    }

    let mut fun: ItemFn = syn::parse2::<syn::ItemFn>(item.clone()).map_err(|e| {
        Error::new(
            item.span(),
            format!("#[{method}] must be above a function. \n{e}"),
        )
    })?;
    let mut evolving_args = Vec::new();
    for arg in &mut fun.sig.inputs {
        let FnArg::Typed(arg) = arg else { continue };
        let mut markers = arg
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("evolve"));
        let marker = markers.next();
        if let Some(marker) = marker {
            if !attrs.evolution
                || markers.next().is_some()
                || !matches!(marker.meta, syn::Meta::Path(_))
            {
                return Err(Error::new_spanned(
                    marker,
                    "one #[evolve] argument marker is allowed on an evolution endpoint",
                ));
            }
        }
        evolving_args.push(marker.is_some());
        arg.attrs.retain(|attr| !attr.path().is_ident("evolve"));
    }
    let signature = &fun.sig;
    if attrs.tripwire && signature.asyncness.is_some() {
        return Err(Error::new(
            signature.span(),
            "tripwire endpoints must be synchronous; request handles cannot cross await",
        ));
    }
    if raw_protocol {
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
        let output_bytes = matches!(&signature.output, ReturnType::Type(_, ty) if byte_vec(ty));
        if attrs.raw && (args.len() != 1 || !byte_vec(&args[0].1) || !output_bytes) {
            return Err(Error::new(
                signature.span(),
                "raw endpoint signature must be exactly one Vec<u8> argument and a Vec<u8> return",
            ));
        }
        if attrs.tripwire {
            let message = args.first().is_some_and(|(_, ty)| match ty.as_ref() {
                Type::Path(path) if path.qself.is_none() => path.path.segments.last().is_some_and(|segment| {
                    matches!(&segment.arguments, syn::PathArguments::AngleBracketed(arguments)
                        if arguments.args.len() == 1
                        && matches!(arguments.args.first(), Some(syn::GenericArgument::Lifetime(lifetime)) if lifetime.ident == "_"))
                }),
                _ => false,
            });
            if args.len() != 1 || !message || matches!(&signature.output, ReturnType::Default) {
                return Err(Error::new(
                    signature.span(),
                    "tripwire endpoints require one Message<'_> argument and an explicit return type implementing AsRef<[u8]>",
                ));
            }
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
    if raw_protocol && (function_name.contains(['\t', '\n', '\r']) || function_name.is_empty()) {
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
    let (arg_tuple, arg_types): (Vec<Ident>, Vec<Box<Type>>) =
        get_args(method, signature)?.iter().cloned().unzip();
    let ret_type = match &signature.output {
        ReturnType::Default => quote!(()),
        ReturnType::Type(_, ty) => quote!(#ty),
    };
    let evolution_types = attrs.evolution.then(|| {
        let wire_types = arg_types.iter().zip(&evolving_args).map(|(ty, evolving)| {
            if *evolving {
                quote!(#ty)
            } else {
                quote!(#cratename::wire::evolve::Fixed<#ty>)
            }
        });
        let reply_type = if attrs.evolve_reply {
            ret_type.clone()
        } else {
            quote!(#cratename::wire::evolve::Fixed<#ret_type>)
        };
        quote! {
            #[cfg(target_family = "wasm")]
            #[derive(#cratename::wire::upstream::Wire)]
            #[wire(crate = "::cdk_rsx::wire::upstream")]
            struct __CdkRsxEvolvingRequest(#(#wire_types,)*);

            #[cfg(target_family = "wasm")]
            #[derive(#cratename::wire::upstream::Wire)]
            #[wire(crate = "::cdk_rsx::wire::upstream")]
            struct __CdkRsxEvolvingReply(#reply_type);
        }
    });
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
    } else if attrs.tripwire || method.is_lifecycle() {
        quote! {}
    } else if attrs.evolution {
        let bindings = arg_tuple.iter().zip(&evolving_args).map(|(arg, evolving)| {
            if *evolving {
                quote!(#arg)
            } else {
                quote!(#cratename::wire::evolve::Fixed(#arg))
            }
        });
        quote! {
            const __CDK_RSX_REQUEST_LIMITS: #cratename::wire::Limits = #cratename::wire::assert_limits(#request_limits);
            let __CdkRsxEvolvingRequest(#(#bindings,)*) =
                #cratename::__argument_evolving(__CDK_RSX_REQUEST_LIMITS);
        }
    } else {
        quote! {
            const __CDK_RSX_REQUEST_LIMITS: #cratename::wire::Limits = #cratename::wire::assert_limits(#request_limits);
            let ( #( #arg_tuple, )* ) = #cratename::argument_with_limits(__CDK_RSX_REQUEST_LIMITS);
        }
    };

    // 4. function call
    let function_call = if attrs.tripwire {
        let arg = &arg_tuple[0];
        let request = &arg_types[0];
        let max = attrs.max_arg_bytes.as_ref().unwrap();
        quote! {{
            const __CDK_RSX_MAX_ARG_BYTES: usize = {
                let max: usize = #max;
                assert!(max > 0, "Tripwire byte limit must be positive");
                max
            };
            <#request>::with_current(__CDK_RSX_MAX_ARG_BYTES, |#arg| #name(#arg))
                .unwrap_or_else(|error| #cratename::tripwire::__reject_request(error))
        }}
    } else if signature.asyncness.is_some() {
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
    let return_encode = if raw_protocol {
        quote! { #cratename::api::msg_reply(result); }
    } else if method.is_lifecycle() || attrs.manual_reply {
        quote! {}
    } else if attrs.evolution {
        let value = if attrs.evolve_reply {
            quote!(result)
        } else {
            quote!(#cratename::wire::evolve::Fixed(result))
        };
        let scratch = attrs
            .evolution_scratch
            .as_ref()
            .map_or_else(|| quote!(0), |size| quote!(#size));
        quote! {
            const __CDK_RSX_RESPONSE_LIMITS: #cratename::wire::Limits = #cratename::wire::assert_limits(#response_limits);
            #cratename::__reply_evolving(
                __CdkRsxEvolvingReply(#value), __CDK_RSX_RESPONSE_LIMITS, &mut [0; #scratch],
            )
            .unwrap_or_else(|error| #cratename::api::trap(format!("Wire reply rejected: {error}")));
        }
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
    let descriptor = if raw_protocol {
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
        let mode = if method == MethodType::Query {
            if attrs.composite {
                "composite_query"
            } else {
                "query"
            }
        } else {
            "update"
        };
        let evolution = attrs.evolution;
        let signature = if evolution {
            let request = arg_types.iter().zip(&evolving_args).map(|(ty, evolving)| {
                if *evolving {
                    quote!(#cratename::wire::evolve::schema_for::<#ty>(registry))
                } else {
                    quote!(<#ty as #cratename::wire::WireType>::wire_type(registry))
                }
            });
            let reply = if attrs.evolve_reply {
                quote!(#cratename::wire::evolve::schema_for::<#ret_type>(registry))
            } else {
                quote!(<#ret_type as #cratename::wire::WireType>::wire_type(registry))
            };
            quote! {
                (
                    #cratename::interface::evolution_tuple(vec![#(#request,)*]),
                    #cratename::interface::evolution_tuple(vec![#reply]),
                )
            }
        } else {
            quote! {
                (
                    <(#(#arg_types,)*) as #cratename::wire::WireType>::wire_type(registry),
                    <#ret_type as #cratename::wire::WireType>::wire_type(registry),
                )
            }
        };
        let assert_arguments = if evolution {
            let checks = arg_types.iter().zip(&evolving_args).map(|(ty, evolving)| {
                if *evolving {
                    quote!(let _ = #cratename::assert_evolving_argument::<#ty>;)
                } else {
                    quote!(let _ = #cratename::assert_arguments::<#ty>;)
                }
            });
            quote!(#(#checks)*)
        } else {
            quote!(let _ = #cratename::assert_arguments::<(#(#arg_types,)*)>;)
        };
        quote! {
            #[cfg(not(target_family = "wasm"))]
            #(#cfg_attrs)*
            #cratename::interface::inventory::submit! {
                #cratename::interface::Method {
                    package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
                    name: #function_name,
                    mode: #mode,
                    evolution: #evolution,
                    request_limits: #cratename::wire::assert_limits(#request_limits),
                    response_limits: #cratename::wire::assert_limits(#response_limits),
                    signature: |registry| {
                        #assert_arguments
                        #signature
                    },
                }
            }
        }
    };
    let expanded = quote! {
        #descriptor
        #[cfg(target_family = "wasm")]
        #(#cfg_attrs)*
        #[unsafe(export_name = #export_name)]
        fn #outer_function_ident() {
            #body
        }

    };
    let expanded = if let Some(evolution_types) = evolution_types {
        quote! {
            #(#cfg_attrs)*
            const _: () = {
                #evolution_types
                #expanded
            };
        }
    } else {
        expanded
    };
    Ok(quote! {
        #expanded
        #[cfg(target_family = "wasm")]
        #fun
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

    #[test]
    fn tripwire_keeps_executor_guards_and_raw_metadata_without_copying_arguments() {
        let expanded = ic_update(
            quote!(tripwire, max_arg_bytes = crate::MAX, guard = crate::guard),
            quote!(
                fn submit(request: crate::Submit<'_>) -> [u8; 8] {
                    request.reply()
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(expanded.contains("in_executor_context"));
        assert!(expanded.contains(":: guard ()"));
        assert!(expanded.contains(":: with_current (__CDK_RSX_MAX_ARG_BYTES"));
        assert!(expanded.contains("| request | submit (request)"));
        assert!(expanded.contains("msg_reply (result)"));
        assert!(expanded.contains("tripwire :: __reject_request (error)"));
        assert!(!expanded.contains("Tripwire request rejected"));
        assert!(expanded.contains("assert ! (max > 0"));
        assert!(expanded.contains("cdk-rsx:raw-methods"));
        assert!(!expanded.contains("argument_bytes"));
        assert!(!expanded.contains("argument_with_limits"));
        assert!(!expanded.contains("inventory"));
        assert!(!expanded.contains("spawn"));
        assert!(expanded.find(":: guard ()").unwrap() < expanded.find(":: with_current").unwrap());
    }

    #[test]
    fn tripwire_rejects_async_owned_or_unbounded_request_contracts() {
        let valid = quote!(
            fn submit(request: Submit<'_>) -> Vec<u8> {
                vec![]
            }
        );
        for options in [
            quote!(tripwire),
            quote!(tripwire, raw, max_arg_bytes = 128),
            quote!(tripwire, manual_reply, max_arg_bytes = 128),
            quote!(tripwire, request_limits = LIMITS, max_arg_bytes = 128),
            quote!(tripwire, response_limits = LIMITS, max_arg_bytes = 128),
            quote!(tripwire, tripwire, max_arg_bytes = 128),
        ] {
            assert!(ic_update(options, valid.clone()).is_err());
        }
        for item in [
            quote!(
                async fn submit(request: Submit<'_>) -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn submit(request: Submit<'static>) -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn submit(request: Vec<u8>) -> Vec<u8> {
                    request
                }
            ),
            quote!(
                fn submit(request: &Submit<'_>) -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn submit() -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn submit(request: Submit<'_>, other: u8) -> Vec<u8> {
                    vec![]
                }
            ),
            quote!(
                fn submit(request: Submit<'_>) {}
            ),
        ] {
            assert!(ic_update(quote!(tripwire, max_arg_bytes = 128), item).is_err());
        }
        assert!(
            ic_heartbeat(
                quote!(tripwire, max_arg_bytes = 128),
                quote!(
                    fn tick() {}
                )
            )
            .is_err()
        );
    }
}
