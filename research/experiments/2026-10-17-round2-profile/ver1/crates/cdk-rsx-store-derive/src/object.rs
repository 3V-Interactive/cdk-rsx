//! Explicit object ABI generation. Native Rust size, alignment and field order
//! are deliberately not inputs to these persistent layouts.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, Type};

pub(crate) fn record(members: &[(u32, &Ident, &Type, String)]) -> TokenStream {
    let tags: Vec<_> = members.iter().map(|m| m.0).collect();
    let names: Vec<_> = members.iter().map(|m| m.1).collect();
    let types: Vec<_> = members.iter().map(|m| m.2).collect();
    let labels: Vec<_> = members.iter().map(|m| &m.3).collect();
    let indices: Vec<_> = (0..members.len()).collect();
    let count = members.len();
    let layout = quote! { ::cdk_rsx_store::codec::object::record_layout([
        #((<#types as ::cdk_rsx_store::Codec>::OBJECT_SIZE, <#types as ::cdk_rsx_store::Codec>::OBJECT_ALIGN)),*
    ]) };
    quote! {
        const OBJECT_SIZE: ::core::option::Option<usize> = #layout.size;
        const OBJECT_PREFIX_SIZE: usize = #layout.prefix;
        const OBJECT_MAX_SIZE: usize = #layout.maximum([#(<#types as ::cdk_rsx_store::Codec>::MAX_SIZE),*]);
        const OBJECT_ALIGN: usize = #layout.align;
        const OBJECT_CONTRACT: ::cdk_rsx_store::codec::ContractId = {
            let layout = #layout;
            let mut hash = ::cdk_rsx_store::codec::object::hash("record", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
                .child(Self::CONTRACT).u64(#count as u64)
                .u64(Self::OBJECT_PREFIX_SIZE as u64).u64(Self::OBJECT_MAX_SIZE as u64);
            #(hash = hash.u64(#tags as u64).bytes(#labels.as_bytes())
                .u64(layout.offsets[#indices] as u64)
                .child(<#types as ::cdk_rsx_store::Codec>::OBJECT_CONTRACT);)*
            hash.finish()
        };
        fn encode_object(&self, out: &mut [u8]) -> ::cdk_rsx_store::Result<()> {
            ::cdk_rsx_store::codec::object::check_size(out, Self::OBJECT_SIZE)?;
            let layout = const { #layout };
            out.fill(0);
            #(
                let offset = layout.offsets[#indices];
                let size = <#types as ::cdk_rsx_store::Codec>::OBJECT_SIZE
                    .ok_or(::cdk_rsx_store::Error::Codec("variable object field"))?;
                <#types as ::cdk_rsx_store::Codec>::encode_object(&self.#names, &mut out[offset..offset + size])?;
            )*
            Ok(())
        }
        fn decode_object(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> {
            let layout = const { #layout };
            if bytes.len() < Self::OBJECT_PREFIX_SIZE || bytes.len() > Self::OBJECT_MAX_SIZE {
                return Err(::cdk_rsx_store::Error::Codec("invalid object record length"));
            }
            let mut cursor = layout.prefix;
            let value = Self { #(#names: {
                let offset = layout.offsets[#indices];
                match <#types as ::cdk_rsx_store::Codec>::OBJECT_SIZE {
                    Some(size) => <#types as ::cdk_rsx_store::Codec>::decode_object(&bytes[offset..offset + size])?,
                    None => ::cdk_rsx_store::codec::object::decode_tail::<#types>(bytes, offset, &mut cursor)?,
                }
            }),* };
            if cursor != bytes.len() {
                return Err(::cdk_rsx_store::Error::Codec("trailing object record bytes"));
            }
            Ok(value)
        }
        fn encode_object_variable(&self, out: &mut ::std::vec::Vec<u8>) -> ::cdk_rsx_store::Result<()> {
            let layout = const { #layout };
            let start = out.len();
            let result = (|| -> ::cdk_rsx_store::Result<()> {
                out.resize(start.checked_add(layout.prefix).ok_or(::cdk_rsx_store::Error::Capacity)?, 0);
                #(
                    let offset = layout.offsets[#indices];
                    match <#types as ::cdk_rsx_store::Codec>::OBJECT_SIZE {
                        Some(size) => <#types as ::cdk_rsx_store::Codec>::encode_object(
                            &self.#names, &mut out[start + offset..start + offset + size])?,
                        None => ::cdk_rsx_store::codec::object::encode_tail(&self.#names, out, start, offset)?,
                    }
                )*
                Ok(())
            })();
            if result.is_err() { out.truncate(start); }
            result
        }
    }
}

pub(crate) fn enumeration(variants: &[(u32, &Ident, Option<&Type>, String)]) -> TokenStream {
    let mut entries = Vec::new();
    let mut contracts = Vec::new();
    let mut encode = Vec::new();
    let mut decode = Vec::new();
    for (ordinal, (tag, name, payload, label)) in variants.iter().enumerate() {
        let ordinal = ordinal as u32;
        contracts.push(
            quote! { hash = hash.u64(#tag as u64).u64(#ordinal as u64).bytes(#label.as_bytes()); },
        );
        if let Some(ty) = payload {
            entries.push(quote! { (<#ty as ::cdk_rsx_store::Codec>::OBJECT_SIZE, <#ty as ::cdk_rsx_store::Codec>::OBJECT_ALIGN) });
            contracts.push(quote! { hash = hash.u64(1).child(<#ty as ::cdk_rsx_store::Codec>::OBJECT_CONTRACT); });
            encode.push(quote! { Self::#name(payload) => {
                out[..4].copy_from_slice(&#ordinal.to_le_bytes());
                let size = <#ty as ::cdk_rsx_store::Codec>::OBJECT_SIZE
                    .ok_or(::cdk_rsx_store::Error::Codec("variable object variant"))?;
                <#ty as ::cdk_rsx_store::Codec>::encode_object(payload, &mut out[offset..offset + size])?;
            } });
            decode.push(quote! { #ordinal => {
                let size = <#ty as ::cdk_rsx_store::Codec>::OBJECT_SIZE
                    .ok_or(::cdk_rsx_store::Error::Codec("variable object variant"))?;
                Ok(Self::#name(<#ty as ::cdk_rsx_store::Codec>::decode_object(&bytes[offset..offset + size])?))
            } });
        } else {
            entries.push(quote! { (Some(0usize), 1usize) });
            contracts.push(quote! { hash = hash.u64(0); });
            encode.push(
                quote! { Self::#name => { out[..4].copy_from_slice(&#ordinal.to_le_bytes()); } },
            );
            decode.push(quote! { #ordinal => Ok(Self::#name) });
        }
    }
    let layout = quote! { ::cdk_rsx_store::codec::object::union_layout([#(#entries),*]) };
    let count = variants.len();
    quote! {
        const OBJECT_SIZE: ::core::option::Option<usize> = #layout.size;
        const OBJECT_ALIGN: usize = #layout.align;
        const OBJECT_CONTRACT: ::cdk_rsx_store::codec::ContractId = {
            let mut hash = ::cdk_rsx_store::codec::object::hash("enum", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
                .child(Self::CONTRACT).u64(#count as u64).u64(#layout.offsets[0] as u64);
            #(#contracts)*
            hash.finish()
        };
        fn encode_object(&self, out: &mut [u8]) -> ::cdk_rsx_store::Result<()> {
            ::cdk_rsx_store::codec::object::check_size(out, Self::OBJECT_SIZE)?;
            let offset = const { #layout.offsets[0] };
            out.fill(0);
            match self { #(#encode),* }
            Ok(())
        }
        fn decode_object(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> {
            ::cdk_rsx_store::codec::object::check_size(bytes, Self::OBJECT_SIZE)?;
            let offset = const { #layout.offsets[0] };
            match <u32 as ::cdk_rsx_store::Codec>::decode(&bytes[..4])? {
                #(#decode),*,
                _ => Err(::cdk_rsx_store::Error::Codec("unknown object enum variant")),
            }
        }
    }
}
