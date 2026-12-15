# IC signature verification and the cost of aggregation

13 December 2026 · Local PocketIC · SIMD128 · Protocol 7

**Choose by the limiting resource.** For 100 changing leanSPHINCS
signatures on wasm64, verifying the aggregate took **294.3M** instructions.
Direct verification with scratch cleanup took **544.8M**, but committed
only **12 KiB** per warm update. The aggregate committed **1,100 KiB**
and incurred a page charge of 20M instructions. The two paths solve
different application needs. A direct batch returns individual verdicts.
A proof establishes the entire expected set or fails.

The [native worker](../2026-12-13-pq-prover3/README.md) generates every
proof off-chain. The IC only verifies. Account separately for the time to
collect signatures and prove, and the one-time authenticated program setup.
The specialized verifier and upstream protocol remain experimental.

## Changing requests

Whole billed instructions already include the page column. Dirty counts
64 KiB heap regions. Committed counts changes in 4 KiB pages as reported
by both the scheduler and the tracker. They can move in opposite directions.
These are warm medians over 24 updates per row, each following one cold
verification. No history writes. All stable deltas were zero.

| Batch | Wasm | Path | Whole | Page charge | Dirty | Committed KiB | Wire request B |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| leanSPHINCS 100 | 64 | Direct typed | 546,884,574 | 3,600,000 | 22 | 1,136 | 571,806 |
| | 64 | Direct clean | 544,802,515 | 1,920,000 | 12 | 12 | 571,806 |
| | 64 | Proof clean | 294,290,090 | 20,000,000 | 54 | 1,100 | 204,591 |
| | 32 | Direct typed | 539,937,227 | 3,520,000 | 22 | 1,136 | 571,806 |
| | 32 | Direct clean | 537,900,074 | 1,920,000 | 12 | 12 | 571,806 |
| | 32 | Proof clean | 286,603,120 | 19,280,000 | 50 | 1,112 | 204,591 |
| leanXMSS 400 | 64 | Direct typed | 297,449,881 | 4,560,000 | 28 | 1,556 | 786,406 |
| | 64 | Proof clean | 291,667,782 | 19,840,000 | 53 | 1,040 | 231,672 |
| | 32 | Direct typed | 293,046,012 | 4,480,000 | 28 | 1,556 | 786,406 |
| | 32 | Proof clean | 284,050,166 | 19,120,000 | 49 | 1,048 | 231,672 |

Each route used a fresh install and the same five windows in the same order,
repeated five times. Each window starts 100 records later in a circular
corpus of 500 distinct signers. SPHINCS windows are disjoint, XMSS windows
overlap by 300 records. The XMSS keys are pruned fixtures. Each signed
record stays intact. The direct host verifies all decisions and the proof
host independently reconstructs both sorted claim lists. The [join](../../../../benches/crypto/pq/compare.mjs)
checks raw signature digests, claims, order, setup, route and completed work.
The direct clean replay additionally matched all 25 direct typed request
hashes and ordered verdicts on each width. There is no direct clean
leanXMSS benchmark in this build.

Cold heap costs differed. In wasm64/32 order, SPHINCS direct clean
committed 36/36 KiB, typed 1,140/1,140 KiB and proof 2,468/2,204 KiB.
XMSS typed committed 1,560/1,560 KiB and proof 2,452/2,164 KiB.
A warm direct clean SPHINCS batch always committed exactly 12 KiB.
[Scratch controls](../2026-12-13-scratch-controls/README.md) explain why
restoring the heap in the same update works and why page charges remain.

One-time proof preparation cost 7,129,336,828 / 6,968,484,091 instructions.
Dividing by median paired savings and rounding up gives about **29 / 28**
SPHINCS batches of 100 against direct clean, or **1,233 / 775** XMSS
batches of 400 against direct typed. These estimates assume sustained
warm rates and charge the full guest to one scheme. Both schemes can share
one prepared guest. They exclude installation, off-chain proving and
ingress pricing. They are separate from the two calls needed to amortize
the [incremental change to an existing verifier](../2026-12-13-pq-verify3/README.md).

## Where aggregate verification first cost fewer instructions

The direct route here is the ordinary typed update with paired SPHINCS
or two-record XMSS. Proof uses borrowed input and a clean opening table.
Both receive complete fresh requests. Each cell below is one successful
call. The transition excludes guest preparation.

| Scheme | Wasm | N | Direct | Proof |
| --- | ---: | ---: | ---: | ---: |
| leanSPHINCS | 64 | 52 | 284,835,030 | 288,593,512 |
| | 64 | 53 | 290,267,729 | 288,704,644 |
| | 32 | 52 | 281,183,205 | 281,242,213 |
| | 32 | 53 | 286,547,255 | 281,269,242 |
| leanXMSS | 64 | 392 | 291,591,394 | 291,834,798 |
| | 64 | 393 | 292,465,891 | 291,704,581 |
| | 32 | 387 | 283,809,679 | 284,348,643 |
| | 32 | 388 | 284,388,662 | 283,591,880 |
| leanXMSS | 64 | 500 | 371,627,727 | 292,207,057 |
| | 32 | 500 | 366,143,286 | 284,503,234 |

All nine SPHINCS sizes 50–58 and 44 XMSS sizes 368, 376, 380–416,
420, 424, 428, 432 and 500 matched on each width. All later sampled
sizes favored the proof. Other batches, signer distributions, direct
routes and builds may shift the transition. In particular at N52 wasm32
the difference was just 59,008 instructions. These sweeps reuse growing
prefixes. XMSS N400 typed on wasm64 committed only 36 KiB following N399,
compared with 1,556 KiB when the window moved. Use the changing runs
above for heap decisions. See [proof-side measurements](../2026-12-13-pq-verify3/README.md#additional-sizes-for-direct-verification-comparisons)
for the complete prefix matrix.

## Direct signature optimizations

The [ML-DSA public arithmetic](../2026-12-13-pq-mldsa3/README.md) uses
signed SIMD128 multiplication, fused transform stages and packed decoding.
On both sides, the paired verifier sorts by the full public key and prepares
one matrix per distinct key. The leanSPHINCS update reuses short Keccak
inputs and groups paired rounds. All rows use clean storage and no history.
These comparisons rotate by 17 records per request. Distinct medians use
12 warm updates. One-key and mixed each use four. Mixed uses ten keys.
Instruction medians are rounded to the nearest whole instruction.

| Scheme and keys, N100 | Wasm | Before | Selected | Saved |
| --- | ---: | ---: | ---: | ---: |
| ML-DSA-44 distinct | 64 | 106,724,567 | 102,285,833 | 4.16% |
| ML-DSA-44 one | 64 | 40,838,426 | 37,967,725 | 7.03% |
| ML-DSA-44 mixed | 64 | 52,939,705 | 49,925,634 | 5.69% |
| leanSPHINCS distinct | 64 | 552,143,600 | 544,800,977 | 1.33% |
| ML-DSA-44 distinct | 32 | 103,859,861 | 99,931,378 | 3.78% |
| ML-DSA-44 one | 32 | 38,972,559 | 36,410,992 | 6.57% |
| ML-DSA-44 mixed | 32 | 50,542,325 | 47,855,802 | 5.32% |
| leanSPHINCS distinct | 32 | 545,041,326 | 537,898,710 | 1.31% |

Across all 252 traced direct updates per build and width, both the page
charge and committed delta matched the control for every input. Sustained
distinct N100 ML-DSA charged 1.60M for pages and touched ten dirty regions,
SPHINCS 1.92M and twelve. Each committed 12 KiB with no history, 16 KiB
with a separate history page. No discarded attempts. The sequence includes
cold, changing, high-water and post-peak inputs, mixed, late-invalid and
early-invalid signatures, truncation and recovery. Each run also included
24 untraced controls with matching reports. Local untraced warm medians
over five distinct calls went from 48.47 to 31.40 ms for ML-DSA and
91.22 to 67.58 ms for SPHINCS on wasm64, 33.56 to 31.87 and 68.30 to
66.09 ms on wasm32. Shared-host load and sequential builds prevent a
latency conclusion. Standalone ML-DSA timings sometimes worsened.

### Why the fully unrolled Keccak candidate lost

The [standalone trial](../2026-12-13-pq-sphincs3/README.md) predicted
lower cost. Installed SPHINCS rose to 567,401,777 / 553,210,710 instructions,
2.76% / 1.50% above control. The hottest physical paired prefix function
contained 291 static `v128.store` instructions versus 84 in the control.
The [selected implementation](../../../../cdk-rsx/crates/crypto/hash/src/keccak/permutation.rs)
keeps the first round separate, then three groups of seven and two final
rounds. It alternates extra 44 and 20-bit rotations over ten pairs.
That left 85 static vector stores. These static counts are separate from
measured page changes.

| Profile, first warm N100 | Before | Fully unrolled | Grouped |
| --- | ---: | ---: | ---: |
| wasm64 paired prefix | 480,150,000 | 500,209,600 | 477,589,200 |
| wasm32 paired prefix | 475,610,400 | 488,336,800 | 473,010,800 |

On wasm64 the scalar SPHINCS permutation work also shifted from
54,701,300 to 25,802,500 plus 25,029,200 in the new scalar prefix.
In ML-DSA, the two full Keccak functions remained at 50,492,000 and
20,170,400 on wasm64. The physical verification function went from
13,204,316 to 9,121,916 with helper boundaries changing. Whole requests
decide selection. All instruction ledgers reconciled. Detailed stacks
truncated, so the breakdown uses physical functions from the prepared
artifacts and does not infer a complete call tree.

### Other users of the hash functions

First valid N16 typed updates. Each build also exercised N1, invalid and
mixed batches, two samples per case, a no-op and truncated controls.

| Scheme and backend | wasm64 before → selected | wasm32 before → selected |
| --- | ---: | ---: |
| SLH-DSA-SHAKE-128s reference | 836,040,059 → 836,040,059 | 822,519,118 → 822,519,118 |
| SLH-DSA fixed | 385,184,626 → 318,118,618 | 382,669,597 → 314,742,070 |
| SLH-DSA paired | 228,495,825 → 225,340,986 | 225,876,720 → 222,676,301 |
| leanXMSS scalar | 21,174,631 → 18,025,218 | 20,967,724 → 17,751,304 |
| leanXMSS paired | 16,105,694 → 15,042,782 | 15,876,563 → 14,790,915 |
| leanXMSS x2 | 12,819,892 → 12,766,564 | 12,566,369 → 12,512,233 |

Page charges stayed equal. In six of the 75 calls per width the selected
build committed **one more 4 KiB page**. All six were the first paired
SLH-DSA call after the fixed backend, 16 to 20 KiB at both sizes across
all three patterns. The second sample did not regress. Keep the paired
path as the lowest instruction option here, with that memory caveat.

## Reproduce the measurements

Build each direct source with the [PQ guide](../../../../benches/crypto/pq/README.md#committed-heap-delta-on-successive-updates)
using `--debug-artifacts --archive-sources --features simd128-ntt,scratch-bench`,
both targets, isolated output and one owner per cache. Use the same signed
corpora on both sides. The standard signature generator uses fresh keys.
Here `P` is the ignored experiment root, `B=benches/crypto/pq` and
`POCKET_IC_BIN` is the delta profiler below. The host at
`5d9c1ad1909ded105f5fad2fb69d08a9323dee8f` supports changing inputs.
The original single-prefix comparisons used the same typed update before
the variant option was added. Both widths replayed all 72 family cases
with equal body, whole, page and dirty counts using the updated runner.

```bash
unset LD_LIBRARY_PATH
for bits in 64 32; do
  dir="$P/scoped$bits"
  export CDK_RSX_WIRE_RUNTIME="$dir/pq.wire.runtime.mjs"
  opts=(--artifact "$dir" --bits "$bits" --corpora "$P/inputs" --pocket-ic "$POCKET_IC_BIN")
  dest="$P/clean$bits"
  node "$B/scratch.mjs" "${opts[@]}" --out "$dest" --modes clean --rounds 12 --plain --profiles
  node "$B/scratch-summary.mjs" "$dest" >"$dest.jsonl"
  for i in 0 1; do
    cdk-rsx profile symbolize --artifact "$dir/pq.manifest.json" \
      --trace "$dest/traces/$i-clean-0-profile-1/trace.json.gz" --output "$dest/$i-source.json"
  done
  node "$B/run.mjs" "${opts[@]}" --delta --scratch-artifact --out "$P/family$bits" \
    --schemes slh-dsa-shake-128s,lean-xmss --batches 1,16 --patterns valid,mixed,invalid --samples 2
done
```

Use [the native build](../../../../benches/crypto/lean-vm/fixture/README.md)
for `F` and its authenticated `G`. Build the [proof canister](../../../../benches/crypto/lean-vm/README.md#reproduce-from-the-repository-root)
without debug artifacts into `$P/proof64` and `$P/proof32`. These changing
cases use complete signed windows, five variants, one process per proof
file and a single verifier installation per path, width and scheme.

```bash
B=benches/crypto/pq
V=benches/crypto/lean-vm
for type in lean xmss; do
  scheme=sphincs; name=lean-sphincs; backend=paired; n=100; stride=5718; join=()
  if [[ $type == xmss ]]; then
    scheme=xmss; name=lean-xmss; backend=x2; n=400; stride=1966; join=(--xmss)
  fi
  flags=()
  src="$P/inputs/$type-distinct"
  cat "$src" "$src" >"$P/$type.double"
  for i in {0..4}; do
    d="$P/window-$type-$i"
    dd if="$P/$type.double" of="$d.bin" bs="$stride" skip=$((100*i)) count="$n" status=none
    "$F" --scheme "$scheme" --prover fast --guest "$G" "$d.bin" "$d" 12 "$n"
    mv "$d.bin" "$d/corpus.bin"
    if (( i > 0 )); then flags+=(--variant "$d"); fi
  done
  for bits in 64 32; do
    export CDK_RSX_WIRE_RUNTIME="$P/scoped$bits/pq.wire.runtime.mjs"
    first="$P/window-$type-0"
    direct="$P/direct-$type-$bits"; proof="$P/aggregate-$type-$bits"
    opts=(--artifact "$P/scoped$bits" --bits "$bits" --corpora "$P/inputs" --pocket-ic "$POCKET_IC_BIN")
    node "$B/run.mjs" "${opts[@]}" --out "$direct" --delta --scratch-artifact \
      --schemes "$name" --batches "$n" --patterns valid --samples 5 --backends "$backend" "${flags[@]}"
    node "$V/run.mjs" --artifact "$P/proof$bits" --fixtures "$first" --corpus "$first/corpus.bin" \
      --pocket-ic "$POCKET_IC_BIN" --out "$proof" --scheme "$scheme" --batches "$n" --rounds 5 \
      --mode clean --scoped --delta "${flags[@]}"
    node "$B/compare.mjs" "${join[@]}" "$direct" distinct "$backend" "$proof" >"$direct.json"
    if [[ $type == lean ]]; then
      node "$B/scratch.mjs" "${opts[@]}" --out "$P/windows$bits" --scheme lean-sphincs \
        --modes clean --compact --rounds 24 --rotate-by 100 --history off
      node "$B/scratch-summary.mjs" "$P/windows$bits" >"$P/windows$bits.jsonl"
    fi
  done
done
```

Discard sample zero for warm statistics. Use the remaining 24 pairs.
Compare the direct clean rows to typed by step, request length and SHA-256,
verdicts and checked count. For the size sweep omit variants, use one sample
per direct size and one proof round. Use the sizes above in ascending order
for direct. For proof use one SPHINCS run, one XMSS run for 368, 376, every
fourth size from 380 through 432, and 500, and a fresh run for the missing
27 XMSS integers from 381 through 415. Pass both XMSS output directories
to `compare.mjs --xmss`. Verify every reported cost against the matched
input sizes and hashes before computing the transition.

## Source and qualification

Direct builds used pinned rustc `7df81381d027710708209f36b98d11b1c88f8d2e`,
Node 24.22.3 and private PocketIC processes with profiler SHA-256
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
Each SDK input digest below covers 22,273 paths from the canonical receipt's
`sources` under `cdk-rsx/` sorted by repository-relative path in C order.
Hash each line as lowercase file SHA-256, two spaces, path, LF. Both widths
gave the same digest per source. Only the listed SDK cryptography changes
differed among the 22,401 direct build inputs.

| Build | Unified commit | SDK Git tree | SDK input SHA-256 |
| --- | --- | --- | --- |
| Control 64 | `3f616c6422059e05eef9dd518101f0fe7043ce38` | `403f2c30bf8870655307a093b44fc59f5519ad1b` | `6825fde974a49402021ca49d6e48d00955e6eb81af6675edfd189ae0acc7c574` |
| Control 32 | `8ff99fce7167ff8098f5efff11567a9d29450c3d` | Same | Same |
| Fully unrolled | `667860d3d01d1a3293d937c84d386c99e97fe486` | `3f410b3f5176f4c65c68e39e4f77f0ac897f3b20` | `97889417a93e355932e36ef6791b690a7013ba6b80ed918709c449f8d89c517c` |
| Selected | `5bf15b6e1d99561678266b926a8a05ec811c5320` | `5e652b23bb93ce8ae47202c7c3483dd4b06f64ba` | `f0a117b5027b22bdd4f50e6750d4707a3eef43555b3008c227ccfec5e5af0d3f` |

| Direct image | Wasm | Bytes | Prepared SHA-256 |
| --- | ---: | ---: | --- |
| Control | 64 | 417,520 | `1d4f748d631bbcb56482ff41ce8778f48c290bebd82166d1814a2b9511c4edfb` |
| Control | 32 | 392,623 | `1a52c258f759624506335ec1c5fbef78dc87d3b39445c29f0e876f7a88f1b75b` |
| Fully unrolled | 64 | 485,280 | `f08e4ec7dcb839a7d88b55e9f074e7ab2f6867fe47644eb177f1698bcfab997e` |
| Fully unrolled | 32 | 461,058 | `205a543974104d879228694bc4fd235159d3d830534d6518bcc7a2622bf1ae8e` |
| Selected | 64 | 437,745 | `1ac8128b57a2b513531402baed683aa913f3b795ab72c05005534802f0fd9575` |
| Selected | 32 | 413,493 | `cf7809e2631eeef6d34057a97be9886e957ccfe0f48c4865558e52f63767c72d` |

The root harness at `a01c05dffcd6327bee04c741a077f9fc587d0fcb` used the
selected SDK tree. It passed 94 tests. Both external XMSS checks passed
separately on 100 valid and 100 invalid upstream records. Result SHA-256
`eb540349b6d86715c1a78b9bb8cf2a70f17e03b8677fdb03a8bd07e837171f10`.
Both widths ran the ten cryptographic checks in the browser fixture under
Node and five SDK library suites with Wasm SIMD enabled. This round did
not qualify browser latency or secret-side behavior.

The aggregate rows use the exact non-debug [candidate images and SDK closure](../2026-12-13-pq-verify3/README.md#reproduction-and-identities)
at `fdce38df04cb5ce2c4ba735fb8200ded35497619`. For the changing runs
we reopened the immutable, verified bundles and installed fresh local
canisters. The proof module has no dependency on the direct SDK hash or
ML-DSA crate. Its locked normal dependency graph on both targets excludes
the aggregation and prover crates, including with all canister features.

A separate integration check at `0fc21b735a78fd030361e9f7f9044dee536d5cf5`
used SDK tree `7b678c631a20df9e30e01118887433b66a73a7b5` and 1,741 SDK
source records with digest `04e2b1126fe47006eb74b0e8aa51a3246e88b5dc681109fb5adcc5a420c93af3`.
Both release and debug-artifact builds excluded proving. All 72 diagnostic
updates passed, including recursive proof, false deferred value, rejection
and recovery. Relocated compiler path remapping and function ordering
changed the image hashes even at matching release sizes. The Wire sections
and all 158 named execution and verifier function bodies agreed after
demangling. The relocated results cover their own sequences only.
