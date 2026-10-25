use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use std::fmt::Formatter;
use syn::spanned::Spanned;
use syn::{Error, FnArg, ItemFn, Pat, PatIdent, PatType, Path, ReturnType, Signature, Type};

#[derive(Default)]
struct ExportAttributes {
    name: Option<String>,
    guard: Vec<Path>,
    decode_with: Option<Path>,
    encode_with: Option<Path>,
    manual_reply: bool,
    composite: bool,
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
                "manual_reply" | "composite" => {
                    let value = if input.peek(syn::Token![=]) {
                        input.parse::<syn::Token![=]>()?;
                        input.parse::<syn::LitBool>()?.value()
                    } else {
                        true
                    };
                    if name == "manual_reply" {
                        out.manual_reply = value;
                    } else {
                        out.composite = value;
                    }
                }
                "name" => {
                    input.parse::<syn::Token![=]>()?;
                    out.name = Some(input.parse::<syn::LitStr>()?.value());
                }
                "guard" | "decode_with" | "encode_with" => {
                    input.parse::<syn::Token![=]>()?;
                    if input.peek(syn::LitStr) {
                        return Err(input.error("expected a Rust path, without quotes"));
                    }
                    let path: Path = input.parse()?;
                    match name.as_str() {
                        "guard" => out.guard.push(path),
                        "decode_with" => out.decode_with = Some(path),
                        _ => out.encode_with = Some(path),
                    }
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
    if attrs.composite && method != MethodType::Query {
        return Err(Error::new(attr_span, "composite is only valid on queries"));
    }
    if attrs.manual_reply && (attrs.encode_with.is_some() || method.is_lifecycle()) {
        return Err(Error::new(
            attr_span,
            "manual_reply cannot be combined with encode_with or lifecycle hooks",
        ));
    }

    let fun: ItemFn = syn::parse2::<syn::ItemFn>(item.clone()).map_err(|e| {
        Error::new(
            item.span(),
            format!("#[{method}] must be above a function. \n{e}"),
        )
    })?;
    let signature = &fun.sig;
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
        if attrs.decode_with.is_some() {
            return Err(Error::new(
                attr_span,
                format!("#[{method}] function cannot have a decode_with attribute."),
            ));
        }
    }
    let arg_decode = if let Some(decode_with) = &attrs.decode_with {
        let decode_with_ident = decode_with;
        if arg_tuple.len() == 1 {
            let arg_one = &arg_tuple[0];
            quote! {
                let arg_bytes = #cratename::bounded_arg_data();
                let #arg_one = #decode_with_ident(arg_bytes);
            }
        } else {
            quote! {
            let arg_bytes = #cratename::bounded_arg_data();
            let ( #( #arg_tuple, )* ) = #decode_with_ident(arg_bytes); }
        }
    } else if method.is_lifecycle() {
        quote! {}
    } else {
        quote! { let ( #( #arg_tuple, )* ) = #cratename::argument(); }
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
        if attrs.encode_with.is_some() {
            return Err(Error::new(
                attr_span,
                format!("#[{method}] function cannot have an encode_with attribute."),
            ));
        }
    }
    let return_encode = if method.is_lifecycle() || attrs.manual_reply {
        quote! {}
    } else {
        let return_bytes = if let Some(encode_with) = &attrs.encode_with {
            let encode_with_ident = encode_with;
            match return_length {
                0 => quote! { #encode_with_ident()},
                _ => quote! { #encode_with_ident(result)},
            }
        } else {
            match &signature.output {
                ReturnType::Default => quote! { #cratename::encode_reply(()).unwrap() },
                ReturnType::Type(_, ty) if matches!(ty.as_ref(), Type::Tuple(_)) => {
                    quote! { #cratename::encode_reply(result).unwrap() }
                }
                _ => quote! { #cratename::encode_reply((result,)).unwrap() },
            }
        };
        quote! {
            let bytes: ::std::vec::Vec<u8> = #return_bytes;
            #cratename::api::msg_reply(bytes);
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
    let descriptor = if method.is_lifecycle() {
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
        let ret_types: Vec<&Type> = match &signature.output {
            ReturnType::Default => vec![],
            ReturnType::Type(_, ty) => match ty.as_ref() {
                Type::Tuple(tuple) => tuple.elems.iter().collect(),
                ty => vec![ty],
            },
        };
        let modes = if method == MethodType::Query {
            if attrs.composite {
                quote!(vec![#cratename::candid::types::FuncMode::CompositeQuery])
            } else {
                quote!(vec![#cratename::candid::types::FuncMode::Query])
            }
        } else {
            quote!(vec![])
        };
        quote! {
            #[cfg(not(target_arch = "wasm64"))]
            #(#cfg_attrs)*
            #cratename::interface::inventory::submit! {
                #cratename::interface::Method {
                    package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
                    name: #function_name,
                    signature: |env| #cratename::candid::types::Function {
                        args: vec![#(env.add::<#arg_types>()),*],
                        rets: vec![#(env.add::<#ret_types>()),*],
                        modes: #modes,
                    },
                }
            }
        }
    };
    Ok(quote! {
        #descriptor
        #[cfg(target_arch = "wasm64")]
        #(#cfg_attrs)*
        #[unsafe(export_name = #export_name)]
        fn #outer_function_ident() {
            #body
        }

        #[cfg(target_arch = "wasm64")]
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
    fn tuple_returns_match_candid_argument_shape() {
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
        assert!(scalar.contains("encode_reply ((result ,))"));
        assert!(singleton.contains("encode_reply (result)"));
        assert!(pair.contains("encode_reply (result)"));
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
}
