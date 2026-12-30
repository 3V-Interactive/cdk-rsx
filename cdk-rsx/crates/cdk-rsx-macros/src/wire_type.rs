//! Host-only metadata for the native Serde encoding, never a Wasm type table.
use proc_macro2::TokenStream;
use quote::quote;
use std::collections::BTreeSet;
use syn::{Attribute, Data, DeriveInput, Error, Fields, LitStr, Type, visit::Visit};

#[derive(Default)]
struct Options {
    rename: Option<String>,
    rename_all: Option<String>,
    bytes: bool,
    skip: bool,
    transparent: bool,
    as_type: Option<Type>,
}
fn options(attrs: &[Attribute]) -> syn::Result<Options> {
    let mut out = Options::default();
    let mut wire_bytes = None;
    let mut custom_adapter = None;
    for attr in attrs {
        if attr.path().is_ident("wire") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("bytes") {
                    wire_bytes = Some(meta.path);
                } else if meta.path.is_ident("as") {
                    out.as_type = Some(meta.value()?.parse()?);
                } else {
                    return Err(meta.error("supported WireType options are bytes and as = Type"));
                }
                Ok(())
            })?;
        }
        if attr.path().is_ident("serde") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename") { out.rename = Some(meta.value()?.parse::<LitStr>()?.value()); }
                else if meta.path.is_ident("rename_all") { out.rename_all = Some(meta.value()?.parse::<LitStr>()?.value()); }
                else if meta.path.is_ident("skip") { out.skip = true; }
                else if meta.path.is_ident("transparent") { out.transparent = true; }
                else if meta.path.is_ident("with") {
                    let path = meta.value()?.parse::<LitStr>()?.value();
                    if matches!(path.trim_start_matches("::"), "serde_bytes" | "cdk_rsx_wire::bytes" | "cdk_rsx::wire::bytes") { out.bytes = true; }
                    else { custom_adapter = Some(meta.path); }
                } else if meta.path.is_ident("default") || meta.path.is_ident("bound") || meta.path.is_ident("crate") || meta.path.is_ident("alias") {
                    if meta.input.peek(syn::Token![=]) { let _: LitStr = meta.value()?.parse()?; }
                } else if meta.path.is_ident("deny_unknown_fields") { }
                else { return Err(meta.error("WireType cannot infer this Serde representation; use an explicit WireType implementation")); }
                Ok(())
            })?;
        }
    }
    if let Some(path) = wire_bytes
        && !out.bytes
    {
        return Err(Error::new_spanned(
            path,
            "#[wire(bytes)] requires a Serde byte adapter such as #[serde(with = \"cdk_rsx::wire::bytes\")]",
        ));
    }
    if let Some(path) = custom_adapter
        && out.as_type.is_none()
    {
        return Err(Error::new_spanned(
            path,
            "custom Serde encoding requires #[wire(as = ActualWireType)]",
        ));
    }
    if out.bytes
        && let Some(ty) = &out.as_type
    {
        return Err(Error::new_spanned(
            ty,
            "a Serde byte adapter already determines the Wire representation, remove #[wire(as = ...)]",
        ));
    }
    Ok(out)
}

// Bound parameters used by the projected fields only. Predicates on whole
// field types would make recursive declarations depend on their own impl.
#[derive(Default)]
struct ProjectedTypes(BTreeSet<syn::Ident>);

impl<'ast> Visit<'ast> for ProjectedTypes {
    fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
        if path.qself.is_none() && path.path.leading_colon.is_none() {
            self.0.insert(path.path.segments[0].ident.clone());
        }
        syn::visit::visit_type_path(self, path);
    }
}
fn renamed(name: &str, rule: Option<&str>, variant: bool) -> syn::Result<String> {
    let Some(rule) = rule else {
        return Ok(name.trim_start_matches("r#").into());
    };
    let name = name.trim_start_matches("r#");
    let snake = if variant {
        let mut s = String::new();
        for (i, c) in name.chars().enumerate() {
            if c.is_uppercase() && i > 0 {
                s.push('_');
            }
            s.extend(c.to_lowercase());
        }
        s
    } else {
        name.into()
    };
    let pascal: String = snake
        .split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|x| x.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect();
    Ok(match rule {
        "lowercase" => {
            if variant {
                name.to_lowercase()
            } else {
                name.into()
            }
        }
        "UPPERCASE" => name.to_uppercase(),
        "snake_case" => snake,
        "SCREAMING_SNAKE_CASE" => snake.to_uppercase(),
        "kebab-case" => snake.replace('_', "-"),
        "SCREAMING-KEBAB-CASE" => snake.replace('_', "-").to_uppercase(),
        "PascalCase" => {
            if variant {
                name.into()
            } else {
                pascal
            }
        }
        "camelCase" => {
            let p = if variant { name.to_owned() } else { pascal };
            let mut c = p.chars();
            c.next()
                .map(|x| x.to_lowercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        }
        _ => {
            return Err(Error::new(
                proc_macro2::Span::call_site(),
                "unsupported serde rename_all rule",
            ));
        }
    })
}
fn fields(
    fields: &Fields,
    root: &TokenStream,
    opts: &Options,
    used: &mut ProjectedTypes,
) -> syn::Result<TokenStream> {
    let variant_adapter = opts.bytes || opts.as_type.is_some();
    if variant_adapter && !matches!(fields, Fields::Unnamed(f) if f.unnamed.len() == 1) {
        return Err(Error::new_spanned(
            fields,
            "a Wire variant adapter requires a single unnamed field",
        ));
    }
    let mut nodes = Vec::new();
    let mut names = Vec::new();
    for f in fields {
        let o = options(&f.attrs)?;
        if o.skip {
            continue;
        }
        if variant_adapter && (o.bytes || o.as_type.is_some()) {
            return Err(Error::new_spanned(
                f,
                "specify a Wire adapter on the variant or its field only",
            ));
        }
        let adapter = if variant_adapter { opts } else { &o };
        let ty = adapter.as_type.as_ref().unwrap_or(&f.ty);
        used.visit_type(ty);
        nodes.push(if adapter.bytes {
            quote!(#root::bytes_schema::<#ty>(registry))
        } else {
            quote!(<#ty as #root::WireType>::wire_type(registry))
        });
        if let Some(name) = &f.ident {
            names.push(o.rename.unwrap_or(renamed(
                &name.to_string(),
                opts.rename_all.as_deref(),
                false,
            )?));
        }
    }
    if opts.transparent {
        if nodes.len() != 1 {
            return Err(Error::new_spanned(
                fields,
                "transparent Wire type requires one serialized field",
            ));
        }
        return Ok(nodes.remove(0));
    }
    Ok(match fields {
        Fields::Unit => quote!(#root::serde_json::json!({"k":"unit"})),
        Fields::Named(_) => {
            quote!(#root::serde_json::json!({"k":"record","fields":[#({"name":#names,"value":#nodes}),*]}))
        }
        Fields::Unnamed(f) if f.unnamed.len() == 1 && nodes.len() == 1 => {
            let n = &nodes[0];
            quote!(#root::serde_json::json!({"k":"newtype","item":#n}))
        }
        Fields::Unnamed(_) => quote!(#root::serde_json::json!({"k":"tuple","items":[#(#nodes),*]})),
    })
}
pub fn expand(input: TokenStream, root: TokenStream) -> syn::Result<TokenStream> {
    let ast: DeriveInput = syn::parse2(input)?;
    let opts = options(&ast.attrs)?;
    let name = &ast.ident;
    let mut used = ProjectedTypes::default();
    if opts.bytes || opts.as_type.is_some() {
        return Err(Error::new_spanned(
            name,
            "apply a Wire adapter to a field or newtype variant",
        ));
    }
    let body = match &ast.data {
        Data::Struct(s) => {
            // Serde ignores skip on a newtype struct, but honors it on enum payloads.
            if let Fields::Unnamed(f) = &s.fields
                && f.unnamed.len() == 1
                && options(&f.unnamed[0].attrs)?.skip
            {
                return Err(Error::new_spanned(
                    f,
                    "Serde still serializes this newtype field. Remove skip or use a named field.",
                ));
            }
            fields(&s.fields, &root, &opts, &mut used)?
        }
        Data::Enum(e) => {
            let mut variants = Vec::new();
            let mut index = 0u32;
            for v in &e.variants {
                let o = options(&v.attrs)?;
                if o.skip {
                    return Err(Error::new_spanned(
                        v,
                        "WireType requires explicit metadata for skipped variants",
                    ));
                }
                let node = fields(&v.fields, &root, &o, &mut used)?;
                let vname = o.rename.unwrap_or(renamed(
                    &v.ident.to_string(),
                    opts.rename_all.as_deref(),
                    true,
                )?);
                variants.push(quote!({"id":#index,"name":#vname,"value":#node}));
                index += 1;
            }
            quote!(#root::serde_json::json!({"k":"enum","variants":[#(#variants),*]}))
        }
        Data::Union(u) => {
            return Err(Error::new_spanned(
                u.union_token,
                "WireType does not support unions",
            ));
        }
    };
    let mut generics = ast.generics.clone();
    for p in generics.type_params_mut() {
        if used.0.contains(&p.ident) {
            p.bounds.push(syn::parse_quote!(#root::WireType));
        }
    }
    let (ig, tg, wc) = generics.split_for_impl();
    Ok(quote! {
        #[cfg(not(target_family="wasm"))]
        impl #ig #root::WireType for #name #tg #wc {
            fn wire_type(registry:&mut #root::Registry)->#root::Schema { registry.define_wire_type::<Self>(|registry| #body) }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inferred_shapes_must_follow_serde() {
        let skipped = quote!(
            struct Secret(#[serde(skip)] u8);
        );
        assert!(expand(skipped, quote!(wire)).is_err());
        let variant = quote!(
            enum Value {
                E(#[serde(skip)] u8),
            }
        );
        assert!(expand(variant, quote!(wire)).is_ok());
        let custom = quote!(
            struct Hex(#[serde(with = "hex::bytes")] Vec<u8>);
        );
        assert!(expand(custom, quote!(wire)).is_err());
        let explicit = quote!(
            struct Hex(
                #[serde(with = "hex::bytes")]
                #[wire(as = String)]
                Vec<u8>,
            );
        );
        assert!(expand(explicit, quote!(wire)).is_ok());
    }

    #[test]
    fn a_type_override_cannot_remove_the_serde_length_prefix() {
        let item = quote! {
            enum Value {
                #[wire(as = [u8; 2])]
                #[serde(with = "serde_bytes")]
                Item([u8; 2]),
            }
        };
        let err = expand(item, quote!(wire)).unwrap_err();
        assert!(err.to_string().contains("remove #[wire(as"));
    }

    #[test]
    fn metadata_cannot_change_serde_bytes_on_its_own() {
        for item in [
            quote!(
                struct Id {
                    #[wire(bytes)]
                    id: [u8; 2],
                }
            ),
            quote!(
                enum Value {
                    #[wire(bytes)]
                    Item(Vec<u8>),
                }
            ),
        ] {
            let err = expand(item, quote!(wire)).unwrap_err();
            assert!(err.to_string().contains("requires a Serde byte adapter"));
        }
    }
}
