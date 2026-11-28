#![doc = include_str!("../README.md")]
#![warn(
    elided_lifetimes_in_paths,
    missing_debug_implementations,
    unsafe_op_in_unsafe_fn,
    clippy::undocumented_unsafe_blocks,
    clippy::missing_safety_doc
)]

use proc_macro::TokenStream;
use syn::Error;

mod dto;
mod export;
mod root;
mod service;
mod service_view;

/// Package-owned root expansion source for the facade lifecycle contract.
#[doc(hidden)]
#[proc_macro]
pub fn __root_policy_source(input: TokenStream) -> TokenStream {
    let _ = syn::parse_macro_input!(input as syn::parse::Nothing);
    let source = include_str!("root.rs");
    quote::quote!(#source).into()
}

/// Make an existing authored view available to generated service composition.
///
/// Mark the inherent impl containing `view`, using
/// `#[service_view(view = EngineView<'a, A, D, E>)]`. Its generics and where
/// clause are reused unchanged. `'a` and `A` name the borrowed frame in the
/// view template and are reserved in the marked impl. Fields, constructors and
/// the inherent view remain authored; the macro emits only the static Service
/// projection implementation. Conditional views gate the marked impl, rather
/// than its view method, so both implementations share that configuration.
#[proc_macro_attribute]
pub fn service_view(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(service_view::expand, "service_view", attr, item)
}

/// Generate a private memory binding and statically scoped service views.
///
/// `memory = memory::current` binds the owner's generated `Memory` and private
/// `KEY`. `#[service]` fields expose borrowed dependency views in the same frame;
/// `Rc` dependencies are borrowed without cloning. `actor = actor` additionally
/// generates `read` and `with` around the existing actor. The view name defaults
/// to the service name followed by `View`; `view = View` overrides it.
/// Actor services can specify `error = DomainError`, which must implement
/// `From<cdk_rsx_store::Error>`, to preserve domain errors in their callbacks.
#[proc_macro_attribute]
pub fn service(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(service::expand, "service", attr, item)
}

/// Mark `pub mod memory` and generate the SDK lifecycle hooks.
///
/// With `state = App`, register the transient app and generate scoped `read` and
/// `with`. `transients = [CACHE]` explicitly registers additional reclaimable
/// roots. Optional `check` and `shutdown` callbacks still perform application
/// drain checks and shutdown; generated registration does not discover roots or
/// prove domain quiescence. Initialization and restoration remain explicit.
/// `error = DomainError` matches an actor service's custom error type.
/// The actual Actor type supplies the complete root catalog automatically,
/// including the built-in collection policy. `policies = [digest, ...]` adds
/// custom interpretation policies, and `previous = [memory::v1::Memory]`
/// explicitly admits a compiled source tree for owner-local conversion.
#[proc_macro_attribute]
pub fn root(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(root::expand, "root", attr, item)
}

fn handle_debug_and_errors<F>(
    cb: F,
    name: &str,
    attr: TokenStream,
    item: TokenStream,
) -> TokenStream
where
    F: FnOnce(
        proc_macro2::TokenStream,
        proc_macro2::TokenStream,
    ) -> Result<proc_macro2::TokenStream, Error>,
{
    if std::env::var_os("CDK_RSX_DEBUG").is_some() {
        eprintln!("--- CDK_RSX_MACROS DEBUG ---");
        eprintln!("{name}\n    attr: {attr}\n    item: {item}");
    }

    let result = cb(attr.into(), item.into());

    if std::env::var_os("CDK_RSX_DEBUG").is_some() {
        eprintln!("--------- RESULT  ---------");
        if let Ok(ref stream) = result {
            eprintln!("{stream}");
        }
        eprintln!("---------------------------");
    }

    result.map_or_else(|e| e.to_compile_error().into(), Into::into)
}

#[proc_macro_attribute]
pub fn query(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(export::ic_query, "ic_query", attr, item)
}

#[proc_macro_attribute]
pub fn update(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(export::ic_update, "ic_update", attr, item)
}

#[proc_macro_attribute]
pub fn heartbeat(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(export::ic_heartbeat, "ic_heartbeat", attr, item)
}

#[proc_macro_attribute]
pub fn inspect_message(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(export::ic_inspect_message, "ic_inspect_message", attr, item)
}

#[proc_macro_attribute]
pub fn on_low_wasm_memory(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(
        export::ic_on_low_wasm_memory,
        "ic_on_low_wasm_memory",
        attr,
        item,
    )
}

mod wire_type;
/// Derive ordinary Wire encoding and native interface metadata together.
///
/// Expands to the existing Serde Serialize/Deserialize and WireType derives.
/// Other derives and Serde/Wire field options remain available. The default
/// Serde crate path is the SDK reexport; an explicit `serde(crate = ...)` wins.
#[proc_macro_attribute]
pub fn dto(attr: TokenStream, item: TokenStream) -> TokenStream {
    handle_debug_and_errors(dto::expand, "dto", attr, item)
}

/// Describe the actual Serde representation in native-only endpoint metadata.
#[proc_macro_derive(WireType, attributes(wire, serde))]
pub fn wire_type(input: TokenStream) -> TokenStream {
    wire_type::expand(input.into(), quote::quote!(::cdk_rsx::wire))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
#[doc(hidden)]
#[proc_macro_derive(WireTypeStandalone, attributes(wire, serde))]
pub fn wire_type_standalone(input: TokenStream) -> TokenStream {
    wire_type::expand(input.into(), quote::quote!(::cdk_rsx_wire))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
