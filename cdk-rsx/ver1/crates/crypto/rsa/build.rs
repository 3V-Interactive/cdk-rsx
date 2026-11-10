use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn wasm_compiler() -> PathBuf {
    if let Some(path) = env::var_os("RSA_CLANG") {
        return path.into();
    }
    for directory in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
        let candidate = directory.join("clang");
        if !candidate.is_file() {
            continue;
        }
        let candidate = candidate.canonicalize().unwrap_or(candidate);
        // Nix host wrappers inject host-only flags. Use their declared original
        // compiler for the explicit freestanding Wasm target.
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
    let target = env::var("TARGET").expect("Cargo target");
    assert!(
        !target.starts_with("wasm32"),
        "this crate targets native tools and IC wasm64"
    );
    let vendor = Path::new("vendor/bearssl");
    let mut build = cc::Build::new();
    build
        .std("c99")
        .opt_level(3)
        .include(vendor.join("inc"))
        .include(vendor.join("src"))
        .flag_if_supported("-fno-strict-aliasing")
        .flag_if_supported("-ffunction-sections")
        .flag_if_supported("-fdata-sections")
        .file("src/baseline.c")
        .file("src/optimized.c")
        .file("src/montmul.c")
        .file("src/public.c")
        .file("src/compact.c")
        .file("src/public_montmul.c");
    if target.starts_with("wasm64") {
        build.compiler(wasm_compiler());
        build
            .flag("--target=wasm64-unknown-unknown")
            .flag("-ffreestanding")
            .flag("-mbulk-memory")
            .flag("-mno-multivalue")
            .include("shim");
    }
    for name in [
        "i31_decode",
        "i31_encode",
        "i31_bitlen",
        "i31_decmod",
        "i31_tmont",
        "i31_fmont",
        "i31_montmul",
        "i31_sub",
        "i31_muladd",
        "i31_ninv31",
        "i31_add",
        "i32_div32",
    ] {
        build.file(vendor.join(format!("src/int/{name}.c")));
    }
    for name in [
        "src/hash/sha2small.c",
        "src/codec/dec32be.c",
        "src/codec/enc32be.c",
    ] {
        build.file(vendor.join(name));
    }
    build.compile("rsx_crypto_rsa_public");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=shim");
    println!("cargo:rerun-if-env-changed=RSA_CLANG");
    println!("cargo:rerun-if-env-changed=PATH");
}
