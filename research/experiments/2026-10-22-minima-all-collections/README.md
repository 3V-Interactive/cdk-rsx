# Minima: matched optimization across every collection

The selected source has passed actual Main core, sketch, paper and supplementary
operation gates. The [dated report](../../benchmarks/minima/optimization-2026-10-22.md)
and [generated data](../../benchmarks/minima/optimization-2026-10-22.json) cover all
26 collection families, counting Rateless encoder/decoder together and frozen
Map/Set separately. They retain original-to-Main and checkpoint-to-Main results
separately; no mixed-population aggregate is presented as application throughput.

The [compact evidence packet](evidence/README.md) preserves saved replies,
per-function results and execution ledgers with explicit retained/omitted scope.

This pass starts from `dd497158` and retains the
[first optimization study](../2026-10-21-minima-optimization/README.md) unchanged.
The selected compiled inputs equal experimental E `8dd48fb1`; actual Main was
rebuilt after documentation changes. Its manifests record the then-current HEAD
`dd497158` with selected code staged. Source/output manifests and the
[source equivalence proof](main-qualification/source-native-equivalence.json),
not that HEAD alone, identify the tested implementation.

## Accepted scope

Minima retains private rooted ownership, whole exclusive 64KiB payload blocks,
fixed encodings, generations, bounds and rollback through the IC. Borrowed block
authority and inline metadata for the first sixteen pages reduce shared control
costs; overflow metadata remains scalable. Exact short-key hash preparation,
narrow useful spans and opt-in grouping reduce repeated work. Frozen builders,
packed counting-filter staging, fresh/sparse sketch paths and bounded Cuckoo
search retain their normal overflow/Full and exact-set mutation contracts.

Some paper families benefit primarily from the shared engine/hash layer in this
pass. Memento, Set/Q and Aeris also retain their first-pass work. The report labels
those layers explicitly rather than implying a new algorithm for each family.

Bloom's grouped construction and Cuckoo's max64 search implementation are
selected using [matched optional-source evidence](optional-operations/comparison.md).
Preparation, allocation, verification and Drop are included. The
[selection note](optional-operations/selection.md) preserves the preliminary
cohort separately from final Main. SlotArena grouping remains opt-in: repeated
and nearby requests improve, while distant32/128 regress about 2.24%/6.73%.
Scalar access remains appropriate where source-page reuse cannot repay grouping.

SDK/Store and ordinary engines remain unchanged. Actual rebuilt Main RRT
installed **and raw** modules match the qualified controls, with matching
compiler/flags/features/Cargo/Wasm-tool evidence in the
[RRT reuse proof](main-qualification/rrt-exact-reuse.json). Historical Heavy16
observations are reused by exact identity; no new Heavy16 run is implied.

## Matched evidence

| Evidence lane | Captured scope | Retained comparison |
| --- | --- | --- |
| Final core/sketch vs matched original library control | 159 core + 150 sketch scenarios, public replies and source/fixture proof | [Coverage](main-to-matched-control/coverage.md), [all functions](main-to-matched-control/functions.csv), [exact data](main-to-matched-control/comparison.json) |
| Final core/sketch vs checkpoint | Same existing functions, separate denominator | [Coverage](main-to-checkpoint/coverage.md), [all functions](main-to-checkpoint/functions.csv), [exact data](main-to-checkpoint/comparison.json) |
| Final thirteen paper families | 32 scenarios, 13 profile pairs, 32 IO companions, nine lifecycle stages | [Comparison](main-papers/comparison.md), [all labelled controls](main-papers/functions.csv), [profile scope](main-papers/profile-scope.json) |
| Final supplementary APIs and builders | 37 scenarios with 32 calls each; six strict bounded profiles | [Comparison](main-operations/comparison.md), [all functions](main-operations/functions.csv), [operator receipt](main-operations/operator-receipt.json) |
| Native source reuse | 317 engine/collection/integration/doctest passes, one existing ignore; one operation-model fixture; five paper-fixture tests | [Source/log proof](main-qualification/source-native-equivalence.json) |

Core/sketch populations are 100,000; paper population is 2,048. Each lane retains
its own inputs, counts, geometry, source and artifact identities. New bulk APIs
use equivalent explicit old scalar loops only in the old benchmark fixture.
Production libraries contain no compatibility adapters. Call preparation and
sorting are included in the measured supplementary and paper batch endpoints;
other construction/setup is not silently counted as a build benchmark.

The [original-to-checkpoint coverage](baseline-to-checkpoint/coverage.md) and all
frozen old packet paths remain intact. Experimental A/B/D/E and rejected attempts
are retained separately from final Main. Final report generation reads frozen
comparison evidence through [the renderer](tooling/render-final-report.py).

## Measurement boundaries

Complete replicated endpoint instructions include wrappers, work, reply, cleanup
and page charges. Body counters, API/copy charges, provider traffic and capacities
remain separate. No no-op subtraction or native-wall-time speedup claim is used.
The pinned PocketIC binary is 16.1 with SHA256
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`.
It charges tracked 64KiB regions while direct stable-read eligibility checks
untouched 4KiB logical source granules within each physical execution. Tracking
starts fresh for a new execution; DTS suspension resumes the same trackers,
while restart begins a new epoch.

All primary windows and semantic/source audits pass. This does not imply full
stack/API attribution for every operation. Paper Exa has partial physical stack
details while its full ledger reconciles; other primary batch rows are not
individually stack-profiled. The six supplementary diagnostic pairs pass strict
completeness and zero observer-delta checks. Historical P12/CMS/FrozenMap
observer-limit captures remain explicitly unqualified and preserved. Software
provider IO excludes allocator/growth/init and is not exhaustive IC API/page
accounting. Original per-event stable API names and read/write lengths are not
reconstructed from general profile debits.

Every family has measured scenarios, plus native/reference/property/fault or
lifecycle coverage as documented. This is not an all-API, all-width, all-height,
all-precision or universal accuracy/performance qualification. Physical capacity
is not live payload or host RSS. Ownership, bounds, generations, hash/seed bytes,
atomic preflight and exact-set-authorized deletion remain required. No journal,
silent Cuckoo fingerprint loss, legacy adapter or abandoned-format migration was
introduced.

## Compact tracked evidence and full local captures

The tracked study keeps a compact capsule of before/after metrics, replies,
page/API ledgers, source/output pins, patches and selected bounded profiles and
lifecycle captures. Complete raw sessions and full raw/debug/source/origin
bundles remain gitignored under `playground/minima-all-20261022/`, indexed by
manifest and hashes. The compact capsule does not provide portable replay of
every raw frame. Full re-symbolization and complete raw replay require those
exact local inputs; the independent raw audits used those frozen captures.
