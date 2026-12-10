//! Generate borrowed service composition, with no additional runtime layer.
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Fields, Ident, ItemStruct, Meta, Path, Token, Type,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

#[derive(Default)]
struct Options {
    memory: Option<Path>,
    actor: Option<Ident>,
    view: Option<Ident>,
    binding: Option<Path>,
    error: Option<Type>,
}
impl Parse for Options {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut options = Self::default();
        while !input.is_empty() {
            let name: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            match name.to_string().as_str() {
                "memory" if options.memory.is_none() => options.memory = Some(input.parse()?),
                "actor" if options.actor.is_none() => options.actor = Some(input.parse()?),
                "view" if options.view.is_none() => options.view = Some(input.parse()?),
                "binding" if options.binding.is_none() => options.binding = Some(input.parse()?),
                "error" if options.error.is_none() => options.error = Some(input.parse()?),
                _ => {
                    return Err(syn::Error::new(
                        name.span(),
                        "unknown or duplicate service option",
                    ));
                }
            }
            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }
        if options.memory.is_some() && options.actor.is_some() {
            return Err(input.error("a service cannot own both module memory and an actor"));
        }
        if options.binding.is_some() && options.memory.is_none() {
            return Err(input.error("binding requires memory"));
        }
        if options.error.is_some() && options.actor.is_none() {
            return Err(input.error("error requires actor"));
        }
        Ok(options)
    }
}

fn contains_cfg(meta: &Meta) -> syn::Result<bool> {
    if meta.path().is_ident("cfg") {
        return Ok(true);
    }
    if meta.path().is_ident("cfg_attr") {
        let args = meta
            .require_list()?
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)?;
        // The first argument is the predicate, not an emitted attribute.
        for attr in args.iter().skip(1) {
            if contains_cfg(attr)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let options: Options = syn::parse2(attr)?;
    let mut item: ItemStruct = syn::parse2(item)?;
    if !item.generics.params.is_empty() || item.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &item.generics,
            "service declarations must be concrete types",
        ));
    }
    let mut fields = match &mut item.fields {
        Fields::Named(fields) => fields.named.iter().cloned().collect::<Vec<_>>(),
        Fields::Unit => Vec::new(),
        Fields::Unnamed(_) => {
            return Err(syn::Error::new_spanned(
                &item,
                "service fields must be named",
            ));
        }
    };
    let mut dependencies = Vec::new();
    let mut field_cfgs = Vec::with_capacity(fields.len());
    for field in &mut fields {
        for attr in &field.attrs {
            if attr.path().is_ident("cfg_attr") && contains_cfg(&attr.meta)? {
                let message = if options.actor.as_ref() == field.ident.as_ref() {
                    "the actor field cannot be conditionally compiled with #[cfg_attr(..., cfg(...))]"
                } else {
                    "use #[cfg(...)] directly on service fields instead of #[cfg_attr(..., cfg(...))]"
                };
                return Err(syn::Error::new_spanned(attr, message));
            }
        }
        let projected = field
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("service"));
        field.attrs.retain(|attr| !attr.path().is_ident("service"));
        let cfgs = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("cfg"))
            .cloned()
            .collect::<Vec<_>>();
        if projected {
            dependencies.push((field.ident.clone().unwrap(), field.ty.clone(), cfgs.clone()));
        }
        field_cfgs.push(cfgs);
    }
    if let Some(actor) = &options.actor {
        let Some(actor_index) = fields
            .iter()
            .position(|field| field.ident.as_ref() == Some(actor))
        else {
            return Err(syn::Error::new_spanned(
                actor,
                "actor must name an owned field",
            ));
        };
        if !field_cfgs[actor_index].is_empty() {
            return Err(syn::Error::new_spanned(
                actor,
                "the actor field cannot be conditionally compiled with #[cfg]",
            ));
        }
        if dependencies.iter().any(|(name, _, _)| name == actor) {
            return Err(syn::Error::new_spanned(
                actor,
                "the actor field cannot be projected as a service",
            ));
        }
    }
    let name = &item.ident;
    let visibility = &item.vis;
    let view = options
        .view
        .unwrap_or_else(|| format_ident!("{}View", name));
    let binding = options
        .binding
        .unwrap_or_else(|| syn::parse_quote!(::cdk_rsx_store::binding));
    let error = options
        .error
        .unwrap_or_else(|| syn::parse_quote!(::cdk_rsx_store::Error));
    if options.memory.is_some()
        && fields
            .iter()
            .any(|field| field.ident.as_ref().is_some_and(|id| id == "memory"))
    {
        return Err(syn::Error::new_spanned(
            &item,
            "memory is reserved for the generated private binding",
        ));
    }
    let memory_field = options
        .memory
        .as_ref()
        .map(|memory| quote!(memory: #binding::Memory<#memory::Memory>,));
    item.fields = Fields::Named(syn::parse_quote!({ #memory_field #(#fields),* }));
    item.semi_token = None;
    let memory_view = options
        .memory
        .as_ref()
        .map(|memory| quote!(memory: #binding::MemoryView<'a, A, #memory::Memory>,));
    let bind_memory = options
        .memory
        .as_ref()
        .map(|memory| quote!(memory: #binding::Memory::bind(reference, &#memory::KEY),));
    let constructor_params = fields
        .iter()
        .zip(&field_cfgs)
        .map(|(field, cfgs)| {
            let field_name = field.ident.as_ref().unwrap();
            let field_ty = &field.ty;
            quote!(#(#cfgs)* #field_name: #field_ty)
        })
        .collect::<Vec<_>>();
    let constructor_inits = fields
        .iter()
        .zip(&field_cfgs)
        .map(|(field, cfgs)| {
            let field_name = field.ident.as_ref().unwrap();
            quote!(#(#cfgs)* #field_name)
        })
        .collect::<Vec<_>>();
    let constructor = match &options.memory {
        Some(memory) => quote! {
            pub(crate) fn bind(reference: ::cdk_rsx_store::ModuleRef<#memory::Memory>, #(#constructor_params),*) -> Self {
                Self { #bind_memory #(#constructor_inits),* }
            }
        },
        None => {
            quote! { pub(crate) fn new(#(#constructor_params),*) -> Self { Self { #(#constructor_inits),* } } }
        }
    };
    let view_memory = options
        .memory
        .as_ref()
        .map(|_| quote!(memory: self.memory.view(access),));
    let service_field =
        (!fields.is_empty()).then(|| quote!(#[allow(dead_code)] service: &'a #name,));
    let service_value = (!fields.is_empty()).then(|| quote!(service: self,));
    let access_field = options.memory.is_none().then(|| quote!(access: &'a A,));
    let access_value = options.memory.is_none().then(|| quote!(access,));
    let view_access = if options.memory.is_some() {
        quote!(self.memory.access())
    } else {
        quote!(self.access)
    };
    let projections = dependencies.iter().map(|(field, ty, cfgs)| {
        quote! {
            #(#cfgs)*
            #[inline]
            pub fn #field(&self) -> <#ty as ::cdk_rsx_store::binding::Service>::View<'a, A> {
                ::cdk_rsx_store::binding::Service::view(&self.service.#field, #view_access)
            }
        }
    });
    let actor_methods = options.actor.as_ref().map(|actor| quote! {
        pub(crate) fn read<R>(&self, f: impl for<'a, 's> FnOnce(#view<'a, ::cdk_rsx_store::ReadScope<'s>>) -> ::core::result::Result<R, #error>) -> ::core::result::Result<R, #error> {
            self.#actor.read(|access, _| Ok(f(self.view(access)))).map_err(<#error as ::core::convert::From<::cdk_rsx_store::Error>>::from)?
        }
        pub(crate) fn with<R>(&self, f: impl for<'a, 's> FnOnce(#view<'a, ::cdk_rsx_store::Scope<'s>>) -> ::core::result::Result<R, #error>) -> ::core::result::Result<R, #error> {
            self.#actor.with(|access, _| Ok(f(self.view(access)))).map_err(<#error as ::core::convert::From<::cdk_rsx_store::Error>>::from)?
        }
    });
    let root_certificate = options.actor.as_ref().map(|actor| {
        let ty = &fields
            .iter()
            .find(|field| field.ident.as_ref() == Some(actor))
            .unwrap()
            .ty;
        quote! {
            // SAFETY: the associated memory is projected from the same actual
            // Actor field used by the generated read/with methods.
            unsafe impl ::cdk_rsx_store::binding::RootService for #name {
                type Memory = <#ty as ::cdk_rsx_store::binding::ActorMemory>::Memory;
            }
        }
    });
    Ok(quote! {
        #item
        impl #name {
            #constructor
            #[inline]
            pub fn view<'a, A: ::cdk_rsx_store::Access + 'a>(&'a self, access: &'a A) -> #view<'a, A> {
                #view { #view_memory #service_value #access_value }
            }
            #actor_methods
        }
        #visibility struct #view<'a, A: ::cdk_rsx_store::Access + 'a> {
            #memory_view
            #service_field
            #access_field
        }
        impl<'a, A: ::cdk_rsx_store::Access + 'a> #view<'a, A> {
            #[allow(dead_code)]
            #[inline]
            fn access(&self) -> &'a A { #view_access }
            #(#projections)*
        }
        impl ::cdk_rsx_store::binding::Service for #name {
            type View<'a, A: ::cdk_rsx_store::Access + 'a> = #view<'a, A> where Self: 'a;
            #[inline]
            fn view<'a, A: ::cdk_rsx_store::Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> { self.view(access) }
        }
        #root_certificate
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_static_service_contracts_are_rejected() {
        for (options, item) in [
            (
                quote!(memory = Mem, actor = actor),
                quote!(
                    pub struct Bad;
                ),
            ),
            (
                quote!(binding = native),
                quote!(
                    pub struct Bad;
                ),
            ),
            (
                quote!(error = DomainError),
                quote!(
                    pub struct Bad;
                ),
            ),
            (
                quote!(actor = actor),
                quote!(
                    pub struct Bad;
                ),
            ),
            (
                quote!(),
                quote!(
                    pub struct Bad<T> {
                        value: T,
                    }
                ),
            ),
            (
                quote!(),
                quote!(
                    pub struct Bad(u64);
                ),
            ),
            (
                quote!(memory = Mem),
                quote!(
                    pub struct Bad {
                        memory: u64,
                    }
                ),
            ),
            (
                quote!(unexpected = true),
                quote!(
                    pub struct Bad;
                ),
            ),
        ] {
            assert!(expand(options, item).is_err());
        }
    }
    #[test]
    fn generated_projection_has_no_runtime_container_or_rc_clone() {
        let output = expand(
            quote!(actor = actor),
            quote!(
                pub struct App {
                    actor: Actor<Mem>,
                    #[service]
                    scores: Rc<Scores>,
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(output.contains("Service :: view"));
        assert!(!output.contains("clone"));
        assert!(!output.contains("Box"));
        assert!(!output.contains("dyn"));
    }
    #[test]
    fn field_cfg_attributes_propagate_to_constructor_and_projection() {
        let output = expand(
            quote!(memory = Mem),
            quote!(
                pub struct App {
                    #[cfg(feature = "v2")]
                    #[service]
                    #[allow(dead_code)]
                    audit: Rc<Audit>,
                    #[cfg(feature = "metrics")]
                    metrics: u64,
                }
            ),
        )
        .unwrap()
        .to_string();
        // Both `#[cfg]` attributes appear on struct fields, bind params, Self initializers,
        // and the projected `audit` view method; `#[allow(dead_code)]` stays off params/methods.
        assert_eq!(output.matches("# [cfg (feature = \"v2\")]").count(), 4);
        assert_eq!(output.matches("# [cfg (feature = \"metrics\")]").count(), 3);
        assert!(output.contains("# [cfg (feature = \"v2\")] audit : Rc < Audit >"));
        assert!(output.contains("# [cfg (feature = \"v2\")] # [inline] pub fn audit"));
        assert_eq!(
            output
                .matches("# [allow (dead_code)] audit : Rc < Audit >")
                .count(),
            1
        );
        assert!(!output.contains("# [allow (dead_code)] # [inline] pub fn audit"));
    }
    #[test]
    fn cfg_on_actor_field_is_rejected() {
        let error = expand(
            quote!(actor = actor),
            quote!(
                pub struct App {
                    #[cfg(feature = "v2")]
                    actor: Actor<Mem>,
                }
            ),
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("actor field cannot be conditionally compiled")
        );
    }

    #[test]
    fn cfg_attr_cannot_make_service_fields_conditional() {
        for attr in [
            quote!(#[cfg_attr(feature = "v2", cfg(feature = "audit"))]),
            quote!(#[cfg_attr(feature = "v2", allow(dead_code), cfg_attr(feature = "tracing", cfg(feature = "audit")))]),
        ] {
            for projection in [quote!(), quote!(#[service])] {
                let error = expand(
                    quote!(memory = Mem),
                    quote! {
                        pub struct App {
                            #attr
                            #projection
                            audit: Rc<Audit>,
                        }
                    },
                )
                .unwrap_err();
                assert!(error.to_string().contains("use #[cfg(...)] directly"));
            }
            let error = expand(
                quote!(actor = actor),
                quote! {
                    pub struct App {
                        #attr
                        actor: Actor<Mem>,
                    }
                },
            )
            .unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("actor field cannot be conditionally compiled")
            );
        }
    }

    #[test]
    fn cfg_attr_without_cfg_stays_on_the_field() {
        let output = expand(
            quote!(memory = Mem),
            quote! {
                pub struct App {
                    #[cfg_attr(cfg, cfg_attr(feature = "audit", allow(dead_code)))]
                    #[service]
                    audit: Rc<Audit>,
                }
            },
        )
        .unwrap()
        .to_string();
        assert_eq!(output.matches("cfg_attr (cfg ,").count(), 1);
        assert!(output.contains("pub fn audit"));
    }
}
