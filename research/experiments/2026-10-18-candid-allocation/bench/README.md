# Current wasm64 allocation-locality qualification

The selected 32 KiB codec allocation domain reduces the 100k heap application's
complete endpoint instruction means by 70–80%, with a worst 1.79% regression
across the ordinary 144-row application matrix. The longer 1,024-call traces
retain that improvement, with a worst 1.83% durable-control regression. See the
[compact comparison](comparison.md), [full matched rows](codec32-comparison/comparison.json)
and [long matched rows](long-comparison/comparison.json). Candid wire encoding,
decoding validation, business rules and collection algorithms are unchanged.

Each size N means N account rows, N inventory rows and max(10,N/10) receipt rows.
The largest canister contains 210,000 records. Population is committed before
measurement. Cases restore the same populated state, perform one untimed no-op,
and execute the complete sequence without intervening diagnostics. Primary
means include all calls and the normal generated synchronous endpoint through
return, with the observer's small instrumentation/prepaid-tail overhead.
Scheduler-only round overhead is excluded; actual cycle debits are separate.
These endpoints do not have body timers or phase probes. Client work is excluded.

The normal matrix covers sizes 100/10k/100k, twelve cases and three repetitions.
Its distributed cases repeat one fixed permutation's 32 distinct inputs; repeated
trials are reproducibility evidence, not 96 independent inputs. The long matrix
extends the same action formulas to 1,024 distinct IDs/inputs at 100k, one trial.
The original 32 inputs are its prefix. Its chunked before/after inspections respect
the unchanged canister query limit and never enter the measured sequence.

## Frozen packets

| Packet | SDK source revision | Measured intervals / updates | Scope |
|---|---|---:|---|
| [baseline](baseline) | `b8e099dc` | 432 / 3,852 | Current wasm64 before the change |
| [terminal-first](terminal-first) | `cb5b01e6` (same SDK as `b9d8d06b`) | 432 / 3,852 | Rejected general allocator policy |
| [codec256](codec256) | `378284f3` (same SDK as `b4d843f2`) | 432 / 3,852 | Initial 256 KiB domain |
| [codec32-screen](codec32-screen) | `920f4928` (`b4d843f2` + `1342f5ef`) | 144 / 1,284 | Focused 100k screen |
| [codec32](codec32) | `920f4928`, exact screen Wasms | 432 / 3,852 | Selected full matrix |
| [long-baseline](long-baseline) | Exact baseline Wasms | 12 / 12,288 | Longer trace reference |
| [long-codec32](long-codec32) | Exact selected Wasms | 12 / 12,288 | Longer trace qualification |

All normal full matrices include original-versus-observer size-100 behavioral and
memory identity checks, in addition to the binary transform's preservation proof.
The focused and long packets reuse their already qualified exact artifacts.
Every measured reply and affected-state inspection matches an independent model;
baseline and candidate traces, results and inspected state match each other.
All raw observer sum/count/no-op checks pass. The upstream stable-structures
control intentionally remains wasm32 and is exactly unchanged across candidates.
RSX controls are actual wasm64; this does not restore RSX wasm32 support.

Artifacts, server/tool hashes, source inventories, compiler receipts and reused
artifact lineage are retained in each packet. Wasm binaries remain in the ignored
measured archives named by controls/artifact-reuse metadata; their hashes and
observer-preservation proofs are committed. The canonical raw result is
`results.json.gz`; redundant uncompressed/per-cohort outputs remain only in those
ignored archives. All owned servers were stopped. The [packaging proof](packaging-proof.json)
identifies raw hashes and original locations. Read the [IC review](../ic-review.md)
and [rejected allocator pressure experiments](../allocator-locality.md).

## Reproduction and limits

Use the frozen SDK revision, pinned compiler, PocketIC 16 and ordinary
`bash bench/app-scenarios/run.sh` for each full matrix. Keep the output physically
inside that checkout because the source auditor enforces that boundary. Set
`BENCH_SIZES=100,10000,100000`, `BENCH_TRIALS=3`, `BENCH_JOBS=4`, a short
repository-local `TMPDIR`, and a distinct archive. The root worktree used
`/srv/shared/code/icrustmem/bench/target` as its shared build cache. Rejected and selected candidate directories also retain `sdk.patch` against the
base revision and source-reconstruction proofs, so their exact sources can be
recreated even without the local experimental branch. Do not audit an
old campaign against changed current source: its inventories deliberately require
the recorded revision. The 32 KiB screen's documentation conflict was resolved
before execution; an additional source-freeze receipt proves all compiled inputs
unchanged before the run.

The [long runner](long-runner) is a standalone host-only copy of the unchanged
typed PocketIC runner with narrowly recorded differences in its `origin.json`.
Build its pinned Cargo lock for the native host, then run `app-long-runner` with
`APP_SCENARIOS_ARCHIVE`, `POCKET_IC_BIN`, `BENCH_SIZES=100000`, `BENCH_TRIALS=1`
and `BENCH_JOBS=4`. The archive's `controls.json` selects the exact prior binaries;
no canister rebuild or instrumentation change is involved. Capture the long
runner, protocol, server and input hashes before and after, as these packets do.

Regenerate comparisons from compressed evidence into a fresh output directory:

```sh
python3 research/experiments/2026-10-18-candid-allocation/bench/compare.py \
  research/experiments/2026-10-18-candid-allocation/bench/baseline \
  research/experiments/2026-10-18-candid-allocation/bench/codec32 \
  tmp/candid-comparison-replay
```

Repeat with `long-baseline` and `long-codec32` for the long comparison. The script
checks matched actions, outcomes and state before deriving any mean. Raw sum/count
receipts remain the authority; aggregate observers do not provide whole-call
medians or P95 values.

IC main/stable capacities remain unchanged across selected baseline/candidate
cohorts. These are capacities, not live bytes, allocator headroom or fragmentation.
The codec domain reserves 32 KiB from the existing 14 MiB runtime arena; its native
pressure tests and fallback/lifetime guarantees are separate from these app
measurements. Actual async/KEEP/query/trap qualification is also separate and is
not implied by these synchronous application traces. Regional metering explains
the locality hypothesis, but these experiments do not count page faults or
partition CPU versus memory-tracking charges.
