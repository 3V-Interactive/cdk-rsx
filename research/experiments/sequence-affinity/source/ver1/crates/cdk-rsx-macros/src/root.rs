use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    Expr, ExprClosure, Ident, ItemMod, Pat, Token, Type,
    parse::{Parse, ParseStream},
};

#[derive(Default)]
struct Options {
    bindings: Option<Type>,
    bind: Option<Expr>,
    init: Option<ExprClosure>,
    runtime: Option<Expr>,
}
impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut out = Self::default();
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match key.to_string().as_str() {
                "bindings" if out.bindings.is_none() => out.bindings = Some(input.parse()?),
                "bind" if out.bind.is_none() => out.bind = Some(input.parse()?),
                "init" if out.init.is_none() => out.init = Some(input.parse()?),
                "runtime" if out.runtime.is_none() => out.runtime = Some(input.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        key.span(),
                        "unknown or duplicate root option",
                    ));
                }
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        Ok(out)
    }
}

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let opts: Options = syn::parse2(attr)?;
    let declaration: ItemMod = syn::parse2(item)?;
    let module = &declaration.ident;
    let initializer = opts
        .init
        .unwrap_or_else(|| syn::parse_quote!(|tx, (): ()| #module::current::new(tx)));
    if initializer.asyncness.is_some()
        || initializer.constness.is_some()
        || initializer.movability.is_some()
        || initializer.capture.is_some()
        || initializer.lifetimes.is_some()
        || !initializer.attrs.is_empty()
        || !matches!(initializer.output, syn::ReturnType::Default)
        || initializer.inputs.len() != 2
    {
        return Err(syn::Error::new_spanned(
            &initializer,
            "root init must be an unmodified synchronous closure with a writer and typed argument tuple",
        ));
    }
    let Pat::Ident(write) = &initializer.inputs[0] else {
        return Err(syn::Error::new_spanned(
            &initializer.inputs[0],
            "expected writer identifier",
        ));
    };
    let Pat::Type(arguments) = &initializer.inputs[1] else {
        return Err(syn::Error::new_spanned(
            &initializer.inputs[1],
            "expected a typed Candid argument tuple",
        ));
    };
    let args_type = &arguments.ty;
    let args = &arguments.pat;
    let init = &initializer.body;
    let access = opts.bindings.map_or_else(
        || quote!(::cdk_rsx::store::module::Module<__rsx_memory::Memory>),
        |ty| quote!(#ty),
    );
    let bind = opts
        .bind
        .unwrap_or_else(|| syn::parse_quote!(|root, _memory| Ok(root)));
    let restore = opts.runtime.map(|f| quote!(let _: () = (#f)();));
    Ok(quote! { #declaration

        #[doc(hidden)]
        use self::#module::current as __rsx_memory;
        #[doc(hidden)]
        type __RsxAccess = #access;
        #[doc(hidden)]
        type __RsxActor = ::cdk_rsx::store::binding::Actor<__rsx_memory::Memory, __RsxAccess>;
        fn __rsx_bind(root: ::cdk_rsx::store::module::Module<__rsx_memory::Memory>, memory: &__rsx_memory::Memory) -> ::cdk_rsx::store::Result<__RsxAccess> { let bind: fn(::cdk_rsx::store::module::Module<__rsx_memory::Memory>, &__rsx_memory::Memory) -> ::cdk_rsx::store::Result<__RsxAccess> = #bind; bind(root, memory) }
        #[cfg(target_arch = "wasm64")]
        ::std::thread_local! {
            static __RSX_ACTOR: ::std::cell::RefCell<Option<__RsxActor>> = const { ::std::cell::RefCell::new(None) };
        }
        /// Native host entry for tests: construct persistent data, then bind services.
        #[cfg(not(target_arch = "wasm64"))]
        pub fn create<M: ::cdk_rsx::store::Memory>(store: &mut ::cdk_rsx::Store<M>, args: __RsxArgs) -> ::cdk_rsx::store::Result<__RsxActor> {
            let root = __rsx_initialize(store, args)?;
            __cdk_rsx_actor::bind(store, root)
        }
        /// Native host restart after reopening memory or completing conversion.
        #[cfg(not(target_arch = "wasm64"))]
        pub fn open<M: ::cdk_rsx::store::Memory>(store: &::cdk_rsx::Store<M>) -> ::cdk_rsx::store::Result<__RsxActor> {
            let root = ::cdk_rsx::store::module::Module::open(store)?;
            __cdk_rsx_actor::bind(store, root)
        }

        #[doc(hidden)]
        type __RsxArgs = #args_type;

        #[doc(hidden)]
        #[cfg_attr(not(target_arch = "wasm64"), allow(dead_code))]
        fn __rsx_initialize<M: ::cdk_rsx::memory_store::Memory>(
            store: &mut ::cdk_rsx::Store<M>,
            arguments: __RsxArgs,
        ) -> ::cdk_rsx::memory_store::Result<::cdk_rsx::memory_store::module::Module<__rsx_memory::Memory>> {
            let _ = ::cdk_rsx::assert_arguments::<__RsxArgs>;
            ::cdk_rsx::memory_store::module::initialize_actor(store, |#write| {
                let #args = arguments;
                #init
            })
        }

        #[doc(hidden)]
        #[cfg(target_arch = "wasm64")]
        fn __rsx_restore_runtime() {
            #restore
        }

        #[doc(hidden)]
        #[cfg_attr(not(target_arch = "wasm64"), allow(dead_code))]
        mod __cdk_rsx_actor {
            use super::__rsx_memory as selected;
            use ::cdk_rsx::memory_store::module::{ActorMemory, Module};
            use ::cdk_rsx::memory_store::{Memory, Result, Store};

            pub(super) fn initialize<M: Memory>(
                store: &mut Store<M>,
                arguments: super::__RsxArgs,
            ) -> Result<Module<selected::Memory>> {
                super::__rsx_initialize(store, arguments)
            }

            pub(super) fn upgrade<M: Memory>(
                store: &mut Store<M>,
            ) -> Result<Module<selected::Memory>> {
                selected::Memory::install(store)
            }

            pub(super) fn bind<M: Memory>(
                store: &Store<M>, root: Module<selected::Memory>,
            ) -> Result<super::__RsxActor> {
                ::cdk_rsx::store::binding::Actor::bind(store, root, super::__rsx_bind)
            }

            #[cfg(target_arch = "wasm64")]
            #[unsafe(export_name = "canister_init")]
            pub extern "C" fn __init() {
                let arguments: super::__RsxArgs = ::cdk_rsx::argument();
                let mut store = ::cdk_rsx::initialize();
                let root = ::cdk_rsx::checked(initialize(&mut *store, arguments));
                let actor = ::cdk_rsx::checked(bind(&*store, root));
                super::__RSX_ACTOR.with_borrow_mut(|slot| *slot = Some(actor));
                drop(store);
                super::__rsx_restore_runtime();
            }

            #[cfg(target_arch = "wasm64")]
            #[unsafe(export_name = "canister_pre_upgrade")]
            pub extern "C" fn __pre_upgrade() {
                ::cdk_rsx::assert_upgrade_ready();
            }

            #[cfg(target_arch = "wasm64")]
            #[unsafe(export_name = "canister_post_upgrade")]
            pub extern "C" fn __upgrade() {
                ::cdk_rsx::argument::<()>();
                let mut store = ::cdk_rsx::reopen();
                let root = ::cdk_rsx::checked(upgrade(&mut *store));
                let actor = ::cdk_rsx::checked(bind(&*store, root));
                super::__RSX_ACTOR.with_borrow_mut(|slot| *slot = Some(actor));
                drop(store);
                super::__rsx_restore_runtime();
            }
        }
        /// One synchronous application execution; finalize attachments before returning.
        #[cfg(target_arch = "wasm64")]
        pub fn with<R>(f: impl for<'b, 'a, 'w, 's> FnOnce(
            <__RsxAccess as ::cdk_rsx::store::binding::Binding>::View<'b,
                ::cdk_rsx::store::binding::Update<'a, 'w, 's, ::cdk_rsx::CanisterMemory>>,
        ) -> ::cdk_rsx::store::Result<R>) -> R {
            ::cdk_rsx::assert_storage_update();
            __RSX_ACTOR.with_borrow(|slot| {
                let actor = slot.as_ref().expect("actor bindings were not initialized");
                ::cdk_rsx::with_store(|store| ::cdk_rsx::checked(actor.update(store, f)))
            })
        }
        /// Read-only views of the already-bound application services.
        #[cfg(target_arch = "wasm64")]
        pub fn read<R>(f: impl for<'b, 'a, 's> FnOnce(
            <__RsxAccess as ::cdk_rsx::store::binding::Binding>::View<'b,
                ::cdk_rsx::store::binding::Query<'a, 's, ::cdk_rsx::CanisterMemory>>,
        ) -> ::cdk_rsx::store::Result<R>) -> R {
            __RSX_ACTOR.with_borrow(|slot| {
                let actor = slot.as_ref().expect("actor bindings were not initialized");
                ::cdk_rsx::read_store(|store| ::cdk_rsx::checked(actor.read(store, f)))
            })
        }
        /// Generate this canister's typed Candid interface on the build host.
        #[cfg(not(target_arch = "wasm64"))]
        pub fn candid() -> ::std::result::Result<::std::string::String, ::std::string::String> {
            ::cdk_rsx::interface::export::<__RsxArgs>(concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")))
        }
        ::cdk_rsx::install_allocator!();
    })
}
