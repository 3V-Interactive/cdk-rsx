use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields};

pub(crate) fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "MemoryContract requires a concrete memory boundary; put generic Persistent records inside a concrete memory struct",
        ));
    }
    if !matches!(input.data, Data::Struct(_) | Data::Enum(_)) {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "MemoryContract requires a persistent record or enum",
        ));
    }
    let name = &input.ident;
    let view = format_ident!("{}View", name);
    let vis = &input.vis;
    let mut members = Vec::new();
    if let Data::Struct(data) = &input.data {
        if let Fields::Named(fields) = &data.fields {
            for field in &fields.named {
                let ident = field.ident.as_ref().unwrap();
                let (tag, _) = super::label(ident, &field.attrs, "field")?;
                members.push((tag, ident, &field.ty, &field.vis));
            }
        }
    }
    members.sort_by_key(|member| member.0);
    let tags: Vec<_> = members.iter().map(|member| member.0).collect();
    let types: Vec<_> = members.iter().map(|member| member.2).collect();
    let field_count = members.len();
    let mut accessors = Vec::new();
    let mut setters = Vec::new();
    for (index, (_, field, ty, field_vis)) in members.iter().enumerate() {
        let setter = format_ident!("set_{}", field.to_string().trim_start_matches("r#"));
        if members.iter().any(|member| member.1 == &setter) {
            return Err(syn::Error::new_spanned(
                field,
                format!(
                    "generated memory setter `{setter}` collides with another field; rename one field"
                ),
            ));
        }
        let offset = quote! { const {
            ::cdk_rsx_store::codec::object::record_layout([
                #((<#types as ::cdk_rsx_store::Codec>::OBJECT_SIZE, <#types as ::cdk_rsx_store::Codec>::OBJECT_ALIGN)),*
            ]).field_offset(#index)
        } };
        accessors.push(quote! {
            /// Read just this field, preserving the owning memory's capability.
            #field_vis fn #field(&self) -> ::cdk_rsx_store::Result<
                <#ty as ::cdk_rsx_store::binding::MemoryField>::Projection<A>
            > {
                self.__rsx_memory.project_layout(#index, #offset, |bytes| {
                    let () = <#name as ::cdk_rsx_store::Codec>::VALIDATE;
                    if bytes.len() > <#name as ::cdk_rsx_store::Codec>::MAX_SIZE {
                        return Err(::cdk_rsx_store::Error::Codec("record exceeds declared maximum size"));
                    }
                    let fields = ::cdk_rsx_store::codec::decode_fields(bytes,
                        <#name as ::cdk_rsx_store::Codec>::SCHEMA,
                        [#(#tags),*], [#(<#types as ::cdk_rsx_store::Codec>::MAX_SIZE),*])?;
                    <#ty as ::cdk_rsx_store::Codec>::decode(fields[#index])
                })
            }
        });
        setters.push(quote! {
            /// Replace this field without decoding unrelated fixed-layout fields.
            #field_vis fn #setter(&self, value: #ty) -> ::cdk_rsx_store::Result<()> {
                self.__rsx_memory.replace_field(#offset, value, |record, value| {
                    record.#field = value;
                })
            }
        });
    }
    Ok(quote! {
        impl ::cdk_rsx_store::MemoryContract for #name {
            const VERSION: u32 =
                ::cdk_rsx_store::codec::memory_version_from_module_path(module_path!());
            const FIELD_COUNT: usize = #field_count;
        }
        const _: () = {
            let _ = <#name as ::cdk_rsx_store::MemoryContract>::VERSION;
            let _: ::cdk_rsx_store::codec::ContractId =
                <#name as ::cdk_rsx_store::Codec>::OBJECT_CONTRACT;
            ::cdk_rsx_store::codec::validate_codec::<#name>();
        };
        /// Execution-scoped typed projections of this exact memory contract.
        #vis struct #view<'a, A: ::cdk_rsx_store::binding::Access> {
            __rsx_memory: ::cdk_rsx_store::binding::Bound<'a, #name, A>,
        }
        impl<A: ::cdk_rsx_store::binding::Access> Copy for #view<'_, A> {}
        impl<A: ::cdk_rsx_store::binding::Access> Clone for #view<'_, A> {
            fn clone(&self) -> Self { *self }
        }
        impl<'a, A: ::cdk_rsx_store::binding::Access> #view<'a, A> {
            #[doc(hidden)]
            #vis fn __from_bound(memory: ::cdk_rsx_store::binding::Bound<'a, #name, A>) -> Self {
                Self { __rsx_memory: memory }
            }
            #(#accessors)*
        }
        impl<A: ::cdk_rsx_store::binding::MutAccess> #view<'_, A> {
            #(#setters)*
        }
        impl<'a, A: ::cdk_rsx_store::binding::Access> ::core::ops::Deref for #view<'a, A> {
            type Target = ::cdk_rsx_store::binding::Bound<'a, #name, A>;
            fn deref(&self) -> &Self::Target { &self.__rsx_memory }
        }
    })
}
