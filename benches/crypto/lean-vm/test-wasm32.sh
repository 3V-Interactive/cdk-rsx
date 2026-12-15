#!/usr/bin/env bash
# Run a freestanding WebAssembly verifier in Node with no host imports. Embed
# disposable public vectors in the test only. Keep the Cargo workspace clean.
set -euo pipefail
bench=$(cd "$(dirname "$0")" && pwd)
export FIXTURES
FIXTURES=$(realpath "${1:?expected a fixture directory produced with --diagnostics}")
probe=$(mktemp -d "${TMPDIR:?source tools/env.sh}/leanvm-probe.XXXXXXXX")
trap 'rm -rf -- "$probe"' EXIT
cp "$bench/Cargo.lock" "$probe/Cargo.lock"
cat > "$probe/Cargo.toml" <<TOML
[workspace]

[package]
name = "portable-test"
version = "0.1.0"
edition = "2024"

[lib]
path = "probe.rs"
crate-type = ["cdylib"]

[dependencies]
lean-vm-verifier = { path = "$bench/verifier" }
TOML
cat > "$probe/probe.rs" <<'RUST'
use lean_vm_verifier::{Error, Opening, Verifier};

#[unsafe(no_mangle)]
pub extern "C" fn verify() {
    let v = Verifier::prepare(include_bytes!(concat!(env!("FIXTURES"), "/guest.deflate"))).unwrap();
    let expected = include_bytes!(concat!(env!("FIXTURES"), "/1/expected.bin"));
    let proof = include_bytes!(concat!(env!("FIXTURES"), "/1/proof.bin"));
    let negative = include_bytes!(concat!(env!("FIXTURES"), "/false-value.bin"));
    assert_eq!(v.verify(expected, negative), Err(Error::Deferred));
    v.verify(expected, proof).unwrap();
    let mut dirty = vec![0xa5; Opening::BYTES + Opening::ALIGN];
    let offset = dirty.as_ptr().align_offset(Opening::ALIGN);
    let mut table = Opening::from_bytes(&mut dirty[offset..][..Opening::BYTES]).unwrap();
    assert_eq!(v.verify_with(expected, negative, Some(&mut table)), Err(Error::Deferred));
    assert_eq!(v.verify_with(expected, &proof[..8], Some(&mut table)), Err(Error::Shape));
    v.verify_with(expected, proof, Some(&mut table)).unwrap();
}
RUST
# Cargo prunes other members of the copied lock when adding this test root.
# Require every external package to match the benchmark's lock.
cargo metadata --manifest-path "$probe/Cargo.toml" --offline --format-version 1 >/dev/null
python3 - "$bench/Cargo.lock" "$probe/Cargo.lock" <<'PY'
import sys, tomllib
def external(path):
    with open(path, "rb") as f:
        return {(p["name"], p["version"], p["source"], p.get("checksum"))
                for p in tomllib.load(f)["package"] if "source" in p}
if external(sys.argv[2]) - external(sys.argv[1]):
    sys.exit("probe resolved dependencies outside the benchmark lock")
PY
cargo build --manifest-path "$probe/Cargo.toml" --target wasm32-unknown-unknown \
    --target-dir "$probe/target" --release --locked --offline
node --input-type=module - "$probe/target/wasm32-unknown-unknown/release/portable_test.wasm" <<'JS'
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const bytes = readFileSync(process.argv[2]);
const {instance} = await WebAssembly.instantiate(bytes, {});
instance.exports.verify();
console.log('success', createHash('sha256').update(bytes).digest('hex'),
    'linear bytes', instance.exports.memory.buffer.byteLength);
JS
