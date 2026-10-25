# Minima optimization, round three

The selected source is `17c8cec7`, starting from `b20da386`. Its native checks
and all four actual-canister suites passed. The [dated report](../../benchmarks/minima/optimization-2026-10-22-round3.md)
and [every-function CSV](functions.csv) record the final matched costs; the
[compact evidence](evidence/README.md) retains the new cohorts and audits.

The goal is fewer complete endpoint instructions across all 26 collection
families, with matched per-function work, saved results and page costs. Final
numbers belong in the [dated report](../../benchmarks/minima/optimization-2026-10-22-round3.md). This ledger records source decisions,
rejected hypotheses and evidence scope rather than provisional performance totals.

The [previous study](../2026-10-22-minima-all-collections/README.md),
[qualified report](../../benchmarks/minima/optimization-2026-10-22.md) and
[compact baseline packet](../2026-10-22-minima-all-collections/evidence/README.md)
remain frozen. Their exact accepted Main artifacts/results provide the control;
a Git revision alone does not establish artifact or workload identity. They are
linked here, not repackaged or silently relabelled as this round's measurements.

## Source and selection

The [selection ledger](selection.md), [hypothesis ledger](hypotheses.md) and
[machine-readable cohorts](ledger.json) distinguish component native experiments,
combined candidate qualification and selected Main qualification. Some families
have family-specific work; others retain their algorithms and use the shared
engine/hash improvement. All-family coverage does not mean every API, precision,
key width or mutation/error regime is measured.

The engine's [private collection-borrow proof](author-notes/collection-borrow-proof.md)
removes redundant owner-table access only for a genuine live Collection borrow.
Exact provider Root and bounds checks remain. Raw Blocks can outlive Collection,
so their domain/live-owner/full-generation validation remains. Physical release,
Drop/reuse and external identities retain their checks. No journal, compatibility
adapter, retained payload cache or shared SDK/ordinary-engine change is introduced.

## Scalar and bulk work

Existing scalar APIs remain separately useful and measured. New sorted lookup,
graph-prefix and Set/Q observation APIs perform equivalent logical work through
different collection APIs. Their measured endpoints include input preparation,
sorting, entry/output scratch, verification and Drop. Graph outputs restore request
order; sorted outputs restore original key positions; Set/Q retain scalar
intermediate increase counts. These are not identical-machine-work comparisons.
No performance claim for an unmeasured API is inherited from another function.

## Retained scope

[Author notes](author-notes/README.md), [source/native receipts](author-receipts/README.md),
[independent reviews](reviews/README.md), [HLL rejection evidence](rejected-hll/README.md)
and [archived tools](tools/README.md) are compact supporting snapshots. Their
[copy manifest](copy-manifest.json) pins original paths, byte lengths and hashes.
Original wording and component counts remain scoped to their named commits;
they do not assert final Main success.

The root operator owns final data, artifact receipts, raw-session audits and the
new compact evidence packet. Full local sessions/debug/source archives and Cargo
metadata caches stay under `playground/minima-next-20261022/`; none is copied here.
These notes/tools do not provide portable full-raw replay or re-symbolization.
