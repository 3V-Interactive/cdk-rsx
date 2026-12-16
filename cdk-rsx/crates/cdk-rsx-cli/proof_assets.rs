//! Ship the same reviewed inputs from the checkout and the packaged CLI.
use super::{Result, record};
use sha2::Sha256;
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
    let inventory = "contracts/inputs.txt";
    let paths = fs::read_to_string(base.join(inventory))?;
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing output directory")?);
    let mut assets = fs::File::create(out.join("proof-inputs.rs"))?;
    writeln!(assets, "const PROOF_INPUTS: &[(&str, &[u8])] = &[")?;
    let mut seen = std::collections::BTreeSet::new();
    for label in std::iter::once(inventory).chain(paths.lines()) {
        if label.is_empty()
            || !seen.insert(label)
            || !Path::new(label)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        {
            return Err(format!("invalid verification input {label:?}").into());
        }
        let source = base.join(label).canonicalize()?;
        record(hash, label, &source)?;
        writeln!(assets, "({label:?}, include_bytes!({source:?})),")?;
    }
    writeln!(assets, "];")?;
    Ok(())
}
