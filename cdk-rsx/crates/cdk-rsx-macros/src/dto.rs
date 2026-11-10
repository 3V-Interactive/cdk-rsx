//! Ordinary Wire declarations with the existing Serde and metadata derives.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Meta, Token, parse_quote, punctuated::Punctuated};

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(syn::Error::new_spanned(attr, "dto takes no options"));
    }
    let mut item: DeriveInput = syn::parse2(item)?;
    if matches!(item.data, Data::Union(_)) {
        return Err(syn::Error::new_spanned(
            item.ident,
            "dto requires a struct or enum",
        ));
    }
    let mut serde_crate = false;
    for attr in &item.attrs {
        if attr.path().is_ident("serde") {
            let options = attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
            serde_crate |= options.iter().any(|option| option.path().is_ident("crate"));
        }
    }
    item.attrs.insert(
        0,
        parse_quote!(#[derive(
            ::cdk_rsx::serde::Serialize,
            ::cdk_rsx::serde::Deserialize,
            ::cdk_rsx::WireType
        )]),
    );
    if !serde_crate {
        item.attrs
            .push(parse_quote!(#[serde(crate = "cdk_rsx::serde")]));
    }
    Ok(quote!(#item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_dto_declarations_are_rejected() {
        assert!(
            expand(
                quote!(bytes),
                quote!(
                    struct Request;
                )
            )
            .is_err()
        );
        assert!(
            expand(
                quote!(),
                quote!(
                    fn request() {}
                )
            )
            .is_err()
        );
        assert!(expand(quote!(), quote!(union Request { n: u64 })).is_err());
    }
}
