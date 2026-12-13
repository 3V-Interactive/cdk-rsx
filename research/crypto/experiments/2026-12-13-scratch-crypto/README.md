# Caller-owned verification storage on Wasm

13 December 2026. **A borrowed ML-DSA-44 key and workspace kept the observed
Wasm stack below 1.5 KiB** on both target widths. The paired leanSPHINCS
workspace removed 640 bytes of stack depth. These are isolated verification
calls. Only an installed update can establish the cost of clearing the
workspace, committed delta, page charges and end-to-end instructions.

## Storage and lifetime

Both crates expose `with_workspace(&mut [u8], |work| ...)` and return
`Option<R>`. Short or misaligned prefixes return `None` before the callback
or any writes. Larger slices leave the suffix alone. Initial bytes can have
any values. The closure cannot return the workspace borrow. The owner
chooses the baseline and cleanup policy and can clear once after a batch.
The crypto libraries have no allocator or IC dependency.

| Crate | Bytes | Alignment on both targets | Use inside the closure |
| --- | ---: | ---: | --- |
| [ML-DSA](../../../../cdk-rsx/crates/crypto/mldsa/README.md#borrow-initialized-bytes-for-a-batch) | 28,736 | 8 | `prepare_paired(&public)` or `prepare_paired_bytes(&encoded)`, then `verify(message, context, signature)` |
| [leanSPHINCS](../../../../cdk-rsx/crates/crypto/lean-sphincs/README.md#verify) | 648 | 1 | `verify_bytes_paired(key, message, signature)` |

ML-DSA uses one 20,544-byte prepared key and 8,192 bytes of scratch. The
two 840-byte SHAKE128 streams temporarily occupy the row accumulator
starting at offset 26,688. Preparation replaces every matrix entry, all
four transformed public polynomials and the 64-byte SHAKE256 digest.
Verification returns false before preparation in each scope. No verdict is
cached. The two [checked casts](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/workspace.rs)
rely on exclusive borrows, checked size and alignment, padding-free C layouts
and arrays of unsigned integers. The 648-byte leanSPHINCS node view uses
safe slice grouping. Neither path processes signing keys.

The SIMD workspace defers canonical reduction of the four responses and
the challenge until the row products. These transforms are below 17q.
Matrix and public key entries remain below q, so adding 17q² before
subtracting the challenge product keeps the sum in [0, 85q²). This bound
is below 2³²q, so one Montgomery reduction suffices. The [SIMD tests](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/simd128/tests.rs)
check the bound and residue on every basis vector and verify the row
equation after adding 16q to the response and challenge inputs.

## Results

Each row uses the same module and records as the other paths for that
scheme and width. `control` calls the ordinary paired API with local storage.
`scoped` uses the caller's workspace. ML-DSA `borrowed` additionally reads
the exact 1,312-byte public encoding directly. The ML-DSA measurements
cover 32 distinct OpenSSL signatures. The leanSPHINCS measurements cover
the pinned known answer. Fuel is the median across valid records, in
Wasmtime 43.0.0 units. Stack depth and write span are maxima in bytes.

| Scheme | Width | Path | Stack depth | Write span | Fuel |
| --- | ---: | --- | ---: | ---: | ---: |
| ML-DSA | 64 | control | 45,664 | 45,648 | 903,524.5 |
| ML-DSA | 64 | scoped | 2,816 | 2,800 | 898,819.5 |
| ML-DSA | 64 | borrowed | 1,504 | 1,488 | 898,803.5 |
| ML-DSA | 32 | control | 45,632 | 45,616 | 901,833.5 |
| ML-DSA | 32 | scoped | 2,800 | 2,784 | 898,167.5 |
| ML-DSA | 32 | borrowed | 1,488 | 1,472 | 898,149.5 |
| leanSPHINCS | 64 | control | 2,208 | 2,208 | 4,805,288 |
| leanSPHINCS | 64 | scoped | 1,568 | 1,568 | 4,805,284 |
| leanSPHINCS | 32 | control | 2,176 | 2,176 | 4,804,540 |
| leanSPHINCS | 32 | scoped | 1,536 | 1,536 | 4,804,536 |

The unmodified modules supplied fuel and write spans. The host filled
the whole linear stack with 0xa5 before each valid call and scanned it
afterward. The span starts at the lowest changed byte and ends at the
initial stack pointer. Stores that restore the marker are invisible. A
second, instrumented copy recorded the minimum stack pointer. These
observations exclude the host engine stack and make no worst-case claim.

WABT 1.0.36 disassembly shows a 16-byte top frame for ML-DSA `borrowed` and
a 1,328-byte frame for `scoped`. Preparation reserves 208 bytes. The
verifier receives the two addresses at offsets 0 and 20,544 in caller
memory. There is no full prepared-key or scratch copy in either entry.
The leanSPHINCS wrapper's frame falls from 688 to 48 bytes and drops
the 648-byte local fill. The ML-DSA control still copies a full key in
the optimized module. Its frame depends on inlining and which other
exports are linked. The table compares functions in the final images,
without treating an older source or the installed benchmark as identical.

Two additional leanSPHINCS candidates were dropped. Replacing the
multipart hashes with the SDK scalar sponge reduced scoped write span
to 1,120/1,088 bytes on wasm64/32 but raised fuel to 4,831,534/4,833,476.
Specialized padding for the message, codewords and long node inputs
reached 992/976 bytes and 4,801,946/4,801,245 fuel. The saving of about
0.07% on one signature did not justify maintaining more padding code.

## Qualification and reproduction

The unified base was `c065dfbfa508bdecedf2345ef0b2d395d426e13a`. The
workspace API landed at `762b5c5116cfb7f3722e12745adaec3963713ce8` and
the ML-DSA changes at `d2697c58c8822e3e60c8e45ab64b0a21e412fa6f`.
The [ML-DSA](../../../../cdk-rsx/crates/crypto/mldsa/examples/mldsa_workspace.rs)
and [leanSPHINCS](../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_workspace.rs)
probes are at `8f97b6cd7fd3c0c22e9296befbf484eafecc4d2d`. The complete
`cdk-rsx` Git tree is `a5182757e6beedc3749e02cf7671d490e2766d61`.
Its Cargo lock SHA-256 is `13650003e95f46cabd9e29cd29b76923745d572dec931387ce412bfdc3b7ac1c`.
Rustc `7df81381d027710708209f36b98d11b1c88f8d2e` used release thin LTO,
one codegen unit, source-built std and the SDK target flags with SIMD128.
Absolute registry paths in panic data can change binary hashes on relocation.

| Probe | Bytes | SHA-256 |
| --- | ---: | --- |
| ML-DSA wasm64 | 64,369 | `e0fc931af19a4163b55ff5f9b265bb1df28954929eff85894f19256f0a78d113` |
| ML-DSA wasm32 | 59,786 | `0cf68287342331a53eb44c986769eba045a5d746c7e1bb339348431f3119c9cf` |
| leanSPHINCS wasm64 | 46,327 | `973d33ec03cf8704717d96ecdab9ee815287bfcde356f69746983645e8b611f9` |
| leanSPHINCS wasm32 | 42,599 | `5c0b11fbe23d446c2e2967356d48d0d7858cc33a21e667a9e9f0ffdffa9e26e6` |

Both default and all-feature native release runs passed 25 tests and two
compile-fail doctests. On each Wasm target all three test binaries
returned zero from `main(0, 0)`. Tests include arbitrary initialized
storage, adjacent canaries, malformed lengths and encodings, key changes,
early and late failures, recovery, NIST vectors and the adversarial WOTS+C
sums. Strict-provenance Miri passed the focused prepared-key comparison
and initialized-byte readback. The longer Miri run against the superseded
first implementation was stopped. Native and Wasm runs covered that
key-replacement sequence on the final source. These checks do not
establish side-channel resistance or provide a cryptographic audit.

Run from the repository root with the pinned compiler, rust-src, Miri,
an offline Cargo home, OpenSSL 3.6.5, WABT and Python with
`wasmtime==43.0.0`. Keep the temporary directories private.

```bash
set -euo pipefail
mkdir -p tmp
export P=$(mktemp -d "$PWD/tmp/crypto-workspace.XXXXXXXX")
export CARGO_TARGET_DIR="$P/target" TMPDIR="$P/temp"
source tools/env.sh
crates=(-p cdk-rsx-crypto-mldsa -p cdk-rsx-crypto-lean-sphincs)
args=(--locked --offline "${crates[@]}")
(
  cd cdk-rsx
  cargo metadata --format-version 1 --offline --locked >/dev/null
  cargo test "${args[@]}" --release
  cargo test "${args[@]}" --release --all-features
  cargo clippy "${args[@]}" --all-targets --all-features --no-deps -- -D warnings
  MIRIFLAGS=-Zmiri-strict-provenance cargo miri test --locked --offline \
    -p cdk-rsx-crypto-mldsa --lib initialized_storage_matches_the_prepared_key
  for bits in 64 32; do
    target="wasm$bits-unknown-unknown"
    opts=("${args[@]}" --target "$target" --release --all-features)
    cargo build "${opts[@]}" -Zbuild-std=std,panic_abort \
      --example mldsa_workspace --example lean_workspace
    cargo test "${opts[@]}" -Zbuild-std=std,panic_abort,test \
      --no-run --lib --test verify --message-format json > "$P/tests$bits.jsonl"
  done
)
```

For ML-DSA, use the public test seed consisting of byte `i` repeated
32 times and byte `128+i` repeated 36 times as the message, for `i=0..31`.
OpenSSL deterministic signing with an empty context produced corpus SHA-256
`eab72b6cd0a10ab878ee0e688e277b6927b33516f247128d6b2a0e26ef65aeb6`.
The direct runner's [corpus checker](../../../../benches/crypto/pq/corpus.mjs)
accepted all 32 distinct keys and claims. The leanSPHINCS
[known answer](../../../../cdk-rsx/crates/crypto/lean-sphincs/tests/vectors/known.kat)
has SHA-256 `f338b9e7644f071b77a1814109ae223a46fc783b0770675128e24a59f923ca24`.

```bash
python3 - <<'PY'
import json, os, statistics, subprocess
from pathlib import Path
import wasmtime as w

p = Path(os.environ["P"])
def run(*args, data=b""):
    return subprocess.check_output(args, input=data)

ml = []
for i in range(32):
    key = run("openssl", "genpkey", "-algorithm", "ML-DSA-44",
              "-pkeyopt", "hexseed:" + (bytes([i])*32).hex())
    pk = run("openssl", "pkey", "-pubout", "-outform", "DER", data=key)[-1312:]
    msg = bytes([128+i])*36
    (p/"message").write_bytes(msg)
    sig = run("openssl", "pkeyutl", "-sign", "-rawin", "-inkey", "/dev/stdin",
              "-in", p/"message", "-pkeyopt", "deterministic:1", data=key)
    ml.append(pk + msg + sig)
lean = [Path("cdk-rsx/crates/crypto/lean-sphincs/tests/vectors/known.kat").read_bytes()]

config = w.Config()
config.wasm_memory64 = True
config.consume_fuel = True
engine = w.Engine(config)
def load(binary):
    store = w.Store(engine)
    mod = w.Module(engine, binary)
    assert not mod.imports
    return store, w.Instance(store, mod, []).exports(store)

for bits in (64, 32):
    files = [j["executable"] for j in map(json.loads, (p/f"tests{bits}.jsonl").open())
             if j.get("executable") and j["profile"]["test"]]
    assert len(files) == 3
    for test in files:
        store, ex = load(Path(test).read_bytes())
        store.set_fuel(10**13)
        assert ex["main"](store, 0, 0) == 0
    base = Path(os.environ["CARGO_TARGET_DIR"])/f"wasm{bits}-unknown-unknown/release/examples"
    for name, rows, size in [("mldsa", ml, 28736), ("lean", lean, 648)]:
        path = base/f"{name}_workspace.wasm"
        wat = run("wasm2wat", "--enable-memory64", path).decode()
        wat = wat.replace('(export "memory"', f'(global $low (export "low") (mut i{bits}) (i{bits}.const 0)) (export "memory"')
        sp = "$__stack_pointer"
        wat = wat.replace(f"global.set {sp}", f"global.set {sp} global.get {sp} global.get $low i{bits}.lt_u if global.get {sp} global.set $low end")
        for binary in [path.read_bytes(), w.wat2wasm(wat)]:
            store, ex = load(binary)
            mem = ex["memory"]
            top = ex["__stack_pointer"].value(store)
            row = ex["__heap_base"].value(store)
            work = (row + len(rows[0]) + 15) & -8
            mark = b"\xa5"
            mem.write(store, mark*(size+16), work-8)
            for func in ["control", "scoped", "borrowed"]:
                if func not in ex:
                    continue
                args = [row] if func == "control" else [row, work]
                if "low" in ex:
                    ex["low"].set_value(store, top)
                fuels, spans = [], []
                for record in rows:
                    mem.write(store, record, row)
                    mem.write(store, mark*top, 0)
                    store.set_fuel(100_000_000)
                    assert ex[func](store, *args) == 1
                    fuels.append(100_000_000 - store.get_fuel())
                    assert ex["__stack_pointer"].value(store) == top
                    assert mem.read(store, row, row+len(record)) == record
                    assert mem.read(store, work-8, work) == mark*8
                    assert mem.read(store, work+size, work+size+8) == mark*8
                    spans.append(len(mem.read(store, 0, top).lstrip(mark)))
                if "low" in ex:
                    print(bits, name, func, "depth", top-ex["low"].value(store))
                else:
                    print(bits, name, func, "span", max(spans), "fuel", statistics.median(fuels))
PY
```
