use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields};

pub fn expand(input: DeriveInput) -> syn::Result<TokenStream> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "Bindings describes a concrete startup object; put access generics on its generated View methods",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input,
            "Bindings requires a struct",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input,
            "Bindings requires named fields",
        ));
    };
    let name = &input.ident;
    let view = format_ident!("{}View", name);
    let vis = &input.vis;
    let mut accessors = Vec::new();
    let mut memory_fields = Vec::new();
    let mut memory_initializers = Vec::new();
    let mut constructor_args = Vec::new();
    let mut constructor_fields = Vec::new();
    for field in &fields.named {
        let field_name = field.ident.as_ref().unwrap();
        let ty = &field.ty;
        let fv = &field.vis;
        let mut value = false;
        for attr in &field.attrs {
            if attr.path().is_ident("binding") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("value") && !value {
                        value = true;
                        Ok(())
                    } else {
                        Err(meta.error("expected #[binding(value)]; declare service memory as Memory<Mem::State>"))
                    }
                })?;
            }
        }
        if let Some((state, handle)) = memory_types(ty)? {
            let mut state_view = state.clone();
            let last = state_view.segments.last_mut().unwrap();
            last.ident = format_ident!("{}View", last.ident);
            if value {
                return Err(syn::Error::new_spanned(
                    field,
                    "Memory fields provide scoped access and cannot use #[binding(value)]",
                ));
            }
            if !matches!(fv, syn::Visibility::Inherited) {
                return Err(syn::Error::new_spanned(
                    fv,
                    "a memory binding must be private; expose service methods instead",
                ));
            }
            if !memory_fields.is_empty() {
                return Err(syn::Error::new_spanned(
                    field,
                    "a service has one memory binding; inject other services as dependencies",
                ));
            }
            constructor_args.push(quote! { #field_name: #handle });
            constructor_fields.push(quote! {
                #field_name: ::cdk_rsx_store::binding::Memory::<#state>::from_module(#field_name.inner)
            });
            // Expanded inside the owning module: the opaque handle never gains
            // a public Binding implementation or a public raw-memory accessor.
            memory_fields.push(quote! { #field_name: #state_view<'a, A> });
            memory_initializers.push(quote! {
                #field_name: #state_view::__from_bound(::cdk_rsx_store::binding::Binding::view(&self.#field_name, access))
            });
            continue;
        }
        constructor_args.push(quote! { #field_name: #ty });
        constructor_fields.push(quote! { #field_name });
        accessors.push(if value {
            quote! { #fv fn #field_name(&self) -> &'a #ty { &self.__rsx_bindings.#field_name } }
        } else {
            quote! { #fv fn #field_name(&self) -> <#ty as ::cdk_rsx_store::binding::Binding>::View<'a, A> {
                ::cdk_rsx_store::binding::Binding::view(&self.__rsx_bindings.#field_name, self.__rsx_access)
            } }
        });
    }
    let constructor = (!memory_fields.is_empty()).then(|| {
        quote! {
            impl #name {
                /// Bind opaque memory and dependencies without accessing storage.
                #vis fn bind(#(#constructor_args),*) -> Self {
                    Self { #(#constructor_fields),* }
                }
            }
        }
    });
    Ok(quote! {
        #constructor
        #vis struct #view<'a, A: ::cdk_rsx_store::binding::Access> {
            __rsx_bindings: &'a #name,
            __rsx_access: A,
            #(#memory_fields,)*
        }
        impl<A: ::cdk_rsx_store::binding::Access> Copy for #view<'_, A> {}
        impl<A: ::cdk_rsx_store::binding::Access> Clone for #view<'_, A> { fn clone(&self) -> Self { *self } }
        impl ::cdk_rsx_store::binding::Binding for #name {
            type View<'a, A: ::cdk_rsx_store::binding::Access> = #view<'a, A> where Self: 'a;
            fn view<A: ::cdk_rsx_store::binding::Access>(&self, access: A) -> Self::View<'_, A> {
                #view { __rsx_bindings: self, __rsx_access: access, #(#memory_initializers,)* }
            }
        }
        impl<'a, A: ::cdk_rsx_store::binding::Access> #view<'a, A> { #(#accessors)* }
    })
}

/// Follow the memory-folder convention at expansion time. A concrete handle
/// path keeps private state types out of the public constructor's signature.
fn memory_types(ty: &syn::Type) -> syn::Result<Option<(syn::Path, syn::Path)>> {
    let syn::Type::Path(outer) = ty else {
        return Ok(None);
    };
    let Some(last) = outer.path.segments.last() else {
        return Ok(None);
    };
    if last.ident != "Memory" {
        return Ok(None);
    }
    let invalid = || {
        syn::Error::new_spanned(
            ty,
            "service memory must be Memory<Mem::State>, with a concrete state path and companion Mem::MemoryHandle",
        )
    };
    if outer.qself.is_some() {
        return Err(invalid());
    }
    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return Err(invalid());
    };
    if args.args.len() != 1 {
        return Err(invalid());
    }
    let Some(syn::GenericArgument::Type(syn::Type::Path(state))) = args.args.first() else {
        return Err(invalid());
    };
    if state.qself.is_some()
        || state.path.segments.len() < 2
        || state
            .path
            .segments
            .iter()
            .any(|segment| !matches!(segment.arguments, syn::PathArguments::None))
    {
        return Err(invalid());
    }
    let mut handle = state.path.clone();
    handle.segments.last_mut().ok_or_else(invalid)?.ident = format_ident!("MemoryHandle");
    Ok(Some((state.path.clone(), handle)))
}

pub fn transparent(input: &DeriveInput) -> syn::Result<TokenStream> {
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "transparent Persistent requires one named field",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            input,
            "transparent Persistent requires one named field",
        ));
    };
    if fields.named.len() != 1 {
        return Err(syn::Error::new_spanned(
            input,
            "transparent Persistent requires exactly one field",
        ));
    }
    let field = &fields.named[0];
    if let Some(attr) = field.attrs.iter().find(|a| a.path().is_ident("persistent")) {
        return Err(syn::Error::new_spanned(
            attr,
            "transparent fields cannot have persistent attributes",
        ));
    }
    let member = field.ident.as_ref().unwrap();
    let ty = &field.ty;
    let name = &input.ident;
    let mut generics = input.generics.clone();
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(#ty: ::cdk_rsx_store::Codec));
    let (ig, tg, wc) = generics.split_for_impl();
    let eager = input
        .generics
        .params
        .is_empty()
        .then(|| quote! { const _: () = <#name as ::cdk_rsx_store::Codec>::VALIDATE; });
    Ok(quote! {
        #eager
        impl #ig ::cdk_rsx_store::Codec for #name #tg #wc {
            const CONTRACT: ::cdk_rsx_store::codec::ContractId = <#ty as ::cdk_rsx_store::Codec>::CONTRACT;
            const SCHEMA: u64 = <#ty as ::cdk_rsx_store::Codec>::SCHEMA;
            const MAX_SIZE: usize = <#ty as ::cdk_rsx_store::Codec>::MAX_SIZE;
            const FIXED_SIZE: ::core::option::Option<usize> = <#ty as ::cdk_rsx_store::Codec>::FIXED_SIZE;
            const OBJECT_SIZE: ::core::option::Option<usize> = <#ty as ::cdk_rsx_store::Codec>::OBJECT_SIZE;
            const OBJECT_PREFIX_SIZE: usize = <#ty as ::cdk_rsx_store::Codec>::OBJECT_PREFIX_SIZE;
            const OBJECT_MAX_SIZE: usize = <#ty as ::cdk_rsx_store::Codec>::OBJECT_MAX_SIZE;
            const OBJECT_ALIGN: usize = <#ty as ::cdk_rsx_store::Codec>::OBJECT_ALIGN;
            const OBJECT_CONTRACT: ::cdk_rsx_store::codec::ContractId = <#ty as ::cdk_rsx_store::Codec>::OBJECT_CONTRACT;
            const REFERENCE_DEPTH: ::core::option::Option<u32> = <#ty as ::cdk_rsx_store::Codec>::REFERENCE_DEPTH;
            const VALIDATE: () = ::cdk_rsx_store::codec::validate_codec::<#ty>();
            fn encode(&self, out: &mut ::std::vec::Vec<u8>) -> ::cdk_rsx_store::Result<()> { <#ty as ::cdk_rsx_store::Codec>::encode(&self.#member, out) }
            fn decode(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> { Ok(Self { #member: <#ty as ::cdk_rsx_store::Codec>::decode(bytes)? }) }
            fn encode_fixed(&self, out: &mut [u8]) -> ::cdk_rsx_store::Result<()> { <#ty as ::cdk_rsx_store::Codec>::encode_fixed(&self.#member, out) }
            fn encode_object(&self, out: &mut [u8]) -> ::cdk_rsx_store::Result<()> { <#ty as ::cdk_rsx_store::Codec>::encode_object(&self.#member, out) }
            fn encode_object_variable(&self, out: &mut ::std::vec::Vec<u8>) -> ::cdk_rsx_store::Result<()> { <#ty as ::cdk_rsx_store::Codec>::encode_object_variable(&self.#member, out) }
            fn decode_object(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> { Ok(Self { #member: <#ty as ::cdk_rsx_store::Codec>::decode_object(bytes)? }) }
            fn visit_references(&self, visitor: &mut dyn FnMut(::cdk_rsx_store::ResourceId)) { <#ty as ::cdk_rsx_store::Codec>::visit_references(&self.#member, visitor) }
        }
        impl #ig ::cdk_rsx_store::binding::MemoryField for #name #tg #wc {
            type Projection<A: ::cdk_rsx_store::binding::Access> = Self;
            fn into_projection<A: ::cdk_rsx_store::binding::Access>(self, _: A) -> Self { self }
        }
    })
}
