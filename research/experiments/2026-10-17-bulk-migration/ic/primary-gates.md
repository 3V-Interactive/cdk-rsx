# Independent IC gates: allocator and Map migration

Measured on 18 October 2026 with actual wasm64 artifacts and existing typed
`pocket-ic=16.0.0` helpers. [IC constraints](ic-constraints.md) pin the release
binary/source and define finite limits, rollback and metric boundaries.

## Inputs and reproduction

Baseline `1eadee26811bbee62521ae24abee52154adda695` has SDK inventory
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
Allocator runtime source is `2de2dea16735e58bab11b83f5da28dfdb8bbb27f`;
Map runtime source is `ad36f0c108c702f7d5b87b6d9dd633ccca4ac300`.
Later checkout commits during builds add research evidence. Each `*-build.json`
pins its actual checkout, full SDK/fixture input hashes and all Wasm hashes.
Canonical build, Candid and toolchain reports are in [evidence](evidence).
Both fresh native descriptor and Wasm root compilations are required, followed
by actual export/Candid verification. Unique source snapshots use fresh mtimes.
The migration fixture has fourteen endpoints; allocator fixtures have six/seven.
Candidate Map V1 bytes reuse the fresh baseline exactly, with
[separate lineage](evidence/map-v1-lineage.json). No SDK edits occurred here.

Run from the repo, using a checkout of the named frozen SDK as SDK_ROOT:

```sh
source ver1/tools/env.sh
export RUSTFLAGS='' CARGO_ENCODED_RUSTFLAGS='' CARGO_BUILD_JOBS=6
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
LANE=research/experiments/2026-10-17-bulk-migration/ic
cargo build --offline --locked --manifest-path "$LANE/runner/Cargo.toml" --target x86_64-unknown-linux-gnu
python3 "$LANE/build.py" baseline --sdk ver1 --fixture canister --versions v1 v2 fail
python3 "$LANE/build.py" allocator-candidate --sdk "$SDK_ROOT/ver1" --fixture allocator-canister --versions v1
python3 "$LANE/build.py" map-candidate --sdk "$SDK_ROOT/ver1" --fixture canister --versions v2
export POCKET_IC_BIN=/path/to/verified/pocket-ic-16
bash "$LANE/run.sh" baseline --large
bash "$LANE/run.sh" baseline --large-mib=256
bash "$LANE/run.sh" baseline --payload --repeat3
bash "$LANE/run.sh" baseline
```

Build allocator baseline using the baseline SDK and the identical fixture.
Use allocator-controls-canister for automatic-caller controls. Run those probes
with ICMIG_RUNNER_BIN set to the compiled allocator/allocator-controls binary.
run.sh creates short socket paths; owned servers are killed and reaped. Raw
receipts retain historical worktree paths for provenance; documentation links
resolve in the repository. Actual binaries, caches and source snapshots are ignored.

## Allocator

[Primary comparison](comparison-allocator.json) covers nine trim geometries and
two handoff scenarios, both placements, three freshly installed trials: 66 scopes.
All 66 decrease. Results, source/final state and all thirteen before/after
Store/memory counters match exactly. Repeats are exact. Trim gains range
0.1278–20.1356%; whole-handoff gains 0.07254–0.86126%.

The handoff proves reuse of original source Index/Payload offsets by another
resource, fresh incarnations, zero initialization and later target reads.
Live source sentinels and the saved root survive. Per artifact, eighteen
first/middle/final-release traps restore callable source data, Store counters,
both arena capacities and executable hash. Sixty-six WrongOwner traps preserve
source/target data and counters. These are raw Store qualification probes with
generated lifecycle, not service authoring examples or full-conversion timing.
No raw IC backing-image hash is claimed.

[Automatic-caller comparison](comparison-allocator-controls.json) has twelve
matched fresh scopes, all lower and all results/state/counters equal:

| Scope | Retained instructions | Stable instructions |
| --- | ---: | ---: |
| Free last live group member | 415,817 → 414,845 | 91,699 → 91,142 |
| Retire and completely reclaim | 523,546 → 520,885 | 194,613 → 193,197 |

Two previous frees prepare one live member outside the counter. Measurement
encloses the last complete root write scope, or detachment plus finalization
and complete reclamation. The fixture's initial build used wrong import paths
and a u64 instead of usize budget. It was corrected and rebuilt for both SDKs;
the [compiler failure](evidence/allocator-fixture-compile-failure.log.gz) remains.

An additional [zero-budget diagnostic](comparison-allocator-zero.json) reuses the
exact primary Wasms: retained 5,320 → 5,350 and stable 84,996 → 85,026
instructions in all three fresh trials (+30, +0.564%/+0.0353%). All state and
counters match. Root accepts this explicit constant no-op residual; the 78
nonzero-work scopes above all decrease. No runtime guard was added to hide it.

## Map conversion and later operations

[Scalar comparison](comparison-map-candidate.json): six populations/placements
(100/10,000/100,000), 42 operation rows. Thirty-eight equal; four maximum-key
inserts cost exactly +1 instruction at 10k/100k in both placements (at most
0.000108%). All 156 memory comparisons equal. Root accepted this negligible
residual explicitly; this is not a zero-regression result. Post-upgrade prefix
decreases 1.80–55.26%.

[Payload comparison](comparison-map-candidate-repeat3.json): 100/4,096/49,152
entries, both placements, ten operations, three snapshot-restored repeats.
Forty-two of sixty rows decrease, eighteen equal, none increase. All 2,262
memory comparisons equal; repeated instructions/memory are exact. These are
repeated states, not three independent populations. Prefix decreases 16.61–38.04%.

Every transformed value/key and full cardinality are checked. Adopted payload
identity/bytes survive. Later controls include hit/miss, checked scan, overwrite,
maximum/interior insert, remove, sixteen gap fills, the known 31→32 payload
capacity boundary and 32→33 key split. Mutations restore their stated bases.
No tracking cost is subtracted or normalized.

Complete charged-install cycles at 100 entries increase 0.3575% retained/
0.3528% stable for scalar, 0.0595%/0.0454% for payload despite lower prefixes.
Compilation/system/tail costs occupy a different interval; the larger binary
does not establish an exact decomposition. Raw cycle charges remain preserved.

## Larger fresh baseline

[128 MiB](baseline-large-results.json) and [256 MiB](baseline-large256-results.json)
both pass late failure after complete migration/cleanup, callable V1 restoration,
all data checks, and subsequent successful conversion in both placements.
Logical payload is three parts changed and one adopted; every byte is checked.
These are non-consuming baseline controls.

| Logical bytes | Placement | Startup prefix | Allocated bytes before → after | Payload backing extent after |
| --- | --- | ---: | ---: | ---: |
| 134,217,728 | retained | 28,961,809,213 | 541,098,752 → 541,102,848 | 955,990,528 |
| 134,217,728 | stable | 29,814,881,343 | 541,098,752 → 541,102,848 | 956,039,168 |
| 268,435,456 | retained | 57,868,740,166 | 1,082,422,016 → 1,082,426,112 | 1,910,653,440 |
| 268,435,456 | stable | 59,582,471,169 | 1,082,422,016 → 1,082,426,112 | 1,910,702,080 |

The prefix ends at startup bind after conversion/cleanup; compilation,
pre-upgrade and the remaining lifecycle tail are excluded. Capacity names the
payload backing; raw receipts include both arenas and management sizes. These
extents are not peaks. Resource preflights precede both sizes. 256 MiB uses the
same Wasms with a bounded population parameter. Fifteen explicit ticks at
128 MiB and 29/30 at 256 MiB are not DTS slice counts. Query/queued-update
observations remain in raw receipts and describe only those observed runs.

Repeated trials disable PocketIC execution-rate throttling: both instruction/
install-code debit and heap-delta rates. Per-execution instruction/page budgets
remain; the [configuration review](ic-constraints.md) corrects earlier shorthand. The [consuming research](consuming-gates.md) records separate instrumented
peak/reuse proof and both rejected policies. Hash, ordered authoring and final
combined/default controls continue separately.
