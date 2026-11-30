//! Owner-private version declarations and their compiled catalog certificates.
use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Expr, Fields, GenericParam, ItemStruct, LitStr, Path, Type, parse_macro_input, parse_quote,
    spanned::Spanned,
};

/// Package-owned source inputs for the Store kernel contract.
#[doc(hidden)]
#[proc_macro]
pub fn __package_policy(input: TokenStream) -> TokenStream {
    let _ = parse_macro_input!(input as syn::parse::Nothing);
    cdk_rsx_compat::emit_package_recipe(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        env!("CARGO_PKG_NAME"),
        include_str!("../Cargo.toml"),
        include_bytes!("lib.rs"),
    )
}

/// Declare one frozen module version. Data defaults to Data, Children to ().
/// Identity defaults to the module path plus marker name; source is the
/// declaration's source file. Generic markers require explicit semantic inputs.
#[proc_macro_attribute]
pub fn memory(attributes: TokenStream, input: TokenStream) -> TokenStream {
    expand(attributes.into(), parse_macro_input!(input as ItemStruct))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(
    attributes: proc_macro2::TokenStream,
    input: ItemStruct,
) -> syn::Result<proc_macro2::TokenStream> {
    let mut owner: Option<Path> = None;
    let mut data: Type = parse_quote!(Data);
    let mut children: Type = parse_quote!(());
    let mut source: Option<LitStr> = None;
    let mut contract: Option<Expr> = None;
    let mut sources = Vec::<Expr>::new();
    let mut dependencies = Vec::<Expr>::new();
    let mut hylix = false;
    let mut key: Option<syn::Ident> = None;
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("owner") {
            owner = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("data") {
            data = meta.value()?.parse()?;
        } else if meta.path.is_ident("children") {
            children = meta.value()?.parse()?;
        } else if meta.path.is_ident("source") {
            source = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("contract") {
            contract = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("hylix") {
            hylix = true;
        } else if meta.path.is_ident("key") {
            key = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("sources") {
            let values: syn::ExprArray = meta.value()?.parse()?;
            sources = values.elems.into_iter().collect();
        } else if meta.path.is_ident("dependencies") {
            let values: syn::ExprArray = meta.value()?.parse()?;
            dependencies = values.elems.into_iter().collect();
        } else {
            return Err(meta.error(
                "expected owner, data, children, hylix, key, source, sources, contract or dependencies",
            ));
        }
        Ok(())
    });
    syn::parse::Parser::parse2(parser, attributes)?;
    if !matches!(input.fields, Fields::Unit) {
        return Err(syn::Error::new(
            input.span(),
            "memory expects a unit marker; persisted fields belong to Data",
        ));
    }
    for parameter in &input.generics.params {
        if let GenericParam::Lifetime(parameter) = parameter {
            return Err(syn::Error::new(
                parameter.span(),
                "memory markers are static; use owned type/const parameters rather than lifetimes",
            ));
        }
    }
    let generic = !input.generics.params.is_empty();
    if generic && key.as_ref().is_some_and(|key| key != "associated") {
        return Err(syn::Error::new(
            key.as_ref().unwrap().span(),
            "generic memory uses an owner-private associated KEY; named module keys require a concrete marker",
        ));
    }
    if generic && dependencies.is_empty() {
        return Err(syn::Error::new(
            input.ident.span(),
            "generic memory requires explicit semantic dependencies = [..]; qualify saved type/const interpretation without relying on type names",
        ));
    }
    let owner = owner.ok_or_else(|| {
        syn::Error::new(
            input.ident.span(),
            "memory requires owner = crate::owner to keep KEY private",
        )
    })?;
    let source = match source {
        Some(source) => source,
        None => {
            let path = input.ident.span().unwrap().local_file().ok_or_else(|| {
                syn::Error::new(
                    input.ident.span(),
                    "source file unavailable; specify source = \"vN.rs\"",
                )
            })?;
            let filename = path.file_name().ok_or_else(|| {
                syn::Error::new(
                    input.ident.span(),
                    "source filename unavailable; specify source explicitly",
                )
            })?;
            LitStr::new(&filename.to_string_lossy(), input.ident.span())
        }
    };
    let name = &input.ident;
    let identity = contract
        .map(|v| quote!(#v))
        .unwrap_or_else(|| quote!(concat!(module_path!(), "::", stringify!(#name))));
    let visibility = &input.vis;
    let attributes = &input.attrs;
    let generics = &input.generics;
    let (implementation, arguments, predicates) = generics.split_for_impl();
    let parameters = generics
        .type_params()
        .map(|parameter| &parameter.ident)
        .collect::<Vec<_>>();
    let witness = quote!((#(::core::marker::PhantomData<#parameters>,)*));
    let associated_key = generic || key.as_ref().is_some_and(|key| key == "associated");
    let private_key = if associated_key {
        quote!(pub(in #owner) const KEY: ::cdk_rsx_store::MemoryKey<Self> = unsafe { ::cdk_rsx_store::MemoryKey::new() };)
    } else {
        quote!()
    };
    let module_key = if associated_key {
        quote!()
    } else {
        let key = key.unwrap_or_else(|| format_ident!("KEY"));
        quote!(pub(in #owner) const #key: ::cdk_rsx_store::MemoryKey<#name> = unsafe { ::cdk_rsx_store::MemoryKey::new() };)
    };
    let cache = format_ident!("__CDK_RSX_PHYSICAL_{}", name);
    let native = if hylix {
        quote!(::cdk_rsx_store::hylix::Record<#data>)
    } else {
        quote!(#data)
    };
    let hylix_impl = if hylix {
        quote! {
            unsafe impl #implementation ::cdk_rsx_store::hylix::ModuleMemory for #name #arguments #predicates { type HylixData = #data; }
        }
    } else {
        quote!()
    };
    let hylix_policy = if hylix {
        quote!(::cdk_rsx_store::__private::HYLIX_POLICY,)
    } else {
        quote!()
    };
    let hylix_size = if hylix {
        quote!(Some(<#data as ::cdk_rsx_store::__private::Codec>::SIZE as u64))
    } else {
        quote!(None)
    };
    let cache_declaration = if generic {
        quote!()
    } else {
        quote! {
            ::std::thread_local! {
                #[allow(non_upper_case_globals)]
                static #cache: ::std::cell::Cell<Option<[u8; 32]>> = const { ::std::cell::Cell::new(None) };
            }
        }
    };
    let physical_digest = if generic {
        quote!(Self::__CDK_RSX_ABI.digest())
    } else {
        quote! {
            #cache.with(|cache| match cache.get() {
                Some(digest) => digest,
                None => { let digest = Self::__CDK_RSX_ABI.digest(); cache.set(Some(digest)); digest }
            })
        }
    };
    Ok(quote! {
        #(#attributes)*
        #visibility struct #name #generics (::cdk_rsx_store::__private::Declaration<#native, #children, #witness>) #predicates;
        impl #implementation #name #arguments #predicates {
            #private_key
            const __CDK_RSX_ABI: ::cdk_rsx_store::__private::Physical =
                ::cdk_rsx_store::__private::physical::<::cdk_rsx_store::PhysicalModule<Self>>();
        }
        #cache_declaration
        // SAFETY: the actual Data/Children bounds and full cell certificate are
        // checked by the compiler; KEY is visible only within the owner.
        unsafe impl #implementation ::cdk_rsx_store::ModuleMemory for #name #arguments #predicates {
            type Data = #native;
            type Children = #children;
            const CONTRACT: [u8; 32] = ::cdk_rsx_store::__private::semantic_contract(
                #identity, &[include_str!(#source), #(#sources),*], &[#hylix_policy #(#dependencies),*]
            );
            fn physical_contract() -> [u8; 32] {
                #physical_digest
            }
        }
        #hylix_impl
        // SAFETY: the marker's sole field is the generated declaration witness;
        // these metadata methods never read a marker or retained pointer.
        unsafe impl #implementation ::cdk_rsx_store::__private::CatalogSpec for #name #arguments #predicates {
            const PHYSICAL: &'static ::cdk_rsx_store::__private::Physical = &Self::__CDK_RSX_ABI;
            const SEMANTIC: [u8; 32] = <Self as ::cdk_rsx_store::ModuleMemory>::CONTRACT;
            const HYLIX_SIZE: Option<u64> = #hylix_size;
        }
        #module_key
    })
}
