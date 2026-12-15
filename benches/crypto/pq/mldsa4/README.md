# ML-DSA-44 group policies on installed wasm32

The [direct comparison](../../../../research/crypto/experiments/2026-12-13-ml-direct/README.md)
uses three independent installs of each build. The same [scoped Wire
method](../canister/src/scratch.rs) sorts indices by the full public
key, checks every signature and scatters verdicts into original order.
Every policy clears the input and the same 28,736-byte workspace before
returning. `prepared_keys` counts input groups even if a key is streamed
multiple times or an invalid lane is rejected before expansion.

| Mode | Policy |
| --- | --- |
| `clean` | Pair adjacent singleton groups. Prepare a repeated group once and prepare each unmatched singleton. |
| `prepare` | Prepare once per key, including every singleton. |
| `stream` | Take consecutive pairs in sorted order regardless of reuse. Prepare an odd tail. |

The [generator](groups.py) makes public deterministic OpenSSL records.
The [runner](../scratch.mjs) verifies each record with Node OpenSSL and
checks the entire order of keys. At 85 and 32 signatures it uses distinct
keys, a single key, 13 keys cyclically and one shared key every third
record among singletons. At 84 signatures it uses 42 and 28 cyclic keys
so every group contains exactly two or three records. Each cell has one
initial call and 12 more calls rotating three windows at record offsets
0, 85 and 170. The first call of a later cell is a transition on a warm
canister. Mixed verdicts, malformed hints, altered commitments, a truncated
packet and recovery follow. No stateful key cache or history is enabled.

## Reproduce

Use the [pinned build tools](../../../../docs/building.md), an exclusive,
populated Cargo home including the locked Wasm standard library build,
OpenSSL 3.6.5, WABT, Node 24, the installed PocketIC JS dependencies and
the [pinned delta profiler](../../../../research/crypto/experiments/2026-12-13-scratch-delta/README.md).
Set `POCKET_IC_BIN` to its absolute path. The current checkout provides the
benchmark scripts. The [builder](installed.sh) records the requested Git
trees, exports the selected SDK and benchmark to a disposable directory
and calls the canonical app builder there. Record those tree identities
even if Git reports a surrounding checkout in the build manifest.
The scalar control disables vector code in the cloned configuration and
dependency features. WABT checks the entire installed module.

```bash
set -euo pipefail
unset LD_LIBRARY_PATH
source tools/env.sh
mkdir -p tmp
D=$(mktemp -d "$PWD/tmp/groups.XXXXXXXX")
Q=benches/crypto/pq
export CDK_RSX_BENCH_TMPDIR="$PWD/tmp"
export CDK_RSX_CLI=$(command -v cdk-rsx)
python3 "$Q/mldsa4/groups.py" "$D/inputs"
for variant in base pair combined scalar; do
  flavor=simd
  case $variant in
    base) rev=1d5ea0afe ;;
    pair) rev=159371edd ;;
    combined) rev=3116e07a8 ;;
    scalar) rev=3116e07a8; flavor=scalar ;;
  esac
  bash "$Q/mldsa4/installed.sh" "$rev" "$flavor" "$D/$variant"
  app="$D/$variant/app"
  export CDK_RSX_WIRE_RUNTIME="$app/pq.wire.runtime.mjs"
  node "$Q/scratch.mjs" --artifact "$app" --bits 32 --corpora "$D/inputs" \
    --pocket-ic "$POCKET_IC_BIN" --out "$D/$variant/rows" --scheme ml-dsa-44 \
    --ml-groups --history off --rounds 12 --plain --profiles
  node "$Q/scratch-summary.mjs" "$D/$variant/rows" > "$D/$variant.jsonl"
done
for variant in base pair scalar; do
  node "$Q/scratch-summary.mjs" --compare-builds "$D/$variant/rows" \
    "$D/combined/rows" > "$D/$variant-comparison.jsonl"
done
```

The [summary](../scratch-summary.mjs) reopens the raw traces and scheduler
records. It checks matching work, whole instructions, heap and stable delta.
Use `phase=sustained` for the warm medians. `body` spans ordering, key setup,
verification and verdict construction. It excludes argument copying, Wire
framing, restoration and reply. Page charges are part of the whole call.
The two-call detailed profile uses only `clean`. Check the second call's
`source.status` before using its named Wasm boundaries. Host timing uses
the separate untraced sequence.

## Separate phase diagnostics

Use Python with `wasmtime==51.0.0`, GNU sed and WABT. The scripts first
compile an ordinary [probe](probe.rs). They preserve phase boundaries
only in a second disposable copy and insert a probe around each named SDK
call. The counters include instrumentation. The probe checks the verdict
order, stack restoration, buffer guards, linear capacity and expected
call counts. It receives sorted rows, so it excludes the canister's sort.

```bash
for rev in 1d5ea0afe 3116e07a8; do
  bash "$Q/mldsa4/direct.sh" "$rev" "$D/phase-$rev"
  python3 "$Q/mldsa4/direct.py" "$D/phase-$rev" "$D/inputs"
done
```

The [earlier standalone comparison](../../../../research/crypto/experiments/2026-12-13-pq-mldsa4/README.md)
uses `build.sh` to enable pairing only on its candidate. Here both arms
already pair singleton keys. The [worker qualification](../browser/README.md)
uses randomized signatures separately.

For a shorter latency comparison, run the three SIMD builds on one
private server. Each cell has one initial call and 18 timed calls per
build. The [driver](alternate.mjs) rotates the order after each set of
three requests. Each window occupies each build position twice. Each
request goes to the same three installations in sequence. Median paired
differences can differ from differences of medians. These timings include
local server and client overhead.

```bash
export CDK_RSX_WIRE_RUNTIME="$D/base/app/pq.wire.runtime.mjs"
node "$Q/mldsa4/alternate.mjs" "$D/inputs" "$D/alternate" \
  "$D/base/app" "$D/pair/app" "$D/combined/app"
```
