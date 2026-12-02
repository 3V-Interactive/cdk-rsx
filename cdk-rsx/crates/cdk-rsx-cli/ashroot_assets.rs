//! Embed the original, versioned Ashroot fixture without maintaining a copy.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn generate(root: &Path) -> io::Result<()> {
    let packaged = root.join("templates/ashroot/fixture");
    let checkout = root.join("../../../tests");
    let (fixture, manifest, scenario) = if packaged.is_dir() {
        (
            packaged.clone(),
            packaged.join("Cargo.toml.in"),
            packaged.join("rehearse.mjs"),
        )
    } else {
        let fixture = checkout.join("canisters/ashroot-probe");
        (
            fixture.clone(),
            fixture.join("Cargo.toml"),
            checkout.join("pocketic/ashroot-scenario.mjs"),
        )
    };
    if !manifest.is_file() || !scenario.is_file() {
        return Err(io::Error::other(
            "missing Ashroot fixture; stage the CLI with tests/tools/rehearse-packaged-sdk.py before packaging",
        ));
    }
    let dir =
        PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("missing OUT_DIR"))?);
    let mut out = fs::File::create(dir.join("ashroot-template.rs"))?;
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", scenario.display());
    writeln!(
        out,
        "const MANIFEST: &str = include_str!({:?});",
        manifest.canonicalize()?
    )?;
    writeln!(
        out,
        "const SCENARIO: &[u8] = include_bytes!({:?});",
        scenario.canonicalize()?
    )?;
    writeln!(out, "const SOURCES: &[(&str, &[u8])] = &[")?;
    files(&fixture, &fixture.join("src"), &mut out)?;
    writeln!(out, "];\n")
}

fn files(root: &Path, dir: &Path, out: &mut fs::File) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            files(root, &path, out)?;
        } else if kind.is_file() {
            let relative = path.strip_prefix(root).map_err(io::Error::other)?;
            writeln!(
                out,
                "({relative:?}, include_bytes!({:?})),",
                path.canonicalize()?
            )?;
        } else {
            return Err(io::Error::other(format!(
                "non-regular Ashroot fixture input {}",
                path.display()
            )));
        }
    }
    Ok(())
}
