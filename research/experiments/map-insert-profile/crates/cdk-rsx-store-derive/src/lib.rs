//! Derive a name-identified storage contract, never a native Rust layout.
use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input, parse_quote};

mod bindings;
mod memory_contract;
mod object;
mod upgrade_plan;

/// Generate borrowed, capability-typed views of a startup service object.
///
/// A private `memory: Memory<Mem::State>` field selects the typed service wrapper
/// from `cdk_rsx_store::binding`. Its generated constructor accepts the companion
/// `Mem::MemoryHandle`, unwrapping `inner` inside the owner module. The view lends
/// a private generated `Mem::StateView<A>` field with typed field projections;
/// other dependencies get borrowed getters.
/// Write the wrapper as `Memory<...>` or its qualified path, and qualify the
/// concrete state through its memory module. The derive does not resolve aliases
/// of the wrapper. Without a Memory field, constructors remain application-owned.
#[proc_macro_derive(Bindings, attributes(binding))]
pub fn bindings(input: TokenStream) -> TokenStream {
    match bindings::expand(parse_macro_input!(input as DeriveInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Declare a concrete module memory boundary, inferring its revision from `vN`.
///
/// Use alongside `Persistent` on the complete memory record in `memory/vN.rs`.
/// This implements `MemoryContract` and eagerly validates its revision, recursive
/// contract and codec bounds at build time. Ordinary nested value records need
/// only `Persistent`; this derive does not allocate or register an instance.
#[proc_macro_derive(MemoryContract)]
pub fn memory_contract(input: TokenStream) -> TokenStream {
    match memory_contract::expand(parse_macro_input!(input as DeriveInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Construct a typed upgrade plan with a SHA-256 identity computed at build time.
///
/// ```ignore
/// cdk_rsx_store::upgrade_plan!(
///     v1::Memory => Memory,
///     upgrade,
///     sources = ["src/root/memory/v1.rs", "src/root/memory/v2.rs"],
///     revision = "optional explicit behavior/configuration revision",
/// )
/// ```
///
/// The nonempty manifest lists files relative to the invoking crate's
/// `CARGO_MANIFEST_DIR`. File order is significant; file paths are not hashed.
/// The normalized token spellings of the selected source type, target type and
/// converter expression are also hashed, so selecting another entrypoint changes
/// the identity even when both converters appear in the same listed source file.
/// Duplicate files (including path aliases) are rejected. Compiler dependencies
/// track the files, while only the resulting 32-byte identity enters the plan.
///
/// List every frozen source contract and helper that determines conversion
/// behavior. This macro does not discover transitive dependencies or capture
/// build configuration, and token spellings do not resolve aliases or imports.
/// Include relevant configuration/lock files or change
/// `revision` when such inputs affect the plan. Source and target schema checks
/// remain the upgrade engine's responsibility. A source edit, including a
/// comment edit, produces a different plan; an in-progress upgrade must retain
/// its original conversion implementation and identity.
#[proc_macro]
pub fn upgrade_plan(input: TokenStream) -> TokenStream {
    let manifest = parse_macro_input!(input as upgrade_plan::Input);
    match upgrade_plan::expand(manifest) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// The frozen field/variant ID algorithm. Hash only during macro expansion.
/// Multiplication is modulo 2^32; no ID, including zero, is reserved.
fn label_id(label: &str) -> u32 {
    label.as_bytes().iter().fold(0u32, |hash, byte| {
        hash.wrapping_mul(223).wrapping_add(*byte as u32)
    })
}

fn label(
    ident: &syn::Ident,
    attributes: &[syn::Attribute],
    kind: &str,
) -> syn::Result<(u32, String)> {
    if let Some(attribute) = attributes
        .iter()
        .find(|attr| attr.path().is_ident("persistent"))
    {
        return Err(syn::Error::new_spanned(
            attribute,
            format!("persistent {kind} IDs are generated from names; remove #[persistent(...)]"),
        ));
    }
    let spelling = ident.to_string();
    let name = spelling.strip_prefix("r#").unwrap_or(&spelling).to_owned();
    Ok((label_id(&name), name))
}

fn collision(kind: &str, id: u32, first: &syn::Ident, second: &syn::Ident) -> syn::Error {
    let mut error = syn::Error::new_spanned(
        second,
        format!(
            "persistent {kind} ID collision: `{first}` and `{second}` both hash to {id}; rename one {kind}"
        ),
    );
    error.combine(syn::Error::new_spanned(
        first,
        "first colliding declaration",
    ));
    error
}

#[proc_macro_derive(Persistent, attributes(persistent))]
pub fn persistent(input: TokenStream) -> TokenStream {
    match expand(parse_macro_input!(input as DeriveInput)) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let attributes: Vec<_> = input
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("persistent"))
        .collect();
    if attributes.len() > 1 {
        return Err(syn::Error::new_spanned(
            attributes[1],
            "duplicate persistent container attribute",
        ));
    }
    if let Some(attribute) = attributes.first() {
        if attribute
            .parse_args::<syn::Ident>()
            .is_ok_and(|ident| ident == "transparent")
        {
            return bindings::transparent(&input);
        }
        return Err(syn::Error::new_spanned(
            attribute,
            "Persistent records use structural schemas; remove #[persistent(...)]; derive MemoryContract on the module memory boundary",
        ));
    }
    if let Data::Enum(data) = &input.data {
        return expand_enum(&input, data);
    }
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(syn::Error::new_spanned(
                    &input.ident,
                    "Persistent requires a named-field struct",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new_spanned(
                &input.ident,
                "Persistent currently supports named-field structs",
            ));
        }
    };
    let mut members = Vec::new();
    for field in fields {
        let ident = field.ident.as_ref().unwrap();
        let (tag, label) = label(ident, &field.attrs, "field")?;
        members.push((tag, ident, &field.ty, label));
    }
    members.sort_by_key(|member| member.0);
    for pair in members.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(collision("field", pair[0].0, pair[0].1, pair[1].1));
        }
    }
    let mut generics = input.generics.clone();
    for (_, _, ty, _) in &members {
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty: ::cdk_rsx_store::Codec));
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let name = &input.ident;
    let count = members.len();
    let eager_validation = if input.generics.params.is_empty() {
        quote! { const _: () = <#name as ::cdk_rsx_store::Codec>::VALIDATE; }
    } else {
        quote! {}
    };
    let tags: Vec<_> = members.iter().map(|member| member.0).collect();
    let names: Vec<_> = members.iter().map(|member| member.1).collect();
    let types: Vec<_> = members.iter().map(|member| member.2).collect();
    let labels: Vec<_> = members.iter().map(|member| &member.3).collect();
    let indices: Vec<_> = (0..count).map(syn::Index::from).collect();
    let object = object::record(&members);
    Ok(quote! {
        #eager_validation
        impl #impl_generics ::cdk_rsx_store::Codec for #name #type_generics #where_clause {
            #object
            const CONTRACT: ::cdk_rsx_store::codec::ContractId = {
                let mut hash = ::cdk_rsx_store::codec::ContractHash::codec("record", <Self as ::cdk_rsx_store::Codec>::SCHEMA, <Self as ::cdk_rsx_store::Codec>::MAX_SIZE, <Self as ::cdk_rsx_store::Codec>::REFERENCE_DEPTH).u64(#count as u64);
                #(hash = hash.u64(#tags as u64).bytes(#labels.as_bytes()).child(<#types as ::cdk_rsx_store::Codec>::CONTRACT);)*
                hash.finish()
            };
            const SCHEMA: u64 = {
                let mut fingerprint = ::cdk_rsx_store::codec::combine_schema(
                    ::cdk_rsx_store::codec::hash_schema_name("icrustmem.v1.structural-record"),
                    #count as u64,
                );
                #(
                    fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, #tags as u64);
                    fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, ::cdk_rsx_store::codec::hash_schema_name(#labels));
                    fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, <#types as ::cdk_rsx_store::Codec>::SCHEMA);
                )*
                fingerprint
            };
            const MAX_SIZE: usize = 12 #( + 8 + <#types as ::cdk_rsx_store::Codec>::MAX_SIZE )*;
            const REFERENCE_DEPTH: Option<u32> = {
                let mut depth = Some(0);
                #(depth = ::cdk_rsx_store::codec::reference_depth_max(depth, <#types as ::cdk_rsx_store::Codec>::REFERENCE_DEPTH);)*
                depth
            };
            const VALIDATE: () = {
                #(::cdk_rsx_store::codec::validate_codec::<#types>();)*
                ::cdk_rsx_store::codec::validate_codec_bound(<Self as ::cdk_rsx_store::Codec>::MAX_SIZE);
                ::cdk_rsx_store::codec::object::validate::<Self>();
            };
            fn encode(&self, out: &mut ::std::vec::Vec<u8>) -> ::cdk_rsx_store::Result<()> {
                let () = <Self as ::cdk_rsx_store::Codec>::VALIDATE;
                let start = out.len();
                let result = (|| -> ::cdk_rsx_store::Result<()> {
                    out.extend_from_slice(&<Self as ::cdk_rsx_store::Codec>::SCHEMA.to_le_bytes());
                    out.extend_from_slice(&(#count as u32).to_le_bytes());
                    #(::cdk_rsx_store::codec::encode_field(#tags, &self.#names, out)?;)*
                    Ok(())
                })();
                if result.is_err() { out.truncate(start); }
                result
            }
            fn decode(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> {
                let () = <Self as ::cdk_rsx_store::Codec>::VALIDATE;
                if bytes.len() > <Self as ::cdk_rsx_store::Codec>::MAX_SIZE {
                    return Err(::cdk_rsx_store::Error::Codec("record exceeds declared maximum size"));
                }
                let fields = ::cdk_rsx_store::codec::decode_fields(bytes,
                    <Self as ::cdk_rsx_store::Codec>::SCHEMA, [#(#tags),*],
                    [#(<#types as ::cdk_rsx_store::Codec>::MAX_SIZE),*])?;
                Ok(Self { #(#names: <#types as ::cdk_rsx_store::Codec>::decode(fields[#indices])?),* })
            }
            fn visit_references(&self, visitor: &mut dyn FnMut(::cdk_rsx_store::ResourceId)) {
                #(<#types as ::cdk_rsx_store::Codec>::visit_references(&self.#names, visitor);)*
            }
        }
        impl #impl_generics ::cdk_rsx_store::Record for #name #type_generics #where_clause {
            fn schema() -> ::cdk_rsx_store::Schema {
                ::cdk_rsx_store::Schema {
                    fingerprint: <Self as ::cdk_rsx_store::Codec>::SCHEMA,
                    fields: ::std::vec![#(::cdk_rsx_store::codec::FieldSchema {
                        tag: #tags, name: #labels,
                        codec: <#types as ::cdk_rsx_store::Codec>::SCHEMA,
                        max_size: <#types as ::cdk_rsx_store::Codec>::MAX_SIZE,
                    }),*],
                    variants: ::std::vec::Vec::new(),
                }
            }
        }
        impl #impl_generics ::cdk_rsx_store::binding::MemoryField for #name #type_generics #where_clause {
            type Projection<A: ::cdk_rsx_store::binding::Access> = Self;
            fn into_projection<A: ::cdk_rsx_store::binding::Access>(self, _: A) -> Self { self }
        }
    })
}

fn expand_enum(input: &DeriveInput, data: &syn::DataEnum) -> syn::Result<proc_macro2::TokenStream> {
    if data.variants.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "Persistent requires at least one variant",
        ));
    }
    let count = data.variants.len();
    let mut variants = Vec::new();
    for variant in &data.variants {
        let (tag, label) = label(&variant.ident, &variant.attrs, "variant")?;
        if variant.discriminant.is_some() {
            return Err(syn::Error::new_spanned(
                variant,
                "persistent variant IDs come from names; native discriminants are unsupported",
            ));
        }
        let payload = match &variant.fields {
            Fields::Unit => None,
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                let field = fields.unnamed.first().unwrap();
                if field
                    .attrs
                    .iter()
                    .any(|attr| attr.path().is_ident("persistent"))
                {
                    return Err(syn::Error::new_spanned(
                        field,
                        "persistent variant IDs come from names; its payload has a complete codec",
                    ));
                }
                Some(&field.ty)
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    variant,
                    "use a unit variant or one payload with a complete codec; wrap named fields in a Persistent struct",
                ));
            }
        };
        variants.push((tag, &variant.ident, payload, label));
    }
    variants.sort_by_key(|variant| variant.0);
    for pair in variants.windows(2) {
        if pair[0].0 == pair[1].0 {
            return Err(collision("variant", pair[0].0, pair[0].1, pair[1].1));
        }
    }
    let mut generics = input.generics.clone();
    for (_, _, payload, _) in &variants {
        if let Some(ty) = payload {
            generics
                .make_where_clause()
                .predicates
                .push(parse_quote!(#ty: ::cdk_rsx_store::Codec));
        }
    }
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    let name = &input.ident;
    let eager_validation = if input.generics.params.is_empty() {
        quote! { const _: () = <#name as ::cdk_rsx_store::Codec>::VALIDATE; }
    } else {
        quote! {}
    };
    let mut fingerprints = Vec::new();
    let object = object::enumeration(&variants);
    let mut contracts = Vec::new();
    let mut maximums = Vec::new();
    let mut validations = Vec::new();
    let mut depths = Vec::new();
    let mut encoders = Vec::new();
    let mut decoders = Vec::new();
    let mut visitors = Vec::new();
    let mut schemas = Vec::new();
    for (ordinal, (tag, variant, payload, label)) in variants.into_iter().enumerate() {
        // The schema fingerprint gates decoding, so wire discriminants can be
        // dense ordinals while logical IDs remain stable across source reordering.
        let ordinal = u32::try_from(ordinal)
            .map_err(|_| syn::Error::new_spanned(variant, "too many persistent variants"))?;
        fingerprints.push(
            quote! {
                fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, #tag as u64);
                fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, ::cdk_rsx_store::codec::hash_schema_name(#label));
            },
        );
        contracts.push(
            quote! { hash = hash.u64(#tag as u64).u64(#ordinal as u64).bytes(#label.as_bytes()); },
        );
        if let Some(ty) = payload {
            contracts.push(
                quote! { hash = hash.u64(1).child(<#ty as ::cdk_rsx_store::Codec>::CONTRACT); },
            );
            validations.push(quote! { ::cdk_rsx_store::codec::validate_codec::<#ty>(); });
            depths.push(quote! { depth = ::cdk_rsx_store::codec::reference_depth_max(depth, <#ty as ::cdk_rsx_store::Codec>::REFERENCE_DEPTH); });
            fingerprints.push(quote! {
                fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, 1);
                fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, <#ty as ::cdk_rsx_store::Codec>::SCHEMA);
            });
            maximums.push(quote! { if <#ty as ::cdk_rsx_store::Codec>::MAX_SIZE > maximum { maximum = <#ty as ::cdk_rsx_store::Codec>::MAX_SIZE; } });
            encoders.push(quote! { Self::#variant(payload) => {
                out.extend_from_slice(&#ordinal.to_le_bytes());
                ::cdk_rsx_store::codec::encode_sized(payload, out)?;
            } });
            decoders.push(quote! { #ordinal => {
                let payload = ::cdk_rsx_store::codec::take_sized(&mut rest, <#ty as ::cdk_rsx_store::Codec>::MAX_SIZE)?;
                if !rest.is_empty() { return Err(::cdk_rsx_store::Error::Codec("trailing enum bytes")); }
                Ok(Self::#variant(<#ty as ::cdk_rsx_store::Codec>::decode(payload)?))
            } });
            visitors.push(quote! { Self::#variant(payload) => <#ty as ::cdk_rsx_store::Codec>::visit_references(payload, visitor) });
            schemas.push(quote! { ::cdk_rsx_store::codec::VariantSchema {
                tag: #tag, name: #label, codec: Some(<#ty as ::cdk_rsx_store::Codec>::SCHEMA),
                max_size: <#ty as ::cdk_rsx_store::Codec>::MAX_SIZE,
            } });
        } else {
            contracts.push(quote! { hash = hash.u64(0); });
            fingerprints.push(
                quote! { fingerprint = ::cdk_rsx_store::codec::combine_schema(fingerprint, 0); },
            );
            encoders.push(quote! { Self::#variant => {
                out.extend_from_slice(&#ordinal.to_le_bytes());
                out.extend_from_slice(&0u32.to_le_bytes());
            } });
            decoders.push(quote! { #ordinal => {
                ::cdk_rsx_store::codec::take_sized(&mut rest, 0)?;
                if !rest.is_empty() { return Err(::cdk_rsx_store::Error::Codec("trailing enum bytes")); }
                Ok(Self::#variant)
            } });
            visitors.push(quote! { Self::#variant => {} });
            schemas.push(quote! { ::cdk_rsx_store::codec::VariantSchema {
                tag: #tag, name: #label, codec: None, max_size: 0,
            } });
        }
    }
    Ok(quote! {
        #eager_validation
        impl #impl_generics ::cdk_rsx_store::Codec for #name #type_generics #where_clause {
            #object
            const CONTRACT: ::cdk_rsx_store::codec::ContractId = {
                let mut hash = ::cdk_rsx_store::codec::ContractHash::codec("enum", <Self as ::cdk_rsx_store::Codec>::SCHEMA, <Self as ::cdk_rsx_store::Codec>::MAX_SIZE, <Self as ::cdk_rsx_store::Codec>::REFERENCE_DEPTH).u64(#count as u64);
                #(#contracts)*
                hash.finish()
            };
            const SCHEMA: u64 = {
                let mut fingerprint = ::cdk_rsx_store::codec::combine_schema(
                    ::cdk_rsx_store::codec::hash_schema_name("icrustmem.v1.structural-enum"),
                    #count as u64,
                );
                #(#fingerprints)*
                fingerprint
            };
            const MAX_SIZE: usize = { let mut maximum = 0; #(#maximums)* 16 + maximum };
            const REFERENCE_DEPTH: Option<u32> = {
                let mut depth = Some(0);
                #(#depths)*
                depth
            };
            const VALIDATE: () = {
                #(#validations)*
                ::cdk_rsx_store::codec::validate_codec_bound(<Self as ::cdk_rsx_store::Codec>::MAX_SIZE);
                ::cdk_rsx_store::codec::object::validate::<Self>();
            };
            fn encode(&self, out: &mut ::std::vec::Vec<u8>) -> ::cdk_rsx_store::Result<()> {
                let () = <Self as ::cdk_rsx_store::Codec>::VALIDATE;
                let start = out.len();
                let result = (|| -> ::cdk_rsx_store::Result<()> {
                    out.extend_from_slice(&<Self as ::cdk_rsx_store::Codec>::SCHEMA.to_le_bytes());
                    match self { #(#encoders),* }
                    Ok(())
                })();
                if result.is_err() { out.truncate(start); }
                result
            }
            fn decode(bytes: &[u8]) -> ::cdk_rsx_store::Result<Self> {
                let () = <Self as ::cdk_rsx_store::Codec>::VALIDATE;
                if bytes.len() < 16 || bytes.len() > <Self as ::cdk_rsx_store::Codec>::MAX_SIZE {
                    return Err(::cdk_rsx_store::Error::Codec("invalid enum length"));
                }
                if <u64 as ::cdk_rsx_store::Codec>::decode(&bytes[..8])? != <Self as ::cdk_rsx_store::Codec>::SCHEMA {
                    return Err(::cdk_rsx_store::Error::SchemaMismatch);
                }
                let ordinal = <u32 as ::cdk_rsx_store::Codec>::decode(&bytes[8..12])?;
                let mut rest = &bytes[12..];
                match ordinal { #(#decoders),*, _ => Err(::cdk_rsx_store::Error::Codec("unknown enum variant")) }
            }
            fn visit_references(&self, visitor: &mut dyn FnMut(::cdk_rsx_store::ResourceId)) {
                match self { #(#visitors),* }
            }
        }
        impl #impl_generics ::cdk_rsx_store::Record for #name #type_generics #where_clause {
            fn schema() -> ::cdk_rsx_store::Schema {
                ::cdk_rsx_store::Schema {
                    fingerprint: <Self as ::cdk_rsx_store::Codec>::SCHEMA,
                    fields: ::std::vec::Vec::new(),
                    variants: ::std::vec![#(#schemas),*],
                }
            }
        }
        impl #impl_generics ::cdk_rsx_store::binding::MemoryField for #name #type_generics #where_clause {
            type Projection<A: ::cdk_rsx_store::binding::Access> = Self;
            fn into_projection<A: ::cdk_rsx_store::binding::Access>(self, _: A) -> Self { self }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generated(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        expand(syn::parse2(input).unwrap()).unwrap()
    }

    #[test]
    fn frozen_label_hash_fixtures() {
        for (label, expected) in [
            ("", 0),
            ("a", 97),
            ("name", 1_224_700_491),
            ("control", 427_912_029),
            ("description", 1_595_738_364),
            ("type", 1_292_432_058),
            ("Ready", 2_045_251_651),
            ("Waiting", 2_893_615_469),
            ("é", 43_654),
        ] {
            assert_eq!(label_id(label), expected, "{label}");
        }
        assert_ne!(label_id("Ready"), label_id("ready"));
    }

    #[test]
    fn raw_identifiers_use_the_semantic_name() {
        let ident: syn::Ident = syn::parse_str("r#type").unwrap();
        assert_eq!(
            label(&ident, &[], "field").unwrap(),
            (1_292_432_058, "type".into())
        );
        let output = generated(quote! {
            struct A { r#type: u8 }
        })
        .to_string();
        assert!(output.contains("name : \"type\""));
        assert!(!output.contains("\"r#type\""));
        assert!(output.contains("self . r#type"));
    }

    #[test]
    fn declarations_can_be_reordered_without_changing_generated_contract() {
        let forward = generated(quote! {
            struct A { name: u8, control: u32, description: u64 }
        });
        let reordered = generated(quote! {
            struct A { description: u64, name: u8, control: u32 }
        });
        assert_eq!(forward.to_string(), reordered.to_string());

        let forward = generated(quote! {
            enum A { Ready, Waiting(u64), Failed(u32) }
        });
        let reordered = generated(quote! {
            enum A { Failed(u32), Ready, Waiting(u64) }
        });
        assert_eq!(forward.to_string(), reordered.to_string());
    }

    #[test]
    fn collision_diagnostics_identify_both_names_and_id() {
        assert_eq!(label_id("f98yy9go29"), 931_747_235);
        assert_eq!(label_id("f645ptvfom"), 931_747_235);
        for input in [
            quote! {
                    struct A { f98yy9go29: u8, f645ptvfom: u8 }
            },
            quote! {
                    enum A { f98yy9go29, f645ptvfom }
            },
        ] {
            let error = expand(syn::parse2(input).unwrap()).unwrap_err().to_string();
            for expected in ["ID collision", "f98yy9go29", "f645ptvfom", "931747235"] {
                assert!(error.contains(expected), "{error}");
            }
        }
    }

    #[test]
    fn schemas_include_names_not_only_their_narrow_ids() {
        let first = generated(quote! {
            struct A { f98yy9go29: u8 }
        })
        .to_string();
        let second = generated(quote! {
            struct A { f645ptvfom: u8 }
        })
        .to_string();
        assert!(first.contains("hash_schema_name (\"f98yy9go29\")"));
        assert!(second.contains("hash_schema_name (\"f645ptvfom\")"));
        assert_ne!(first, second);
    }

    #[test]
    fn enum_wire_discriminants_are_dense_and_logical_ids_are_named() {
        let output: syn::File = syn::parse2(generated(quote! {
            enum A { Waiting(u64), Ready }
        }))
        .unwrap();
        let mut checked = 0;
        for item in output.items {
            let syn::Item::Impl(implementation) = item else {
                continue;
            };
            for item in implementation.items {
                let syn::ImplItem::Fn(function) = item else {
                    continue;
                };
                let body = function.block;
                let body = quote!(#body).to_string();
                if function.sig.ident == "encode" {
                    for ordinal in ["0u32 . to_le_bytes", "1u32 . to_le_bytes"] {
                        assert!(body.contains(ordinal), "{body}");
                    }
                    assert!(!body.contains("2045251651"), "{body}");
                    assert!(!body.contains("2893615469"), "{body}");
                    checked += 1;
                } else if function.sig.ident == "decode" {
                    for ordinal in ["0u32 =>", "1u32 =>"] {
                        assert!(body.contains(ordinal), "{body}");
                    }
                    checked += 1;
                } else if function.sig.ident == "schema" {
                    for logical_id in ["2045251651u32", "2893615469u32"] {
                        assert!(body.contains(logical_id), "{body}");
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 3);
    }

    #[test]
    fn generated_encoding_and_decoding_do_not_hash_or_sort_names() {
        for input in [
            quote! {
                    struct A { name: u8, control: u32 }
            },
            quote! {
                    enum A { Ready, Waiting(u64) }
            },
        ] {
            let output: syn::File = syn::parse2(generated(input)).unwrap();
            let mut checked = 0;
            for item in output.items {
                let syn::Item::Impl(implementation) = item else {
                    continue;
                };
                for item in implementation.items {
                    let syn::ImplItem::Fn(function) = item else {
                        continue;
                    };
                    if function.sig.ident == "encode" || function.sig.ident == "decode" {
                        let body = function.block;
                        let body = quote!(#body).to_string();
                        assert!(!body.contains("hash"), "{body}");
                        assert!(!body.contains("sort"), "{body}");
                        checked += 1;
                    }
                }
            }
            assert_eq!(checked, 2);
        }
    }

    fn schema_expression(input: proc_macro2::TokenStream) -> String {
        let generated: syn::File = syn::parse2(generated(input)).unwrap();
        for item in generated.items {
            let syn::Item::Impl(implementation) = item else {
                continue;
            };
            for item in implementation.items {
                if let syn::ImplItem::Const(constant) = item
                    && constant.ident == "SCHEMA"
                {
                    let value = constant.expr;
                    return quote!(#value).to_string();
                }
            }
        }
        panic!("derive omitted Codec::SCHEMA");
    }

    #[test]
    fn schemas_are_structural_not_type_named() {
        for (left, right) in [
            (
                quote!(
                    struct Original {
                        name: u64,
                        control: u32,
                    }
                ),
                quote!(
                    struct Renamed {
                        control: u32,
                        name: u64,
                    }
                ),
            ),
            (
                quote!(
                    enum Original {
                        Waiting(u64),
                        Ready,
                    }
                ),
                quote!(
                    enum Renamed {
                        Ready,
                        Waiting(u64),
                    }
                ),
            ),
        ] {
            assert_eq!(schema_expression(left), schema_expression(right));
        }
        let plain = generated(quote!(
            struct Record {
                amount: u64,
            }
        ))
        .to_string();
        for unwanted in [
            "FAMILY",
            "VERSION",
            "MemoryContract",
            "module_path",
            "type_name",
        ] {
            assert!(!plain.contains(unwanted), "{plain}");
        }
    }

    #[test]
    fn schema_domains_counts_and_payload_kinds_are_explicit() {
        let record = schema_expression(quote!(
            struct Record {
                amount: u64,
            }
        ));
        assert!(record.contains("icrustmem.v1.structural-record"));
        assert!(record.contains("1usize as u64"));
        assert!(record.contains("< u64 as :: cdk_rsx_store :: Codec > :: SCHEMA"));
        let unit = schema_expression(quote!(
            enum Choice {
                Item,
            }
        ));
        let payload = schema_expression(quote!(
            enum Choice {
                Item(()),
            }
        ));
        assert!(unit.contains("icrustmem.v1.structural-enum"));
        assert_ne!(unit, payload);
    }

    #[test]
    fn rejects_ambiguous_schema_declarations() {
        for (input, expected) in [
            (
                quote! {
                    struct A { #[persistent(tag = 1)] a: u8 }
                },
                "field IDs are generated from names",
            ),
            (
                quote! {
                    #[persistent(family = "x", version = 1)]
                    struct A {}
                },
                "records use structural schemas",
            ),
            (
                quote! {
                    #[persistent(family = "x", version = 0)]
                    struct A {}
                },
                "records use structural schemas",
            ),
            (
                quote! {
                    enum A { #[persistent(tag = 1)] A }
                },
                "variant IDs are generated from names",
            ),
            (
                quote! {
                    enum A { A(u32, u64) }
                },
                "unit variant or one payload",
            ),
            (
                quote! {
                    enum A { A = 1 }
                },
                "native discriminants are unsupported",
            ),
            (
                quote! {
                    enum A { A(#[persistent(tag = 1)] u8) }
                },
                "its payload has a complete codec",
            ),
        ] {
            let error = expand(syn::parse2(input).unwrap()).unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
        }
    }
}
