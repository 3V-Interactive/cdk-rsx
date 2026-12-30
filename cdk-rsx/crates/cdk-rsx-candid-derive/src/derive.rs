use super::{candid_path, docs::extract_doc_comments, get_lit_str, idl_hash};
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::BTreeSet;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, GenericParam, Generics, Token};

pub(crate) fn derive_idl_type(
    input: DeriveInput,
    custom_candid_path: &Option<TokenStream>,
) -> syn::Result<TokenStream> {
    let candid = candid_path(custom_candid_path);
    let root_docs = extract_doc_comments(&input.attrs);
    let name = input.ident;
    let generics = add_trait_bounds(input.generics, custom_candid_path);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let (ty_body, ty_doc_body, ser_body) = match input.data {
        Data::Enum(ref data) => {
            enum_from_ast(&name, &root_docs, &data.variants, custom_candid_path)?
        }
        Data::Struct(ref data) => {
            let mut shape = struct_from_ast(&data.fields, custom_candid_path)?;
            shape.doc.docs = root_docs;
            (
                shape.ty,
                quote_type_doc(&candid, &shape.doc),
                serialize_struct(&shape.members, &shape.is_bytes, custom_candid_path),
            )
        }
        Data::Union(_) => unimplemented!("doesn't derive union type"),
    };
    let generated = quote! {
        impl #impl_generics #candid::types::CandidType for #name #ty_generics #where_clause {
            fn _ty() -> #candid::types::Type {
                (const { #ty_body }).build()
            }
            fn _ty_doc() -> #candid::types::TypeDoc {
                #ty_doc_body
            }
            fn id() -> #candid::types::TypeId { #candid::types::TypeId::of::<#name #ty_generics>() }

            fn idl_serialize<__S>(&self, __serializer: __S) -> ::std::result::Result<(), __S::Error>
                where
                __S: #candid::types::Serializer,
                {
                    #ser_body
                }
        }
    };
    Ok(generated)
}

#[derive(Clone, Default)]
struct TypeDocSpec {
    docs: Vec<String>,
    fields: Vec<DocField>,
}

impl TypeDocSpec {
    fn is_empty(&self) -> bool {
        self.docs.is_empty() && self.fields.iter().all(DocField::is_empty)
    }
}

#[derive(Clone)]
struct DocField {
    key: u32,
    docs: Vec<String>,
    ty: Option<Box<TypeDocSpec>>,
}

impl DocField {
    fn is_empty(&self) -> bool {
        self.docs.is_empty()
            && match self.ty.as_deref() {
                None => true,
                Some(doc) => doc.is_empty(),
            }
    }
}

struct Shape {
    ty: TokenStream,
    doc: TypeDocSpec,
    members: Vec<Ident>,
    is_bytes: Vec<bool>,
    style: Style,
}

struct Variant {
    real_ident: syn::Ident,
    renamed_ident: String,
    hash: u32,
    ty: TokenStream,
    docs: Vec<String>,
    payload_doc: Option<TypeDocSpec>,
    members: Vec<Ident>,
    with_bytes: bool,
    style: Style,
}
enum Style {
    Struct,
    Tuple,
    Unit,
}
impl Variant {
    fn to_pattern(&self) -> (TokenStream, Vec<TokenStream>) {
        match self.style {
            Style::Unit => (quote! {}, Vec::new()),
            Style::Struct => {
                let id: Vec<_> = self.members.iter().map(|ident| ident.to_token()).collect();
                (
                    quote! {
                        {#(ref #id),*}
                    },
                    id,
                )
            }
            Style::Tuple => {
                let id: Vec<_> = self
                    .members
                    .iter()
                    .map(|ident| {
                        let ident = ident.to_string();
                        let var = format!("__field{ident}");
                        syn::parse_str(&var).unwrap()
                    })
                    .collect();
                (
                    quote! {
                        (#(ref #id),*)
                    },
                    id,
                )
            }
        }
    }
}

fn enum_from_ast(
    name: &syn::Ident,
    root_docs: &[String],
    variants: &Punctuated<syn::Variant, Token![,]>,
    custom_candid_path: &Option<TokenStream>,
) -> syn::Result<(TokenStream, TokenStream, TokenStream)> {
    let mut fs: Vec<_> = variants
        .iter()
        .map(|variant| {
            let id = variant.ident.clone();
            let attrs = get_attrs(&variant.attrs, &id.unraw().to_string())?;
            let (renamed_ident, hash) = match attrs.rename {
                Some(ref rename) => (rename.clone(), idl_hash(rename)),
                None => {
                    let id = id.unraw().to_string();
                    let hash = idl_hash(&id);
                    (id, hash)
                }
            };
            let shape = struct_from_ast(&variant.fields, custom_candid_path)?;
            Ok(Variant {
                real_ident: id,
                renamed_ident,
                hash,
                ty: shape.ty,
                docs: extract_doc_comments(&variant.attrs),
                payload_doc: (!shape.doc.is_empty()).then_some(shape.doc),
                members: shape.members,
                with_bytes: attrs.with_bytes,
                style: shape.style,
            })
        })
        .collect::<syn::Result<_>>()?;
    let unique: BTreeSet<_> = fs.iter().map(|Variant { hash, .. }| hash).collect();
    assert_eq!(unique.len(), fs.len());
    fs.sort_unstable_by_key(|Variant { hash, .. }| *hash);

    let id = fs.iter().map(|Variant { renamed_ident, .. }| renamed_ident);
    let hash = fs.iter().map(|Variant { hash, .. }| hash);
    let ty = fs.iter().map(|Variant { ty, .. }| ty);
    let candid = candid_path(custom_candid_path);
    let ty_gen = quote! {
        #candid::types::static_type::TypeDescriptor::Variant(
            &[
                #(#candid::types::static_type::FieldDescriptor {
                    label: #candid::types::static_type::FieldLabel::named(#id, #hash),
                    ty: #ty }
                ),*
            ]
        )
    };
    let ty_doc_gen = quote_type_doc(
        &candid,
        &TypeDocSpec {
            docs: root_docs.to_vec(),
            fields: fs
                .iter()
                .map(|variant| DocField {
                    key: variant.hash,
                    docs: variant.docs.clone(),
                    ty: variant.payload_doc.clone().map(Box::new),
                })
                .collect(),
        },
    );

    let id = fs.iter().map(|Variant { real_ident, .. }| {
        syn::parse_str::<TokenStream>(&format!("{name}::{real_ident}")).unwrap()
    });
    let index = 0..fs.len() as u64;
    let (pattern, members): (Vec<_>, Vec<_>) = fs
        .iter()
        .map(|f| {
            let (pattern, id) = f.to_pattern();
            (
                pattern,
                if f.with_bytes {
                    quote! {
                        #(#candid::types::Compound::serialize_blob(&mut ser, #id.as_ref())?;)*
                    }
                } else {
                    quote! {
                        #(#candid::types::Compound::serialize_element(&mut ser, #id)?;)*
                    }
                },
            )
        })
        .unzip();
    let variant_gen = quote! {
        match *self {
            #(#id #pattern => {
                let mut ser = __serializer.serialize_variant(#index)?;
                #members
            }),*
        };
        Ok(())
    };
    Ok((ty_gen, ty_doc_gen, variant_gen))
}

fn serialize_struct(
    idents: &[Ident],
    is_bytes: &[bool],
    custom_candid_path: &Option<TokenStream>,
) -> TokenStream {
    let candid = candid_path(custom_candid_path);
    let id = idents.iter().map(|ident| ident.to_token());
    let ser_elem = id.zip(is_bytes.iter()).map(|(id, is_bytes)| {
        if *is_bytes {
            quote! { #candid::types::Compound::serialize_blob(&mut ser, self.#id.as_ref())?; }
        } else {
            quote! { #candid::types::Compound::serialize_element(&mut ser, &self.#id)?; }
        }
    });
    quote! {
        let mut ser = __serializer.serialize_struct()?;
        #(#ser_elem)*
        Ok(())
    }
}

fn struct_from_ast(
    fields: &syn::Fields,
    custom_candid_path: &Option<TokenStream>,
) -> syn::Result<Shape> {
    let candid = candid_path(custom_candid_path);
    Ok(match *fields {
        syn::Fields::Named(ref fields) => {
            let (fs, doc, idents, is_bytes) = fields_from_ast(&fields.named, custom_candid_path)?;
            Shape {
                ty: quote! { #candid::types::static_type::TypeDescriptor::Record(#fs) },
                doc,
                members: idents,
                is_bytes,
                style: Style::Struct,
            }
        }
        syn::Fields::Unnamed(ref fields) => {
            let (fs, doc, idents, is_bytes) = fields_from_ast(&fields.unnamed, custom_candid_path)?;
            if idents.len() == 1 {
                // Newtypes are inlined to the inner type (no record wrapper),
                // so field-level docs are not representable in the output.
                let newtype = derive_type(&fields.unnamed[0].ty, custom_candid_path);
                Shape {
                    ty: quote! { #newtype },
                    doc: TypeDocSpec::default(),
                    members: idents,
                    is_bytes,
                    style: Style::Tuple,
                }
            } else {
                Shape {
                    ty: quote! { #candid::types::static_type::TypeDescriptor::Record(#fs) },
                    doc,
                    members: idents,
                    is_bytes,
                    style: Style::Tuple,
                }
            }
        }
        syn::Fields::Unit => Shape {
            ty: quote! { #candid::types::static_type::TypeDescriptor::Null },
            doc: TypeDocSpec::default(),
            members: Vec::new(),
            is_bytes: Vec::new(),
            style: Style::Unit,
        },
    })
}

#[derive(Clone)]
enum Ident {
    Named(syn::Ident),
    Renamed(String),
    Unnamed(u32),
}

impl Ident {
    fn to_token(&self) -> TokenStream {
        match self {
            Ident::Named(ident) => quote! { #ident },
            Ident::Unnamed(i) => syn::parse_str::<TokenStream>(&format!("{i}")).unwrap(),
            Ident::Renamed(_) => unreachable!(),
        }
    }
}
impl std::fmt::Display for Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Ident::Named(ref ident) => f.write_fmt(format_args!("{ident}")),
            Ident::Renamed(ref ident) => f.write_fmt(format_args!("{ident}")),
            Ident::Unnamed(ref i) => f.write_fmt(format_args!("{}", *i)),
        }
    }
}

struct Field {
    real_ident: Ident,
    renamed_ident: Ident,
    hash: u32,
    ty: TokenStream,
    docs: Vec<String>,
    with_bytes: bool,
}

#[derive(Default)]
struct Attributes {
    rename: Option<String>,
    with_bytes: bool,
}

fn get_attrs(attrs: &[syn::Attribute], default: &str) -> syn::Result<Attributes> {
    use syn::Meta;
    let mut res = Attributes::default();
    let mut decoded = None;
    let mut aliases = Vec::new();
    for attr in attrs.iter().filter(|a| a.path().is_ident("serde")) {
        for item in attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
            let key = item.path();
            if key.is_ident("skip")
                || key.is_ident("skip_serializing")
                || key.is_ident("skip_deserializing")
                || key.is_ident("skip_serializing_if")
            {
                return Err(syn::Error::new_spanned(
                    item,
                    "Candid publishes every field and variant; keep omitted data in a separate type",
                ));
            }
            match &item {
                Meta::NameValue(m) => {
                    let Ok(lit) = get_lit_str(&m.value) else {
                        continue;
                    };
                    if key.is_ident("rename") {
                        res.rename = Some(lit.value());
                        decoded = res.rename.clone();
                    } else if key.is_ident("alias") {
                        aliases.push(lit.value());
                    } else if key.is_ident("with") && lit.value() == "serde_bytes" {
                        res.with_bytes = true;
                    }
                }
                Meta::List(list) if key.is_ident("rename") => {
                    list.parse_nested_meta(|meta| {
                        let name = meta.value()?.parse::<syn::LitStr>()?.value();
                        if meta.path.is_ident("serialize") {
                            res.rename = Some(name);
                        } else if meta.path.is_ident("deserialize") {
                            decoded = Some(name);
                        }
                        Ok(())
                    })?;
                }
                _ => {}
            }
        }
    }
    let published = res.rename.as_deref().unwrap_or(default);
    if decoded.as_deref().unwrap_or(default) != published && !aliases.iter().any(|a| a == published)
    {
        return Err(syn::Error::new_spanned(
            &attrs[0],
            "the Candid name must also be accepted by Deserialize; use the same name or an alias",
        ));
    }
    Ok(res)
}

fn fields_from_ast(
    fields: &Punctuated<syn::Field, syn::Token![,]>,
    custom_candid_path: &Option<TokenStream>,
) -> syn::Result<(TokenStream, TypeDocSpec, Vec<Ident>, Vec<bool>)> {
    let candid = candid_path(custom_candid_path);
    let mut fs: Vec<_> = fields
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let default = field
                .ident
                .as_ref()
                .map(|id| id.unraw().to_string())
                .unwrap_or_default();
            let attrs = get_attrs(&field.attrs, &default)?;
            let (real_ident, renamed_ident, hash) = match field.ident {
                Some(ref ident) => {
                    let real_ident = Ident::Named(ident.clone());
                    match attrs.rename {
                        Some(ref renamed) => {
                            let renamed_ident = Ident::Renamed(renamed.clone());
                            (real_ident, renamed_ident, idl_hash(renamed))
                        }
                        None => (
                            real_ident.clone(),
                            real_ident,
                            idl_hash(&ident.unraw().to_string()),
                        ),
                    }
                }
                None => (Ident::Unnamed(i as u32), Ident::Unnamed(i as u32), i as u32),
            };
            Ok(Field {
                real_ident,
                renamed_ident,
                hash,
                ty: derive_type(&field.ty, custom_candid_path),
                docs: extract_doc_comments(&field.attrs),
                with_bytes: attrs.with_bytes,
            })
        })
        .collect::<syn::Result<_>>()?;
    let unique: BTreeSet<_> = fs.iter().map(|Field { hash, .. }| hash).collect();
    assert_eq!(unique.len(), fs.len());
    fs.sort_unstable_by_key(|Field { hash, .. }| *hash);

    let id = fs.iter().map(
        |Field {
             renamed_ident,
             hash,
             ..
         }| match renamed_ident {
            Ident::Named(id) => {
                let name = id.unraw().to_string();
                quote! { #candid::types::static_type::FieldLabel::named(#name, #hash) }
            }
            Ident::Renamed(id) => {
                quote! { #candid::types::static_type::FieldLabel::named(#id, #hash) }
            }
            Ident::Unnamed(i) => {
                quote! { #candid::types::static_type::FieldLabel::numbered(#i) }
            }
        },
    );
    let ty = fs.iter().map(|Field { ty, .. }| ty);
    let ty_gen = quote! {
        &[
            #(#candid::types::static_type::FieldDescriptor {
                label: #id,
                ty: #ty }
            ),*
        ]
    };
    let idents: Vec<Ident> = fs
        .iter()
        .map(|Field { real_ident, .. }| real_ident.clone())
        .collect();
    let is_bytes: Vec<_> = fs.iter().map(|f| f.with_bytes).collect();
    let doc = TypeDocSpec {
        docs: Vec::new(),
        fields: fs
            .iter()
            .map(|field| DocField {
                key: field.hash,
                docs: field.docs.clone(),
                ty: None,
            })
            .collect(),
    };
    Ok((ty_gen, doc, idents, is_bytes))
}

fn quote_doc_lines(docs: &[String]) -> Vec<TokenStream> {
    docs.iter().map(|doc| quote! { #doc.to_string() }).collect()
}

fn quote_type_doc(candid: &TokenStream, doc: &TypeDocSpec) -> TokenStream {
    if doc.is_empty() {
        return quote! { #candid::types::TypeDoc::default() };
    }
    let docs = quote_doc_lines(&doc.docs);
    let field_inserts: Vec<_> = doc
        .fields
        .iter()
        .filter(|field| !field.is_empty())
        .map(|field| {
            let key = field.key;
            let field_doc = quote_field_doc(candid, field);
            quote! {
                doc.fields.insert(#key, #field_doc);
            }
        })
        .collect();
    quote! {{
        let mut doc = #candid::types::TypeDoc::default();
        doc.docs = vec![#(#docs,)*];
        #(#field_inserts)*
        doc
    }}
}

fn quote_field_doc(candid: &TokenStream, doc: &DocField) -> TokenStream {
    let docs = quote_doc_lines(&doc.docs);
    let ty = match doc.ty.as_deref() {
        Some(ty) if !ty.is_empty() => {
            let ty = quote_type_doc(candid, ty);
            quote! { Some(Box::new(#ty)) }
        }
        _ => quote! { None },
    };
    quote! {
        #candid::types::FieldDoc {
            docs: vec![#(#docs,)*],
            ty: #ty,
        }
    }
}

fn derive_type(t: &syn::Type, custom_candid_path: &Option<TokenStream>) -> TokenStream {
    let candid = candid_path(custom_candid_path);
    quote! {
        #candid::types::static_type::TypeDescriptor::Type(<#t as #candid::types::CandidType>::ty)
    }
}

fn add_trait_bounds(mut generics: Generics, custom_candid_path: &Option<TokenStream>) -> Generics {
    for param in &mut generics.params {
        let candid = candid_path(custom_candid_path);
        if let GenericParam::Type(ref mut type_param) = *param {
            let bound = syn::parse_quote! { #candid::types::CandidType };
            type_param.bounds.push(bound);
        }
    }
    generics
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn omitted_fields_and_incompatible_renames_are_diagnosed() {
        for input in [
            syn::parse_quote!(
                struct Record {
                    #[serde(skip)]
                    hidden: u8,
                }
            ),
            syn::parse_quote!(
                struct Pair(#[serde(skip_deserializing)] u8, u8);
            ),
            syn::parse_quote!(
                enum Choice {
                    #[serde(skip_serializing)]
                    Hidden,
                }
            ),
            syn::parse_quote!(
                struct Choice {
                    #[serde(skip_serializing_if = "redact")]
                    secret: String,
                }
            ),
            syn::parse_quote!(
                struct Count {
                    #[serde(rename(serialize = "out", deserialize = "in"))]
                    count: Option<u8>,
                }
            ),
        ] {
            assert!(derive_idl_type(input, &None).is_err());
        }
    }
}
