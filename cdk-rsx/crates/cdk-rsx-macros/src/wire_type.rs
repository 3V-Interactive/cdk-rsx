//! Host-only metadata for the native Serde encoding, never a Wasm type table.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, Data, DeriveInput, Error, Fields, LitStr, Type};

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
    for attr in attrs {
        if attr.path().is_ident("wire") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("bytes") {
                    out.bytes = true;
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
                    if path == "serde_bytes" || path.ends_with("::bytes") { out.bytes = true; }
                    else if !attrs.iter().any(|a| a.path().is_ident("wire")) { return Err(meta.error("custom Serde encoding requires #[wire(as = ActualWireType)]")); }
                } else if meta.path.is_ident("default") || meta.path.is_ident("bound") || meta.path.is_ident("crate") || meta.path.is_ident("alias") {
                    if meta.input.peek(syn::Token![=]) { let _: LitStr = meta.value()?.parse()?; }
                } else if meta.path.is_ident("deny_unknown_fields") { }
                else { return Err(meta.error("WireType cannot infer this Serde representation; use an explicit WireType implementation")); }
                Ok(())
            })?;
        }
    }
    Ok(out)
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
    rename_all: Option<&str>,
    transparent: bool,
) -> syn::Result<TokenStream> {
    let mut nodes = Vec::new();
    let mut names = Vec::new();
    for f in fields {
        let o = options(&f.attrs)?;
        if o.skip {
            continue;
        }
        let ty = o.as_type.as_ref().unwrap_or(&f.ty);
        nodes.push(if o.bytes && o.as_type.is_none() {
            quote!(#root::bytes_schema::<#ty>(registry))
        } else {
            quote!(<#ty as #root::WireType>::wire_type(registry))
        });
        if let Some(name) = &f.ident {
            names.push(
                o.rename
                    .unwrap_or(renamed(&name.to_string(), rename_all, false)?),
            );
        }
    }
    if transparent {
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
    let body = match &ast.data {
        Data::Struct(s) => fields(
            &s.fields,
            &root,
            opts.rename_all.as_deref(),
            opts.transparent,
        )?,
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
                let vname = o.rename.unwrap_or(renamed(
                    &v.ident.to_string(),
                    opts.rename_all.as_deref(),
                    true,
                )?);
                let node = fields(&v.fields, &root, o.rename_all.as_deref(), false)?;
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
        p.bounds.push(syn::parse_quote!(#root::WireType));
    }
    let (ig, tg, wc) = generics.split_for_impl();
    Ok(quote! {
        #[cfg(not(target_family="wasm"))]
        impl #ig #root::WireType for #name #tg #wc {
            fn wire_type(registry:&mut #root::Registry)->#root::Schema { registry.define::<Self>(|registry| #body) }
        }
    })
}
