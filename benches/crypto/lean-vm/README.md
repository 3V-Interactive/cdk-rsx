# Experimental leanVM proof benchmark

This private workspace measures complete leanSPHINCS and leanXMSS aggregate checks. Its
[verifier](verifier/src/lib.rs) has no IC dependency. The [off-chain prover](fixture/README.md)
offers a stable control and an opt-in parallel backend with a reusable local
worker. Only verification runs on the IC. Both native backends check their
output with the upstream verifier and the specialized verifier.
The standalone runtime uses a [specialized execution verifier](execution/src/lib.rs),
bytemuck, miniz_oxide and RustCrypto SHA-3/Keccak. Cargo still fetches the
whole leanVM repository. Keep this experiment outside the SDK and the shared crypto lock.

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
  Fiat–Shamir IV against the protocol 7 pin. The authenticated program is
  independent of any workspace. A restart via upgrade needs preparation again.
* `verify` receives two Wire byte buffers. The first is canonical
  `AggregateClaims`. The leanXMSS list precedes leanSPHINCS. Each has a
  little-endian u64 count immediately followed by that many strictly increasing
  72-byte key/message pairs. Require one list of 1–500 pairs and the other
  empty, followed by a single zero DA flag. A key may recur with different
  messages. Reject mixed schemes, DA and trailing bytes.
  The second holds the 384-byte deferred claim followed by the execution proof.
  The caller sends both buffers in full on every update.
* The statement uses Ethereum Keccak-256 and the guest's cell ordering. It
  binds the IV, both list digests in scheme order (including the hash of
  the empty list), null DA digest, 23 coordinates and their claimed value.
  Require complete execution verification and then independently evaluate
  the pinned bytecode. At the all-zero point the
  multilinear evaluates exactly to its first stacked word. Recursive proofs
  exercise the general evaluation.
* The wrapper bounds proof size at 384 KiB, checks eight-byte alignment and
  reads the eight header fields as full u128s before VM allocation. Allow memory
  log 1–22, six row counts each at most 2²⁰ and inverse-rate log 2 only.
  The pinned layout caps the stacked log at 30 and stacked claims at 512.
  WHIR has at most six query levels, 112 positions per level, 64 lanes per
  leaf and 32 residual coefficients at this rate. Program evaluation splits
  the equality tables into 2¹⁵ and 2⁸ entries. Verification still allocates
  internally. The optional caller-owned opening table also holds temporary
  Merkle and Keccak data between evaluations. There is no proven whole-heap
  bound. Wire decoding precedes these checks under the SDK's large payload
  limits.

The leanXMSS guest proves that a key signed a message at some leaf index.
It does not publish that index or enforce safe leaf reservation or reuse.
These fixtures use distinct pruned test keys. There is no signing service.

## Execution verifier

The [build script](execution/build.rs) locates the pinned upstream verifier
through locked offline Cargo metadata and checks the SHA3-256 of every source
file and the test model together before generating modules in `OUT_DIR`. The native
oracle and prover still use unmodified upstream code. Cargo can warn that the
build dependency is unused because the script consumes its source via metadata.

* Substitute RustCrypto's unrolled Keccak-f[1600] for the upstream permutation.
  The transcript, Merkle scheme and padding stay fixed.
* Inflate directly into aligned words. Stream the tag and all little-endian
  words into the IV hash. Retain the upstream program validator and check
  the IV against the original pin.
* The [prepared program](execution/src/prepared.rs) groups positions by
  nonzero word within each block. In a block with no zero words it recovers
  the most frequent group's weight from the others because all weights sum
  to one. Short runs of words related by powers of the field generator use
  Horner's rule and a single full product per run. XOR and bit reversal are
  linear, so high halves can be reversed back and both limbs reduced once
  after summing each block's products. Every requested opening is evaluated
  independently. No proofs or verdicts are cached.
* The aggregate wrapper is the only supported protocol. It checks inverse-rate
  log 2 before using `verify_execution_only`. That function checks execution
  without recording a recursion witness. Its [Merkle frontier](execution/src/frontier.rs)
  holds at most 112 queries per level. Other rates can require more queries.
  Use `verify_execution_in` for other rates or to obtain a recursion witness.
  The prepared bytecode also owns the immutable instruction tables.
* The optional opening table takes exactly 524,288 initialized bytes aligned
  for u64. It expands one field element into twice as many weights per round,
  overwriting every new entry before reading it. Each private position is a
  15-bit block offset. Four independent lookups at a time contribute to the
  same XOR sum, with a scalar tail. The checked execution walk reuses this
  storage for the 4,480-byte frontier and the 30,720-byte
  [Keccak transpose](execution/src/transpose.rs) in separate phases. Authenticated
  rows remain borrowed from the proof. Execution and nonzero deferred
  evaluations each rebuild the weights. The guest and proof stay separate.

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
cargo fetch --manifest-path cdk-rsx/Cargo.toml --locked
cargo fetch --manifest-path "$M" --locked
cargo test --manifest-path "$M" --workspace --release --locked --offline
cargo tree --manifest-path "$M" -p lean-vm-verifier --edges normal --locked --offline
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path "$M" \
  -p lean-vm-fixture --release --locked --offline
F="$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/lean-vm-fixture"
```

Each raw record has a 36-byte key, a 36-byte message and a signature of
5,646 bytes for leanSPHINCS or 1,894 for leanXMSS. Each batch uses the first
N records, checked directly with the corresponding upstream verifier before
proving. Use the shared `benches/crypto/cases/src/lean_sphincs/distinct.bin`
for a short run through 100. To regenerate all populations with the direct
benchmark's generator, use its pinned clean checkout.

```bash
git clone https://github.com/leanEthereum/leanVM.git "$D/upstream"
git -C "$D/upstream" checkout --detach 05d8a464e96ee79132fdfc3ca9323ea6b427f76f
G=benches/crypto/cases/src/lean_sphincs/generate.sh
bash "$G" "$D/upstream" distinct 500 >"$D/distinct"
bash "$G" "$D/upstream" one-key 100 >"$D/one-key"
bash "$G" "$D/upstream" mixed 100 >"$D/mixed"
X=benches/crypto/cases/src/lean_xmss/generate.sh
bash "$X" "$D/upstream" distinct 500 >"$D/xmss.bin"
(
  ulimit -v 16777216
  "$(which time)" -v "$F" "$D/distinct" "$D/sweep" 2 1 8 16 32 64 85 100 --diagnostics
  "$(which time)" -v "$F" "$D/distinct" "$D/large" 2 128 256 500
  "$F" "$D/distinct" "$D/breakpoints" 2 33 36 52 56 60 62 66 68 70 72 76 80 91 92 93 96 104 320 360
  "$F" --scheme xmss "$D/xmss.bin" "$D/xmss" 2 \
    1 8 16 32 64 85 100 128 160 192 224 256 320 500 --diagnostics
  for population in one-key mixed; do
    "$F" "$D/$population" "$D/prove-$population" 2 100
  done
)
cargo run --manifest-path "$M" --release --offline --locked \
  -p lean-vm-verifier --example allocations -- "$D/sweep" 1 8 16 32 64 85 100
cargo run --manifest-path "$M" --release --offline --locked \
  -p lean-vm-verifier --example allocations -- "$D/large" 128 256 500
cargo run --manifest-path "$M" --release --offline --locked \
  -p lean-vm-verifier --example allocations -- "$D/xmss" 1 100 500
bash "$B/test-wasm32.sh" "$D/sweep"
bash "$B/test-wasm32.sh" "$D/xmss"
```

For a single proof, use `"$F" "$D/distinct" "$D/first" 2 1` and pass
`--batches 1` to the host without diagnostics. Worker count includes the
dispatcher and must be 1–32. The optional diagnostics require at least two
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
  run_leanvm_population breakpoints distinct --batches 33,36,52,56,60,62,66,68,70,72,76,80,91,92,93,96,104,320,360
  run_leanvm_population xmss xmss.bin --scheme xmss --diagnostics \
    --batches 1,8,16,32,64,85,100,128,160,192,224,256,320,500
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
last batch. `--profile-prepare` profiles preparation itself and can take
many minutes. Run it in a separate invocation from ordinary timings.
The regular rows already include page charges. Use an owned short
temporary path for PocketIC. Keep generated proofs, guest, archives, binaries
and traces out of Git.

## Changing proofs and committed delta

The host calls `configure` once after preparation. Every mode uses the same
Wasm and the same two-buffer `verify` request. Claims and the full-width
proof header pass [structural checks](verifier/src/lib.rs) before any
opening loan. A structurally valid request can still fail during execution
before the first opening. Acceptance requires the independent deferred check.

| `--mode` | Verification workspace |
| --- | --- |
| `baseline` (default) | Original allocating equality kernel and position sum. |
| `allocate` | Frontier, transpose and grouped opening with fresh storage for each verification. |
| `reuse` | Same calculation on a lazily allocated vector retained without cleanup. Lab control only. |
| `clean` | Same calculation in a lazy [platform workspace](../../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs), cleared once at scope exit. |

`--history` reserves an independent 4 KiB aligned heap object. Each
verification after preparation, including rejection, overwrites it with
the low byte of a counter starting at one, then writes the little-endian
u64 counter and up to 32 leading claim bytes at offsets 0 and 8. The final
query checks the page against a host reconstruction. It also checks the
next loan in clean mode sees zeros. This state lasts between updates on
the same installation and has no KEEP contract.

Use the compiler setup, native fixture executable and clean upstream checkout
above. Build both width artifacts as above. The
[fixture script](scratch-fixtures.sh) generates five disjoint groups of 100
distinct keys, including three full sweeps, plus three sets of 100 messages
under one key. Wrapped N500 inputs change the message for key zero, so
canonical sorting cannot produce the same statement. Proving takes several
minutes. Set `POCKET_IC_BIN` to the [delta profiler pin](../../minima-graph/measurement.mjs).

For five circular XMSS windows over exactly 500 signed records, use
`--permuted-500` only with the original 500 records followed by rotations
of 100, 200, 300 and 400 records. The runner checks each rotation and
requires identical canonical claims and proof bytes at N500. Label that
row **repeated**. Smaller batches still require five different statements
and proofs.

```bash
S="$D/changing"
bash "$B/scratch-fixtures.sh" "$F" "$D/upstream" "$S"
for width in 64 32; do
  for group in sustained record ordinary sweep history repeated; do
    dirs=(0 1 2 3 4)
    flags=(--batches 100 --rounds 5)
    case "$group" in
      record) flags+=(--history) ;;
      ordinary) flags+=(--ordinary) ;;
      sweep|history)
        dirs=(0 1 2)
        flags=(--batches 1,32,33,100,256,500 --rounds 3 --diagnostics)
        if [[ "$group" == history ]]; then flags+=(--history); fi ;;
      repeated) dirs=(same-0 same-1 same-2); flags=(--batches 100 --rounds 3) ;;
    esac
    for variant in "${dirs[@]:1}"; do flags+=(--variant "$S/$variant"); done
    results=()
    for mode in baseline allocate reuse clean; do
      out="$D/$group-$width-$mode"
      results+=("$out")
      env -u LD_LIBRARY_PATH node "$B/run.mjs" --artifact "$D/artifact-$width" \
        --fixtures "$S/${dirs[0]}" --corpus "$S/${dirs[0]}/corpus.bin" \
        --out "$out" --pocket-ic "$POCKET_IC_BIN" --delta --mode "$mode" "${flags[@]}"
    done
    node "$B/compare.mjs" "${results[@]}"
  done
done
```

Each `--variant` directory supplies its own `corpus.bin`, identical
`guest.deflate` and per-size claim and proof files. The host checks both
claims and proofs change. It cycles through the variants in order for
each size. Use a fresh result directory per invocation. `--delta` selects
the profiler with scheduler and OS-page counters. Without it the original
binary still measures instructions and 64 KiB regions, and reports committed
delta as unavailable. `--ordinary` omits both trace and system captures.
The [comparison](compare.mjs) takes two or more matched modes from the same
artifact with either delta captures or ordinary timings. It checks ordered
requests, verdicts and history, replays the delta accounting and reports the
first call of each size separately from warm medians and nearest-rank p95.
Only the first size begins with an unused workspace. Use `--single` with
one result directory for replay and summary without an across-arm comparison.

The exit counter covers closure return, cleanup and metering overhead. Page
charges are already part of whole instructions. Runtime pages are sampled
after verification while the Wire arguments are still live. See the
[scratch experiment](../../../research/crypto/experiments/2026-12-13-scratch-proof/README.md)
for overheads, rejected proofs and first-use effects.

## Borrow the Wire input

Add `--scoped` to route verification updates to
[`scoped_verify`](canister/src/scoped.rs). The host uses the generated
`verify` codec in both directions. The canister takes the bounded synchronous
argument source from Tripwire, copies the complete Wire packet once, borrows
its two byte strings during verification and restores the packet before
encoding the report into a fixed 96-byte slice with Wire's projected
encoder. It replies from the initialized prefix only. The opening mode
is independent of this flag.
The input workspace lazily reserves seven 64 KiB pages. Oversized packets
up to the same 2 MiB Wire limit use temporary storage and pass through the
same checks. The final history query checks the entire previously lent
prefix of the reusable input workspace.
Add `--readback` to repeat the query after each verification, including
normal rejections, and to compare the history bytes with the host model.

The report includes the packet length in borrowed and cleared bytes and
adds its exit interval. The body counter still brackets the verifier only,
including history and opening cleanup. Whole-update instructions also
include Wire input, packet cleanup and reply. To compare changing inputs
on the same Wasm, use the five fixture directories above.

```bash
for width in 64 32; do
  for route in typed scoped; do
    flags=()
    if [[ $route == scoped ]]; then flags+=(--scoped); fi
    env -u LD_LIBRARY_PATH node "$B/run.mjs" --artifact "$D/artifact-$width" \
      --fixtures "$S/0" --corpus "$S/0/corpus.bin" --batches 100 --rounds 5 \
      --variant "$S/1" --variant "$S/2" --variant "$S/3" --variant "$S/4" \
      --mode clean --delta --pocket-ic "$POCKET_IC_BIN" "${flags[@]}" \
      --out "$D/$route-$width"
  done
  node "$B/compare.mjs" "$D/typed-$width" "$D/scoped-$width"
done
```

For a comparison with an older build use that revision's own runner
for the control, then pass `--across-builds` to the current comparison.
This requires distinct installed hashes, one Wasm width and one opening
mode. It checks the ordered Wire request hashes, outcomes, history and
profiler settings across the two routes. See the
[installed verification results](../../../research/crypto/experiments/2026-12-13-pq-verify3/README.md).

## Source attribution

For [source attribution](../../../docs/profiling.md#rank-charges-and-resolve-source),
add `--debug-artifacts` to the canonical builder and keep `--archive-sources`.
The expanded debug archive exceeds Node 24's string limit in this checkout.
Use Bun 1.3.13 in place of Node for that invocation of `run.mjs`, with the
same verified archive and generated client. To compare against the original
SPHINCS verifier, use its own build and runner from the control commit, then
repeat on the candidate with the same corpus and fixtures. Use
`--batches 1,100 --diagnostics --profile` on both. Resolve each profile with
the matching artifact and an installed SDK CLI. For the wasm64 run use

```bash
cdk-rsx profile symbolize --artifact "$D/artifact-64/lean-vm-bench.manifest.json" \
  --trace "$D/rows64-sweep/traces/profile-100/trace.json.gz" \
  --output "$D/profile-64.json"
```

For a separate `--scoped --mode clean --delta --profile --writes` run,
save the symbolized profile as `symbol.json` in the run directory. After
replay with `compare.mjs`, run `python3 "$B/regions.py" RUN_DIRECTORY`.
It groups first accesses and first writes by physical function. Stack
write spans are lower bounds when the write mask is truncated. See the
[workspace measurements](../../../research/crypto/experiments/2026-12-13-pq-proof4/README.md).

## Attribution and scope

[leanEthereum/leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f)
is pinned under MIT or Apache-2.0. Preserve the [MIT notice](LICENSE-leanVM-MIT)
with upstream-derived verifier and guest material.
The local parser, digest adapter, negative controls, fixture tools and
[canister](canister/src/lib.rs) are experimental. See the
[second-round results](../../../research/crypto/experiments/2026-12-13-pq-proof2/README.md)
and [original qualification](../../../research/crypto/experiments/2026-12-13-pq-leanvm/README.md)
for measured costs, assumptions and limits.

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
