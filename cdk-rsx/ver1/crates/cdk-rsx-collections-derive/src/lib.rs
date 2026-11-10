//! Structural authoring for Collections' scoped Hylix temporary owners.
use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::visit_mut::VisitMut;
use syn::{Data, DeriveInput, Fields, GenericParam, Generics, parse_macro_input, parse_quote};

/// Structural owning-field moves for Collections' scoped temporary owners.
/// The generated carrier view is transient and deliberately has no codec.
/// Requires the FieldwiseValue proof normally emitted by derived HylixValue.
#[proc_macro_derive(OwnedRecord)]
pub fn owned_record(input: TokenStream) -> TokenStream {
    expand_owned_record(parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_owned_record(input: DeriveInput) -> syn::Result<Tokens> {
    let name = &input.ident;
    let visibility = &input.vis;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            name,
            "OwnedRecord requires a named-field struct",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &data.fields,
            "OwnedRecord requires named fields",
        ));
    };
    let fields_name = format_ident!("{}Fields", name);
    let (_, original_types, _) = input.generics.split_for_impl();
    let mut replace_self = RecordSelf(parse_quote!(#name #original_types));
    let mut fields_generics = bounds(input.generics.clone(), &input.data, true)?;
    // In the generated view, Self must still name the original record rather
    // than the view. Preserve owner-written generic and associated-type bounds.
    replace_self.visit_generics_mut(&mut fields_generics);
    fields_generics
        .params
        .insert(0, parse_quote!('__cdk_rsx_owned));
    let (_, fields_types, fields_predicates) = fields_generics.split_for_impl();
    let mut generics = bounds(input.generics.clone(), &input.data, true)?;
    generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#name #original_types: ::cdk_rsx_engine_hylix::FieldwiseValue));
    let (implementation, types, predicates) = generics.split_for_impl();
    let field_names: Vec<_> = fields
        .named
        .iter()
        .map(|field| field.ident.as_ref().unwrap())
        .collect();
    let field_visibilities: Vec<_> = fields.named.iter().map(|field| &field.vis).collect();
    let field_types: Vec<_> = fields
        .named
        .iter()
        .map(|field| {
            let mut ty = field.ty.clone();
            replace_self.visit_type_mut(&mut ty);
            ty
        })
        .collect();
    let locals: Vec<_> = (0..fields.named.len())
        .map(|index| format_ident!("__cdk_rsx_field_{index}"))
        .collect();
    let empty = fields.named.is_empty();
    let brand_field = empty.then(|| quote! {
        __cdk_rsx_brand: ::core::marker::PhantomData<&'__cdk_rsx_owned ::cdk_rsx_collections::hylix::ownership::Owners>,
    });
    let brand_value = empty.then(|| quote! { __cdk_rsx_brand: ::core::marker::PhantomData, });
    let brand_pattern = empty.then(|| quote! { __cdk_rsx_brand: _, });
    let empty_default = empty.then(|| {
        let (fields_implementation, _, _) = fields_generics.split_for_impl();
        quote! {
            impl #fields_implementation ::core::default::Default for #fields_name #fields_types #fields_predicates {
                fn default() -> Self { Self { #brand_value } }
            }
        }
    });
    let mut rebuild = quote! { Self { #(#field_names: #locals),* } };
    for local in locals.iter().rev() {
        rebuild = quote! { #local.__transfer(|#local, _| #rebuild) };
    }
    Ok(quote! {
        /// Nonpersistable owning fields. Unused fields retire on ordinary Drop.
        #visibility struct #fields_name #fields_generics #fields_predicates {
            #(#field_visibilities #field_names: ::cdk_rsx_collections::hylix::ownership::Owned<'__cdk_rsx_owned, #field_types>,)*
            #brand_field
        }
        #empty_default
        impl #implementation #name #types #predicates {
            /// Split an actual temporary owner into its separately owned fields.
            #visibility fn split_owned<'__cdk_rsx_owned>(
                __cdk_rsx_source: ::cdk_rsx_collections::hylix::ownership::Owned<'__cdk_rsx_owned, Self>,
            ) -> #fields_name #fields_types {
                // SAFETY: the source token encloses the complete split. Every
                // field moves exactly once into a newly protected field owner.
                unsafe {
                    __cdk_rsx_source.__transfer(|__cdk_rsx_value, __cdk_rsx_owners| {
                        let Self { #(#field_names: #locals),* } = __cdk_rsx_value;
                        #fields_name {
                            #(#field_names: __cdk_rsx_owners.__produce(|| #locals),)*
                            #brand_value
                        }
                    })
                }
            }
            /// Build an actual temporary owner by moving every field once.
            #visibility fn from_owned_fields<'__cdk_rsx_owned>(
                __cdk_rsx_owners: &'__cdk_rsx_owned ::cdk_rsx_collections::hylix::ownership::Owners,
                __cdk_rsx_fields: #fields_name #fields_types,
            ) -> ::cdk_rsx_collections::hylix::ownership::Owned<'__cdk_rsx_owned, Self> {
                // SAFETY: a pending target exists before any field is consumed.
                // Nested transfers retain all source tokens until the complete
                // raw record has been assembled; no raw field escapes.
                unsafe {
                    __cdk_rsx_owners.__produce(|| {
                        let #fields_name { #(#field_names: #locals,)* #brand_pattern } = __cdk_rsx_fields;
                        #rebuild
                    })
                }
            }
        }
    })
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

fn bounds(mut generics: Generics, data: &Data, ownership: bool) -> syn::Result<Generics> {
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
    // A fixed carrier can encode independently of its parameter: Payload<D>,
    // for example, persists a blob descriptor while D is a transient Wire DTO.
    // Require the actual fields rather than incorrectly requiring D: Codec.
    let fields: Vec<_> = match data {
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
        generics.make_where_clause().predicates.push(if ownership {
            parse_quote!(#ty: ::cdk_rsx_engine_hylix::HylixValue)
        } else {
            parse_quote!(#ty: ::cdk_rsx_engine_hylix::Codec)
        });
    }
    Ok(generics)
}
