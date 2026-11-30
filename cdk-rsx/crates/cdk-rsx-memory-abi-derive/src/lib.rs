//! A deliberately closed, source-controlled unsigned-byte enum recipe.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Expr, Fields, Lit, ext::IdentExt, parse_macro_input};

/// Lend the recipe bytes of the proc macro selected by Cargo.
#[doc(hidden)]
#[proc_macro]
pub fn __abi_recipe(input: TokenStream) -> TokenStream {
    assert!(input.is_empty(), "ABI recipe takes no arguments");
    let span = proc_macro2::Span::call_site();
    let manifest = syn::LitByteStr::new(include_bytes!("../Cargo.toml"), span);
    let source = syn::LitByteStr::new(include_bytes!("lib.rs"), span);
    quote! {
        [("Cargo.toml", #manifest as &[u8]), ("src/lib.rs", #source as &[u8])]
    }
    .into()
}

#[proc_macro_derive(Tagged)]
pub fn tagged(input: TokenStream) -> TokenStream {
    match derive(parse_macro_input!(input as DeriveInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let mut c = false;
    let mut byte = false;
    for attribute in &input.attrs {
        if attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr") {
            return Err(syn::Error::new_spanned(
                attribute,
                "Tagged declarations cannot select representation with cfg",
            ));
        }
        if attribute.path().is_ident("repr") {
            attribute.parse_nested_meta(|meta| {
                if meta.path.is_ident("C") && !c {
                    c = true;
                    Ok(())
                } else if meta.path.is_ident("u8") && !byte {
                    byte = true;
                    Ok(())
                } else {
                    Err(meta.error("Tagged admits only repr(C, u8) or nullary repr(u8)"))
                }
            })?;
        }
    }
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Tagged requires an enum",
        ));
    };
    if !byte || data.variants.is_empty() || data.variants.len() > 256 {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Tagged requires 1..=256 variants and an explicit u8 representation",
        ));
    }
    let mut names = Vec::new();
    let mut values = Vec::new();
    let mut used = [false; 256];
    for variant in &data.variants {
        for attribute in &variant.attrs {
            if attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr") {
                return Err(syn::Error::new_spanned(
                    attribute,
                    "Tagged cases cannot be conditional",
                ));
            }
        }
        if !c && !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                &variant.fields,
                "Tagged payload enums require repr(C, u8)",
            ));
        }
        let Some((_, Expr::Lit(value))) = &variant.discriminant else {
            return Err(syn::Error::new_spanned(
                &variant.ident,
                "Tagged cases require explicit unsigned-byte integer literals",
            ));
        };
        let Lit::Int(value) = &value.lit else {
            return Err(syn::Error::new_spanned(
                value,
                "Tagged discriminants must be u8 integer literals",
            ));
        };
        if !value.suffix().is_empty() && value.suffix() != "u8" {
            return Err(syn::Error::new_spanned(
                value,
                "Tagged discriminants must be u8 integer literals",
            ));
        }
        let number = value.base10_parse::<u8>()?;
        if used[number as usize] {
            return Err(syn::Error::new_spanned(
                value,
                "duplicate Tagged discriminant",
            ));
        }
        used[number as usize] = true;
        names.push(variant.ident.unraw().to_string());
        values.push(number);
    }
    let name = &input.ident;
    let (implementation, types, predicates) = input.generics.split_for_impl();
    let representation = if c { quote!(CWithU8) } else { quote!(U8) };
    Ok(quote! {
        // SAFETY: the derive admits only the documented fixed tag repr and
        // literal mapping. This method ignores the raw receiver completely.
        unsafe impl #implementation ::cdk_rsx_memory_abi::Tagged for #name #types #predicates {
            fn __cdk_rsx_tag_recipe(self: *const Self) -> ::cdk_rsx_memory_abi::TagRecipe {
                ::cdk_rsx_memory_abi::TagRecipe {
                    representation: ::cdk_rsx_memory_abi::TagRepresentation::#representation,
                    variants: &[#(::cdk_rsx_memory_abi::TagVariant { name: #names, value: #values }),*],
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_only_explicit_supported_tag_carriers() {
        for source in [
            "#[repr(C,u8)] enum E<T> { None=0, Some(T)=1 }",
            "#[repr(u8)] enum E { A=3, B=19 }",
        ] {
            assert!(derive(syn::parse_str(source).unwrap()).is_ok(), "{source}");
        }
        for source in [
            "enum E { A, B }",
            "#[repr(u8)] enum E { A, B=1 }",
            "#[repr(u8)] enum E { A(u64)=0 }",
            "#[repr(C,u16)] enum E { A=0 }",
            "#[repr(u8)] enum E { A=0, B=0 }",
            "#[repr(u8)] enum E { A=256 }",
            "#[repr(u8)] enum E { A=1+1 }",
            "#[repr(u8)] enum E {}",
            "#[repr(u8)] struct E(u8);",
            "#[repr(C,u8)] enum E { #[cfg(any())] A=0 }",
        ] {
            assert!(derive(syn::parse_str(source).unwrap()).is_err(), "{source}");
        }
    }
}
