use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn main() {
    let mut files = vec![PathBuf::from("Cargo.toml"), PathBuf::from("build.rs")];
    files.extend(
        fs::read_dir("src")
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "rs")),
    );
    files.sort();
    println!("cargo:rerun-if-changed=src");
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-minima-source-policy-v1\0");
    for path in files {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.to_str().unwrap().as_bytes();
        let bytes = fs::read(&path).unwrap();
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name);
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    let digest: [u8; 32] = hash.finalize().into();
    fs::write(PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_policy.rs"),
        format!("/// Exact collection and storage interpretation sources.\npub const MINIMA_POLICY: [u8; 32] = {digest:?};\n")).unwrap();
}
