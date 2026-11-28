//! Lifecycle authoring over the one SDK implementation. Persistent schemas and
//! typed root construction/binding remain in the application memory owner.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Expr, Ident, ItemMod, Path, Token, Type, bracketed,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

struct Options {
    init: Path,
    restore: Path,
    check: Option<Path>,
    shutdown: Option<Path>,
    arguments: Type,
    request_limits: Expr,
    state: Option<Type>,
    transients: Vec<Path>,
    view: Option<Path>,
    error: Type,
    policies: Vec<Expr>,
    previous: Vec<Type>,
}
impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let (mut init, mut restore, mut check, mut shutdown, mut arguments) =
            (None, None, None, None, None);
        let (mut state, mut transients, mut view, mut error) = (None, None, None, None);
        let (mut policies, mut previous, mut request_limits) = (None, None, None);
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match name.to_string().as_str() {
                "init" if init.is_none() => init = Some(input.parse()?),
                "restore" if restore.is_none() => restore = Some(input.parse()?),
                "check" if check.is_none() => check = Some(input.parse()?),
                "shutdown" if shutdown.is_none() => shutdown = Some(input.parse()?),
                "arguments" if arguments.is_none() => arguments = Some(input.parse()?),
                "request_limits" if request_limits.is_none() => {
                    request_limits = Some(input.parse()?)
                }
                "state" if state.is_none() => state = Some(input.parse()?),
                "view" if view.is_none() => view = Some(input.parse()?),
                "error" if error.is_none() => error = Some(input.parse()?),
                "policies" if policies.is_none() => {
                    let content;
                    bracketed!(content in input);
                    policies = Some(
                        Punctuated::<Expr, Token![,]>::parse_terminated(&content)?
                            .into_iter()
                            .collect(),
                    );
                }
                "previous" if previous.is_none() => {
                    let content;
                    bracketed!(content in input);
                    previous = Some(
                        Punctuated::<Type, Token![,]>::parse_terminated(&content)?
                            .into_iter()
                            .collect(),
                    );
                }
                "transients" if transients.is_none() => {
                    let content;
                    bracketed!(content in input);
                    transients = Some(
                        Punctuated::<Path, Token![,]>::parse_terminated(&content)?
                            .into_iter()
                            .collect(),
                    );
                }
                _ => {
                    return Err(syn::Error::new(
                        name.span(),
                        "unknown or duplicate root option",
                    ));
                }
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        let required = |name| syn::Error::new(input.span(), format!("root requires `{name}`"));
        if state.is_none() {
            if check.is_none() {
                return Err(required("check"));
            }
            if shutdown.is_none() {
                return Err(required("shutdown"));
            }
            if transients.is_some() {
                return Err(input.error("transients requires state"));
            }
            if view.is_some() {
                return Err(input.error("view requires state"));
            }
            if error.is_some() {
                return Err(input.error("error requires state"));
            }
            if policies.is_some() || previous.is_some() {
                return Err(input.error("policies and previous require state"));
            }
        }
        let arguments = match arguments {
            Some(arguments) => arguments,
            None if state.is_some() => syn::parse_quote!(()),
            None => return Err(required("arguments")),
        };
        Ok(Self {
            init: init.ok_or_else(|| required("init"))?,
            restore: restore.ok_or_else(|| required("restore"))?,
            check,
            shutdown,
            arguments,
            request_limits: request_limits
                .unwrap_or_else(|| syn::parse_quote!(::cdk_rsx::wire::DEFAULT_LIMITS)),
            state,
            transients: transients.unwrap_or_default(),
            view,
            error: error.unwrap_or_else(|| syn::parse_quote!(::cdk_rsx_store::Error)),
            policies: policies.unwrap_or_default(),
            previous: previous.unwrap_or_default(),
        })
    }
}

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let Options {
        init,
        restore,
        check,
        shutdown,
        arguments,
        request_limits,
        state,
        transients,
        view,
        error,
        policies,
        previous,
    } = syn::parse2(attr)?;
    let declaration: ItemMod = syn::parse2(item)?;
    if !matches!(declaration.vis, syn::Visibility::Public(_)) {
        return Err(syn::Error::new_spanned(
            &declaration,
            "root memory module must be public",
        ));
    }
    if declaration.ident != "memory" {
        return Err(syn::Error::new_spanned(
            &declaration.ident,
            "root must mark `pub mod memory`",
        ));
    }
    let (lifecycle, init, restore, check, shutdown) = if let Some(state) = state {
        let view = match view {
            Some(view) => view,
            None => {
                let Type::Path(path) = &state else {
                    return Err(syn::Error::new_spanned(
                        &state,
                        "state requires a named application type or explicit view",
                    ));
                };
                let mut view = path.path.clone();
                let last = view.segments.last_mut().ok_or_else(|| {
                    syn::Error::new_spanned(&state, "state requires a named application type")
                })?;
                last.ident = quote::format_ident!("{}View", last.ident);
                view
            }
        };
        let custom_check = check.map(|check| quote!(#check()?;));
        let custom_shutdown = shutdown.map(|shutdown| quote!(#shutdown()?;));
        let policy_list = quote!(__CDK_RSX_POLICIES);
        let source_names = (0..previous.len())
            .map(|index| quote::format_ident!("__CDK_RSX_SOURCE_CATALOG_{index}"))
            .collect::<Vec<_>>();
        let source_catalogs = source_names.iter().zip(&previous).map(|(name, memory)| {
            quote! {
                const #name: ::cdk_rsx_store::Catalog = ::cdk_rsx_store::catalog::<#memory>();
            }
        });
        let source_matches = source_names
            .iter()
            .map(|name| quote!(|| saved == #name.digest(#policy_list)));
        let names = (0..transients.len())
            .map(|index| quote::format_ident!("__cdk_rsx_clear_transient_{index}"))
            .collect::<Vec<_>>();
        let inspections = (0..transients.len())
            .map(|index| quote::format_ident!("__cdk_rsx_transient_clear_{index}"))
            .collect::<Vec<_>>();
        let extra_callbacks = transients.iter().zip(&names).zip(&inspections).map(|((root, clear), inspect)| quote! {
            fn #clear() { drop(::cdk_rsx::transient::ReclaimableKey::take(&#root)); }
            fn #inspect() -> bool { ::cdk_rsx::transient::ReclaimableKey::inspect(&#root, |slot| slot.is_none()) }
        });
        let extra_roots = transients.iter().zip(&names).zip(&inspections).map(|((root, clear), inspect)| quote! {
            ::cdk_rsx::transient::TransientRoot { name: stringify!(#root), clear: #clear, is_clear: #inspect },
        });
        let generated = quote! {
            const __CDK_RSX_POLICIES: &[[u8; 32]] = &[
                ::cdk_rsx::transient::__ROOT_POLICY,
                #(#policies),*
            ];
            const __CDK_RSX_TARGET_CATALOG: ::cdk_rsx_store::Catalog = ::cdk_rsx_store::catalog::<<#state as ::cdk_rsx_store::binding::RootService>::Memory>();
            #(#source_catalogs)*
            ::std::thread_local! { static __CDK_RSX_ADMITTED: ::std::cell::Cell<bool> = const { ::std::cell::Cell::new(false) }; }
            fn __cdk_rsx_catalog_digest() -> [u8; 32] { __CDK_RSX_TARGET_CATALOG.digest(#policy_list) }
            fn __cdk_rsx_admit_digest(is_upgrade: i32, saved: [u8; 32]) -> bool {
                let accepted = match is_upgrade {
                    0 => true,
                    1 => saved == __cdk_rsx_catalog_digest() #(#source_matches)*,
                    _ => false,
                };
                __CDK_RSX_ADMITTED.set(accepted);
                accepted
            }
            #[cfg(target_family = "wasm")]
            #[unsafe(export_name = "__cdk_rsx_memory_abi_admit")]
            pub extern "C" fn __cdk_rsx_admit(is_upgrade: i32) -> i32 {
                let saved = if is_upgrade == 1 {
                    // SAFETY: the canonical checked startup calls this only
                    // after admitting the fixed bootstrap, before any pointer.
                    unsafe { ::cdk_rsx_store::__private::read_saved_digest() }
                } else { [0; 32] };
                if !__cdk_rsx_admit_digest(is_upgrade, saved) {
                    ::cdk_rsx::trap("root catalog rejected");
                }
                1
            }
            fn __cdk_rsx_require_admission() {
                assert!(__CDK_RSX_ADMITTED.get(), "root catalog not admitted");
            }
            #[cfg(target_family = "wasm")]
            static APP: ::cdk_rsx::transient::HotRoot<#state> = {
                // SAFETY: this expansion also defines the unique canister init
                // and memory-admission exports. Duplicate generated roots fail
                // the final link. APP is private and fixes one App type for the
                // executable lifetime; registered teardown clears it before KEEP.
                unsafe { ::cdk_rsx::transient::HotRoot::new() }
            };
            #[cfg(not(target_family = "wasm"))]
            ::std::thread_local! { static APP: ::cdk_rsx::transient::Reclaimable<Option<#state>> = const { ::cdk_rsx::transient::Reclaimable::new() }; }
            fn __cdk_rsx_clear_app() { ::cdk_rsx::transient::RootKey::clear(&APP); }
            fn __cdk_rsx_app_clear() -> bool { ::cdk_rsx::transient::RootKey::is_empty(&APP) }
            #(#extra_callbacks)*
            static __CDK_RSX_ROOTS: &[::cdk_rsx::transient::TransientRoot] = &[
                ::cdk_rsx::transient::TransientRoot { name: concat!(module_path!(), "::APP"), clear: __cdk_rsx_clear_app, is_clear: __cdk_rsx_app_clear },
                #(#extra_roots)*
            ];
            fn save(app: #state) {
                ::cdk_rsx::transient::RootKey::install(&APP, app);
            }
            fn __cdk_rsx_publish_root() {
                __cdk_rsx_require_admission();
                assert!(!::cdk_rsx::transient::RootKey::is_empty(&APP), "root callback did not install app");
                #[cfg(target_family = "wasm")]
                // SAFETY: admission preceded the callback; its successful
                // construction/conversion installed the typed target app.
                unsafe { ::cdk_rsx_store::__private::write_saved_digest(__cdk_rsx_catalog_digest()) };
            }
            fn __cdk_rsx_initialize_root(arguments: #arguments) -> ::core::result::Result<(), #error> {
                __cdk_rsx_require_admission();
                #init(arguments)?;
                __cdk_rsx_publish_root();
                Ok(())
            }
            fn __cdk_rsx_restore_root() -> ::core::result::Result<(), #error> {
                __cdk_rsx_require_admission();
                #restore()?;
                __cdk_rsx_publish_root();
                Ok(())
            }
            fn __cdk_rsx_check_root() -> ::core::result::Result<(), #error> {
                ::cdk_rsx_store::assert_quiescent();
                #custom_check
                Ok(())
            }
            fn __cdk_rsx_shutdown_root() -> ::core::result::Result<(), #error> {
                #custom_shutdown
                ::cdk_rsx::transient::run_registered(__CDK_RSX_ROOTS);
                Ok(())
            }
            fn __cdk_rsx_checked<R>(result: ::core::result::Result<R, #error>) -> R {
                result.unwrap_or_else(|error| ::cdk_rsx::trap(format!("root memory: {error:?}")))
            }
            pub(crate) fn read<R>(f: impl for<'a, 's> FnOnce(#view<'a, ::cdk_rsx_store::ReadScope<'s>>) -> ::core::result::Result<R, #error>) -> R {
                __cdk_rsx_checked(::cdk_rsx::transient::RootKey::with(&APP, |app| app.read(f)))
            }
            pub(crate) fn with<R>(f: impl for<'a, 's> FnOnce(#view<'a, ::cdk_rsx_store::Scope<'s>>) -> ::core::result::Result<R, #error>) -> R {
                __cdk_rsx_checked(::cdk_rsx::transient::RootKey::with(&APP, |app| app.with(f)))
            }
        };
        (
            generated,
            quote!(__cdk_rsx_initialize_root),
            quote!(__cdk_rsx_restore_root),
            quote!(__cdk_rsx_check_root),
            quote!(__cdk_rsx_shutdown_root),
        )
    } else {
        (
            quote!(),
            quote!(#init),
            quote!(#restore),
            quote!(#check),
            quote!(#shutdown),
        )
    };
    Ok(quote! {
        #declaration
        #lifecycle
        ::cdk_rsx::static_canister! {
            init = #init,
            restore = #restore,
            check = #check,
            shutdown = #shutdown,
            arguments = #arguments,
            request_limits = #request_limits
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_mode_declares_one_inventory_and_preserves_domain_hooks() {
        let output = expand(
            quote!(
                state = App,
                init = install,
                restore = reopen,
                check = domain_check,
                shutdown = domain_shutdown,
                transients = [CACHE]
            ),
            quote!(
                pub mod memory;
            ),
        )
        .unwrap()
        .to_string();
        assert_eq!(output.matches("run_registered").count(), 1);
        assert!(output.contains("domain_check () ?"));
        assert!(output.contains("domain_shutdown () ?"));
        assert!(output.contains("take (& CACHE)"));
        assert!(output.contains("AppView"));
        assert!(output.contains("transient :: __ROOT_POLICY"));
        assert!(!output.contains("COLLECTIONS_POLICY"));
        assert!(!output.contains("WIRE_POLICY"));
        assert!(output.contains("RootService > :: Memory"));
        assert!(output.contains("HotRoot < App >"));
        assert!(output.contains("RootKey :: install"));
        assert!(output.contains("RootKey :: clear"));
    }

    #[test]
    fn lifecycle_attribute_delegates_to_the_single_hidden_hook_implementation() {
        let expanded = expand(
            quote!(
                init = install,
                restore = reopen,
                check = drained,
                shutdown = clear,
                arguments = (u64,)
            ),
            quote!(
                pub mod memory;
            ),
        )
        .unwrap()
        .to_string();
        assert!(expanded.contains("static_canister"));
        for path in ["install", "reopen", "drained", "clear"] {
            assert!(expanded.contains(path));
        }
        assert!(!expanded.contains("HostedStore"));
        assert!(!expanded.contains("initialize_actor"));
    }

    #[test]
    fn every_lifecycle_stage_is_required_and_unknown_options_are_rejected() {
        for options in [
            quote!(init = a, restore = b, check = c, shutdown = d),
            quote!(init = a, restore = b, check = c, arguments = ()),
            quote!(init = a, restore = b, shutdown = d, arguments = ()),
            quote!(init = a, check = c, shutdown = d, arguments = ()),
            quote!(restore = b, check = c, shutdown = d, arguments = ()),
            quote!(
                init = a,
                restore = b,
                check = c,
                shutdown = d,
                arguments = (),
                bindings = Service
            ),
            quote!(
                init = a,
                init = z,
                restore = b,
                check = c,
                shutdown = d,
                arguments = ()
            ),
        ] {
            assert!(
                expand(
                    options,
                    quote!(
                        pub mod memory;
                    )
                )
                .is_err()
            );
        }
    }

    #[test]
    fn root_marks_the_public_memory_owner() {
        let options = quote!(
            init = a,
            restore = b,
            check = c,
            shutdown = d,
            arguments = ()
        );
        assert!(
            expand(
                options.clone(),
                quote!(
                    mod memory;
                )
            )
            .is_err()
        );
        assert!(
            expand(
                options,
                quote!(
                    pub mod state;
                )
            )
            .is_err()
        );
    }
}
