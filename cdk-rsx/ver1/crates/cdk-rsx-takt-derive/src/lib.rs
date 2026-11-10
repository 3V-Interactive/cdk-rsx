//! Compile-time payload metadata for version-owned Takt progress enums.
//!
//! The derive reads only the enum supplied by rustc. It emits traits and impls;
//! the enum, its layout, its discriminants and its payload types are unchanged.

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, ext::IdentExt, parse_macro_input};

/// Expose each tuple variant's payload type without repeating it in JSON.
///
/// An enum named `Progress` receives a hidden sibling module named
/// `__takt_Progress`. Each variant names a trait with an associated `Payload`
/// implemented by that enum. Generated workflow code can therefore use
/// `<Progress as memory::v1::__takt_Progress::Request>::Payload` for the
/// `Request` stage. JSON still owns the stage list and graph; generated exhaustive
/// matches check that its stages exactly cover the selected memory enum.
///
/// Each stage must be a tuple variant containing exactly one payload. Ordinary
/// enum generics and where clauses are preserved in the metadata impls. The
/// metadata is generated beside the actual enum, so `Types.Data` must select
/// that enum's defining module rather than a facade that reexports only its name.
#[proc_macro_derive(Progress)]
pub fn progress(input: TokenStream) -> TokenStream {
    expand(parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Takt Progress can only be derived for an enum",
        ));
    };
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Takt Progress needs at least one stage",
        ));
    }

    let mut stages = Vec::with_capacity(data.variants.len());
    let mut errors: Option<syn::Error> = None;
    for variant in &data.variants {
        match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                stages.push((&variant.ident, &fields.unnamed[0].ty));
            }
            _ => {
                let error = syn::Error::new_spanned(
                    variant,
                    "Takt Progress stages must be tuple variants with exactly one payload",
                );
                if let Some(errors) = &mut errors {
                    errors.combine(error);
                } else {
                    errors = Some(error);
                }
            }
        }
    }
    if let Some(errors) = errors {
        return Err(errors);
    }

    let name = &input.ident;
    let module = format_ident!("__takt_{}", name.unraw());
    let visibility = &input.vis;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let traits = stages.iter().map(|(stage, _)| {
        quote! {
            #[allow(non_camel_case_types)]
            pub trait #stage {
                type Payload;
            }
        }
    });
    let implementations = stages.iter().map(|(stage, payload)| {
        quote! {
            #[automatically_derived]
            impl #impl_generics self::#module::#stage for #name #type_generics #where_clause {
                type Payload = #payload;
            }
        }
    });
    Ok(quote! {
        #[doc(hidden)]
        #[allow(non_snake_case)]
        #visibility mod #module {
            #(#traits)*
        }
        #(#implementations)*
    })
}
