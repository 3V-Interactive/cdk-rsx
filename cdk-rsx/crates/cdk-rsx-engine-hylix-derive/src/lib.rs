//! Fixed positional codecs, independent of Rust padding and pointer layout.
//! Field order and enum declaration order belong to the owner's versioned schema.
use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::visit::Visit;
use syn::visit_mut::VisitMut;
use syn::{Data, DeriveInput, Fields, GenericParam, Generics, parse_macro_input, parse_quote};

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

#[proc_macro_derive(Codec)]
pub fn codec(input: TokenStream) -> TokenStream {
    expand(parse_macro_input!(input as DeriveInput), false)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Delegates explicit sharing and retirement to fields. This does not add
/// ownership edges during decoding, ordinary Drop, or record writeback.
#[proc_macro_derive(HylixValue)]
pub fn hylix_value(input: TokenStream) -> TokenStream {
    expand(parse_macro_input!(input as DeriveInput), true)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

struct RecordSelf(syn::Path);
impl VisitMut for RecordSelf {
    fn visit_path_mut(&mut self, path: &mut syn::Path) {
        if path.leading_colon.is_none()
            && path
                .segments
                .first()
                .is_some_and(|part| part.ident == "Self")
        {
            let mut replacement = self.0.clone();
            replacement
                .segments
                .extend(path.segments.iter().skip(1).cloned());
            *path = replacement;
        } else {
            syn::visit_mut::visit_path_mut(self, path);
        }
    }
}

struct Recursion<'a> {
    name: &'a syn::Ident,
    found: bool,
}
impl<'ast> Visit<'ast> for Recursion<'_> {
    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        if ty
            .path
            .segments
            .last()
            .is_some_and(|part| part.ident == "Self" || part.ident == *self.name)
        {
            self.found = true;
        } else {
            syn::visit::visit_type_path(self, ty);
        }
    }
}

fn bounds(input: &DeriveInput, ownership: bool) -> syn::Result<Generics> {
    let mut generics = input.generics.clone();
    for parameter in &mut generics.params {
        match parameter {
            GenericParam::Type(parameter) => {
                if ownership {
                    parameter.bounds.push(parse_quote!('static));
                }
            }
            GenericParam::Lifetime(parameter) => {
                return Err(syn::Error::new_spanned(
                    parameter,
                    "Hylix records must own their values; lifetime parameters are unsupported",
                ));
            }
            GenericParam::Const(_) => {}
        }
    }
    // The generated method bodies check every field. Concrete records need
    // no impl predicates, including when a type alias hides a recursive edge.
    if generics.params.is_empty() {
        return Ok(generics);
    }
    // A fixed carrier can encode independently of its parameter: Payload<D>,
    // for example, persists a blob descriptor while D is a transient Wire DTO.
    // Require the actual fields rather than incorrectly requiring D: Codec.
    let fields: Vec<_> = match &input.data {
        Data::Struct(data) => data.fields.iter().collect(),
        Data::Enum(data) => data
            .variants
            .iter()
            .flat_map(|variant| &variant.fields)
            .collect(),
        Data::Union(_) => Vec::new(),
    };
    for field in fields {
        let ty = &field.ty;
        // Requiring Map<K, Self>: HylixValue to select Self's own impl
        // would force the trait solver to prove the same obligation again.
        let mut recursion = Recursion {
            name: &input.ident,
            found: false,
        };
        recursion.visit_type(ty);
        if recursion.found {
            continue;
        }
        generics.make_where_clause().predicates.push(if ownership {
            parse_quote!(#ty: ::cdk_rsx_engine_hylix::HylixValue)
        } else {
            parse_quote!(#ty: ::cdk_rsx_engine_hylix::Codec)
        });
    }
    Ok(generics)
}

fn field_names(fields: &Fields) -> Vec<syn::Ident> {
    fields
        .iter()
        .enumerate()
        .map(|(index, _)| format_ident!("__hylix_{index}"))
        .collect()
}

fn pattern(path: Tokens, fields: &Fields, names: &[syn::Ident]) -> Tokens {
    match fields {
        Fields::Named(fields) => {
            let labels = fields
                .named
                .iter()
                .map(|field| field.ident.as_ref().unwrap());
            quote!(#path { #(#labels: #names),* })
        }
        Fields::Unnamed(_) => quote!(#path ( #(#names),* )),
        Fields::Unit => path,
    }
}

fn size(fields: &Fields) -> Tokens {
    let types = fields.iter().map(|field| &field.ty);
    quote!(0usize #(+ <#types as ::cdk_rsx_engine_hylix::Codec>::SIZE)*)
}

fn encode_fields(fields: &Fields, names: &[syn::Ident]) -> Tokens {
    let types = fields.iter().map(|field| &field.ty);
    quote! {
        #(let __hylix_end = __hylix_at + <#types as ::cdk_rsx_engine_hylix::Codec>::SIZE;
          ::cdk_rsx_engine_hylix::Codec::encode(#names, &mut out[__hylix_at..__hylix_end]);
          __hylix_at = __hylix_end;)*
    }
}

fn decode_fields(fields: &Fields, names: &[syn::Ident]) -> Tokens {
    let types = fields.iter().map(|field| &field.ty);
    quote! {
        #(let __hylix_end = __hylix_at + <#types as ::cdk_rsx_engine_hylix::Codec>::SIZE;
          let #names = <#types as ::cdk_rsx_engine_hylix::Codec>::decode(&bytes[__hylix_at..__hylix_end])?;
          __hylix_at = __hylix_end;)*
    }
}

fn field_projections(input: &DeriveInput, generics: &Generics) -> Tokens {
    let Data::Struct(data) = &input.data else {
        return quote!();
    };
    let Fields::Named(fields) = &data.fields else {
        return quote!();
    };
    let name = &input.ident;
    let visibility = &input.vis;
    let fields_name = format_ident!("{}HylixFields", name);
    let (implementation, types, predicates) = generics.split_for_impl();
    let mut replace_self = RecordSelf(parse_quote!(#name #types));
    let mut fields_generics = generics.clone();
    replace_self.visit_generics_mut(&mut fields_generics);
    let (_, fields_types, fields_predicates) = fields_generics.split_for_impl();
    let labels: Vec<_> = fields
        .named
        .iter()
        .map(|field| field.ident.as_ref().unwrap())
        .collect();
    let visibilities: Vec<_> = fields.named.iter().map(|field| &field.vis).collect();
    let field_types: Vec<_> = fields
        .named
        .iter()
        .map(|field| {
            let mut ty = field.ty.clone();
            replace_self.visit_type_mut(&mut ty);
            ty
        })
        .collect();
    let mut offset = quote!(0usize);
    let mut offsets = Vec::new();
    for ty in &field_types {
        offsets.push(offset.clone());
        offset = quote!(#offset + <#ty as ::cdk_rsx_engine_hylix::Codec>::SIZE);
    }
    // Empty named records still need to use their generic parameters.
    let marker = fields.named.is_empty().then(|| {
        quote! {
            __cdk_rsx_record: ::core::marker::PhantomData<fn() -> #name #fields_types>,
        }
    });
    let marker_value = fields.named.is_empty().then(|| {
        quote! {
            __cdk_rsx_record: ::core::marker::PhantomData,
        }
    });
    quote! {
        /// Typed spans emitted by this record's exact positional Codec derive.
        #visibility struct #fields_name #fields_generics #fields_predicates {
            #(#visibilities #labels: ::cdk_rsx_engine_hylix::Field<#name #fields_types, #field_types>,)*
            #marker
        }
        impl #implementation #name #types #predicates {
            #visibility const FIELDS: #fields_name #types = #fields_name {
                // SAFETY: these offsets use the same declaration order and
                // complete field codecs as this generated encode/decode pair.
                #(#labels: unsafe { ::cdk_rsx_engine_hylix::Field::new(
                    #offsets, ::core::mem::offset_of!(Self, #labels)
                ) },)*
                #marker_value
            };
        }
    }
}

fn ownership_arm(path: Tokens, fields: &Fields, retaining: bool) -> Tokens {
    let names = field_names(fields);
    let pattern = pattern(path, fields, &names);
    let calls = if retaining {
        quote!(#(::cdk_rsx_engine_hylix::HylixValue::retain(#names, storage)?;)*)
    } else {
        quote!(#(::cdk_rsx_engine_hylix::HylixValue::retire(#names, storage)?;)*)
    };
    quote!(#pattern => { #calls Ok(()) })
}

fn expand(input: DeriveInput, ownership: bool) -> syn::Result<Tokens> {
    let declaration = quote!(#input);
    let name = &input.ident;
    let generics = bounds(&input, ownership)?;
    let (implementation, types, predicates) = generics.split_for_impl();
    if let Data::Union(data) = &input.data {
        return Err(syn::Error::new_spanned(
            data.union_token,
            "Hylix records do not admit unions",
        ));
    }
    if ownership {
        let mut retaining = Vec::new();
        let mut retiring = Vec::new();
        match &input.data {
            Data::Struct(data) => {
                retaining.push(ownership_arm(quote!(Self), &data.fields, true));
                retiring.push(ownership_arm(quote!(Self), &data.fields, false));
            }
            Data::Enum(data) => {
                for variant in &data.variants {
                    let variant_name = &variant.ident;
                    retaining.push(ownership_arm(
                        quote!(Self::#variant_name),
                        &variant.fields,
                        true,
                    ));
                    retiring.push(ownership_arm(
                        quote!(Self::#variant_name),
                        &variant.fields,
                        false,
                    ));
                }
            }
            Data::Union(_) => unreachable!(),
        }
        let fieldwise = matches!(&input.data, Data::Struct(_)).then(|| quote! {
            // SAFETY: this same derive delegates exactly once to every field,
            // with no aliasing interpretation or additional owning edges.
            unsafe impl #implementation ::cdk_rsx_engine_hylix::FieldwiseValue for #name #types #predicates {}
        });
        return Ok(quote! {
            // SAFETY: each field supplies the complete explicit stable ownership
            // contract. No hidden ownership is introduced by this derive.
            unsafe impl #implementation ::cdk_rsx_engine_hylix::HylixValue for #name #types #predicates {
                fn retain(&self, storage: &mut dyn ::cdk_rsx_engine_hylix::Storage) -> ::cdk_rsx_engine_hylix::Result<()> {
                    match self { #(#retaining),* }
                }
                fn retire(self, storage: &mut dyn ::cdk_rsx_engine_hylix::Storage) -> ::cdk_rsx_engine_hylix::Result<()> {
                    match self { #(#retiring),* }
                }
            }
            #fieldwise
        });
    }

    let (size, encode, decode) = match &input.data {
        Data::Struct(data) => {
            let fields = &data.fields;
            let names = field_names(fields);
            let pattern = pattern(quote!(Self), fields, &names);
            let encoding = encode_fields(fields, &names);
            let decoding = decode_fields(fields, &names);
            (
                size(fields),
                quote! {
                    let #pattern = self;
                    let mut __hylix_at = 0usize;
                    #encoding
                    let _ = __hylix_at;
                },
                quote! {
                    let mut __hylix_at = 0usize;
                    #decoding
                    let _ = __hylix_at;
                    Ok(#pattern)
                },
            )
        }
        Data::Enum(data) => {
            let mut maximum = quote!(0usize);
            let mut encodings = Vec::new();
            let mut decodings = Vec::new();
            for (index, variant) in data.variants.iter().enumerate() {
                let index = u32::try_from(index).map_err(|_| {
                    syn::Error::new_spanned(&variant.ident, "too many Hylix variants")
                })?;
                let variant_name = &variant.ident;
                let fields = &variant.fields;
                let current = size(fields);
                maximum = quote!({ let previous = #maximum; let current = #current;
                    if previous > current { previous } else { current } });
                let names = field_names(fields);
                let pattern = pattern(quote!(Self::#variant_name), fields, &names);
                let encoding = encode_fields(fields, &names);
                let decoding = decode_fields(fields, &names);
                encodings.push(quote! { #pattern => {
                    out[..4].copy_from_slice(&#index.to_le_bytes());
                    let mut __hylix_at = 4usize;
                    #encoding
                    let _ = __hylix_at;
                }});
                decodings.push(quote! { #index => {
                    let mut __hylix_at = 4usize;
                    #decoding
                    let _ = __hylix_at;
                    Ok(#pattern)
                }});
            }
            (
                quote!(4usize + #maximum),
                quote! {
                    out.fill(0);
                    match self { #(#encodings),* }
                },
                quote! {
                    let __hylix_tag = u32::from_le_bytes(bytes[..4].try_into().unwrap());
                    match __hylix_tag {
                        #(#decodings,)*
                        _ => Err(::cdk_rsx_engine_hylix::Error::Corrupt("Hylix enum tag")),
                    }
                },
            )
        }
        Data::Union(_) => unreachable!(),
    };
    let projections = field_projections(&input, &generics);
    Ok(quote! {
        impl #implementation ::cdk_rsx_engine_hylix::Codec for #name #types #predicates {
            const __CODEC_POLICY: [u8; 32] = ::cdk_rsx_engine_hylix::declaration_policy!(#declaration);
            const SIZE: usize = #size;
            fn encode(&self, out: &mut [u8]) {
                assert_eq!(out.len(), <Self as ::cdk_rsx_engine_hylix::Codec>::SIZE);
                #encode
            }
            fn decode(bytes: &[u8]) -> ::cdk_rsx_engine_hylix::Result<Self> {
                if bytes.len() != <Self as ::cdk_rsx_engine_hylix::Codec>::SIZE {
                    return Err(::cdk_rsx_engine_hylix::Error::Bounds);
                }
                #decode
            }
        }
        #projections
    })
}
