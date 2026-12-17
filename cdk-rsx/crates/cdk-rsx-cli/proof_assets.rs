//! Ship the same reviewed inputs from the checkout and the packaged CLI.
use super::{Result, record};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    default: String,
    shared: Vec<String>,
    target: BTreeMap<String, Target>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    description: String,
    include: Vec<String>,
    starter: Vec<String>,
    witness: String,
    standards: Vec<String>,
    installed: bool,
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

// Expand only against the reviewed inventory. A directory selector must never
// pick up extra files from a checkout or a staged package.
fn targets(
    assets: &mut fs::File,
    base: &Path,
    inventory: &BTreeSet<&str>,
    groups: &toml::Table,
) -> Result<()> {
    let path = "contracts/targets.toml";
    if !inventory.contains(path)
        || inventory.contains("contracts/selected-target.txt")
        || inventory
            .iter()
            .any(|label| label.starts_with("standards/"))
    {
        return Err("invalid proof target inventory".into());
    }
    let catalog: Catalog = toml::from_str(&fs::read_to_string(base.join(path))?)?;
    if !catalog.target.contains_key(&catalog.default)
        || !catalog.shared.iter().any(|file| file == path)
    {
        return Err("missing default proof target or shared catalog".into());
    }
    // The only installed runner is PocketIC. A new platform needs its own
    // runner before it can advertise installed comparisons.
    if !catalog.target.contains_key("ic")
        || catalog
            .target
            .iter()
            .any(|(id, t)| t.installed && id != "ic")
    {
        return Err("invalid IC proof target or unsupported installed runner".into());
    }
    writeln!(
        assets,
        "pub(super) const DEFAULT_TARGET: &str = {:?};",
        catalog.default
    )?;
    writeln!(assets, "pub(super) const TARGETS: &[ModelTarget] = &[")?;
    for (id, target) in catalog.target {
        let Target {
            description,
            include,
            starter,
            witness,
            standards,
            installed,
        } = target;
        if !valid_id(&id)
            || description.trim().is_empty()
            || witness == "Never"
            || !witness.starts_with("Never")
            || !witness
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || standards
                .iter()
                .enumerate()
                .any(|(i, name)| !groups.contains_key(name) || standards[..i].contains(name))
        {
            return Err(format!("invalid proof target {id:?}").into());
        }
        let mut files = BTreeSet::new();
        for selector in catalog.shared.iter().chain(&include) {
            let mut matched = false;
            for &label in inventory {
                if label == selector || (selector.ends_with('/') && label.starts_with(selector)) {
                    if !files.insert(label) {
                        return Err(format!("repeated {id} input {label:?}").into());
                    }
                    matched = true;
                }
            }
            if !matched {
                return Err(format!("unmatched {id} selector {selector:?}").into());
            }
        }
        let mut names = BTreeSet::new();
        let main = starter
            .first()
            .and_then(|s| s.strip_suffix(".tla"))
            .ok_or("missing starter model")?;
        if !starter.contains(&format!("{main}.cfg"))
            || starter.iter().any(|file| {
                !files.contains(file.as_str())
                    || !(file.ends_with(".tla") || file.ends_with(".cfg"))
                    || !names.insert(file.rsplit('/').next().unwrap().to_ascii_lowercase())
            })
        {
            return Err(format!("invalid starter files for {id}").into());
        }
        let files = files.into_iter().collect::<Vec<_>>();
        writeln!(
            assets,
            "ModelTarget {{ id: {id:?}, description: {description:?}, starter: &{starter:?}, witness: {witness:?}, standards: &{standards:?}, installed: {installed}, files: &{files:?} }},"
        )?;
    }
    writeln!(assets, "];")?;
    Ok(())
}

pub fn generate(root: &Path, hash: &mut Sha256) -> Result<()> {
    let packaged = root.join("assets/proofs");
    let base = if packaged.is_dir() {
        packaged
    } else {
        root.join("../../../verification")
    };
    let base = base.canonicalize()?;
    let input = |label: &str| -> Result<PathBuf> {
        let path = base.join(label);
        if label.is_empty()
            || !Path::new(label)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
            || !path.is_file()
            || path.canonicalize()? != path
        {
            return Err(format!("invalid verification input {label:?}").into());
        }
        Ok(path)
    };
    let inventory = "contracts/inputs.txt";
    let paths = fs::read_to_string(input(inventory)?)?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing output directory")?);
    let mut assets = fs::File::create(out.join("proof-inputs.rs"))?;
    writeln!(assets, "const PROOF_INPUTS: &[(&str, &[u8])] = &[")?;
    let mut seen = BTreeSet::new();
    for label in std::iter::once(inventory).chain(paths.lines()) {
        if !seen.insert(label) {
            return Err(format!("repeated verification input {label:?}").into());
        }
        let source = input(label)?;
        record(hash, label, &source)?;
        writeln!(assets, "({label:?}, include_bytes!({source:?})),")?;
    }
    writeln!(assets, "];")?;

    // Keep token contracts out of the default proof inputs and producer receipts.
    let catalog = "contracts/standards.toml";
    record(hash, catalog, &input(catalog)?)?;
    let groups: toml::Table = toml::from_str(&fs::read_to_string(base.join(catalog))?)?;
    targets(&mut assets, &base, &seen, &groups)?;
    writeln!(
        assets,
        "const STANDARDS: &[&str] = &{:?};",
        groups.keys().collect::<Vec<_>>()
    )?;
    writeln!(assets, "const STANDARD_INPUTS: &[(&str, &str, &[u8])] = &[")?;
    for (id, group) in groups {
        if !valid_id(&id) {
            return Err(format!("invalid model standard {id:?}").into());
        }
        let modules = group
            .get("modules")
            .and_then(toml::Value::as_table)
            .filter(|files| !files.is_empty())
            .ok_or("missing standard modules")?;
        let examples = group
            .get("examples")
            .and_then(toml::Value::as_array)
            .ok_or("missing standard examples")?;
        let mut names = BTreeSet::new();
        let mut pins = toml::Table::new();
        for (label, library) in modules
            .keys()
            .map(|name| (Some(name.as_str()), true))
            .chain(examples.iter().map(|item| (item.as_str(), false)))
        {
            let label = label.ok_or("expected standard file path")?;
            let source = input(label)?;
            let name = source
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("missing model name")?;
            if !names.insert(name.to_ascii_lowercase())
                || !(name.ends_with(".tla") || (!library && name.ends_with(".cfg")))
            {
                return Err(format!("invalid or duplicate {id} input {label:?}").into());
            }
            record(hash, label, &source)?;
            let prefix = if library {
                let review = modules[label].as_str().ok_or("missing standard review")?;
                let manifest = input(review)?;
                record(hash, review, &manifest)?;
                let reviewed: toml::Table = toml::from_str(&fs::read_to_string(manifest)?)?;
                let digest = format!("{:x}", Sha256::digest(fs::read(&source)?));
                if reviewed
                    .get("files")
                    .and_then(|v| v.get(name))
                    .and_then(toml::Value::as_str)
                    != Some(&digest)
                {
                    return Err(format!("unreviewed token module {label}").into());
                }
                pins.insert(name.to_string(), digest.into());
                ""
            } else {
                "examples/"
            };
            let relative = format!("standards/{id}/{prefix}{name}");
            writeln!(
                assets,
                "({id:?}, {relative:?}, include_bytes!({source:?})),"
            )?;
        }
        let pin_file = format!("standards/{id}/modules.toml");
        let text = toml::to_string(&pins)?;
        writeln!(assets, "({id:?}, {pin_file:?}, {text:?}.as_bytes()),")?;
    }
    writeln!(assets, "];")?;
    Ok(())
}
