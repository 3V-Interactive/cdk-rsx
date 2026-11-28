//! Build-host fingerprints of explicit production-source interpretation recipes.
#![feature(proc_macro_tracked_path, proc_macro_tracked_env)]

use cdk_rsx_compat as compatibility;
use proc_macro::{Span, TokenStream};
use quote::quote;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use syn::{Item, Meta, Token, parse::Parser, punctuated::Punctuated, visit_mut::VisitMut};

const DOMAIN: &[u8] = b"cdk-rsx-production-source-policy-v2\0";
const MANIFEST: &str = include_str!("../Cargo.toml");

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
        let names: Vec<_> = files.into_iter().map(|file| file.value()).collect();
        let mut inputs = Vec::new();
        if names.is_empty() {
            inputs.push(("source".to_owned(), read(&caller)?));
        } else {
            for name in &names {
                if Path::new(name).is_absolute() {
                    return Err("policy paths must be relative".to_owned());
                }
                inputs.push((
                    name.clone(),
                    read(&caller.parent().ok_or("source parent missing")?.join(name))?,
                ));
            }
        }
        let resolver = resolver()?;
        let raw_producer = producer()?;
        let sdk = checkout_sdk_root(Path::new(env!("CARGO_MANIFEST_DIR")), MANIFEST);
        let producer = producer_identity(&resolver, raw_producer, sdk.is_some());
        let mut records =
            vec![resolver.record(compatibility::PRODUCER_SCOPE, raw_producer, producer)];
        let scope = match sdk {
            Some(root) => compatibility::sdk_scope(root, &caller, &names)?,
            None => None,
        };
        let value = if let Some(scope) = scope {
            // A qualified producer never silently qualifies changed SDK files.
            // Every SDK leaf hashes the RAW producer and actual selected bytes.
            let raw = source_digest(raw_producer, inputs);
            let identity = resolver.resolve(&scope, raw);
            records.push(resolver.record(&scope, raw, identity));
            identity
        } else {
            // An application's files are mandatory inputs. Only the producer
            // component can be qualified; this result is never directly aliased.
            source_digest(producer, inputs)
        };
        Ok(Emission { value, records })
    })();
    finish(result)
}

/// The producer identity is separate from unchanged normalized owner tokens.
/// No declaration result or token stream is a resolver lookup key.
#[proc_macro]
pub fn declaration_policy(arguments: TokenStream) -> TokenStream {
    let source = arguments.to_string();
    let result = (|| {
        let resolver = resolver()?;
        let raw = producer()?;
        let sdk = checkout_sdk_root(Path::new(env!("CARGO_MANIFEST_DIR")), MANIFEST);
        let producer = producer_identity(&resolver, raw, sdk.is_some());
        Ok(Emission {
            value: declaration_digest(producer, production(&source)?),
            records: vec![resolver.record(compatibility::PRODUCER_SCOPE, raw, producer)],
        })
    })();
    finish(result)
}

fn checkout_sdk_root<'a>(package: &'a Path, manifest: &str) -> Option<&'a Path> {
    let crates = package.parent()?;
    // Cargo normalizes an archive manifest's workspace-inherited version.
    // Standalone packages have no checkout hierarchy that proves SDK scope.
    if crates.file_name()? != "crates"
        || !manifest
            .lines()
            .any(|line| line.trim() == "version.workspace = true")
    {
        return None;
    }
    crates.parent()
}

fn producer_identity(
    resolver: &compatibility::Resolver,
    raw: [u8; 32],
    checkout: bool,
) -> [u8; 32] {
    if checkout {
        resolver.resolve(compatibility::PRODUCER_SCOPE, raw)
    } else {
        // SDK leaves from a package may be indistinguishable from application
        // callers. Applying a producer alias here could qualify both at once.
        raw
    }
}
fn tracked_env(name: &str) -> Result<Option<String>, String> {
    match proc_macro::tracked::env_var(name) {
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("compatibility environment {name}: {error}")),
    }
}
fn resolver() -> Result<compatibility::Resolver, String> {
    let context = tracked_env(compatibility::CONTEXT_ENV)?;
    let aliases = tracked_env(compatibility::ALIASES_ENV)?;
    if let Some(path) = &aliases {
        proc_macro::tracked::path(Path::new(path));
    }
    compatibility::Resolver::load(context.as_deref(), aliases.as_deref().map(Path::new))
}
fn producer() -> Result<[u8; 32], String> {
    Ok(digest(vec![
        ("kind".to_owned(), b"producer".to_vec()),
        ("recipe/Cargo.toml".to_owned(), MANIFEST.as_bytes().to_vec()),
        (
            "recipe/lib.rs".to_owned(),
            production(include_str!("lib.rs"))?,
        ),
        (
            "recipe/resolver/Cargo.toml".to_owned(),
            compatibility::RECIPE_MANIFEST.as_bytes().to_vec(),
        ),
        (
            "recipe/resolver/src/lib.rs".to_owned(),
            production(compatibility::RECIPE_SOURCE)?,
        ),
    ]))
}
fn source_digest(producer: [u8; 32], inputs: Vec<(String, Vec<u8>)>) -> [u8; 32] {
    let mut framed = vec![
        ("kind".to_owned(), b"source".to_vec()),
        ("producer".to_owned(), producer.to_vec()),
    ];
    framed.extend(
        inputs
            .into_iter()
            .map(|(name, bytes)| (format!("file/{name}"), bytes)),
    );
    digest(framed)
}
fn declaration_digest(producer: [u8; 32], tokens: Vec<u8>) -> [u8; 32] {
    digest(vec![
        ("kind".to_owned(), b"declaration".to_vec()),
        ("producer".to_owned(), producer.to_vec()),
        ("tokens".to_owned(), tokens),
    ])
}
struct Emission {
    value: [u8; 32],
    records: Vec<String>,
}
impl Emission {
    fn expression(self) -> proc_macro2::TokenStream {
        let values = self.value.iter();
        let records = self.records.concat();
        let len = records.len();
        let bytes = syn::LitByteStr::new(records.as_bytes(), proc_macro2::Span::call_site());
        quote!({
            #[cfg(target_family = "wasm")]
            #[used(compiler)]
            #[unsafe(link_section = "icp:private cdk-rsx-compatibility")]
            static __CDK_RSX_COMPATIBILITY: [u8; #len] = *#bytes;
            [#(#values),*]
        })
    }
}
fn finish(result: Result<Emission, String>) -> TokenStream {
    match result {
        Ok(value) => value.expression().into(),
        Err(error) => format!("compile_error!({error:?})")
            .parse()
            .expect("policy error"),
    }
}
fn read(path: &Path) -> Result<Vec<u8>, String> {
    proc_macro::tracked::path(path);
    read_source(path)
}
fn read_source(path: &Path) -> Result<Vec<u8>, String> {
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
    fn sdk_checkout_requires_workspace_inheritance_and_physical_package_layout() {
        let checkout = Path::new("/sdk");
        let workspace = "version.workspace = true";
        let packaged = r#"version = "0.1.0""#;
        assert_eq!(
            checkout_sdk_root(&checkout.join("crates/policy"), workspace),
            Some(checkout)
        );
        assert_eq!(
            checkout_sdk_root(&checkout.join("crates/policy"), packaged),
            None
        );
        assert_eq!(
            checkout_sdk_root(&checkout.join("packages/policy"), workspace),
            None
        );
    }
    #[test]
    fn qualified_producer_never_normalizes_owner_tokens_or_external_file_bytes() {
        let path =
            std::env::temp_dir().join(format!("cdk-rsx-policy-alias-{}.json", std::process::id()));
        let context = compatibility::hex([1; 32]);
        let raw = [2; 32];
        let identity = [3; 32];
        let payload = serde_json::json!({"format":"cdk-rsx-compat-aliases-v1","entries":[{
            "context":context,"scope":compatibility::PRODUCER_SCOPE,
            "raw":compatibility::hex(raw),"identity":compatibility::hex(identity)
        }]});
        fs::write(&path, serde_json::to_vec(&payload).unwrap()).unwrap();
        let resolver = compatibility::Resolver::load(Some(&context), Some(&path)).unwrap();
        let effective = producer_identity(&resolver, raw, true);
        assert_eq!(effective, identity);
        assert_eq!(producer_identity(&resolver, raw, false), raw);
        let unsigned = production("struct Data { value: u64 }").unwrap();
        let signed = production("struct Data { value: i64 }").unwrap();
        // Same-width scalars can have the same physical classification; the
        // untouched owner tokens must still keep their interpretation distinct.
        assert_ne!(
            declaration_digest(effective, unsigned.clone()),
            declaration_digest(effective, signed.clone())
        );
        assert_eq!(
            declaration_digest(effective, unsigned.clone()),
            declaration_digest(identity, unsigned.clone())
        );
        assert_ne!(
            source_digest(effective, vec![("source".to_owned(), unsigned.clone())]),
            source_digest(effective, vec![("source".to_owned(), signed)])
        );
        // SDK raw leaves retain the raw producer, even when that producer has
        // an effective class: changed actual source needs its own exact entry.
        let raw_leaf = source_digest(raw, vec![("lib.rs".to_owned(), unsigned.clone())]);
        let old_leaf = source_digest(identity, vec![("lib.rs".to_owned(), unsigned)]);
        assert_ne!(raw_leaf, old_leaf);
        assert_eq!(
            resolver.resolve("sdk/crates/example/src/lib.rs:lib.rs", raw_leaf),
            raw_leaf
        );
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn actual_source_and_alias_file_changes_are_read_fresh() {
        let path =
            std::env::temp_dir().join(format!("cdk-rsx-policy-source-{}.rs", std::process::id()));
        fs::write(&path, "struct Data(u64);").unwrap();
        let first = source_digest(
            [7; 32],
            vec![("source".to_owned(), read_source(&path).unwrap())],
        );
        fs::write(&path, "struct Data(i64);").unwrap();
        let second = source_digest(
            [7; 32],
            vec![("source".to_owned(), read_source(&path).unwrap())],
        );
        assert_ne!(first, second);
        fs::remove_file(path).unwrap();
        let path = std::env::temp_dir().join(format!(
            "cdk-rsx-policy-refresh-{}.json",
            std::process::id()
        ));
        let context = compatibility::hex([1; 32]);
        for identity in [[8; 32], [9; 32]] {
            let payload = serde_json::json!({"format":"cdk-rsx-compat-aliases-v1","entries":[{
                "context":context,"scope":compatibility::PRODUCER_SCOPE,
                "raw":compatibility::hex([2;32]),"identity":compatibility::hex(identity)
            }]});
            fs::write(&path, serde_json::to_vec(&payload).unwrap()).unwrap();
            let resolver = compatibility::Resolver::load(Some(&context), Some(&path)).unwrap();
            assert_eq!(
                resolver.resolve(compatibility::PRODUCER_SCOPE, [2; 32]),
                identity
            );
        }
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn records_are_newline_json_in_wasm_only_used_const_statics() {
        let resolver = compatibility::Resolver::load(None, None).unwrap();
        let record = resolver.record(compatibility::PRODUCER_SCOPE, [4; 32], [4; 32]);
        assert!(record.ends_with('\n'));
        let parsed: serde_json::Value = serde_json::from_str(&record).unwrap();
        assert_eq!(parsed["context"], compatibility::hex([0; 32]));
        assert_eq!(parsed.as_object().unwrap().len(), 4);
        let expression = Emission {
            value: [4; 32],
            records: vec![record],
        }
        .expression()
        .to_string();
        assert!(expression.contains("target_family = \"wasm\""));
        assert!(expression.contains("used (compiler)"));
        assert!(expression.contains("icp:private cdk-rsx-compatibility"));
    }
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
