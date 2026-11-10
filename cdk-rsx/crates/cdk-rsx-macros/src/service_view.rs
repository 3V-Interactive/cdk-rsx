//! Static projection bridge for a service with an authored view and constructor.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{
    GenericParam, ImplItem, ItemImpl, Token, Type,
    parse::{Parse, ParseStream},
};

struct Options {
    view: Type,
}
impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name: syn::Ident = input.parse()?;
        if name != "view" {
            return Err(syn::Error::new(
                name.span(),
                "service_view requires view = Type<'a, A, ...>",
            ));
        }
        input.parse::<Token![=]>()?;
        let view = input.parse()?;
        if !input.is_empty() {
            input.parse::<Token![,]>()?;
        }
        if !input.is_empty() {
            return Err(input.error("service_view accepts only view"));
        }
        Ok(Self { view })
    }
}
pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let Options { view } = syn::parse2(attr)?;
    let item: ItemImpl = syn::parse2(item)?;
    if item.trait_.is_some() {
        return Err(syn::Error::new_spanned(
            &item,
            "service_view marks an inherent impl containing view",
        ));
    }
    for parameter in &item.generics.params {
        if match parameter {
            GenericParam::Lifetime(lifetime) => lifetime.lifetime.ident == "a",
            GenericParam::Type(ty) => ty.ident == "A",
            _ => false,
        } {
            return Err(syn::Error::new_spanned(
                parameter,
                "service_view reserves 'a and A for the borrowed frame; rename this implementation parameter",
            ));
        }
    }
    let Some(method) = item.items.iter().find_map(|item| match item {
        ImplItem::Fn(method) if method.sig.ident == "view" => Some(method),
        _ => None,
    }) else {
        return Err(syn::Error::new_spanned(
            &item,
            "service_view must mark the inherent impl containing view",
        ));
    };
    if method.sig.asyncness.is_some() || method.sig.unsafety.is_some() {
        return Err(syn::Error::new_spanned(
            &method.sig,
            "service views must be synchronous and safe",
        ));
    }
    if method
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
    {
        return Err(syn::Error::new_spanned(
            method,
            "gate the view's inherent impl, so its Service projection has the same configuration",
        ));
    }
    let self_type = &item.self_ty;
    let (generics, _, constraints) = item.generics.split_for_impl();
    let conditions = item
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"));
    Ok(quote! {
        #item
        #(#conditions)*
        impl #generics ::cdk_rsx_store::binding::Service for #self_type #constraints {
            type View<'a, A: ::cdk_rsx_store::Access + 'a> = #view where Self: 'a;
            #[inline]
            fn view<'a, A: ::cdk_rsx_store::Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> {
                <#self_type>::view(self, access)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsupported_or_ambiguous_service_contracts_are_rejected() {
        for (options, item) in [
            (
                quote!(view = View<'a, A>),
                quote!(impl Other for Service {}),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(impl Service { fn new() {} }),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(
                    impl<A> Service<A> {
                        fn view() {}
                    }
                ),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(
                    impl<'a> Service<'a> {
                        fn view() {}
                    }
                ),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(impl Service { async fn view() {} }),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(impl Service { unsafe fn view() {} }),
            ),
            (
                quote!(view = View<'a, A>),
                quote!(impl Service { #[cfg(feature = "optional")] fn view() {} }),
            ),
            (
                quote!(view = View<'a, A>, other = Value),
                quote!(impl Service { fn view() {} }),
            ),
        ] {
            assert!(expand(options, item).is_err());
        }
    }
}
