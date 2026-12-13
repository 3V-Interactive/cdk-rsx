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
    println!("cargo:rerun-if-changed=src/frontier.rs");
    println!("cargo:rerun-if-changed=src/transpose.rs");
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
                    ("fn walk(", "fn walk<'a>("),
                    (
                        "proof: &[u8], checked: bool)",
                        "proof: &'a [u8], checked: bool, mut scratch: Option<Opening<'a>>, record: bool)",
                    ),
                    ("proof, true)", "proof, true, None, true)"),
                    ("proof, false)", "proof, false, None, true)"),
                    (
                        "bytecode.fiat_shamir_iv, public_input, checked);",
                        "bytecode.fiat_shamir_iv, public_input, checked); if !record { transcript.frontier = scratch.take(); }",
                    ),
                    (
                        "layout.bytecode.evaluate(&bus.bytecode_point)?",
                        "layout.bytecode.evaluate_with(&bus.bytecode_point, transcript.frontier.as_mut().or(scratch.as_mut()))?",
                    ),
                ] {
                    assert_eq!(data.matches(from).count(), 1);
                    data = data.replace(from, to);
                }
            }
            "src/transcript.rs" => {
                for (from, to) in [
                    (
                        "    read: Read,",
                        "    read: Read, pub(crate) frontier: Option<crate::Opening<'a>>, scalars: usize,",
                    ),
                    (
                        "read: Read::default(),",
                        "read: Read::default(), frontier: None, scalars: 0,",
                    ),
                    ("self.read.scalars.len()", "self.scalars"),
                    (
                        "self.read.scalars.push(value);",
                        "self.scalars += 1; if self.frontier.is_none() { self.read.scalars.push(value); }",
                    ),
                ] {
                    assert_eq!(data.matches(from).count(), 1);
                    data = data.replace(from, to);
                }
                data.push_str(include_str!("src/frontier.rs"));
            }
            "src/whir.rs" => {
                // Both the terminal and non-terminal folds use exactly the
                // original lane conversion and order, including duplicates.
                for (from, to, count) in [
                    ("transcript.merkle(", "transcript.rows(", 2),
                    ("(&query, row)", "(i, &query)", 2),
                    ("queries.iter().zip(words)", "queries.iter().enumerate()", 2),
                    ("lanes_of(&row)", "words.lanes(i, query, lanes_of)", 2),
                ] {
                    assert_eq!(data.matches(from).count(), count);
                    data = data.replace(from, to);
                }
            }
            "src/keccak.rs" => {
                let product = "let weights: Vec<E> = (0..BITS).map(|j| lane_weights[j / 64] * eq_z[j % 64]).collect();";
                let transpose = "weights: linear_transpose(&weights),";
                assert_eq!(data.matches(product).count(), 1);
                assert_eq!(data.matches(transpose).count(), 1);
                data = data.replace(product, "").replace(
                    transpose,
                    &format!(
                        "weights: match transcript.frontier.as_mut() {{
                        Some(table) => transpose_in(table, &lane_weights, &eq_z),
                        None => {{ {product} linear_transpose(&weights) }},
                    }},"
                    ),
                );
                data.push_str(include_str!("src/transpose.rs"));
            }
            "src/layout.rs" => {
                // Instruction definitions depend only on the pinned protocol.
                // Borrow their immutable flush tuples from the prepared guest.
                // Count-column tuples are still materialized for this layout.
                for (from, to, count) in [
                    (
                        "pub struct Table {",
                        "#[derive(Clone, Debug)] pub struct Table {",
                        1,
                    ),
                    ("pub tables: Vec<Table>", "pub tables: &'a [Table]", 1),
                    (
                        "let tables = tables();\n    let [push, pull, count]",
                        "let tables = &bytecode.tables;\n    let [push, pull, count]",
                        1,
                    ),
                    ("pub struct BusBlock {", "pub struct BusBlock<'a> {", 1),
                    (
                        "pub coordinates: Vec<Form>",
                        "pub coordinates: std::borrow::Cow<'a, [Form]>",
                        1,
                    ),
                    ("Vec<BusBlock>", "Vec<BusBlock<'a>>", 4),
                    (
                        "fn table_bus_blocks(tables: &[Table]",
                        "fn table_bus_blocks<'a>(tables: &'a [Table]",
                        1,
                    ),
                    (
                        "|coordinates: &Vec<Form>|",
                        "|coordinates: std::borrow::Cow<'a, [Form]>|",
                        1,
                    ),
                    ("coordinates: coordinates.clone(),", "coordinates,", 1),
                    (
                        ".iter().map(block)",
                        ".iter().map(|tuple| block(std::borrow::Cow::Borrowed(tuple)))",
                        2,
                    ),
                    (
                        "block(&vec![col(local, 0)])",
                        "block(std::borrow::Cow::Owned(vec![col(local, 0)]))",
                        1,
                    ),
                    // Extend the temporary table's lifetime in the pinned test.
                    (
                        "let [push, pull, count] = table_bus_blocks(&tables(),",
                        "let defs = tables(); let [push, pull, count] = table_bus_blocks(&defs,",
                        1,
                    ),
                ] {
                    assert_eq!(data.matches(from).count(), count, "{from}");
                    data = data.replace(from, to);
                }
            }
            "src/bus.rs" => {
                assert_eq!(data.matches("&'a [BusBlock]").count(), 1);
                data = data.replace("&'a [BusBlock]", "&'a [BusBlock<'a>]");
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
