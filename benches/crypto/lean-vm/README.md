# Experimental leanVM proof benchmark

This private workspace measures a complete leanSPHINCS aggregate check. Its
[verifier](verifier/src/lib.rs) has no IC dependency. The [fixture](fixture/src/main.rs)
uses the native stable prover, guest compiler and upstream aggregate verifier.
Only the small upstream execution verifier, miniz_oxide and SHA-3/Keccak enter
the standalone verifier dependency tree. Cargo still fetches the whole leanVM
repository. Keep this experiment outside the SDK and the shared crypto lock.

## Contract

The caller must supply the **exact expected set** independently of the prover.
The host reconstructs it from the raw corpus and checks the published claims
byte for byte. Acceptance establishes a signature for each supplied key and
message conditional on the guest and proof system. It cannot authenticate the
source order, multiplicities, absence of additional signatures, or an external
policy about which claims belong. Bind such context in the signed messages and
enforce the policy separately.

* `prepare` accepts one exact raw DEFLATE stream per fresh instance. Check
  length and SHA3-256 before inflating to 64 MiB. Check consumed and produced
  lengths, validate the little-endian program encoding, then check the
  Fiat–Shamir IV against the protocol 7 pin. The authenticated program is the
  only retained benchmark object. A restart via upgrade needs preparation again.
* `verify` receives two Wire byte buffers. The first is canonical
  `AggregateClaims` with little-endian u64 counts 0 and N, then N strictly
  increasing 72-byte public-key/message pairs and a zero DA flag. N is 1–500.
  A key may recur with different messages. Exclude XMSS, DA and trailing bytes.
  The second holds the 384-byte deferred claim followed by the execution proof.
  The caller sends both buffers in full on every update.
* The statement uses Ethereum Keccak-256 and the guest's cell ordering. It
  binds the IV, empty XMSS digest, leanSPHINCS list digest, null DA digest,
  23 coordinates and their claimed value. Require complete execution verification
  and then independently evaluate the pinned bytecode. At the all-zero point the
  multilinear evaluates exactly to its first stacked word. Recursive proofs
  exercise the general evaluation.
* The wrapper bounds proof size at 384 KiB, checks eight-byte alignment and
  reads the eight header fields as full u128s before VM allocation. Allow memory
  log 1–22, six row counts each at most 2²⁰ and inverse-rate log 2 only.
  The pinned layout caps the stacked log at 30 and stacked claims at 512.
  WHIR has at most six query levels, 112 positions per level, 64 lanes per
  leaf and 32 residual coefficients at this rate. Program evaluation splits
  the equality tables into 2¹⁴ and 2⁹ entries. The upstream implementation still
  allocates internally. These limits constrain proof shapes. Neither a
  caller-owned arena nor a proven whole-heap bound is available. Wire decoding precedes these
  checks under the SDK's large payload limits.

## Reproduce from the repository root

Use the SDK's pinned compiler, its Wasm targets, Python 3.11+, Node and a
profiling PocketIC binary compatible with [the harness](../README.md).
Set `POCKET_IC` to its absolute path. Use a fresh directory for every output.
The initial fetch needs access to GitHub and the Cargo registry.

```bash
set -euo pipefail
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/leanvm.XXXXXXXX")
export CARGO_TARGET_DIR="$D/native" TMPDIR="$D/temp" CARGO_BUILD_JOBS=4
source tools/env.sh
B=benches/crypto/lean-vm
M="$B/Cargo.toml"
npm ci --ignore-scripts --prefix tests/pocketic
cargo fetch --manifest-path "$M" --locked
cargo test --manifest-path "$M" --workspace --release --locked --offline
cargo tree --manifest-path "$M" -p lean-vm-verifier --locked --offline
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path "$M" \
  -p lean-vm-fixture --release --locked --offline
F="$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture"
```

The raw corpus consists of consecutive 36-byte keys, 36-byte messages and
5,646-byte signatures. Each batch uses the first N records, checked directly
before proving. Use the shared `benches/crypto/cases/src/lean_sphincs/distinct.bin`
for a short run through 100. To regenerate all populations with the direct
benchmark's generator, use its pinned clean checkout.

```bash
git clone https://github.com/leanEthereum/leanVM.git "$D/upstream"
git -C "$D/upstream" checkout --detach 05d8a464e96ee79132fdfc3ca9323ea6b427f76f
G=benches/crypto/cases/src/lean_sphincs/generate.sh
bash "$G" "$D/upstream" distinct 500 >"$D/distinct"
bash "$G" "$D/upstream" one-key 100 >"$D/one-key"
bash "$G" "$D/upstream" mixed 100 >"$D/mixed"
(
  ulimit -v 16777216
  "$(which time)" -v "$F" "$D/distinct" "$D/sweep" 2 1 8 16 32 64 85 100 --diagnostics
  "$(which time)" -v "$F" "$D/distinct" "$D/large" 2 128 256 500
  "$F" "$D/distinct" "$D/breakpoints" 2 33 36 91 92 93 320 360
  for population in one-key mixed; do
    "$F" "$D/$population" "$D/prove-$population" 2 100
  done
)
cargo run --manifest-path "$M" --release --offline --locked \
  -p lean-vm-verifier --example allocations -- "$D/sweep" 1 8 16 32 64 85 100
cargo run --manifest-path "$M" --release --offline --locked \
  -p lean-vm-verifier --example allocations -- "$D/large" 128 256 500
bash "$B/test-wasm32.sh" "$D/sweep"
```

For a single proof, use `"$F" "$D/distinct" "$D/first" 2 1` and pass
`--batches 1` to the host without diagnostics. Worker count includes the
dispatcher and must be 1–4. The optional diagnostics require at least two
source records and a batch of one. They generate a real recursive proof and
a [negative control](fixture/src/false_leaf.rs) with a valid execution proof
of a false deferred value. The allocation probe counts requested layout sizes
outside the input buffers, excluding allocator metadata and reserved capacity
beyond those requests. The wasm32 smoke test embeds disposable public vectors
and runs the verifier with no imports in Node.

```bash
export CARGO_TARGET_DIR="$D/ic"
export CDK_RSX_BENCH_TMPDIR="$PWD/tmp"
for width in 64 32; do
  A="$D/artifact-$width"
  python3 cdk-rsx/tools/build-app.py --manifest-path "$M" \
    --package lean-vm-bench --name lean-vm-bench --out-dir "$A" \
    --wasm-target "wasm$width-unknown-unknown" --offline --locked --archive-sources
  run_leanvm_population() {
    local group=$1 corpus=$2
    shift 2
    env -u LD_LIBRARY_PATH node "$B/run.mjs" --artifact "$A" \
      --fixtures "$D/$group" --corpus "$D/$corpus" --out "$D/rows$width-$group" \
      --pocket-ic "$POCKET_IC" "$@"
  }
  run_leanvm_population large distinct --batches 128,256,500
  run_leanvm_population breakpoints distinct --batches 33,36,91,92,93,320,360
  run_leanvm_population prove-one-key one-key --batches 100
  run_leanvm_population prove-mixed mixed --batches 100
  extra=()
  if [[ $width == 64 ]]; then extra+=(--profile); fi
  run_leanvm_population sweep distinct --diagnostics "${extra[@]}"
done
```

The [runner](run.mjs) validates the canonical artifact archive and installed
module hash. Each invocation gets its own fresh canister. It writes input
hashes, full update rows, status, traces and a shutdown receipt under the
chosen output directory. `--profile` adds a separately labelled call to the
last batch. The regular rows already include page charges. Use an owned short
temporary path for PocketIC. Keep generated proofs, guest, archives, binaries
and traces out of Git.

## Attribution and scope

[leanEthereum/leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f)
is pinned without source changes, MIT or Apache-2.0. Preserve the
[MIT notice](LICENSE-leanVM-MIT) with upstream-derived guest material.
The local parser, digest adapter, negative controls, fixture tools and
[canister](canister/src/lib.rs) are experimental. See the
[measurement notes](../../../research/crypto/experiments/2026-12-13-pq-leanvm/README.md)
for security assumptions, timing scope and remaining limits.

For a local end-to-end check add `--cold-prover "$F" --batches 100` to a
single-size invocation of the host runner with the matching sweep fixtures.
After guest preparation and a reference update, it launches the specified
native fixture executable with two workers on exactly the first 100 signed
records. It checks both the fresh statement and stable proof bytes against
the controls and submits the new proof. The elapsed time in `cold.json`
includes process startup, signature checking, guest compilation, compression,
native verification, file I/O, host checks, the traced update and recording
its result. It excludes installation, IC guest preparation, public network
latency and finality. Use a fresh output directory for each observation.
