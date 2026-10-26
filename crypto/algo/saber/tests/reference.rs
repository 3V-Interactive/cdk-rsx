#![cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
use cdk_rsx_crypto_saber::{self as kem, polynomial::BACKENDS};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn oracle(l: usize, input: &[u8]) -> Vec<u8> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let build = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest.join("target"))
        .join(format!("saber-c-oracle-l{l}"));
    fs::create_dir_all(&build).unwrap();
    for file in fs::read_dir(manifest.join("tests/oracle")).unwrap() {
        let file = file.unwrap();
        if file.file_type().unwrap().is_file() {
            fs::copy(file.path(), build.join(file.file_name())).unwrap();
        }
    }
    let params = fs::read_to_string(build.join("SABER_params.h"))
        .unwrap()
        .replace("#define SABER_L 3", &format!("#define SABER_L {l}"));
    fs::write(build.join("SABER_params.h"), params).unwrap();
    let sources = [
        "pack_unpack.c",
        "poly.c",
        "fips202.c",
        "verify.c",
        "cbd.c",
        "SABER_indcpa.c",
        "kem.c",
        "driver.c",
    ];
    let binary = build.join("oracle");
    let output = Command::new("cc")
        .current_dir(&build)
        .args(["-std=c99", "-O2", "-fno-strict-aliasing"])
        .args(sources)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("native C compiler for independent oracle");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Concurrent write avoids deadlock when the complete 100-record reply fills stdout.
    let mut stdin = child.stdin.take().unwrap();
    let input = input.to_owned();
    let writer = std::thread::spawn(move || stdin.write_all(&input).unwrap());
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}
fn entropy(seed: u64) -> [u8; 128] {
    let mut x = seed;
    core::array::from_fn(|_| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as u8
    })
}
#[test]
fn official_c_reference_matches_exact100_seed_records_and_implicit_rejection() {
    let inputs: Vec<_> = (0..100).map(|i| entropy(0x65c8394711 + i)).collect();
    let flat: Vec<_> = inputs.iter().flatten().copied().collect();
    macro_rules! check {
        ($module:ident,$l:literal) => {
            let bytes = oracle($l, &flat);
            let width = kem::$module::PUBLIC_KEY_BYTES
                + kem::$module::SECRET_KEY_BYTES
                + kem::$module::CIPHERTEXT_BYTES
                + 128;
            assert_eq!(bytes.len(), 100 * width);
            for (index, (entropy, expected)) in
                inputs.iter().zip(bytes.chunks_exact(width)).enumerate()
            {
                for backend in BACKENDS {
                    let pair = kem::$module::keygen_from_seeds(
                        entropy[..32].try_into().unwrap(),
                        entropy[32..64].try_into().unwrap(),
                        entropy[64..96].try_into().unwrap(),
                        backend,
                    );
                    let (ct, ss) = pair
                        .public
                        .encapsulate_from_seed(entropy[96..].try_into().unwrap(), backend);
                    let mut pos = 0;
                    macro_rules! field {
                        ($actual:expr,$n:expr) => {{
                            let n = $n;
                            assert_eq!(
                                $actual,
                                &expected[pos..pos + n],
                                "record{index} backend{backend:?}"
                            );
                            pos += n;
                        }};
                    }
                    field!(
                        pair.public.as_bytes().as_slice(),
                        kem::$module::PUBLIC_KEY_BYTES
                    );
                    field!(
                        pair.secret.as_bytes().as_slice(),
                        kem::$module::SECRET_KEY_BYTES
                    );
                    field!(ct.as_bytes().as_slice(), kem::$module::CIPHERTEXT_BYTES);
                    field!(ss.as_bytes().as_slice(), 32);
                    field!(
                        pair.secret.decapsulate(&ct, backend).as_bytes().as_slice(),
                        32
                    );
                    for (offset, mask) in [(0, 1), (kem::$module::CIPHERTEXT_BYTES - 1, 128)] {
                        let mut bad = *ct.as_bytes();
                        bad[offset] ^= mask;
                        let bad = kem::$module::Ciphertext::from_bytes(&bad).unwrap();
                        field!(
                            pair.secret.decapsulate(&bad, backend).as_bytes().as_slice(),
                            32
                        );
                    }
                    assert_eq!(pos, width);
                }
            }
        };
    }
    check!(lightsaber, 2);
    check!(saber, 3);
}
