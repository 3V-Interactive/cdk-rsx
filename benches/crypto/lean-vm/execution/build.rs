//! Compile the pinned verifier with local substitutions. Keep the original
//! crate intact as the prover's verifier and as a separate test oracle.
use sha3::{Digest, Sha3_256};
use std::{env, fs, path::PathBuf, process::Command};

const REV: &str = "05d8a464e96ee79132fdfc3ca9323ea6b427f76f";
const SOURCES: &str = "2b8fa97b0ca6ef832f13b6cc2907697d333faa9a02ff61f59afada6010041632";

fn upstream() -> PathBuf {
    // Ask Cargo for the dependency's actual location. This also handles
    // different Cargo homes without guessing cache layout or fetching code.
    let output = Command::new(env::var_os("CARGO").unwrap())
        .args(["metadata", "--locked", "--offline", "--format-version", "1"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let source = format!("git+https://github.com/leanEthereum/leanVM.git?rev={REV}#{REV}");
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "verifier" && p["source"] == source)
        .expect("pinned leanVM verifier missing");
    let manifest = PathBuf::from(package["manifest_path"].as_str().unwrap());
    manifest.parent().unwrap().to_path_buf()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/prepared.rs");
    let root = upstream();
    let src = root.join("src");
    println!("cargo:rerun-if-changed={}", src.display());
    let mut files = fs::read_dir(src)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect::<Vec<_>>();
    let model = root.join("tests/support/keccak_model.rs");
    println!("cargo:rerun-if-changed={}", model.display());
    files.push(model);
    files.sort();
    let mut hash = Sha3_256::new();
    let sources: Vec<_> = files
        .iter()
        .map(|path| {
            let name = path
                .strip_prefix(&root)
                .unwrap()
                .to_str()
                .unwrap()
                .replace('\\', "/");
            let data = fs::read_to_string(path).unwrap();
            hash.update(&name);
            hash.update([0]);
            hash.update((data.len() as u64).to_le_bytes());
            hash.update(&data);
            (name, data)
        })
        .collect();
    assert_eq!(
        format!("{:x}", hash.finalize()),
        SOURCES,
        "unexpected verifier source"
    );

    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::create_dir_all(out.join("src")).unwrap();
    fs::create_dir_all(out.join("tests/support")).unwrap();
    for (name, mut data) in sources {
        match name.as_str() {
            // include! cannot contain inner doc comments or crate attributes.
            // Our crate root retains the original forbid(unsafe_code).
            "src/lib.rs" => {
                data = data.split_off(data.find("mod bus;").unwrap());
                // Thread an optional loan to the existing checked opening.
                // Preserve both upstream entry points and their checked flags.
                for (from, to) in [
                    (
                        "proof: &[u8], checked: bool)",
                        "proof: &[u8], checked: bool, scratch: Option<&mut Opening<'_>>)",
                    ),
                    ("proof, true)", "proof, true, None)"),
                    ("proof, false)", "proof, false, None)"),
                    (
                        "layout.bytecode.evaluate(&bus.bytecode_point)?",
                        "layout.bytecode.evaluate_with(&bus.bytecode_point, scratch)?",
                    ),
                ] {
                    assert_eq!(data.matches(from).count(), 1);
                    data = data.replace(from, to);
                }
            }
            "src/hash.rs" => {
                let permutation =
                    data.find("pub fn keccak_f(").unwrap()..data.find("fn xor_block(").unwrap();
                data.replace_range(permutation, "pub use ::keccak::f1600 as keccak_f;\n\n");
            }
            // The grouped dot product uses the same multiplication primitive.
            "src/field.rs" => {
                let pos = data.find("const fn clmul_low(").unwrap();
                data.insert_str(pos, "pub(crate) ");
            }
            "src/bytecode.rs" => {
                // Keep the entire instruction encoding predicate and tests.
                let validation = data
                    .find("fn is_valid_encoding_of_a_leanisa_program(")
                    .unwrap();
                data.replace_range(..validation, include_str!("src/prepared.rs"));
            }
            _ => {}
        }
        fs::write(out.join(name), data).unwrap();
    }
}
