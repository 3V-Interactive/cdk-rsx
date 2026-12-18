//! Compile the published database declaration together with private extensions.
use std::{env, fs, path::PathBuf};

fn main() {
    // Store binds the whole declaration file to the installed contract. Compile
    // that same source, and keep additional methods outside the frozen bytes.
    // The explicit path keeps the derive's include_str! on the original file.
    println!("cargo:rerun-if-changed=src/database.rs");
    let source = include_str!("src/database.rs");
    let declaration = "#[cdk_rsx_store::memory(";
    assert_eq!(source.matches(declaration).count(), 1);
    let path = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src/database.rs");
    let body = source.replacen(declaration, &format!("{declaration}source={path:?},"), 1);
    let module = format!(
        "mod database {{\n{body}\ninclude!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src/check_inserts.rs\"));\n}}\n"
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("database_module.rs"), module).unwrap();
}
