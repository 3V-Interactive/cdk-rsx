//! Source qualification complements, and never replaces, physical reflection.
use cdk_rsx_compat as compatibility;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
};

fn word(hash: &mut Sha256, value: &[u8]) {
    hash.update((value.len() as u64).to_le_bytes());
    hash.update(value);
}
fn file(hash: &mut Sha256, label: &str, path: &Path) {
    word(hash, label.as_bytes());
    let mut input =
        fs::File::open(path).unwrap_or_else(|e| panic!("ABI source {}: {e}", path.display()));
    hash.update(input.metadata().unwrap().len().to_le_bytes());
    let mut buffer = [0u8; 65536];
    loop {
        let count = input.read(&mut buffer).expect("ABI source read");
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    println!("cargo:rerun-if-changed={}", path.display());
}
fn source_files(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        assert!(!kind.is_symlink(), "unqualified source symlink");
        if kind.is_dir() {
            source_files(&entry.path(), files)?;
        } else if kind.is_file() {
            files.push(entry.path());
        }
    }
    Ok(())
}
fn rustc(argument: &str) -> String {
    let compiler = env::var_os("RUSTC").expect("qualified Cargo RUSTC");
    let result = Command::new(compiler)
        .arg(argument)
        .output()
        .expect("qualified compiler facts");
    assert!(result.status.success(), "qualified compiler query failed");
    String::from_utf8(result.stdout).expect("compiler facts UTF-8")
}
fn main() {
    for name in [
        compatibility::CONTEXT_ENV,
        compatibility::ALIASES_ENV,
        compatibility::TOOLING_ENV,
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let context = match env::var(compatibility::CONTEXT_ENV) {
        Ok(value) => Some(value),
        Err(env::VarError::NotPresent) => None,
        Err(error) => panic!("compiler compatibility context: {error}"),
    };
    let aliases = env::var_os(compatibility::ALIASES_ENV).map(PathBuf::from);
    if let Some(path) = &aliases {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let resolver = compatibility::Resolver::load(context.as_deref(), aliases.as_deref())
        .unwrap_or_else(|error| panic!("compiler compatibility: {error}"));
    let compiler = PathBuf::from(env::var_os("RUSTC").expect("qualified Cargo RUSTC"));
    let sysroot = PathBuf::from(rustc("--print=sysroot").trim());
    let library = sysroot.join("lib/rustlib/src/rust/library");
    assert!(
        library.is_dir(),
        "ABI qualification requires the pinned rust-src used by -Zbuild-std"
    );
    let version = rustc("-vV");
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rerun-if-changed={}", sysroot.join("lib").display());
    let mut hash = Sha256::new();
    word(&mut hash, b"cdk-rsx-compiler-source-class-v2");
    word(&mut hash, version.as_bytes());
    // The canonical builder pins the trusted producer/build dependency closure.
    // Registry records, their paths and the resolution context stay detached.
    word(&mut hash, compatibility::TOOLING_ENV.as_bytes());
    match env::var(compatibility::TOOLING_ENV) {
        Ok(tooling) => word(
            &mut hash,
            &compatibility::parse_fingerprint(&tooling)
                .unwrap_or_else(|error| panic!("compiler tooling qualification: {error}")),
        ),
        Err(env::VarError::NotPresent) => word(&mut hash, b"unqualified"),
        Err(error) => panic!("compiler tooling qualification: {error}"),
    }
    file(&mut hash, "rustc", &compiler);
    let mut drivers: Vec<_> = fs::read_dir(sysroot.join("lib"))
        .expect("compiler library directory")
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("librustc_driver-")
                && path.extension().is_some_and(|ext| ext == "so")
        })
        .collect();
    drivers.sort();
    assert_eq!(
        drivers.len(),
        1,
        "ABI qualification requires one exact compiler driver"
    );
    file(&mut hash, "rustc-driver", &drivers[0]);
    // The pinned driver dynamically loads LLVM. Qualify that backend too,
    // including its linker script; paths themselves never enter the class.
    let mut backends: Vec<_> = fs::read_dir(sysroot.join("lib"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("libLLVM")
        })
        .collect();
    backends.sort();
    assert!(!backends.is_empty(), "missing qualified LLVM backend");
    hash.update((backends.len() as u64).to_le_bytes());
    for path in backends {
        file(
            &mut hash,
            &path.file_name().unwrap().to_string_lossy(),
            &path,
        );
    }
    let mut sources = Vec::new();
    source_files(&library, &mut sources).expect("complete pinned standard-library source");
    sources.sort();
    assert!(
        !sources.is_empty(),
        "empty standard-library source qualification"
    );
    hash.update((sources.len() as u64).to_le_bytes());
    for path in sources {
        file(
            &mut hash,
            &path.strip_prefix(&library).unwrap().to_string_lossy(),
            &path,
        );
    }
    for name in [
        "TARGET",
        "CARGO_CFG_TARGET_ARCH",
        "CARGO_CFG_TARGET_POINTER_WIDTH",
        "CARGO_CFG_TARGET_ENDIAN",
        "CARGO_CFG_TARGET_FEATURE",
        "CARGO_CFG_TARGET_HAS_ATOMIC",
        "CARGO_CFG_PANIC",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
        word(&mut hash, name.as_bytes());
        word(&mut hash, env::var(name).unwrap_or_default().as_bytes());
    }
    // Exact SDK qualification recipes, never the application executable/source.
    for name in [
        "Cargo.toml",
        "src/lib.rs",
        "src/catalog.rs",
        "src/rooted.rs",
        "src/tagged.rs",
        "build.rs",
    ] {
        file(&mut hash, name, Path::new(name));
    }
    // Cargo chooses and tracks these exact-version build dependencies. Hash
    // their recipe bytes without assuming a workspace sibling layout.
    for (owner, recipe) in [
        (
            "cdk-rsx-compat",
            [
                ("Cargo.toml", compatibility::RECIPE_MANIFEST.as_bytes()),
                ("src/lib.rs", compatibility::RECIPE_SOURCE.as_bytes()),
            ],
        ),
        (
            "cdk-rsx-memory-abi-derive",
            cdk_rsx_memory_abi_derive::__abi_recipe!(),
        ),
        ("cdk-rsx-platform", cdk_rsx_platform::profile::__ABI_RECIPE),
    ] {
        word(&mut hash, owner.as_bytes());
        for (path, bytes) in recipe {
            word(&mut hash, path.as_bytes());
            word(&mut hash, bytes);
        }
    }
    let raw: [u8; 32] = hash.finalize().into();
    let scope = format!(
        "compiler/{}",
        env::var("TARGET").expect("compiler qualification target")
    );
    let identity = resolver.resolve(&scope, raw);
    let record = resolver.record(&scope, raw, identity);
    let bytes = record.as_bytes();
    let len = bytes.len();
    let generated = format!(
        r#"pub const RAW_COMPILER_SOURCE_CLASS: [u8;32] = {raw:?};
pub const COMPILER_SOURCE_CLASS: [u8;32] = {identity:?};
#[cfg(target_family = "wasm")]
#[used(compiler)]
#[unsafe(link_section = "icp:private cdk-rsx-compatibility")]
static __CDK_RSX_COMPILER_COMPATIBILITY: [u8;{len}] = {bytes:?};
"#
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("compiler_class.rs"),
        generated,
    )
    .expect("compiled ABI qualification constants");
}
