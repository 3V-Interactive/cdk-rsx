# Final integrated migration qualification

Selected SDK inventory is
`08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215`.
This is a SHA-256 source-manifest digest, not a Git commit. It contains allocator
trim, the allocation-history Map writer and ordered constructors, plus the Hash
source optimization with ordinary target insertion. Neither consuming policy
nor the rejected grouped Hash target writer is selected.

The original measurements below used inventory
`53ddf74fc172661a194002faec58abf423ea2a161273e4f61aaec06cbfa09e4f`.
A fresh [selected build](selected-build.json) compiles all four Map V2/late-failure
artifacts against the selected SDK. [Actual byte comparisons](evidence/selected-map-artifact-lineage.json)
prove all four are identical to the measured artifacts, with unchanged Candid,
fixture source and exact baseline V1 lineage. Thus their measurements apply to
the selected Map artifacts without inventing a rerun. The Hash migration gate is
qualified separately by its own changed artifacts and receipts.

The original exact [build manifest](combined-final-build.json)
and [artifact/source audit](evidence/combined-final-artifact-audit.json) pin the
actual checkout, all fixture/SDK bytes, fresh native and Wasm compilations,
Candid/export inventory and all four V2/late-failure Wasm hashes. The SDK source
inventory matches its recorded freeze before and after building. The selected
SDK receives an independent before/after and current-byte guard in its new build.
[V1 lineage](evidence/combined-final-v1-lineage.json) reuses the identical
fresh baseline artifacts, with unchanged fixture source and fourteen endpoints.

## Scalar and uniform payload controls

[Scalar comparison](comparison-combined-final.json) covers six cohorts at
100/10,000/100,000 entries in both placements. Of 42 later operations, 38 are
exactly equal and four maximum-key inserts cost +1 instruction (at most
0.000108%). All 156 before/after memory comparisons match. Startup prefixes
fall 1.81–55.24%. The same negligible residual was explicitly accepted in the
isolated gate; this is not zero regression.

[Payload comparison](comparison-combined-final-repeat3.json) covers
100/4,096/49,152 changed entries in both placements and three exact
snapshot-restored repeats. Of sixty operation rows, 42 decrease and eighteen
are equal; none increase. All 2,262 memory comparisons match. Startup prefixes
fall 16.62–38.04%. The prepared 31→32 payload growth, 32→33 split and sixteen-gap
fill are included, alongside checked hit/miss/scan, overwrite, interior/maximum
insert and remove. Full transformed bytes and adopted identity are checked.
These are three restored states, not three independent source populations.

Complete charged installation cycles remain a separate measurement. At scalar
100 entries they increase 0.26940% retained / 0.26475% stable despite lower
prefixes; payload 100 cycles decrease 0.02785% / 0.04188%. Raw charges are
preserved without calibration or normalization. The isolated Map and public
ordered-constructor residuals retain their own source-specific receipts and are
not relabeled as these combined measurements.

## Actual 128 MiB upgrade and rollback

[Raw large receipt](combined-final-large-results.json) and
[baseline comparison](comparison-combined-final-large.json) use 49,152 changed
2,048-byte payloads plus 16,384 unchanged adopted payloads: 100,663,296 changed
bytes + 33,554,432 adopted bytes = 134,217,728 logical bytes. A separate
100-entry scalar Map also converts. Every payload byte is validated; changed
payload byte sums must change, while adopted identities and bytes survive.
The [resource preflight](evidence/combined-final-resource-preflight.json) precedes
this bounded cohort.

| Placement | Baseline startup prefix | Final prefix | Change | Allocated bytes before → after | Post-upgrade payload backing extent |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | 28,961,809,213 | 18,262,663,226 | −36.9423% | 541,098,752 → 541,102,848 | 955,990,528 |
| Stable | 29,814,881,343 | 18,474,294,282 | −38.0367% | 541,098,752 → 541,102,848 | 956,039,168 |

Both late-failure artifacts trap after complete conversion/activation/cleanup.
Callable V1, executable hash, all original/adopted data, all thirteen Store
counters and both arena capacities are restored. Subsequent successful upgrade
checks the complete transformed result. Before/after Store counters and backing
extents exactly match the fresh non-consuming baseline. These are committed
extents, not allocated/reserved high-water or replica/Rust-heap peaks. No final
integrated peak is claimed from the rejected consuming instrumentation.

Each large successful upgrade completes in ten explicit ticks; these are not
DTS slice counts. Pending queries in these runs return revision 1, and the
queued update returns revision 2 after success (revision 1 after rollback).
Their observations support the particular executions and the atomic boundary,
not a guarantee that every query timing returns a value. Complete charged-cycle
intervals are 24,532,847,908 retained / 24,744,499,756 stable and include the
submitted queued observer. The startup prefix excludes that observer.

## Fresh production-default control

The [fresh stable control](combined-final-default-control-results.json) succeeds
with PocketIC's default application-subnet configuration, without disabled rate
limiting, snapshots, restored state or a previous upgrade attempt. The same
128 MiB population is installed through bounded seed updates before upgrading.
Those seed messages naturally advance rounds; this does not prove that an
immediate empty install followed by upgrade avoids rate limiting.

Its startup prefix is 18,474,294,282, with ten explicit ticks and the same final
Store counters/backing extents as above. Every source/adopted/transformed byte
passes. It also observes committed revision 1 queries while pending and revision
2 from the queued update. Its charged-cycle interval includes that observer.
Other repeated performance cohorts disable instruction/install-code and heap-
delta rate throttling through PocketIC's execution-rate flag; per-execution
instruction/page/memory limits remain. [IC constraints](ic-constraints.md) corrects
earlier installation-only shorthand in immutable raw metadata.

## Interpretation and reproduction

The [IC constraints](ic-constraints.md) define the pinned binary/source and finite
limits. Prefix counters begin at post-upgrade entry and end at startup bind
following conversion and cleanup. Compilation, pre-upgrade and the remaining
lifecycle tail are excluded, so this is not an exact complete-install instruction
count. Freeing space and DTS do not reset finite budgets. This 128 MiB sample and
the earlier 256 MiB baseline do not qualify a production limit boundary or an
arbitrary 200 GB atomic rewrite.

The [existing typed runner](runner/src/main.rs) and canonical [build script](build.py)
are unchanged for this final runtime gate. No new client framework or telemetry
API is introduced. Use the pinned environment from [primary gates](primary-gates.md):

```sh
python3 "$LANE/build.py" combined-final --sdk "$FINAL_SDK/ver1" --fixture canister --versions v2 fail
# Materialize the exact baseline V1 bytes according to the lineage receipt.
bash "$LANE/run.sh" combined-final
python3 "$LANE/compare.py" combined-final
bash "$LANE/run.sh" combined-final --payload --repeat3
python3 "$LANE/compare.py" combined-final --payload --repeat3
bash "$LANE/run.sh" combined-final --large
bash "$LANE/run.sh" combined-final --fresh-control
```

Compact JSON/CSV, source inventories and compressed logs are archived. Actual
Wasm/native binaries, cache/build snapshots and temporary servers are excluded.
All owned runtime servers were killed and reaped. Root owns the separate final
normal-operation/native/canonical application gates; these migration receipts
do not replace those checks.
