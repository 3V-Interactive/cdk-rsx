use std::{
    env, fs,
    path::{Path, PathBuf},
};
fn wasm_compiler() -> PathBuf {
    if let Some(path) = env::var_os("FOURQ_CLANG") {
        return path.into();
    }
    for directory in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
        let candidate = directory.join("clang");
        if !candidate.is_file() {
            continue;
        }
        let candidate = candidate.canonicalize().unwrap_or(candidate);
        if let Some(package) = candidate.parent().and_then(Path::parent) {
            if let Ok(original) = fs::read_to_string(package.join("nix-support/orig-cc")) {
                let bare = Path::new(original.trim()).join("bin/clang");
                if bare.is_file() {
                    return bare;
                }
            }
        }
        return candidate;
    }
    "clang".into()
}
fn main() {
    let target = env::var("TARGET").unwrap();
    assert!(
        !target.starts_with("wasm32"),
        "FourQ research port supports native tools and wasm64"
    );
    let base = Path::new("vendor/fourq");
    let mut build = cc::Build::new();
    build
        .std("c99")
        .opt_level(3)
        .include(base)
        .define("USE_ENDO", "true")
        .flag_if_supported("-fno-strict-aliasing")
        .flag_if_supported("-ffunction-sections")
        .flag_if_supported("-fdata-sections")
        .file("src/adapter.c");
    if target.starts_with("wasm64") {
        build
            .compiler(wasm_compiler())
            .flag("--target=wasm64-unknown-unknown")
            .flag("-ffreestanding")
            .flag("-mbulk-memory")
            .flag("-mno-multivalue")
            .include("shim");
    }
    for f in [
        "eccp2.c",
        "eccp2_core.c",
        "eccp2_no_endo.c",
        "crypto_util.c",
    ] {
        build.file(base.join(f));
    }
    build.compile("rsx_crypto_fourq_research");
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=src/adapter.c");
    println!("cargo:rerun-if-changed=shim");
    println!("cargo:rerun-if-env-changed=FOURQ_CLANG");
    println!("cargo:rerun-if-env-changed=PATH");
}
