# Post-quantum signature benchmark

Use the [shared harness](../README.md) for staged primitives and this
[small canister](canister/src/lib.rs) for fresh requests. The latter builds
for both IC pointer widths without the full benchmark's native C dependencies.
The [leanVM workspace](../lean-vm/README.md) measures the proof path separately.
All three use local PocketIC. The [Chromium test](browser/README.md) exercises
the portable primitives independently of IC imports.

## What counts

Every direct update contains two one-byte selectors and a bounded Wire byte
buffer of consecutive public key, 36-byte message and signature records.
The reply contains the admission decision, count, number of key groups,
body counter and one verdict per record in input order. The harness requires
every decision, including every negative, to match the expected value. Each
installation starts with a no-op and sends a truncated record before the valid
cohorts. Neither keys nor results survive an update.

| Scheme | Record bytes | Backend names in selector order |
| --- | ---: | --- |
| ML-DSA-44 | 3,768 | reference, streaming, prepared, paired |
| leanSPHINCS | 5,718 | reference, fixed, paired |
| SLH-DSA-SHAKE-128s | 7,924 | reference, fixed, paired |
| leanXMSS | 1,966 | scalar, paired, x2 |

The standard controls use fips204 and fips205 with the empty context.
The leanSPHINCS control uses the pinned parameters and ordinary Keccak.
leanXMSS uses pruned test keys with a single signed leaf each. Its paired
path works within one record. `x2` hashes across adjacent records, returns
two independent decisions and checks an odd tail with the paired path.
Only distinct and identical populations are available for this fixture.
There is no SDK leanXMSS signer or persistent leaf counter.
`prepared` and `paired` in ML-DSA sort up to 500 indices by the full public
key. Both charge sorting and key preparation. In the scratch benchmark the
workspace path pairs adjacent groups of one signature each. It processes
repeated groups and an odd tail with one prepared matrix at a time. Every
decision goes back to its original position. A malformed lane may skip
expansion while its sibling is checked independently. The `prepared_keys`
field counts distinct input keys for these grouped methods, including
the streaming control that deliberately expands a repeated key again.
See the [ML-DSA group comparison](mldsa4/README.md) for paired, prepared
and mixed scheduling on the same input. The other schemes verify each
record independently, including identical repetitions.

The body counter surrounds verification, output allocation and scatter.
Whole instructions come from the committed execution including Wire and page
charges. Also retain all-attempt round instructions, discarded attempts,
memory completeness, stable pages and local elapsed time. The 2 MiB limit
applies to the complete Wire argument. Signed ingress adds its own overhead.
At 500 signatures ML-DSA and leanXMSS fit directly. The runner explicitly records
cohorts whose records alone exceed the limit. It never substitutes a smaller
batch or counts two updates as one.

## Build and create inputs

Run in Bash at the repository root with Node 24 and OpenSSL 3.6 supporting
both signature schemes. Set `POCKET_IC_BIN` to the absolute path of the
[benchmark binary](../README.md) and `LEANVM` to the clean pinned checkout
described in the [proof guide](../lean-vm/README.md). Each build and result
directory must be fresh. Keep the Cargo target exclusive until both builds
finish. The host can load the generated Wire runtime from the first artifact.

```bash
set -euo pipefail
mkdir -p tmp
P=$(mktemp -d "$PWD/tmp/pq.XXXXXXXX")
export TMPDIR="$P/temp" CARGO_TARGET_DIR="$P/target"
source tools/env.sh
npm ci --ignore-scripts --prefix tests/pocketic
cargo fetch --manifest-path cdk-rsx/Cargo.toml --locked
cargo fetch --manifest-path benches/crypto/Cargo.toml --locked
B=benches/crypto/pq
for bits in 64 32; do
  python3 cdk-rsx/tools/build-app.py --manifest-path benches/crypto/Cargo.toml \
    --package cdk-rsx-crypto-pq-bench --name pq --out-dir "$P/direct$bits" \
    --wasm-target "wasm$bits-unknown-unknown" --debug-artifacts \
    --features simd128-ntt --archive-sources --offline --locked
done
export CDK_RSX_WIRE_RUNTIME="$P/direct64/pq.wire.runtime.mjs"
export CDK_RSX_CLI="$(command -v cdk-rsx)"
node --test benches/crypto/artifacts.test.mjs "$B/run.test.mjs"
mkdir "$P/inputs"
for pop in distinct one-key mixed; do
  ml=500 slh=100 lean=100
  if [[ $pop == distinct ]]; then slh=256 lean=500; fi
  node "$B/corpus.mjs" ml-dsa-44 "$ml" "$pop" "$P/inputs/ml-$pop"
  node "$B/corpus.mjs" slh-dsa-shake-128s "$slh" "$pop" "$P/inputs/slh-$pop"
  bash benches/crypto/cases/src/lean_sphincs/generate.sh \
    "$LEANVM" "$pop" "$lean" > "$P/inputs/lean-$pop"
done
bash benches/crypto/cases/src/lean_xmss/generate.sh \
  "$LEANVM" distinct 500 > "$P/inputs/xmss-distinct"
```

OpenSSL creates new keys and signatures each time. Persist only the public
corpora and timing receipts in ignored storage. Reuse those exact files when
comparing artifacts. The runner rechecks every standard signature in OpenSSL.
The pinned upstream generator independently verifies the leanSPHINCS corpus
and checks its negative mutations for the first 100 distinct rows. For short
distinct runs the [checked fixture](../cases/src/lean_sphincs/distinct.bin)
already supplies those 100 rows. `one-key` varies the message, `mixed` rotates
ten keys at N100 and `identical` repeats the entire first row as a control.

## Measure

Use `--scratch-artifact` with `run.mjs` to exercise the ordinary typed
update on a fresh build that also exposes scratch controls. This checks
the extended interface and leaves the scratch configuration unset.
The [aggregate comparison](compare.mjs) accepts scoped or typed proof runs
and requires matching verification mode, history setting and entry point
across the proof directories. When both sides have cross-checked scheduler
data, it also compares committed bytes separately from dirty heap regions.

For changing batches, pass the same ordered `--variant DIR` options as
the proof runner. Use one scheme and batch size, `--patterns valid`,
distinct keys and no instruction profiles. The first input is the usual
corpus prefix. Each extra directory supplies exactly one batch in
`corpus.bin`. Set `--samples` to the proof runner's `--rounds` value.
Each round cycles through the original batch and all variants. The
comparison checks each pair in order, including repeated rounds. Keep the
first call separate when computing warm medians. The [matched experiment](../../../research/crypto/experiments/2026-12-13-pq-ic3/README.md)
shows why reused prefixes can understate committed bytes.

```bash
for bits in 64 32; do
  opts=(--artifact "$P/direct$bits" --bits "$bits" --corpora "$P/inputs"
        --pocket-ic "$POCKET_IC_BIN")
  samples=1
  if [[ $bits == 64 ]]; then samples=3; fi
  common=ml-dsa-44,lean-sphincs,slh-dsa-shake-128s
  node "$B/run.mjs" "${opts[@]}" --schemes "$common" --out "$P/sweep$bits" \
    --batches 1,8,16,32,64,85,100,128,256,500
  node "$B/run.mjs" "${opts[@]}" --schemes "$common" --out "$P/matrix$bits" --samples "$samples" \
    --populations distinct,one-key,mixed,identical --patterns valid,invalid,mixed,early
  node "$B/run.mjs" "${opts[@]}" --out "$P/paired$bits" --schemes lean-sphincs \
    --backends paired --samples 2 --batches 1,8,16,32,33,36,52,56,60,62,64,66,68,70,72,76,80,85,91,92,93,96,100,104,128,256,320,360,500
  node "$B/run.mjs" "${opts[@]}" --out "$P/xmss$bits" --schemes lean-xmss \
    --samples 2 --batches 1,8,16,32,64,85,100,128,160,192,224,256,320,500
  node "$B/run.mjs" "${opts[@]}" --out "$P/xmss-matrix$bits" --schemes lean-xmss \
    --samples 2 --batches 99,100 --populations distinct,identical --patterns valid,mixed,invalid
done
node "$B/run.mjs" --artifact "$P/direct64" --out "$P/profile" --bits 64 \
  --corpora "$P/inputs" --pocket-ic "$POCKET_IC_BIN" --batches 1 --profiles \
  --schemes "$common" --backends paired
```

`invalid` changes the ML-DSA commitment or last authentication node.
`mixed` changes every other record. `early` uses an invalid hint endpoint
or first WOTS+C counter only on qualified fixtures. See the exclusions in
`results.json`. Every profile has an unprofiled twin. Inspect the ledger,
coverage and observer delta separately from primary rows. Keep the canonical
build, source bundle, public corpus and traces together when analyzing.

To compare two direct builds, run the same sweep on the same public files
and use `node "$B/replay.mjs" "$P/before" "$P/after"`. The join checks each
request digest, population, preparation count and ordered decision vector.
It keeps retries, discarded instructions and incomplete attempt memory
separate from the committed execution. It excludes diagnostic calls.

To compare proofs, pass the matching proof-run directories after the direct
directory, population and backend. Generate all prefixes using the
[proof guide](../lean-vm/README.md) with the same guest and corpus. The comparison checks the target, guest, proof module, raw
prefix hash, independently reconstructed sorted claim bytes, work counts
and complete memory accounting. It reports the first strict saving at a
measured size for each metric. Guest preparation is returned separately.
The 500-claim leanSPHINCS proof remains unmatched.

```bash
node "$B/compare.mjs" "$P/paired64" distinct paired \
  "$D/rows64-sweep" "$D/rows64-large" "$D/rows64-breakpoints"
node "$B/compare.mjs" "$P/matrix64" one-key paired "$D/rows64-prove-one-key"
node "$B/compare.mjs" --xmss "$P/xmss64" distinct x2 "$D/rows64-xmss"
```

To resolve adjacent counts, also generate the three
[extra proof populations](../../../research/crypto/experiments/2026-12-13-pq-proof2/README.md#additional-distinct-key-trials).
With the same artifacts and public inputs, run these direct measurements
per width inside the measurement loop. Use the proof directories for the
corresponding width and range as the last arguments to `compare.mjs`.

```bash
node "$B/run.mjs" "${opts[@]}" --out "$P/sp-edge$bits" --schemes lean-sphincs \
  --backends paired --samples 2 --batches 65,67,69
node "$B/run.mjs" "${opts[@]}" --out "$P/x-edge$bits" --schemes lean-xmss \
  --backends x2 --samples 2 --batches 86,87,88,89,90
node "$B/run.mjs" "${opts[@]}" --out "$P/x-near$bits" --schemes lean-xmss \
  --backends x2 --samples 2 --batches 91,92,93,94,95,96,97,98,99
```

## Staged registry

Use the shared artifact for `keccak256`, `shake128-840`, `shake256-64` and
`shake256-16` with suffixes `-baseline`, `-scalar`, `-fixed`, `-simd2` and
`-simd2-fixed`. Fixed dispatch uses 32, 34, 36, 58, 64, 66, 72, 76 or 80 input bytes.
Use size 36 for `lean-sphincs.verify` and its `.fixed`, `.paired` and
`.early` variants. Distinct staged records stop at 100. ML-DSA key generation
and signing require valid inputs. Verification uses `mldsa44.verify.` followed
by `fresh`, `one-key`, `mixed-keys` or `early` and the suffix `.upstream`,
`.stream`, `.prepared` or `.paired`. Staging uses a nonempty ML-DSA context and
adjacent groups for partial reuse. Report setup, run and control separately.

The direct build above opts into the ML-DSA public transforms. Omit
`--features simd128-ntt` to build the scalar transform control. The browser
build accepts the same feature. The shared benchmark forwards the same
option as `--features mldsa-simd128-ntt`. A separate artifact with unchanged
corpora keeps the transform comparison independent of the upstream control.
To count requested native heap allocations for the same body, run

```bash
cargo run --manifest-path benches/crypto/Cargo.toml --offline --locked \
  --profile test -p cdk-rsx-crypto-pq-bench --example allocations -- "$P/inputs"
```

This checks all thirteen backends with the first 100 distinct records. It excludes
Wire decoding, stack frames, host reads and allocator metadata.

## Committed heap delta on successive updates

The [scratch runner](scratch.mjs) compares the ordinary typed update with
four local controls. All receive the same complete bounded Wire packet and
return the same Report schema. The scoped handler uses the SDK's synchronous
argument source to copy the packet once. It explicitly decodes the tuple
and borrows the byte string. The handler restores storage before encoding
the owned reply. The standard client uses the `fresh_verify_pq` codec for
both endpoints. The custom endpoint has raw method metadata.

| Mode | Wire request | Verifier storage | Restoration |
| --- | --- | --- | --- |
| ordinary | Typed, owned | Original | None |
| verifier | Typed, owned | In place | Verifier only |
| reuse | Borrowed | In place | None, laboratory control |
| clean | Borrowed | In place | Both in one grant |
| input | Borrowed | Original | Request only |

Use the same compiler, setup and public input generation as above. Only
`ml-*` and `lean-*` files are required. Set `POCKET_IC_BIN` to the absolute
path of the [delta profiler](../../../research/crypto/experiments/2026-12-13-scratch-delta/README.md).
The runner pins this build independently. The ordinary [runner](run.mjs)
also accepts `--delta` with that binary and its ordinary two-method artifact.
Without the flag it retains the earlier pin and reports unavailable delta.

```bash
unset LD_LIBRARY_PATH
for bits in 64 32; do
  dir="$P/scoped$bits"
  python3 cdk-rsx/tools/build-app.py --manifest-path benches/crypto/Cargo.toml \
    --package cdk-rsx-crypto-pq-bench --name pq --out-dir "$dir" \
    --wasm-target "wasm$bits-unknown-unknown" --features simd128-ntt,scratch-bench \
    --archive-sources --debug-artifacts --offline --locked
  export CDK_RSX_WIRE_RUNTIME="$dir/pq.wire.runtime.mjs"
  opts=(--artifact "$dir" --bits "$bits" --corpora "$P/inputs" --pocket-ic "$POCKET_IC_BIN")
  for scheme in ml-dsa-44 lean-sphincs; do
    node "$B/scratch.mjs" "${opts[@]}" --out "$P/$scheme-$bits" \
      --scheme "$scheme" --rounds 32 --plain
  done
  node "$B/scratch.mjs" "${opts[@]}" --out "$P/profile-$bits" --history off \
    --compact --rounds 1 --modes ordinary,clean --profiles
  if [[ $bits == 64 ]]; then
    node "$B/scratch.mjs" "${opts[@]}" --out "$P/long" --history on --compact \
      --scheme ml-dsa-44 --rounds 512 --modes ordinary,clean
  fi
done
node "$B/scratch-summary.mjs" "$P"/{ml-dsa-44,lean-sphincs,profile}-{64,32} \
  "$P/long" >"$P/summary.jsonl"
```

Each mode and history setting gets a fresh installation. One cold N100
update precedes the requested warm count. Every next request rotates by
17 complete records by default. In compact mode, `--rotate-by 100` advances
one whole N100 window on a 500-record corpus. The full sequence also exercises small and large
batches, one-key and mixed-key groups, negatives and recovery. The optional
history overwrites one separate 4 KiB heap page with the counter and
record prefix. An out-of-band query checks every byte after each update.
`--plain` repeats the cold call and up to five warm calls on fresh installs
without either observer. `--profiles` repeats the first pair and instruction
profiles the second update. Use only a private, quiescent server.

The [summary tool](scratch-summary.mjs) replays each measured call against
the trace digest, receipt and system ledger. It pairs ordered verdicts,
preparation counts, retained bytes and request hashes before reporting
differences. Scope exit includes the performance counter and return overhead.
The instruction difference between clean and reuse isolates the incremental
cost of restoration. The complete comparison is in the
[direct results](../../../research/crypto/experiments/2026-12-13-scratch-direct/README.md).

### Match rotating direct and aggregate requests

Select `--scheme lean-xmss` to run `x2` with the distinct upstream corpus.
The verifier already uses bounded stack storage. Its three modes are
`ordinary` (owned packet), `reuse` (borrowed packet kept dirty) and
`clean` (borrowed packet restored before returning). Each pair yields
two separate verdicts. An odd tail uses single-record paired verification.

Use the scratch build above and a separate installation per mode. For example,
this sequence makes 25 calls at each size, restarting at the first record
each time the size changes. The first call of each size is reported separately.
At 500 all five rotations have the same canonical claims.

```bash
sizes=32,99,100,380,385,387,388,390,392,393,395,400,405,410,500
node "$B/scratch.mjs" "${opts[@]}" --scheme lean-xmss --modes ordinary,clean \
  --history off --rotate-by 100 --rounds 24 --batches "$sizes" --out "$P/direct-windows"
node "$B/scratch-summary.mjs" "$P/direct-windows"
node "$B/windows.mjs" "$P/direct-windows" "$proof_run" "$P/inputs/xmss-distinct"
```

Set `proof_run` to the [leanVM runner](../lean-vm/README.md) output for
the same ordered sizes and five 100-record offsets, five cycles, scoped clean
updates and the same history setting. The join reconstructs the canonical
claim bytes, checks raw record hashes and reports setup separately. With
history enabled both routes overwrite a dedicated 4 KiB page. The stored
prefix comes from raw records on direct calls and sorted claims on proof calls.

For three independent windows including N500, supply 1,500 ordered records
as `xmss-mixed` or `lean-mixed`. Use `--population mixed --rotate-by 500
--rounds 8` with the same three 500-record blocks passed to the proof
runner in order, two as variants, over three cycles. A small prefix may
contain distinct keys even when the complete file repeats keys. The
[join](windows.mjs) validates the full population, both trace sets, profiler
settings and shutdown receipts. It requires different canonical statements
across disjoint windows. The [worked example](../../../research/crypto/experiments/2026-12-13-pq-round5/reproduce.md)
also compares native worker outputs before installation.

`--batches` also accepts ML-DSA and leanSPHINCS with `--population`
(`distinct`, `mixed` or `one-key`) and `--pattern` (`valid`, `invalid`
or `mixed`). Use `--plain` to repeat the complete explicit size list without
observers. Use the separate default schedule for malformed inputs, recovery
and detailed profiles.

To compare two builds, rerun the identical scratch command in a fresh
directory for each artifact, then run
`node "$B/scratch-summary.mjs" --compare-builds "$control" "$candidate"`.
This rechecks both trace sets, matching their profiler, runner sources,
Wire interface, record order, history, scratch grants and decisions. The
reply includes the measured body counter, so its digest may differ between
builds. Comparisons within one build still check identical replies when
replaying a mode.

At 500 signatures a circular shift of 500 records keeps the same keys.
To replace every key on each successive call, generate five distinct
500-record files, concatenate them in order as `ml-distinct` under a
fresh corpus directory and use `--scheme ml-dsa-44 --population distinct
--batches 32,100,500 --rotate-by 500`. The runner verifies all 2,500
signatures with OpenSSL and checks uniqueness across files. The first
window recurs on call six. The limit stays at 500 signatures per update.
