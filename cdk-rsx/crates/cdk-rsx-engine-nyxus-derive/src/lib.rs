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
    cdk_rsx_compat::emit_package_recipe(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
        env!("CARGO_PKG_NAME"),
        include_str!("../Cargo.toml"),
        include_bytes!("lib.rs"),
    )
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
