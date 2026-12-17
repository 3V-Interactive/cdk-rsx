//! Ship the same reviewed inputs from the checkout and the packaged CLI.
use super::{Result, record};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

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
    let mut seen = std::collections::BTreeSet::new();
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
    writeln!(
        assets,
        "const STANDARDS: &[&str] = &{:?};",
        groups.keys().collect::<Vec<_>>()
    )?;
    writeln!(assets, "const STANDARD_INPUTS: &[(&str, &str, &[u8])] = &[")?;
    for (id, group) in groups {
        if !id.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            || !id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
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
        let mut names = std::collections::BTreeSet::new();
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
