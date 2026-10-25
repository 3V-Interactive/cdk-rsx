# Qualification record

## Selected source before promotion

The selected native runtime has frozen native, actual IC lifecycle and Heavy16
receipts in [minimal-upgrades](../../../../experiments/2026-10-20-minimal-upgrades/README.md).
Nested fixtures cover changed-business KEEP, V1→V2 root/child conversion, unchanged
payload adoption, stale bindings, late-trap rollback and rejected incompatible
catalogs. Callback and timer fixtures prove recovery using actual IC trap logs.

The [last timer artifact](../../../../experiments/2026-10-20-minimal-upgrades/timer-cancellation/README.md)
completes exact Heavy16 in115.089B instructions/49rounds. The latest independently
audited [Motoko control](../../../../experiments/2026-10-20-compute-reset/motoko-external-context.md)
uses 118.381B / 49 rounds. Both are exact frozen artifacts; later renaming/build changes
must not inherit these numbers without new measurement.

## Promotion checks

The full promoted SDK workspace passes **255 tests/doctests, 0 failures, 9 ignored**
using the pinned native compiler and locked offline dependencies. Ignored cases
are documentation examples; focused negative doctests execute. The initial core
checkpoint passes 71 behavior + 31 negative checks, and the full RRT workspace passes
176 checks. These overlap other cohorts; do not sum them as unique tests.

The full SDK formatting gate, package/ownership/Wire policy, 38 canonical-builder
checks, 3 environment checks and the Wire client tests also pass. Core has a pinned
wasm64 library check; actual canister qualification is stronger than that alone.

Fresh canonical artifacts pass actual IC:

| Cohort | Frozen source | Gates |
| --- | --- | --- |
| Quickstart, Shop, Async |3d8ca030| all 3 ordinary app scenarios, same-artifact KEEP, rollback and fresh async work |
| Nested module conversion |4318e9da| 13, including changed-business KEEP, V1→V2 adoption, incompatible layout rejection and late-trap rollback |
| Awaited callback recovery |4318e9da| 11 plus 4 exact real trap log branches |
| Physical timer cancellation |4318e9da| 5 plus exact poll trap/terminal rejection and bounded no-empty-tick trace |
| Composed Fourcans lifecycle |cacbc035| 5, including refused pending-work KEEP and original continuation |
| Chat and basic Rechain | b27e7254 | 2 additional canonical builds, public business calls and same-artifact drained KEEP |
| Complete Heavy16 |cacbc035| exact work, all 7 JSON graphs,16 raw trace hashes, certified tail and 1,024 typed block samples |

The promoted Heavy16 artifact `c3346bd1` uses **107,757,066,864 instructions / 49 rounds**,
with p50/p95/max admission latency 4.8/11.4/18.6 seconds and 269,484,032 bytes grown
fleet Wasm capacity. Latest Motoko uses 118,380,625,057 / 49 rounds. The packet retains
source/build guards and distinguishes metadata-only archival replay from
rechecking omitted executable bytes. See
[promotion evidence](../../../../experiments/rrt/qualification/native-promotion-2026-10-20).

## Historical evidence

Older object-engine, stable/native collection matrices and SDK screens remain
in dated `bench*.md`, `research/` and `rrt/research/` reports. Their source/format
boundaries remain authoritative for those experiments; they do not establish
support or performance of APIs removed from the prototype. Current capability
limits are in [status](status.md).
