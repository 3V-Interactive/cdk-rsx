# Direct signature verification and aggregate costs on the IC

13 December 2026 · Local PocketIC · SIMD128 · Protocol 7

Every aggregate in this study is produced off-chain. On the IC, the caller
supplies an independent expected set and the proof. The verifier checks the
authenticated program, execution and deferred evaluation. The guest accepts
leanXMSS or leanSPHINCS. ML-DSA-44 uses direct verification.

## Comparing equal work

We regenerated 500 raw records per lean family with the pinned upstream
generators. The XMSS keys are pruned single-leaf fixtures. The application
sends every signature and public key for direct verification. For a proof,
it sends every expected key/message pair in canonical order and the full
proof. A successful aggregate establishes the whole expected set. Only
direct verification returns individual decisions in source order.

The [join](../../../../benches/crypto/pq/windows.mjs) reconstructs each
protocol 7 claim list from the original signed records, checks the input
hashes, ordered decisions, history policy, mode and profiler identity and
matches all three paths by size and sample. For each size, take 25 windows
starting at records 0, 100, 200, 300 and 400 in a circular corpus, five
cycles. The tables use the 24 samples after the first at each size. Only
the first size on a new installation includes the cold call. At N500 the
input order changes but the entire canonical request repeats. This is a
separate control for the cost of rechecking the same set.

The ordinary handler owns a decoded packet. The clean handler borrows Wire
bytes and restores its grant during the update. Both XMSS handlers verify
two records at once with independent decisions, then check an odd tail.
Only the request needs a grant for XMSS. SPHINCS also uses 648 bytes for
verification. The scoped proof handler restores the request and a 512 KiB
opening table. These are local benchmark changes. No allocator or executor
change was made. Heavy16, production round throughput and checkpoint latency
were outside this run.

Whole instructions include the page charge. A dirty region is 64 KiB.
Committed KiB come from 4 KiB heap changes cross-checked against the scheduler,
including any other changes made by the handler. Each table reports separate
medians. A lower dirty count can coexist with a higher committed delta.

## Direct clean or aggregate

At 400 changing XMSS signatures on wasm64, **direct cleanup cut committed
heap from 1,556 to 16 KiB** while saving 2.45M whole instructions. The
optimized proof used 23.77M fewer instructions than direct clean and
554,734 fewer Wire bytes. Its higher page cost and 484 KiB committed heap
still matter under pressure. At 100 XMSS signatures the aggregate already
saved ingress, while direct verification took less than one third of the
instructions. At 100 leanSPHINCS signatures, the aggregate roughly halved
instructions but committed 416–480 KiB compared with 12 KiB direct.

Each cost cell gives **whole instructions in millions / committed KiB**.
Direct columns use the control build with the XMSS x2 adapter. The ML-DSA
change below is independent of these rows. The last two columns give
median argument bytes before ingress framing.

| Wasm | Records | Ordinary | Clean | Prior proof | New proof | Direct B | Proof B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | XMSS 32 | 24.054 / 144 | 23.855 / 16 | 263.431 / 996 | 245.430 / 408 | 62,918 | 172,103 |
| 32 | XMSS 99 | 73.169 / 400 | 72.566 / 20 | 273.143 / 1,032 | 254.834 / 420 | 194,640 | 171,063 |
| 32 | XMSS 100 | 73.748 / 400 | 73.145 / 16 | 272.807 / 1,028 | 254.588 / 420 | 196,606 | 170,431 |
| 32 | XMSS 400 | 293.046 / 1,556 | 290.625 / 16 | 284.047 / 1,048 | 265.352 / 424 | 786,406 | 231,672 |
| 32 | XMSS 500 repeated | 366.143 / 1,936 | 363.117 / 12 | 284.497 / 164 | 265.883 / 88 | 983,006 | 238,456 |
| 32 | SPHINCS 100 | 539.937 / 1,136 | 537.900 / 12 | 286.600 / 1,112 | 267.632 / 416 | 571,806 | 204,591 |
| 64 | XMSS 32 | 24.480 / 144 | 24.204 / 16 | 270.411 / 960 | 250.871 / 468 | 62,918 | 172,103 |
| 64 | XMSS 99 | 74.320 / 400 | 73.650 / 20 | 280.433 / 1,020 | 260.469 / 480 | 194,640 | 171,063 |
| 64 | XMSS 100 | 74.910 / 400 | 74.239 / 16 | 280.076 / 1,020 | 260.218 / 480 | 196,606 | 170,431 |
| 64 | XMSS 400 | 297.450 / 1,556 | 294.998 / 16 | 291.668 / 1,040 | 271.227 / 484 | 786,406 | 231,672 |
| 64 | XMSS 500 repeated | 371.628 / 1,936 | 368.583 / 12 | 292.203 / 64 | 271.771 / 120 | 983,006 | 238,456 |
| 64 | SPHINCS 100 | 546.885 / 1,136 | 544.803 / 12 | 294.290 / 1,100 | 273.755 / 480 | 571,806 | 204,591 |

**The repeated XMSS500 proof regressed on wasm64.** It committed 56 KiB
more despite saving 20.43M instructions and dirtying 17 fewer regions. On
wasm32 it committed 76 KiB less. Reordering every raw signature repeatedly
can produce identical sorted proof bytes. No result here estimates the
delta of a new 500-key set on every call.

| Wasm | Records | Ordinary dirty / page M | Clean dirty / page M | New proof dirty / page M |
| --- | --- | ---: | ---: | ---: |
| 32 | XMSS 400 | 28 / 4.48 | 16 / 2.56 | 33 / 16.80 |
| 64 | XMSS 400 | 28 / 4.56 | 16 / 2.56 | 36 / 17.36 |
| 32 | SPHINCS 100 | 22 / 3.52 | 12 / 1.92 | 33 / 16.80 |
| 64 | SPHINCS 100 | 22 / 3.60 | 12 / 1.92 | 36 / 17.36 |

Separate history installations overwrote a single aligned 4 KiB page on
each verification. Warm committed medians increased by exactly 4 KiB in
all four rows and all four arms. The direct prefix came from the first
record, the aggregate prefix from the canonical claims. The runner checked
the actual page bytes by query. This measures a controlled overwrite.
Showtime's append, retained records and other application-specific work
need their own measurements.

The single-use guest preparation on the XMSS sweep cost 6,972,227,003
instructions on wasm32 and 7,133,675,576 on wasm64. At the measured
XMSS400 median difference, approximately 276 or 301 successful groups
respectively pay for this setup in instruction savings alone. This
calculation omits off-chain proving, waiting, ingress and memory limits.
The [proof study](../2026-12-13-pq-proof4/README.md) records cold starts,
both module identities, the allocation and page breakdown, false deferred
claims, recovery, recursive proofs and the larger retained program.
The specialized execution-only helper assumes the aggregate wrapper
validated inverse-rate log 2. Use the recording verifier for other rates.

### Where proofs first saved instructions

An additional matched XMSS sweep used 350, 355 and every even size from
360 through 378. These are warm medians in millions of whole instructions.
Wins count the 24 individually matched calls where the proof used fewer
instructions than direct clean. The one-time guest setup is excluded.

| Records | wasm32 clean | wasm32 proof | Wins | wasm64 clean | wasm64 proof | Wins |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 360 | 261.659 | 265.551 | 0 | 265.594 | 271.547 | 0 |
| 362 | 263.099 | 265.234 | 0 | 267.057 | 271.225 | 0 |
| 364 | 264.540 | 265.379 | 0 | 268.519 | 271.372 | 0 |
| 366 | 265.980 | 265.225 | 24 | 269.981 | 271.216 | 0 |
| 368 | 267.580 | 265.506 | 24 | 271.604 | 271.501 | 20 |
| 370 | 269.020 | 265.338 | 24 | 273.065 | 271.331 | 24 |
| 372 | 270.461 | 265.540 | 24 | 274.528 | 271.536 | 24 |

The first sampled median wins were 366 and 368 respectively. At 368
on wasm64 the proof cost up to 174,018 more instructions on some inputs
and saved up to 628,449 on others. Use these as workload-specific brackets.
The extra committed bytes and off-chain delay can outweigh the marginal
savings, particularly when updates frequently approach the heap delta limit.

## Direct ML-DSA-44

The [pair path](../../../../cdk-rsx/crates/crypto/mldsa/README.md#verify-two-fresh-keys)
pairs adjacent singleton key groups after sorting. Groups with repeated
keys prepare once and reuse that matrix. Odd tails use one preparation.
Each signature yields an independent verdict at its original index.
A malformed response can drop one lane before expansion. The reported
key count tracks input groups. No key or decision persists between calls.

Each cell is **control → candidate** in millions of whole instructions.
These are the medians of nine warm calls after one initial call per size
in ascending order. The first three populations rotate the same 500 signed
records by 100. At 500, all messages recur in a different order. The last
population uses five disjoint groups of 500 freshly generated keys. We
rotate by 500, so every key changes on successive requests at every size.
A key returns after five calls. Only the original three populations ran 99.

| Wasm | Count | One key | Ten keys | Distinct | Complete turnover |
| --- | ---: | ---: | ---: | ---: | ---: |
| 32 | 32 | 12.550 → 12.556 | 18.637 → 18.654 | 32.426 → 29.877 | 32.447 → 29.899 |
| 32 | 99 | 36.069 → 36.087 | 47.644 → 47.672 | 98.947 → 91.144 | — |
| 32 | 100 | 36.410 → 36.428 | 48.088 → 48.116 | 99.930 → 91.966 | 99.945 → 91.980 |
| 32 | 500 | 176.687 → 176.775 | 201.409 → 201.507 | 496.958 → 457.136 | 496.950 → 457.128 |
| 64 | 32 | 13.053 → 13.066 | 19.238 → 19.263 | 33.178 → 30.629 | 33.201 → 30.652 |
| 64 | 99 | 37.610 → 37.645 | 49.708 → 49.756 | 101.278 → 93.474 | — |
| 64 | 100 | 37.966 → 38.002 | 50.175 → 50.223 | 102.285 → 94.320 | 102.300 → 94.334 |
| 64 | 500 | 184.428 → 184.600 | 210.692 → 210.877 | 508.732 → 468.907 | 508.725 → 468.899 |

At N100 distinct, the candidate saved **7.97% on wasm32 and 7.79% on
wasm64**. One and ten keys regressed by less than 0.14% across the table.
The workspace stayed at 28,736 bytes. The paired canister grew 9,394 bytes
on wasm32 and 9,810 bytes on wasm64. The [standalone study](../2026-12-13-pq-mldsa4/README.md)
measured stack high-water falling from 1,488 to 1,136 and 1,504 to 1,200
bytes respectively. Those probes exclude Wire and the surrounding handler.

For both arms and both widths these sizes dirtied 6, 10, 10 and 33
regions respectively. Page charges were 0.96M, 1.60M, 1.60M and 5.28M.
Warm committed heap was 12 KiB, except 8 KiB for 500 with one or ten keys.
The N100 clean workspace and request together borrowed and cleared 405,542
bytes. A separate fresh N100 install committed 36 KiB, charging 100.497M →
92.532M instructions on wasm32 and 102.851M → 94.886M on wasm64.

On the negative control sequence at N100, commitment mismatches took
99.933M → 91.969M on wasm32 and 102.288M → 94.323M on wasm64. The early
hint failure took 73.232M → 37.834M and 74.599M → 38.556M. The schedule
also checked alternating verdicts, a truncated request and a subsequent
valid call. All outputs were checked in original order. Additional mixed
verdicts at 99, 100 and 500 retained the savings. The XMSS controls also
checked mixed and late-invalid lanes and odd tails. After truncation the
next XMSS100 clean call committed 20 KiB on both widths.

### Where the instructions went

We symbolized the second N100 update of each fresh profile replay. All four
ledgers reconciled with no unexplained work and no truncation flags. The
unprofiled call in the same position matched the complete cost and delta.
These are billed charges attributed to physical functions or sampled block
boundaries. They are separate from the [isolated phase probes](../2026-12-13-pq-mldsa4/README.md#where-the-savings-come-from)
for public decoding, SHAKE expansion, matrix arithmetic, transforms and
challenge sampling.

| Attribution | wasm32 control | wasm32 pair | wasm64 control | wasm64 pair |
| --- | ---: | ---: | ---: | ---: |
| Whole update | 99,935,694 | 91,971,172 | 102,290,124 | 94,325,016 |
| Paired Keccak permutation | 50,164,000 | 60,823,850 | 50,492,000 | 61,221,550 |
| Scalar Keccak permutation | 20,124,800 | 2,118,400 | 20,170,400 | 2,123,200 |
| Specialized sort helpers | 33,344 | 33,344 | 40,296 | 40,296 |
| Shared byte comparisons | 16,946 | 16,946 | 18,538 | 18,538 |
| Outer verification function | 17,275 | 17,219 | 19,018 | 19,526 |
| Blocks touching verdict scatter | 2,900 | 5,900 | 2,900 | 6,900 |

The sort rows sum physical sort functions specialized on the
`scratch::verify` comparator. Shared `bcmp` can include work outside sorting.
The last row counts blocks once if either archived boundary in
`canister/src/scratch.rs` contains `verdicts[`. It overlaps the outer
function and includes neighboring operations. There is no separate exact
store charge. The combined permutation cost fell by 7.35M and 7.32M.
Matrix expansion already filled both lanes. The savings came primarily
from pairing the public-key and final transcript hashes.

### Latency and controls

The first full-turnover runs overlapped compilation and other experiments.
At N100 on wasm32 the untraced median went from 32.26 to 44.62 ms despite
lower instructions. We repeated the complete turnover workload in fresh
installations, one process at a time pinned to CPUs 20–23 and 52–55 in
control, pair, pair, control order per width. The instruction medians and
heap costs reproduced. These are local untraced milliseconds for nine
warm calls in each run, including transport. The host was shared.

| Wasm | Count | Control then pair | Pair then control, shown control → pair |
| --- | ---: | ---: | ---: |
| 32 | 100 | 29.38 → 28.76 | 29.02 → 28.08 |
| 32 | 500 | 108.73 → 102.21 | 105.61 → 100.99 |
| 64 | 100 | 29.93 → 28.84 | 29.23 → 29.16 |
| 64 | 500 | 109.19 → 103.99 | 105.40 → 105.92 |

There is no uniform latency guarantee. Select the fresh-key path for its
installed instruction savings. Retain the single-key path for group reuse.

## Qualification boundary

The direct runs, including the serial rechecks, covered 4,394 ordinary
traced updates, 16 profile replay calls and 1,070 untraced controls.
All 4,410 traced calls had one attempt and cross-checked committed deltas,
zero stable change and no observed heap limit event. All 102 crypto and
PQ host tests passed, including live delta controls. The 2,814 proof
captures and 224 untraced proof calls are counted separately.

A clean checkout of `b38ccfa0a8d9534b85a75eb44632032c23787ff3` qualified
165 root harness tests across platform, the PQ benchmark and the seven
crypto packages, with two external XMSS checks run separately. Both
passed against 500 valid and 500 invalid upstream rows and their traces.
The root result SHA-256 was
`5f014657aeb7eb5c43786bf92dd2a4840d6735b477d752f4916ec6cda517a9c3`.
The private leanVM workspace passed 38 release tests, the state fixture
eight, and the worker driver three Python tests. The two canister
dependency trees with all features enabled excluded the prover.

A separate integrated smoke run in Google Chrome 159.0.8154.58 exercised
both browser builds, 20 new workers per build, two additional signatures
per worker and 120 independently checked signatures total. No long tasks
or Wasm growth were observed. SHA-256 was
`1a612b6d79d4b7a714191a4af9fbf8c602c2da934d1a67bd8c034a33f3b61ae7`
for scalar and
`726cad56e1837e1e14c3c9a7e739790dd2844661442ee301d9fff3e25e67212c`
for SIMD. Use the [browser qualification](../2026-12-13-pq-browser4/README.md)
for the larger 22,400-signature experiment and hybrid protocol limits.

See the [downstream archive rehearsal](../2026-12-13-pq-packages4/README.md)
for release ordering, the [worker comparison](../2026-12-13-pq-worker4/README.md)
for native proving and memory policy, and the [durable leaf experiment](../2026-12-13-pq-xmss4/README.md)
for the signer trust boundary. A client cannot infer safe XMSS leaf use
from aggregate verification.

## Direct artifact identities

The canonical builds used pinned Rust nightly-2026-10-15
`7df81381d027710708209f36b98d11b1c88f8d2e`, Node 24.22.3 and the
[delta profiler](../2026-12-13-scratch-delta/README.md)
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
Each source receipt reported unchanged inputs. The two control receipts
have different commits and identical inputs. The candidate archives include
the new browser benchmark files as well as ML-DSA and its scratch adapter.
The browser crate is outside the canister dependency graph.

| Direct build | Unified commit | Wasm bytes | Prepared SHA-256 |
| --- | --- | ---: | --- |
| Control 64 | `2781888dada400d360d416d58e17ce3d760a1ce6` | 438,054 | `6055b972eceeb29640d440d8d016dc67db902a622f7d55b4b399ac9862ad8595` |
| Control 32 | `594cca04611e3e49543cfdcec903f41aed662577` | 413,777 | `18b89561032dae4b339a351e1b64ca6bb27387943a662b174fc5b7a295e1e6c9` |
| Pair 64 | `f170f54bd40089436aac3dbb3eae889d1d84fd53` | 447,864 | `b631c0e7b0be87259fcf65690e69896ab25cfb16d44408c4fd82dee9a8490fe8` |
| Pair 32 | `f170f54bd40089436aac3dbb3eae889d1d84fd53` | 423,171 | `d7fcb0cd30e9a849778b7919b24609be30ee48edcd625aa54f2b1131a4fc34f4` |

For each digest, sort manifest source records by repository-relative path
in byte order. Hash lines of lowercase SHA-256, two spaces, path and LF.
The SDK subset uses exactly the paths starting with `cdk-rsx/`. Other
inputs include the isolated Cargo home.

| Source | SDK tree | SDK paths and digest | Full paths and digest |
| --- | --- | --- | --- |
| Control | `3bdcb46c276fa9e876ccdd7e41aa1df5f9b309f0` | 4,773 · `bdc84c0ddf19c9f370103184e264c8790dc6450cce7629acc2eb26cfdcb8a136` | 22,403 · `32c45b3045cd9dba60a5c198c7189c4505f9798eab871bb71f428286f1712b4c` |
| Pair | `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` | 4,774 · `5285866b67dd487c7995b5c05150c4e999ffe6ba28c4739184be41e12137789a` | 22,407 · `81ed7fa928981ba2105826a8900b3ec21325d2f0f6253980b190081089c83f5f` |

## Reproduce the comparisons

Use the [direct setup and build commands](../../../../benches/crypto/pq/README.md#committed-heap-delta-on-successive-updates)
with the revisions above. Build each target in a fresh directory, with
`--features simd128-ntt,scratch-bench --archive-sources --debug-artifacts`.
Run the host tools from the integrated checkout. The extra 2,500-key
validation and 500-row rotation landed in `cce299e9c`. The initial
turnover runs used an isolated copy with identical runner sources.
The smaller rotations need no new dispatch. Use the same input directory
for both arms. OpenSSL generates new keys each time, so two independent
corpus generations do not make a matched pair.

For the proof folders follow the [proof commands](../2026-12-13-pq-proof4/README.md#reproduction-and-identities).
Set `D` to those outputs, `P` to the direct experiment root, and
`POCKET_IC_BIN` to the pinned binary. Use Bash. The following examples
assume the four direct builds in `$P/ref32`, `$P/ref64`, `$P/opt32` and
`$P/opt64`. Each command creates a new result directory.

```bash
set -euo pipefail
source tools/env.sh
unset LD_LIBRARY_PATH
B=benches/crypto/pq
mkdir "$P/rotation"
for i in 1 2 3 4 5; do
  node "$B/corpus.mjs" ml-dsa-44 500 distinct "$P/rotation/$i"
done
cat "$P/rotation"/{1,2,3,4,5} > "$P/rotation/ml-distinct"
for bits in 32 64; do
  for arm in ref opt; do
    dir="$P/$arm$bits"
    export CDK_RSX_WIRE_RUNTIME="$dir/pq.wire.runtime.mjs"
    host=(--artifact "$dir" --bits "$bits" --pocket-ic "$POCKET_IC_BIN")
    ml=(--scheme ml-dsa-44 --modes clean --history off)
    for pop in distinct mixed one-key; do
      node "$B/scratch.mjs" "${host[@]}" "${ml[@]}" --corpora "$P/inputs" \
        --out "$dir-ml-$pop" --population "$pop" --batches 32,99,100,500 \
        --rotate-by 100 --rounds 9 --plain
    done
    node "$B/scratch.mjs" "${host[@]}" "${ml[@]}" --corpora "$P/rotation" \
      --out "$dir-churn" --batches 32,100,500 --rotate-by 500 --rounds 9 --plain
    node "$B/scratch.mjs" "${host[@]}" "${ml[@]}" --corpora "$P/inputs" \
      --out "$dir-mlbad" --batches 99,100,500 --pattern mixed --rotate-by 100 --rounds 4
    node "$B/scratch.mjs" "${host[@]}" "${ml[@]}" --corpora "$P/inputs" \
      --out "$dir-mlfull" --rounds 4 --profiles
    cdk-rsx profile symbolize --artifact "$dir/pq.manifest.json" \
      --trace "$dir-mlfull/traces/0-clean-0-profile-1/trace.json.gz" --output "$dir-source.json"
  done
  for suffix in ml-distinct ml-mixed ml-one-key mlbad mlfull churn; do
    node "$B/scratch-summary.mjs" --compare-builds "$P/ref$bits-$suffix" "$P/opt$bits-$suffix"
  done
  dir="$P/ref$bits"
  export CDK_RSX_WIRE_RUNTIME="$dir/pq.wire.runtime.mjs"
  host=(--artifact "$dir" --bits "$bits" --pocket-ic "$POCKET_IC_BIN" --corpora "$P/inputs")
  node "$B/scratch.mjs" "${host[@]}" --scheme lean-xmss --out "$dir-xfull" \
    --rounds 4 --history off --plain --profiles
  for run in xmss-main sphincs-main xmss-history sphincs-history xmss-edge; do
    scheme=${run%-*}
    group=${run#*-}
    history=off
    [[ $group != history ]] || history=on
    raw=xmss-distinct
    plain=()
    case $run in
      xmss-main) sizes=32,99,100,380,385,387,388,390,392,393,395,400,405,410,500 ;;
      xmss-edge) sizes=350,355,360,362,364,366,368,370,372,374,376,378 ;;
      xmss-history) sizes=400; plain=(--plain) ;;
      sphincs-main) sizes=100; raw=lean-distinct; plain=(--plain) ;;
      sphincs-history) sizes=100; raw=lean-distinct ;;
    esac
    node "$B/scratch.mjs" "${host[@]}" --out "$dir-$run" --scheme "lean-$scheme" \
      --modes ordinary,clean --history "$history" --rotate-by 100 --rounds 24 \
      --batches "$sizes" "${plain[@]}"
    for proof in original candidate; do
      if [[ $group == edge && $proof == original ]]; then continue; fi
      node "$B/windows.mjs" "$dir-$run" "$D/$proof-$bits-$run" "$P/inputs/$raw" \
        > "$dir-$run-$proof.json"
    done
  done
done
```

All input files held public test data only. The OpenSSL 3.6.5 ML-DSA
corpora had SHA-256 values below. The lean input hashes and corresponding
guest and proof artifacts are recorded in the proof study.

| ML-DSA file | SHA-256 |
| --- | --- |
| 500 distinct | `40a0fd11f5bc1170f017299e0222c5afacd7a91bb2eae3dbb9b51dbdfd248ed9` |
| 500 with ten keys | `53818928d4aefeb8a53e5c367373a895eab2f316e5deada951480aa4074f18bd` |
| 500 with one key | `76b0abb2b48eb0b699fea26ac2cc9969fdbdb31b5fae92b13769cefbec25dcdd` |
| 2,500 distinct | `2db5deca0a5b9af57d04dfc7c38910659d7d5f8d051d04651f2a019b2909d562` |
