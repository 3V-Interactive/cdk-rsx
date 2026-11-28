//! Shared build-host-only resolution of explicitly qualified source identities.
//! Registry bytes and paths are inputs to resolution, never raw fingerprints.

use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

/// Package-owned recipe inputs for the build-host fingerprint producers.
#[doc(hidden)]
pub const RECIPE_MANIFEST: &str = include_str!("../Cargo.toml");
#[doc(hidden)]
pub const RECIPE_SOURCE: &str = include_str!("lib.rs");

pub const CONTEXT_ENV: &str = "CDK_RSX_COMPAT_CONTEXT";
pub const ALIASES_ENV: &str = "CDK_RSX_COMPAT_ALIASES";
pub const TOOLING_ENV: &str = "CDK_RSX_COMPAT_TOOLING";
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
    if scope.is_empty()
        || scope
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '*' | '?' | '[' | ']'))
    {
        return Err("compatibility scope must be exact, without wildcards".to_owned());
    }
    if scope == PRODUCER_SCOPE {
        return Ok(());
    }
    if let Some(target) = scope.strip_prefix("compiler/") {
        if !target.is_empty() && !target.contains('/') {
            return Ok(());
        }
    }
    if let Some(recipe) = scope.strip_prefix("sdk/crates/") {
        if let Some((caller, files)) = recipe.split_once(':') {
            if caller.ends_with(".rs")
                && !files.is_empty()
                && !Path::new(caller)
                    .components()
                    .any(|part| !matches!(part, std::path::Component::Normal(_)))
            {
                return Ok(());
            }
        }
    }
    Err("unsupported compatibility scope".to_owned())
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
}
