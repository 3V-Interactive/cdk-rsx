# Reusing the leanVM verifier's opening table

13 December 2026 · Private verifier benchmark on local PocketIC

For 100 changing leanSPHINCS claims on wasm32, reusing the opening table
and borrowing immutable inputs cut median warm verification from **286.60M
to 267.63M instructions** and committed heap from **1,112 to 416 KiB**.
For 400 changing leanXMSS claims the corresponding results were **284.05M
to 265.35M** and **1,048 to 424 KiB**. Both widths improved across the
changing sets. The prepared program grew, and **repeated XMSS500 on
wasm64 committed 56 KiB more**. The private implementation keeps allocating
during verification. No shared allocator, runtime or SDK change is involved.

## Matched installed updates

Both arms used `scoped_verify`, clean opening storage and the same complete
Wire packets. Each install ran noop, guest preparation and configuration
before sampling. For each size in ascending order, five cycles each used
the first N rows of the 500-record corpus rotated by 0, 100, 200, 300 and
400 records. We excluded only the first call **of each size** from the warm
statistics. The other 24 include four or five observations per input.
The first size alone used a fresh workspace. Separate canisters covered
each scheme, width, implementation and experiment. No history was enabled
in the main sweep.

The [XMSS generator](../../../../benches/crypto/cases/src/lean_xmss/generate.rs)
used rows 0 through 499 with public test seeds. Byte i starts at
`37*i + 11` for the seed and `7*i + 3` for the message, modulo 256.
Both first four bytes are replaced by the little-endian row number.
The first two pruned leaves use indices zero and `u32::MAX`. Later
indices use the low 32 bits of `row * 0x9e3779b9`.

The [host](../../../../benches/crypto/lean-vm/run.mjs) sorted the 72-byte
key/message pairs independently and compared the full canonical statement.
Each smaller size has five distinct statements and proofs. At 500 the five
orders cover exactly the same set. The host checked the precise rotations
and required a **repeated** statement and proof. None of these aggregates
certify source order, multiplicity, a public XMSS leaf or safe signing.

Each pair below gives control → candidate. Instructions include page charges.
Dirty regions count 64 KiB heap regions. Committed heap counts changed
4 KiB pages expressed in KiB. Stable delta was zero.

| Width | Signature count | Whole median, M | Whole p95, M | Dirty regions | Committed heap, KiB |
| --- | --- | ---: | ---: | ---: | ---: |
| 32 | SP100 | 286.600 → 267.632 | 286.906 → 267.901 | 50 → 33 | 1,112 → 416 |
| 32 | XMSS32 | 263.431 → 245.430 | 263.633 → 245.577 | 47 → 32 | 996 → 408 |
| 32 | XMSS99 | 273.143 → 254.834 | 273.447 → 255.137 | 47 → 32 | 1,032 → 420 |
| 32 | XMSS100 | 272.807 → 254.588 | 273.219 → 254.992 | 46 → 32 | 1,028 → 420 |
| 32 | XMSS400 | 284.047 → 265.352 | 284.129 → 265.510 | 49 → 33 | 1,048 → 424 |
| 32 | XMSS500 repeated | 284.497 → 265.883 | 284.497 → 265.883 | 48 → 33 | 164 → 88 |
| 64 | SP100 | 294.290 → 273.755 | 294.567 → 274.030 | 54 → 36 | 1,100 → 480 |
| 64 | XMSS32 | 270.411 → 250.871 | 270.560 → 251.020 | 51 → 35 | 960 → 468 |
| 64 | XMSS99 | 280.433 → 260.469 | 280.745 → 260.776 | 52 → 35 | 1,020 → 480 |
| 64 | XMSS100 | 280.076 → 260.218 | 280.615 → 260.629 | 52 → 35 | 1,020 → 480 |
| 64 | XMSS400 | 291.668 → 271.227 | 291.818 → 271.388 | 53 → 36 | 1,040 → 484 |
| 64 | XMSS500 repeated | 292.203 → 271.771 | 292.203 → 271.771 | 53 → 36 | 64 → 120 |

The main XMSS sweep also sampled 380, 385, 387, 388, 390, 392, 393,
395, 405 and 410. Across the eleven sizes from 380 through 410 the
candidate's warm medians ranged from 265.225M to 265.801M on wasm32
and 271.098M to 271.684M on wasm64, with 424 and 484 KiB respectively.
Repeated inputs can leave identical bytes in previously written pages.
The traces do not identify which final page contents account for the
wasm64 regression. Do not extrapolate the 500 result to changing sets.

Separate candidate-only installs covered 350, 355, 360, 362, 364, 366,
368, 370, 372, 374, 376 and 378 XMSS signatures in that order. These
used the same five rotations, 25 calls at each size and fresh storage
at 350. The two widths matched on all 60 inputs and every ordered request.
Warm medians spanned 265.146–265.551M on wasm32 (33 dirty regions,
424 KiB) and 271.017–271.547M on wasm64 (36 dirty regions, 484 KiB).
These proof rows alone do not establish a crossover with direct verification.

## Preparation and live storage

| Width | Preparation, instructions | Preparation, KiB committed | First SP100, instructions / KiB | First XMSS32, instructions / KiB |
| --- | ---: | ---: | ---: | ---: |
| 32 | 6,968,490,264 → 6,972,227,003 | 42,464 → 42,692 | 287,093,307 / 2,208 → 268,101,043 / 1,204 | 264,087,135 / 2,052 → 246,060,418 / 1,164 |
| 64 | 7,129,343,042 → 7,133,675,576 | 42,324 → 42,680 | 294,795,884 / 2,468 → 274,220,554 / 1,264 | 271,034,352 / 2,320 → 251,500,037 / 1,224 |

Configuration committed 8 KiB and cost under 493,000 instructions in
each main run. On separate profile installs that began at XMSS400, first
use took 284,887,131 → 266,268,139 instructions and 2,168 → 1,232 KiB
on wasm32 or 292,576,542 → 272,146,754 and 2,452 → 1,292 KiB on wasm64.
The platform reported 1,505 committed 64 KiB heap pages
throughout sampling. Runtime pages at SP100 and XMSS400 went from 167 to
171 on wasm32 and from 167 to 173 on wasm64. These counters sample the
end of the measured body while arguments are live. They measure a
different quantity from per-update committed delta.

The reusable [input loan](../../../../benches/crypto/lean-vm/canister/src/scoped.rs)
reserves seven pages, the opening loan eight. Together they reserve
983,040 bytes after first use. Peak combined lengths actually lent and
cleared in the main sweep were 729,647 bytes for SP and 762,744 bytes
for XMSS. The latter includes 238,456 bytes of Wire input. The host checks
the returned counts on every normal return. Oversized requests through
the existing 2 MiB limit still use temporary fallback storage. The normal
frame bound is 429,254 bytes. The fixed 96-byte reply buffer is separate.

The native [allocation probe](../../../../benches/crypto/lean-vm/verifier/examples/allocations.rs)
counts successful allocation and reallocation layout requests on the
unrotated prefix. It excludes inputs, the already allocated opening loan,
allocator overhead and stack. Reallocation replaces the old live size.
All loan calls released all extra allocations. The largest single request
remained 65,536 bytes.

| Input | Calls | Peak extra bytes | Cumulative requested bytes |
| --- | ---: | ---: | ---: |
| SP100 | 13,078 → 6,753 | 1,358,484 → 327,104 | 3,783,588 → 1,448,704 |
| XMSS400 | 13,001 → 6,681 | 1,342,164 → 324,832 | 3,729,236 → 1,435,592 |

Native preparation retained 5,613,526 → 5,929,042 bytes and peaked at
72,919,062 → 73,236,410 extra bytes. The candidate peaked at 327,104
extra bytes over all first-window main sizes. Neither a native layout
count nor a platform page sample proves an upper bound on the Wasm heap.

## Attribution

* [Wire](../../../../benches/crypto/lean-vm/canister/src/scoped.rs)
  copies the complete argument once with Tripwire, then borrows both slices
  through `wire::decode`. After cleanup, `wire::encoded_len` and
  `wire::upstream::evolution::encode_projected_to_slice` with
  `Projected::empty` write exactly the initialized response prefix.
* The [checked walk](../../../../benches/crypto/lean-vm/execution/build.rs)
  counts transcript scalars and skips construction of the unused recursion
  witness. The [frontier](../../../../benches/crypto/lean-vm/execution/src/frontier.rs)
  stores at most 112 index/hash pairs in 4,480 bytes. It authenticates
  packed rows borrowed from the proof, restores zero prefixes and preserves
  sample order and multiplicity. The aggregate wrapper admits inverse-rate
  log 2 only. Other rates can exceed 112 queries and require
  `verify_execution_in`, which also preserves witness recording.
* The prepared program owns immutable instruction definitions for the
  push and pull tables. Verification borrows them and still computes counts.
  The [Keccak transpose](../../../../benches/crypto/lean-vm/execution/src/transpose.rs)
  writes permuted products and column totals into 30,720 bytes of the idle
  opening table. This removes two large temporary arrays and a separate
  product vector. All phases initialize the storage they read.
* The [wrapper](../../../../benches/crypto/lean-vm/verifier/src/lib.rs)
  still checks execution and independently evaluates the deferred opening.
  Execution and any nonzero deferred point rebuild weights in the same
  524,288 bytes. At zero the exact value is the first stacked word.
  A false deferred claim with valid execution must still fail.

For attribution, a separate install ran one cycle and profiled the next
window zero. In all eight cases its request, whole instructions, page
charges and complete committed delta matched sample 5 in the main sweep.
The [region report](../../../../benches/crypto/lean-vm/regions.py)
checked the trace, symbols, module and memory receipt, ledger and page
details. Stack detail and write masks were truncated in every profile.
The spans below are **lower bounds** from the lowest observed stack write
to the recorded stack end. Write counters did not saturate.

| Width and set | Accessed / dirty 64 KiB | First dirty in allocator allocation | Stack span, B | Allocator instructions | Transcript instructions |
| --- | ---: | ---: | ---: | ---: | ---: |
| 32 SP100 | 191 / 50 → 177 / 33 | 27 → 14 | 36,892 → 7,676 | 9,155,696 → 4,396,224 | 3,193,594 → 1,702,690 |
| 32 XMSS400 | 190 / 48 → 177 / 33 | 25 → 14 | 36,892 → 7,676 | 9,072,828 → 4,349,707 | 3,078,407 → 1,683,599 |
| 64 SP100 | 196 / 54 → 181 / 36 | 30 → 14 | 38,152 → 9,656 | 10,564,169 → 5,216,149 | 3,591,458 → 1,879,518 |
| 64 XMSS400 | 195 / 53 → 181 / 36 | 29 → 14 | 38,152 → 9,656 | 10,396,982 → 4,929,785 | 3,461,990 → 1,854,001 |

Every profile had one argument copy costing 500 instructions plus one
per byte for 203,855 SP bytes or 232,120 XMSS bytes. That copy first
dirtied four regions. Physical Wire decode functions accounted for 612
and 638 instructions on wasm32, respectively, and 364 for either input
on wasm64 in both arms. These exclude any inlined work elsewhere. The
original transpose first dirtied stack region 15 in every control. None
of the candidates dirtied it. The physical bytecode evaluation function
first dirtied eight regions before and seven after. In the wasm32 SP
candidate, opening region 289 had already been dirtied at an unresolved
site. Two to four first writes per profile lacked a resolved function.
A first writer does not identify all later writers or the final contents.

The last two columns group physical function names containing
`::transient::`, `::RuntimeAllocator` or `::RuntimePages`, then
`::transcript::` or `MerklePath`. The allocation count uses first faults
in `AllocatorHeap::allocate` alone. Physical `evaluate_with` accounted
for 54,191,359 instructions on wasm32 and 57,867,131 on wasm64 in
both arms and both schemes. Inlining moves work across physical names,
so these buckets cannot isolate the cost of each source edit.

The body counter includes checking, history and opening cleanup. Whole
instructions also include dispatch, input, packet cleanup and reply.
For wasm32 SP100 the warm body median was 285,264,935 → 266,297,129,
the combined scope exit counter was 268,428 → 268,540, and included
page charges were 19.28M → 16.80M. For XMSS400 they were
282,674,782 → 263,980,050, 278,403 → 278,515 and 19.12M → 16.80M.
The exit intervals overlap other counters. They include metering.

## Untraced controls

Separate single-size installs ran the same five rotations for five cycles
without tracing or history. The caller timed `updateCall` through the local
reply on the same PocketIC executable. The control ran first, followed by
the candidate, on CPUs 8–11 and 40–43. Proving had stopped. These are
short shared-host observations, with 24 warm updates per arm. They exclude
the cost of proving, network delivery and public-chain finality.

| Width and set | First call, ms | Warm median, ms | Warm nearest-rank p95, ms |
| --- | ---: | ---: | ---: |
| 32 SP100 | 67.567 → 58.060 | 60.670 → 52.422 | 67.974 → 54.108 |
| 32 XMSS400 | 66.735 → 58.731 | 57.802 → 50.102 | 58.261 → 51.839 |
| 64 SP100 | 73.467 → 57.820 | 62.448 → 51.988 | 63.507 → 52.648 |
| 64 XMSS400 | 72.125 → 61.086 | 61.756 → 53.109 | 63.807 → 54.077 |

Setup and the first five reports agreed exactly with the corresponding
single-size traced installs. The first XMSS400 prefix body counters were
283,120,867 → 264,502,773 on wasm32 and 290,793,536 → 270,365,633
on wasm64. Warm requests and verdicts matched the main sweep. Body counts
also matched except that the original wasm32 XMSS400 single-size run used
up to one fewer instruction than the main run following smaller batches.

## Checks and recovery

Separate fresh installs ran wrong guest, unprepared verification, successful
preparation and configuration, then five valid updates with history off.
A second experiment used 25 valid updates and the existing 4 KiB aligned
heap history control. Both followed with wrong key, duplicate, other scheme,
wrong message, damaged proof, subset, malformed limb, success, extra word,
false deferred claim, success and a two-child recursive proof. These
diagnostics use one or two claims. Each verification triggered a readback
of the reusable packet prefix, clean workspace when configured and modeled
history. Both recovery calls followed the corresponding rejection
immediately apart from the query.

| Width and set | Bad limb → next valid, KiB | False deferred → next valid, KiB | False deferred → next valid, M instructions | Recursive success, M / KiB |
| --- | ---: | ---: | ---: | ---: |
| 32 SP | 12 → 184 | 376 → 380 | 241.104 → 241.059 | 331.420 / 428 |
| 32 XMSS | 12 → 204 | 388 → 384 | 240.415 → 240.853 | 331.029 / 428 |
| 64 SP | 12 → 208 | 408 → 404 | 246.270 → 246.223 | 339.840 / 492 |
| 64 XMSS | 12 → 208 | 408 → 404 | 245.532 → 245.977 | 339.443 / 492 |

These are candidate updates without history. A malformed limb failed
before the opening loan in 1.35–1.38M whole instructions. For comparison
the control's false deferred updates committed 968, 976, 1,024 and
1,016 KiB respectively. All verdicts agreed across builds. The controlled
history overwrites one page on each verification after configuration,
including rejection. The final 37 writes reconstructed identically between
arms and widths for each scheme. In both arms its warm median cost was
one additional dirty region, 4 KiB more committed heap and 164,402
additional instructions on wasm32 or 164,404 on wasm64. This isolates a
small persistent change within one install. It leaves full record appends,
the embedding application's stack and upgrade persistence unmeasured.

The first readback trial expected an allocated history page before
configuration. We excluded that failed harness trial, corrected the host
to expect an empty result then, and reran both arms. Fixed-slice reply
tests compare with the owned encoding, check short output and exercise
ordinary and oversized frames. Other tests cover short and misaligned
storage, frontier capacity, truncated and corrupted rows and paths, repeated
queries and dirty transpose storage. All 38 release workspace tests passed.
Both freestanding wasm32 smoke tests passed without imports. Neither
installed target's normal dependency tree included the prover.
Formatting passed for the three affected packages and the generated
source fragments. The broader Cargo formatting check reported existing
differences in shared SDK and vendor files outside this experiment.

## IC accounting review

The source reviewed was IC
`ee8086a9773725fd1058832a9400297cf0990112` and profiler
`8af7d761dbcec25956bd4671db5e410ed6ed7f95`. The
[deterministic tracker](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/memory_tracker/src/deterministic.rs#L552-L571)
expands a written Wasm region to candidate OS pages. It compares each
with the prior PageMap and drops identical pages. The
[embedder](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder.rs#L1032-L1047)
counts candidates before validation and reports validated counts in
[instance stats](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasmtime_embedder.rs#L1120-L1135).
The [execution path](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/execution_environment/src/execution/call_or_task.rs#L611-L616)
charges the sum of heap and stable dirty OS pages times the OS page size
on successful Wasm return, including a normal verification rejection. The
[scheduler](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/execution_environment/src/scheduler.rs#L1771)
accumulates these bytes. The local profiler patch
`patches/ic/0002-replica-runtime-hooks.patch` lines 3808–3817 exports
the two validated counts separately at attempt completion.

The measured PocketIC executable had SHA-256
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
The checkout's latest build receipt names a different binary
(`90b72cef…`). Source review cannot establish that executable's ancestry.
The measured configuration used one new application subnet, deterministic
time slicing enabled and ordinary instruction limits. First heap access
and first write each cost 80,000 instructions per 64 KiB region per
physical attempt. Restoring bytes can reduce committed delta while those
charges remain. The [capture](../../../../benches/crypto/delta-capture.mjs)
and [replay](../../../../benches/crypto/profile.mjs) require one isolated
ingress, validate execution coverage and reconcile scheduler accounting
against 4,096 times the committed tracker counts. All 2,208 captured
updates in the main, history, diagnostic and profile comparisons passed
with full memory detail, zero stable delta and no discarded attempts.
The same checks passed for the 606 supplemental updates including setup.

## Reproduction and identities

* Control `7359bf3930c85c28691a6cb66c030142d4579356`, candidate
  `9471f71e6be51c4bf51231f96e33d1d52a1a7db6`. The two builds share SDK
  tree `4bc170cacedffdd28b900d7070a8afaa2029e967`. All four receipts
  have 1,743 SDK source entries with SHA-256
  `7af7114d540d6ab8e0dc181791d2b4dbbfb65b89ddc055fb7b8f4d6d8220357b`
  over sorted repository-relative `cdk-rsx/` entries, excluding the
  toolchain, as `<sha256>  <path>\n`.
* Compiler nightly-2026-10-15
  `7df81381d027710708209f36b98d11b1c88f8d2e`, Bun 1.3.13 for the
  expanded artifact archives, Node 24.22.3 for replay and smoke tests.
  The four canonical builds ran sequentially with one private IC target
  and isolated Cargo cache. The original native allocation control used a disposable
  copy of the old verifier with the same allocation example, excluding
  the unrelated canister from that temporary workspace.
* Original native fast fixture SHA-256
  `2440b13f0bd84120f30dbbb405bd062c7fcf27bc3cf1b1e5d3cc72d7dd0109cb`.
  [leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f)
  `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`. Proving, raw signature
  checks and both native proof checks ran off-chain. The compressed
  guest had SHA-256 `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1`.

| Installed Wasm | Bytes | SHA-256 |
| --- | ---: | --- |
| 32 control | 469,477 | `80a21a44b8ea42c4b4ead34b54906388a169d2182f4300392bd469cceeb17dbe` |
| 32 candidate | 480,732 | `cc8b1669cab756a456fa459642e54779805bb388351c6dbf7d77991460b22c10` |
| 64 control | 500,024 | `d79e300a664f0ca2632a61264b799c4d2ea83b98d43246137f2cda61803af13e` |
| 64 candidate | 511,375 | `82cc8a8808ffb746b92d3a2b0bcef1cdbae0283d3674579e2a92b386ffafc48c` |

| Input | SHA-256 |
| --- | --- |
| First 500 original distinct XMSS rows | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |
| First 500 original distinct SP rows | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| Repeated XMSS500 statement | `0c7d9c1a98c5e52280bc33e4a91c0f9e49f0f924ef52d18ba74a4fe248338ae3` |
| Repeated XMSS500 proof | `748518c222959b8a184575e0e974cefbaba2f441f5f471ec6a41e1debf33e7e5` |

Follow the [benchmark setup](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
with a fresh absolute output directory `D`, the pinned upstream tree `UP`
and the profiler executable `POCKET_IC_BIN`. Build the native fixture in
the control checkout with `--features fast-prover` added to its release
command. From the repository root, with `F` pointing to that executable,
generate the fixtures once for both builds.

```bash
set -euo pipefail
main=(32 99 100 380 385 387 388 390 392 393 395 400 405 410 500)
edge=(350 355 360 362 364 366 368 370 372 374 376 378)
guest=()
for scheme in sphincs xmss; do
  stride=5718
  sizes=(100)
  if [[ $scheme == xmss ]]; then stride=1966; sizes=("${main[@]}"); fi
  raw="$D/$scheme-distinct"
  bash "benches/crypto/cases/src/lean_$scheme/generate.sh" "$UP" distinct 500 >"$raw"
  sha256sum "$raw"
  cat "$raw" "$raw" >"$raw.double"
  for i in {0..4}; do
    dest="$D/$scheme-$i"
    dd if="$raw.double" of="$dest.bin" bs="$stride" skip=$((100*i)) count=500 status=none
    extra=()
    if [[ $i == 0 ]]; then extra=(1 --diagnostics); fi
    "$F" --scheme "$scheme" --prover fast "${guest[@]}" "$dest.bin" "$dest" 8 "${sizes[@]}" "${extra[@]}"
    mv "$dest.bin" "$dest/corpus.bin"
    guest=(--guest "$dest/guest.deflate")
  done
done
for i in {0..4}; do
  "$F" --scheme xmss --prover fast --guest "$D/xmss-0/guest.deflate" \
    "$D/xmss-$i/corpus.bin" "$D/edge-$i" 4 "${edge[@]}"
  cp "$D/xmss-$i/corpus.bin" "$D/edge-$i/corpus.bin"
done
```

Build in turn at each exact revision. Set `arm` to `original` or
`candidate`, keeping the same absolute `D` for fresh artifact directories.

```bash
export CARGO_TARGET_DIR="$D/ic-$arm" CARGO_BUILD_JOBS=6
source tools/env.sh
B=benches/crypto/lean-vm
for width in 32 64; do
  python3 cdk-rsx/tools/build-app.py --manifest-path "$B/Cargo.toml" \
    --package lean-vm-bench --name lean-vm-bench --out-dir "$D/$arm-$width" \
    --wasm-target "wasm$width-unknown-unknown" --offline --locked --archive-sources --debug-artifacts
done
```

Use the updated host for both artifacts to keep the new diagnostics,
readback and rotation checks identical. Run each timing invocation alone.
The main and supplemental runs need no diagnostic updates.

```bash
export CDK_RSX_BENCH_TMPDIR="$PWD/tmp"
B=benches/crypto/lean-vm
run_leanvm_proof_set() {
  local arm=$1 width=$2 scheme=$3 group=$4 rounds=$5 batches=$6
  shift 6
  local fixtures=$scheme out="$D/$arm-$width-$scheme-$group"
  if [[ $group == edge ]]; then fixtures=edge; fi
  env -u LD_LIBRARY_PATH bun "$B/run.mjs" --artifact "$D/$arm-$width" \
    --fixtures "$D/$fixtures-0" --corpus "$D/$fixtures-0/corpus.bin" \
    --variant "$D/$fixtures-1" --variant "$D/$fixtures-2" \
    --variant "$D/$fixtures-3" --variant "$D/$fixtures-4" \
    --scheme "$scheme" --batches "$batches" --rounds "$rounds" \
    --mode clean --scoped --delta --pocket-ic "$POCKET_IC_BIN" --out "$out" "$@"
}
for width in 32 64; do
  for scheme in sphincs xmss; do
    n=100
    batches=100
    extra=()
    if [[ $scheme == xmss ]]; then
      n=400
      batches=$(IFS=,; echo "${main[*]}")
      extra=(--permuted-500)
    fi
    for arm in original candidate; do
      run_leanvm_proof_set "$arm" "$width" "$scheme" main 5 "$batches" "${extra[@]}"
      run_leanvm_proof_set "$arm" "$width" "$scheme" history 5 "$n" --history --diagnostics --readback
      run_leanvm_proof_set "$arm" "$width" "$scheme" diag 1 "$n" --diagnostics --readback
      run_leanvm_proof_set "$arm" "$width" "$scheme" profile 1 "$n" --profile --writes
      p="$D/$arm-$width-$scheme-profile"
      env -u LD_LIBRARY_PATH cdk-rsx profile symbolize \
        --artifact "$D/$arm-$width/lean-vm-bench.manifest.json" \
        --trace "$p/traces/profile-$n/trace.json.gz" --output "$p/symbol.json"
      run_leanvm_proof_set "$arm" "$width" "$scheme" plain 5 "$n" --ordinary
    done
    for group in main history diag profile plain; do
      node "$B/compare.mjs" --across-builds "$D"/{original,candidate}-"$width-$scheme-$group"
    done
    python3 "$B/regions.py" "$D"/{original,candidate}-"$width-$scheme-profile"
  done
  run_leanvm_proof_set candidate "$width" xmss edge 5 "$(IFS=,; echo "${edge[*]}")"
  node "$B/compare.mjs" --single "$D/candidate-$width-xmss-edge"
done
```
