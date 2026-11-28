//! A recursive data-only whitelist derive. Physical layout certification is a
//! separate build tool: this macro does not infer ABI stability from field types.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, GenericParam, parse_macro_input, parse_quote};

/// Fingerprint the actual derive package selected by Cargo.
#[doc(hidden)]
#[proc_macro]
pub fn __package_policy(input: TokenStream) -> TokenStream {
    assert!(input.is_empty(), "package policy takes no arguments");
    const MANIFEST: &[u8] = include_bytes!("../Cargo.toml");
    const SOURCE: &[u8] = include_bytes!("lib.rs");
    // Host-only macro recipes are raw. Resolving an alias here would bypass
    // the qualification inventory emitted into the final Wasm target.
    const POLICY: [u8; 32] = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-nyxus-derive-package-v1\0")
        .update(&(MANIFEST.len() as u64).to_le_bytes())
        .update(MANIFEST)
        .update(&(SOURCE.len() as u64).to_le_bytes())
        .update(SOURCE)
        .finalize();
    let bytes = POLICY;
    quote!([#(#bytes),*]).into()
}

#[proc_macro_derive(NyxusData)]
pub fn nyxus_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match derive(input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
fn derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let declaration = quote!(#input);
    let name = input.ident;
    let fields = match input.data {
        Data::Struct(data) => data.fields.into_iter().map(|f| f.ty).collect::<Vec<_>>(),
        Data::Enum(data) => data
            .variants
            .into_iter()
            .flat_map(|v| v.fields)
            .map(|f| f.ty)
            .collect(),
        Data::Union(data) => {
            return Err(syn::Error::new_spanned(
                data.union_token,
                "NyxusData does not admit unions",
            ));
        }
    };
    let mut generics = input.generics;
    for parameter in &mut generics.params {
        match parameter {
            GenericParam::Type(parameter) => parameter
                .bounds
                .push(parse_quote!(::cdk_rsx_engine_nyxus::NyxusData)),
            GenericParam::Lifetime(parameter) => {
                return Err(syn::Error::new_spanned(
                    parameter,
                    "NyxusData requires owned data; lifetime parameters are unsupported",
                ));
            }
            GenericParam::Const(_) => {}
        }
    }
    let (implementation, types, predicates) = generics.split_for_impl();
    // The const body is type-checked even if never evaluated. Keep checks out
    // of impl predicates to support recursive Rc<Self> without cyclic bounds.
    Ok(quote! {
        // SAFETY: every field obligation is checked in the const body. The
        // derive introduces no hidden allocations, aliases or callbacks.
        unsafe impl #implementation ::cdk_rsx_engine_nyxus::NyxusData for #name #types #predicates {
            const __NYXUS_POLICY: [u8; 32] = ::cdk_rsx_engine_nyxus::declaration_policy!(#declaration);
            const __NYXUS_DATA: () = {
                fn admitted<T: ::cdk_rsx_engine_nyxus::NyxusData + ?Sized>() {}
                #(let _ = admitted::<#fields>;)*
            };
        }
    })
}
