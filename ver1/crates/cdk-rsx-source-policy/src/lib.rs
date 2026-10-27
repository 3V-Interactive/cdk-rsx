//! Build-host fingerprints of explicit production-source interpretation recipes.
#![feature(proc_macro_tracked_path)]

use proc_macro::{Span, TokenStream};
use quote::quote;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use syn::{Item, Meta, Token, parse::Parser, punctuated::Punctuated, visit_mut::VisitMut};

const DOMAIN: &[u8] = b"cdk-rsx-production-source-policy-v1\0";

/// Hash the caller's production source, or explicit files relative to it.
/// Include every implementation/helper that interprets the carrier. Test-only
/// items, comments and documentation are not production interpretation inputs.
#[proc_macro]
pub fn source_policy(arguments: TokenStream) -> TokenStream {
    let result = (|| {
        let caller = Span::call_site()
            .local_file()
            .ok_or("source policy requires a local source file")?;
        let files = Punctuated::<syn::LitStr, Token![,]>::parse_terminated
            .parse(arguments)
            .map_err(|error| error.to_string())?;
        let mut inputs = recipe()?;
        if files.is_empty() {
            inputs.push(("source".to_owned(), read(&caller)?));
        } else {
            for file in files {
                let name = file.value();
                if Path::new(&name).is_absolute() {
                    return Err("policy paths must be relative".to_owned());
                }
                inputs.push((
                    name.clone(),
                    read(&caller.parent().ok_or("source parent missing")?.join(&name))?,
                ));
            }
        }
        Ok(digest(inputs))
    })();
    finish(result)
}

/// Hash selected declaration tokens emitted to a derive. Custom semantic
/// implementations remain explicit inputs of the frozen memory owner.
#[proc_macro]
pub fn declaration_policy(arguments: TokenStream) -> TokenStream {
    let source = arguments.to_string();
    finish(production(&source).and_then(|bytes| {
        let mut inputs = recipe()?;
        inputs.push(("declaration".to_owned(), bytes));
        Ok(digest(inputs))
    }))
}
fn recipe() -> Result<Vec<(String, Vec<u8>)>, String> {
    Ok(vec![
        (
            "recipe/Cargo.toml".to_owned(),
            include_bytes!("../Cargo.toml").to_vec(),
        ),
        (
            "recipe/lib.rs".to_owned(),
            production(include_str!("lib.rs"))?,
        ),
    ])
}

fn finish(result: Result<[u8; 32], String>) -> TokenStream {
    match result {
        Ok(value) => format!("{value:?}").parse().expect("policy literal"),
        Err(error) => format!("compile_error!({error:?})")
            .parse()
            .expect("policy error"),
    }
}
fn read(path: &Path) -> Result<Vec<u8>, String> {
    proc_macro::tracked::path(path);
    let bytes =
        fs::read(path).map_err(|error| format!("policy source {}: {error}", path.display()))?;
    if path.extension().is_some_and(|extension| extension == "rs") {
        production(core::str::from_utf8(&bytes).map_err(|error| error.to_string())?)
    } else {
        Ok(bytes)
    }
}
fn test_only(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("test")
            || (attr.path().is_ident("cfg")
                && attr
                    .parse_args::<Meta>()
                    .is_ok_and(|meta| matches!(meta, Meta::Path(path) if path.is_ident("test"))))
    })
}
fn item_attrs(item: &Item) -> &[syn::Attribute] {
    match item {
        Item::Const(x) => &x.attrs,
        Item::Enum(x) => &x.attrs,
        Item::ExternCrate(x) => &x.attrs,
        Item::Fn(x) => &x.attrs,
        Item::ForeignMod(x) => &x.attrs,
        Item::Impl(x) => &x.attrs,
        Item::Macro(x) => &x.attrs,
        Item::Mod(x) => &x.attrs,
        Item::Static(x) => &x.attrs,
        Item::Struct(x) => &x.attrs,
        Item::Trait(x) => &x.attrs,
        Item::TraitAlias(x) => &x.attrs,
        Item::Type(x) => &x.attrs,
        Item::Union(x) => &x.attrs,
        Item::Use(x) => &x.attrs,
        _ => &[],
    }
}
struct Production;
impl VisitMut for Production {
    fn visit_file_mut(&mut self, file: &mut syn::File) {
        file.items.retain(|item| !test_only(item_attrs(item)));
        syn::visit_mut::visit_file_mut(self, file);
    }
    fn visit_item_mod_mut(&mut self, module: &mut syn::ItemMod) {
        if let Some((_, items)) = &mut module.content {
            items.retain(|item| !test_only(item_attrs(item)));
        }
        syn::visit_mut::visit_item_mod_mut(self, module);
    }
    fn visit_item_impl_mut(&mut self, item: &mut syn::ItemImpl) {
        item.items.retain(|item| {
            !test_only(match item {
                syn::ImplItem::Const(x) => &x.attrs,
                syn::ImplItem::Fn(x) => &x.attrs,
                syn::ImplItem::Type(x) => &x.attrs,
                syn::ImplItem::Macro(x) => &x.attrs,
                _ => &[],
            })
        });
        syn::visit_mut::visit_item_impl_mut(self, item);
    }
    fn visit_item_enum_mut(&mut self, item: &mut syn::ItemEnum) {
        item.variants = item
            .variants
            .clone()
            .into_iter()
            .filter(|variant| !test_only(&variant.attrs))
            .collect();
        syn::visit_mut::visit_item_enum_mut(self, item);
    }
    fn visit_fields_named_mut(&mut self, fields: &mut syn::FieldsNamed) {
        fields.named = fields
            .named
            .clone()
            .into_iter()
            .filter(|field| !test_only(&field.attrs))
            .collect();
        syn::visit_mut::visit_fields_named_mut(self, fields);
    }
    fn visit_fields_unnamed_mut(&mut self, fields: &mut syn::FieldsUnnamed) {
        fields.unnamed = fields
            .unnamed
            .clone()
            .into_iter()
            .filter(|field| !test_only(&field.attrs))
            .collect();
        syn::visit_mut::visit_fields_unnamed_mut(self, fields);
    }
    fn visit_block_mut(&mut self, block: &mut syn::Block) {
        block.stmts.retain(
            |statement| !matches!(statement, syn::Stmt::Item(item) if test_only(item_attrs(item))),
        );
        syn::visit_mut::visit_block_mut(self, block);
    }
}
fn without_docs(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    use proc_macro2::{Delimiter, Group, TokenTree};
    let mut result = proc_macro2::TokenStream::new();
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index].clone();
        if matches!(&token, TokenTree::Punct(p) if p.as_char() == '#') {
            let mut attribute = index + 1;
            if matches!(tokens.get(attribute), Some(TokenTree::Punct(p)) if p.as_char() == '!') {
                attribute += 1;
            }
            if let Some(TokenTree::Group(group)) = tokens.get(attribute) {
                if group.delimiter() == Delimiter::Bracket
                    && matches!(group.stream().into_iter().next(), Some(TokenTree::Ident(id)) if id == "doc")
                {
                    index = attribute + 1;
                    continue;
                }
            }
        }
        result.extend([match token {
            TokenTree::Group(group) => {
                TokenTree::Group(Group::new(group.delimiter(), without_docs(group.stream())))
            }
            other => other,
        }]);
        index += 1;
    }
    result
}
fn production(source: &str) -> Result<Vec<u8>, String> {
    let mut file =
        syn::parse_file(source).map_err(|error| format!("invalid policy Rust source: {error}"))?;
    Production.visit_file_mut(&mut file);
    Ok(without_docs(quote!(#file)).to_string().into_bytes())
}
fn digest(mut inputs: Vec<(String, Vec<u8>)>) -> [u8; 32] {
    inputs.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut hash = Sha256::new();
    hash.update(DOMAIN);
    for (name, bytes) in inputs {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    hash.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tests_and_docs_do_not_qualify_production() {
        let a = "/// docs\nstruct A(u64); #[cfg(test)] mod tests { fn first() {} }";
        let b = "/// changed\nstruct A(u64); #[cfg(test)] mod tests { fn second() { panic!() } }";
        assert_eq!(production(a).unwrap(), production(b).unwrap());
        assert_ne!(
            production(a).unwrap(),
            production("struct A(u32);").unwrap()
        );
        assert_ne!(
            production("#[cfg(feature=\"x\")] struct A;").unwrap(),
            production("struct A;").unwrap()
        );
    }
}
