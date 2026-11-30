//! Shared build-host-only resolution of explicitly qualified source identities.
//! Registry bytes and paths are inputs to resolution, never raw fingerprints.
#![cfg_attr(
    feature = "proc-macro",
    feature(proc_macro_tracked_env, proc_macro_tracked_path)
)]

#[cfg(feature = "proc-macro")]
extern crate proc_macro;

use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

/// Package-owned recipe inputs for the build-host fingerprint producers.
#[doc(hidden)]
pub const RECIPE_MANIFEST: &str = include_str!("../Cargo.toml");
#[doc(hidden)]
pub const RECIPE_SOURCE: &str = include_str!("lib.rs");

pub const CONTEXT_ENV: &str = "CDK_RSX_COMPAT_CONTEXT";
pub const ALIASES_ENV: &str = "CDK_RSX_COMPAT_ALIASES";
pub const TOOLING_ENV: &str = "CDK_RSX_COMPAT_TOOLING";
pub const PACKAGE_ROOTS_ENV: &str = "CDK_RSX_COMPAT_PACKAGE_ROOTS";
pub const PRODUCER_SCOPE: &str = "recipe/cdk-rsx-source-policy";
const FORMAT: &str = "cdk-rsx-compat-aliases-v1";
pub type Fingerprint = [u8; 32];
type Key = (Fingerprint, String, Fingerprint);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    entries: Vec<Entry>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    context: String,
    scope: String,
    raw: String,
    identity: String,
}
#[derive(Serialize)]
struct Record<'a> {
    context: String,
    scope: &'a str,
    raw: String,
    identity: String,
}

pub struct Resolver {
    context: Option<Fingerprint>,
    aliases: BTreeMap<Key, Fingerprint>,
}
impl Resolver {
    pub fn load(context: Option<&str>, aliases: Option<&Path>) -> Result<Self, String> {
        // Validate the context even when no aliases are requested. An absent
        // context is raw-only, never an implicit wildcard or zero-context map.
        let context = context.map(parse_fingerprint).transpose()?;
        if aliases.is_some() && context.is_none() {
            return Err(format!("{ALIASES_ENV} requires a valid {CONTEXT_ENV}"));
        }
        let aliases =
            match aliases {
                Some(path) => parse_aliases(&fs::read(path).map_err(|error| {
                    format!("compatibility aliases {}: {error}", path.display())
                })?)?,
                None => BTreeMap::new(),
            };
        Ok(Self { context, aliases })
    }

    pub fn resolve(&self, scope: &str, raw: Fingerprint) -> Fingerprint {
        self.context
            .and_then(|context| self.aliases.get(&(context, scope.to_owned(), raw)).copied())
            .unwrap_or(raw)
    }

    pub fn record(&self, scope: &str, raw: Fingerprint, identity: Fingerprint) -> String {
        let record = Record {
            context: hex(self.context.unwrap_or([0; 32])),
            scope,
            raw: hex(raw),
            identity: hex(identity),
        };
        let mut line = serde_json::to_string(&record).expect("string-only compatibility record");
        line.push('\n');
        line
    }
}

pub fn parse_fingerprint(value: &str) -> Result<Fingerprint, String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(
            "compatibility fingerprints must contain exactly 64 hexadecimal digits".to_owned(),
        );
    }
    let mut digest = [0; 32];
    for (index, pair) in value.as_bytes().chunks_exact(2).enumerate() {
        let digit = |byte: u8| {
            if byte.is_ascii_digit() {
                byte - b'0'
            } else {
                byte.to_ascii_lowercase() - b'a' + 10
            }
        };
        digest[index] = digit(pair[0]) << 4 | digit(pair[1]);
    }
    Ok(digest)
}
pub fn hex(value: Fingerprint) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(64);
    for byte in value {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 15) as usize] as char);
    }
    output
}
fn parse_aliases(bytes: &[u8]) -> Result<BTreeMap<Key, Fingerprint>, String> {
    let document: Document = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid compatibility aliases: {error}"))?;
    if document.format != FORMAT {
        return Err("unsupported compatibility aliases format".to_owned());
    }
    let mut aliases = BTreeMap::new();
    for entry in document.entries {
        validate_scope(&entry.scope)?;
        let key = (
            parse_fingerprint(&entry.context)?,
            entry.scope,
            parse_fingerprint(&entry.raw)?,
        );
        let identity = parse_fingerprint(&entry.identity)?;
        if let Some(previous) = aliases.insert(key, identity) {
            return Err(if previous == identity {
                "duplicate compatibility alias"
            } else {
                "conflicting compatibility aliases"
            }
            .to_owned());
        }
    }
    // Flat canonical anchors A->A and B->A are valid. A->B with B->C is
    // forbidden, including cycles: resolution performs exactly one lookup.
    for ((context, scope, _), identity) in &aliases {
        if aliases
            .get(&(*context, scope.clone(), *identity))
            .is_some_and(|next| next != identity)
        {
            return Err("compatibility alias chains are forbidden".to_owned());
        }
    }
    Ok(aliases)
}
fn validate_scope(scope: &str) -> Result<(), String> {
    if eligible_scope(scope) {
        Ok(())
    } else {
        Err("unsupported compatibility scope".to_owned())
    }
}

pub fn eligible_scope(scope: &str) -> bool {
    if scope.len() > 2048 {
        return false;
    }
    if matches!(
        scope,
        PRODUCER_SCOPE
            | "compiler/wasm32-unknown-unknown"
            | "compiler/wasm64-unknown-unknown"
            | "recipe/package/cdk-rsx-engine-hylix-derive"
            | "recipe/package/cdk-rsx-engine-nyxus-derive"
            | "recipe/package/cdk-rsx-store-derive"
            | "recipe/package/cdk-rsx-wire"
    ) {
        return true;
    }
    let Some((caller, recipes)) = scope
        .strip_prefix("sdk/crates/")
        .and_then(|s| s.split_once(':'))
    else {
        return false;
    };
    let Some((package, relative)) = caller.split_once('/') else {
        return false;
    };
    let path_byte = |byte: u8| byte.is_ascii_alphanumeric() || b"_./-".contains(&byte);
    (package == "cdk-rsx" || package.starts_with("cdk-rsx-"))
        && relative.contains('/')
        && caller.ends_with(".rs")
        && !caller
            .split('/')
            .any(|part| matches!(part, "" | "." | ".."))
        && caller.bytes().all(path_byte)
        && recipes.split(',').all(|recipe| {
            !recipe.is_empty() && !recipe.starts_with('/') && recipe.bytes().all(path_byte)
        })
}

pub fn checkout_sdk_root<'a>(package: &'a Path, manifest: &str) -> Option<&'a Path> {
    let crates = package.parent()?;
    // Published archives carry a normalized package version.
    if crates.file_name()? != "crates"
        || !manifest
            .lines()
            .any(|line| line.trim() == "version.workspace = true")
    {
        return None;
    }
    crates.parent()
}

/// Only the physical caller location grants SDK-leaf eligibility. A caller
/// outside this SDK cannot borrow a scope by selecting an SDK file as input.
pub fn sdk_scope(
    sdk_root: &Path,
    caller: &Path,
    files: &[String],
) -> Result<Option<String>, String> {
    let root = sdk_root
        .canonicalize()
        .map_err(|error| format!("SDK source root: {error}"))?;
    let caller = caller
        .canonicalize()
        .map_err(|error| format!("policy caller: {error}"))?;
    if !caller.starts_with(root.join("crates")) {
        return Ok(None);
    }
    let relative = caller.strip_prefix(root).expect("SDK caller prefix");
    let relative = relative
        .to_str()
        .ok_or("policy caller path is not UTF-8")?
        .replace(std::path::MAIN_SEPARATOR, "/");
    let recipe = if files.is_empty() {
        "source".to_owned()
    } else {
        files.join(",")
    };
    Ok(Some(format!("sdk/{relative}:{recipe}")))
}

/// Source roots independently tied to Cargo's resolved, locked archives by the builder.
#[derive(Default)]
pub struct PackageRoots(BTreeMap<PathBuf, String>);

impl PackageRoots {
    pub fn parse(roots: Option<&str>) -> Result<Self, String> {
        let Some(roots) = roots else {
            return Ok(Self::default());
        };
        let roots: BTreeMap<PathBuf, String> = serde_json::from_str(roots)
            .map_err(|error| format!("compatibility package roots: {error}"))?;
        for (root, scope) in &roots {
            let path = Path::new(scope);
            if !root.is_absolute()
                || !path.starts_with("crates")
                || path.components().count() < 2
                || path
                    .components()
                    .any(|part| !matches!(part, std::path::Component::Normal(_)))
            {
                return Err("invalid compatibility package root or scope".to_owned());
            }
        }
        Ok(Self(roots))
    }

    pub fn owns(&self, package: &Path) -> bool {
        self.0.contains_key(package)
    }

    pub fn source_scope(
        &self,
        package: &Path,
        caller: &Path,
        files: &[String],
    ) -> Result<Option<String>, String> {
        let Some(scope) = self.0.get(package) else {
            return Ok(None);
        };
        let canonical = |path: &Path| {
            path.canonicalize()
                .map_err(|error| format!("package policy source {}: {error}", path.display()))
        };
        let caller = canonical(caller)?;
        let Ok(relative) = caller.strip_prefix(package) else {
            return Ok(None);
        };
        let parent = caller
            .parent()
            .ok_or("package policy source requires a parent")?;
        for file in files {
            if !canonical(&parent.join(file))?.starts_with(package) {
                return Ok(None);
            }
        }
        let recipe = if files.is_empty() {
            "source".to_owned()
        } else {
            files.join(",")
        };
        let relative = relative
            .to_str()
            .ok_or("package policy source path is not UTF-8")?;
        let scope = format!("sdk/{scope}/{relative}:{recipe}");
        validate_scope(&scope)?;
        Ok(Some(scope))
    }
}

/// Resolve the recipe of the code performing this build-host operation.
pub fn package_recipe(
    resolver: &Resolver,
    roots: &PackageRoots,
    package: &Path,
    name: &str,
    manifest: &str,
    raw: Fingerprint,
) -> (Fingerprint, String) {
    let scope = format!("recipe/package/{name}");
    let identity = if checkout_sdk_root(package, manifest).is_some() || roots.owns(package) {
        resolver.resolve(&scope, raw)
    } else {
        raw
    };
    (identity, resolver.record(&scope, raw, identity))
}

/// Generate the same compatibility record for source leaves, recipes and the ABI.
pub fn wasm_record(records: &str) -> String {
    format!(
        r#"#[cfg(target_family = "wasm")]
#[used(compiler)]
#[unsafe(link_section = "icp:private cdk-rsx-compatibility")]
static __CDK_RSX_COMPATIBILITY: [u8;{}] = {:?};"#,
        records.len(),
        records.as_bytes(),
    )
}

#[cfg(feature = "proc-macro")]
pub fn tracked_env(name: &str) -> Result<Option<String>, String> {
    match proc_macro::tracked::env_var(name) {
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(error) => Err(format!("compatibility environment {name}: {error}")),
    }
}

#[cfg(feature = "proc-macro")]
pub fn proc_macro_inputs() -> Result<(Resolver, PackageRoots), String> {
    let context = tracked_env(CONTEXT_ENV)?;
    let aliases = tracked_env(ALIASES_ENV)?;
    if let Some(path) = &aliases {
        proc_macro::tracked::path(Path::new(path));
    }
    Ok((
        Resolver::load(context.as_deref(), aliases.as_deref().map(Path::new))?,
        PackageRoots::parse(tracked_env(PACKAGE_ROOTS_ENV)?.as_deref())?,
    ))
}

#[cfg(feature = "proc-macro")]
pub fn emit_package_recipe(
    package: &Path,
    name: &str,
    manifest: &str,
    source: &[u8],
) -> proc_macro::TokenStream {
    let raw = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-derive-package-v1\0")
        .update_length_prefixed(name.as_bytes())
        .update_length_prefixed(manifest.as_bytes())
        .update_length_prefixed(source)
        .finalize();
    let code = match proc_macro_inputs() {
        Ok((resolver, roots)) => {
            let (identity, record) =
                package_recipe(&resolver, &roots, package, name, manifest, raw);
            format!("{{ {} {identity:?} }}", wasm_record(&record))
        }
        Err(error) => format!("compile_error!({error:?})"),
    };
    code.parse().expect("package recipe tokens")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn row(context: u8, scope: &str, raw: u8, identity: u8) -> serde_json::Value {
        json!({"context":hex([context;32]),"scope":scope,"raw":hex([raw;32]),"identity":hex([identity;32])})
    }
    fn document(entries: Vec<serde_json::Value>) -> Vec<u8> {
        serde_json::to_vec(&json!({"format":FORMAT,"entries":entries})).unwrap()
    }
    #[test]
    fn exact_context_scope_raw_and_unknowns_are_distinct() {
        let aliases = parse_aliases(&document(vec![row(1, PRODUCER_SCOPE, 2, 3)])).unwrap();
        let resolver = Resolver {
            context: Some([1; 32]),
            aliases,
        };
        assert_eq!(resolver.resolve(PRODUCER_SCOPE, [2; 32]), [3; 32]);
        assert_eq!(resolver.resolve(PRODUCER_SCOPE, [4; 32]), [4; 32]);
        assert_eq!(
            resolver.resolve("compiler/wasm64-unknown-unknown", [2; 32]),
            [2; 32]
        );
        let other = Resolver {
            context: Some([9; 32]),
            aliases: resolver.aliases.clone(),
        };
        assert_eq!(other.resolve(PRODUCER_SCOPE, [2; 32]), [2; 32]);
        let raw_only = Resolver {
            context: None,
            aliases: resolver.aliases,
        };
        assert_eq!(raw_only.resolve(PRODUCER_SCOPE, [2; 32]), [2; 32]);
        let record: serde_json::Value =
            serde_json::from_str(&raw_only.record(PRODUCER_SCOPE, [2; 32], [2; 32])).unwrap();
        assert_eq!(record["context"], hex([0; 32]));
    }
    #[test]
    fn malformed_duplicate_conflicting_wildcard_and_chained_inputs_reject() {
        assert!(parse_aliases(b"{}").is_err());
        assert!(
            parse_aliases(
                b"{\"format\":\"cdk-rsx-compat-aliases-v1\",\"format\":\"x\",\"entries\":[]}"
            )
            .is_err()
        );
        for bad in ["".to_owned(), "ab".to_owned(), "z".repeat(64)] {
            assert!(parse_fingerprint(&bad).is_err());
        }
        let mut malformed = row(1, PRODUCER_SCOPE, 2, 3);
        malformed["raw"] = json!("bad");
        assert!(parse_aliases(&document(vec![malformed])).is_err());
        let mut unknown = row(1, PRODUCER_SCOPE, 2, 3);
        unknown["evidence"] = json!("never a resolver input");
        assert!(parse_aliases(&document(vec![unknown])).is_err());
        assert!(
            parse_aliases(&document(vec![
                row(1, PRODUCER_SCOPE, 2, 3),
                row(1, PRODUCER_SCOPE, 2, 3)
            ]))
            .is_err()
        );
        assert!(
            parse_aliases(&document(vec![
                row(1, PRODUCER_SCOPE, 2, 3),
                row(1, PRODUCER_SCOPE, 2, 4)
            ]))
            .is_err()
        );
        assert!(parse_aliases(&document(vec![row(1, "compiler/*", 2, 3)])).is_err());
        assert!(
            parse_aliases(&document(vec![
                row(1, PRODUCER_SCOPE, 2, 3),
                row(1, PRODUCER_SCOPE, 3, 4)
            ]))
            .is_err()
        );
        assert!(
            parse_aliases(&document(vec![
                row(1, PRODUCER_SCOPE, 2, 3),
                row(1, PRODUCER_SCOPE, 3, 2)
            ]))
            .is_err()
        );
        assert!(
            parse_aliases(&document(vec![
                row(1, PRODUCER_SCOPE, 3, 3),
                row(1, PRODUCER_SCOPE, 2, 3)
            ]))
            .is_ok()
        );
        assert!(Resolver::load(None, Some(Path::new("not-read-without-context"))).is_err());
    }
    #[test]
    fn only_physical_sdk_callers_receive_sdk_scopes() {
        let dir = std::env::temp_dir().join(format!("cdk-rsx-compat-scope-{}", std::process::id()));
        let sdk = dir.join("sdk");
        let caller = sdk.join("crates/example/src/lib.rs");
        let app = dir.join("app/src/lib.rs");
        fs::create_dir_all(caller.parent().unwrap()).unwrap();
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::write(&caller, "pub struct S;").unwrap();
        fs::write(&app, "pub struct A;").unwrap();
        assert_eq!(
            sdk_scope(&sdk, &caller, &["lib.rs".to_owned()]).unwrap(),
            Some("sdk/crates/example/src/lib.rs:lib.rs".to_owned())
        );
        assert_eq!(
            sdk_scope(&sdk, &app, &[caller.to_string_lossy().into_owned()]).unwrap(),
            None
        );
        #[cfg(unix)]
        {
            let link = caller.parent().unwrap().join("external.rs");
            std::os::unix::fs::symlink(&app, &link).unwrap();
            assert_eq!(sdk_scope(&sdk, &link, &[]).unwrap(), None);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn archived_scopes_require_the_callers_package_and_all_its_inputs() {
        let dir =
            std::env::temp_dir().join(format!("cdk-rsx-compat-archive-{}", std::process::id()));
        let package = dir.join("vendor/cdk-rsx-wire-0.1.0");
        let caller = package.join("src/lib.rs");
        let app = dir.join("app/src/lib.rs");
        fs::create_dir_all(caller.parent().unwrap()).unwrap();
        fs::create_dir_all(app.parent().unwrap()).unwrap();
        fs::write(&caller, "pub struct S;").unwrap();
        fs::write(package.join("Cargo.toml"), "[package]").unwrap();
        fs::write(&app, "pub struct A;").unwrap();
        let roots = PackageRoots(BTreeMap::from([(
            package.clone(),
            "crates/cdk-rsx-wire".to_owned(),
        )]));
        let files = ["../Cargo.toml".to_owned()];
        let scope = "sdk/crates/cdk-rsx-wire/src/lib.rs:../Cargo.toml";
        assert_eq!(
            roots
                .source_scope(&package, &caller, &files)
                .unwrap()
                .as_deref(),
            Some(scope)
        );
        assert_eq!(
            roots
                .source_scope(app.parent().unwrap(), &caller, &files)
                .unwrap(),
            None
        );
        assert_eq!(roots.source_scope(&package, &app, &files).unwrap(), None);
        let external = ["../../../app/src/lib.rs".to_owned()];
        assert_eq!(
            roots.source_scope(&package, &caller, &external).unwrap(),
            None
        );
        let raw = [2; 32];
        let identities = parse_aliases(&document(vec![row(
            1,
            "recipe/package/cdk-rsx-store-derive",
            2,
            3,
        )]))
        .unwrap();
        let resolver = Resolver {
            context: Some([1; 32]),
            aliases: identities,
        };
        assert_eq!(
            package_recipe(&resolver, &roots, &package, "cdk-rsx-wire", "", raw).0,
            raw
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
