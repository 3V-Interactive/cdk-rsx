//! Compile-time package source policy with explicit compiler dependencies.
//!
//! This host-only macro emits a 32-byte literal, without runtime hashing or
//! absolute paths. The implementation deliberately lives in this single file;
//! its own manifest and this complete implementation are hashed as input too.
//!
//! Use the pinned SDK compiler and content fingerprints. That compiler cannot
//! checksum a tracked directory, so the tracked `src` directory conservatively
//! recompiles each consumer even when unchanged. This is intentional: omitting
//! it would miss additions to unreferenced subdirectories. The host macro crate
//! itself remains cacheable. There is no runtime hashing or source enumeration.
#![feature(proc_macro_tracked_path)]

extern crate proc_macro;

use proc_macro::{Span, TokenStream};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

const DOMAIN: &[u8] = b"cdk-rsx-package-source-policy-v1\0";
const IMPLEMENTATION_MANIFEST: &[u8] = include_bytes!("../Cargo.toml");
const IMPLEMENTATION_SOURCE: &[u8] = include_bytes!("lib.rs");

struct Input {
    name: String,
    bytes: Vec<u8>,
}

/// Hash the caller's Cargo.toml and every recursive src/**/*.rs source, together
/// with this macro's manifest and single-file implementation. All names in the
/// digest are relative and explicitly namespaced; directory paths are compiler
/// dependencies for discovering source additions and removals.
#[proc_macro]
pub fn package_source_policy(arguments: TokenStream) -> TokenStream {
    let result = if arguments.is_empty() {
        expand()
    } else {
        Err("package_source_policy! takes no arguments".to_owned())
    };
    match result {
        Ok(digest) => format!("{digest:?}").parse().expect("digest literal"),
        Err(message) => format!("compile_error!({message:?})")
            .parse()
            .expect("error literal"),
    }
}

fn expand() -> Result<[u8; 32], String> {
    let caller = Span::call_site()
        .local_file()
        .ok_or_else(|| "source policy requires a local caller source file".to_owned())?;
    let root = caller
        .ancestors()
        .skip(1)
        .find(|directory| directory.join("Cargo.toml").is_file())
        .ok_or_else(|| "source policy cannot locate the caller package manifest".to_owned())?;
    // One directory dependency intentionally forces complete enumeration under
    // the pinned content-fingerprint compiler (see the crate documentation).
    // Keep the individual file dependencies too: every read is explicit.
    let source = root.join("src");
    proc_macro::tracked::path(&source);
    let manifest = root.join("Cargo.toml");
    proc_macro::tracked::path(&manifest);
    let mut inputs = vec![
        Input {
            name: "implementation/Cargo.toml".to_owned(),
            bytes: IMPLEMENTATION_MANIFEST.to_vec(),
        },
        Input {
            name: "implementation/src/lib.rs".to_owned(),
            bytes: IMPLEMENTATION_SOURCE.to_vec(),
        },
        Input {
            name: "package/Cargo.toml".to_owned(),
            bytes: read(&manifest, "package/Cargo.toml")?,
        },
    ];
    collect_sources(root, &source, &mut inputs)?;
    digest(inputs)
}

fn collect_sources(root: &Path, directory: &Path, inputs: &mut Vec<Input>) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot enumerate package source directory: {error}"))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("cannot inspect package source entry: {error}"))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| format!("cannot inspect source file type: {error}"))?;
        if kind.is_symlink() {
            return Err("source policy does not follow symlinks inside src".to_owned());
        }
        if kind.is_dir() {
            collect_sources(root, &path, inputs)?;
        } else if kind.is_file() && path.extension().is_some_and(|extension| extension == "rs") {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| "source path escaped package root")?;
            let name = relative_name(relative)?;
            proc_macro::tracked::path(&path);
            inputs.push(Input {
                bytes: read(&path, &name)?,
                name,
            });
        }
    }
    Ok(())
}

fn relative_name(path: &Path) -> Result<String, String> {
    let mut name = String::from("package");
    for component in path.components() {
        let std::path::Component::Normal(part) = component else {
            return Err("source policy requires normal relative path components".to_owned());
        };
        name.push('/');
        name.push_str(part.to_str().ok_or("source policy requires UTF-8 paths")?);
    }
    Ok(name)
}

fn read(path: &PathBuf, name: &str) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("cannot read source policy input {name}: {error}"))
}

fn digest(mut inputs: Vec<Input>) -> Result<[u8; 32], String> {
    inputs.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    if inputs.windows(2).any(|pair| pair[0].name == pair[1].name) {
        return Err("duplicate source policy input name".to_owned());
    }
    let mut hash = Sha256::new();
    hash.update(DOMAIN);
    for input in inputs {
        hash.update((input.name.len() as u64).to_le_bytes());
        hash.update(input.name.as_bytes());
        hash.update((input.bytes.len() as u64).to_le_bytes());
        hash.update(input.bytes);
    }
    Ok(hash.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, bytes: &[u8]) -> Input {
        Input {
            name: name.to_owned(),
            bytes: bytes.to_vec(),
        }
    }

    #[test]
    fn sorting_is_canonical_and_path_content_boundaries_are_framed() {
        let forward = digest(vec![input("a", b"bc"), input("d", b"e")]).unwrap();
        let reverse = digest(vec![input("d", b"e"), input("a", b"bc")]).unwrap();
        assert_eq!(forward, reverse);
        assert_ne!(
            digest(vec![input("a", b"bc")]).unwrap(),
            digest(vec![input("ab", b"c")]).unwrap()
        );
        assert_ne!(
            digest(vec![input("a", b"bc")]).unwrap(),
            digest(vec![input("a", b"bd")]).unwrap()
        );
        assert!(digest(vec![input("a", b"x"), input("a", b"y")]).is_err());
    }

    #[test]
    fn input_names_are_relative_portable_and_namespaced() {
        assert_eq!(
            relative_name(Path::new("src/graph/algorithms.rs")).unwrap(),
            "package/src/graph/algorithms.rs"
        );
        assert!(relative_name(Path::new("/src/lib.rs")).is_err());
        assert!(relative_name(Path::new("../src/lib.rs")).is_err());
    }
}
