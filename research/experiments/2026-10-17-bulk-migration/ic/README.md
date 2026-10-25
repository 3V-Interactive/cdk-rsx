# Independent IC qualification: bulk construction and migration

Baseline `1eadee26811bbee62521ae24abee52154adda695`.
This lane owns typed fixtures, existing PocketIC16 runner adaptation, source/artifact
attribution, IC research and independent component/final gates. Product machinery
belongs to the other lanes. [Primary gates](primary-gates.md) record fresh
128/256 MiB controls, the passing allocator gates and the Map migration gate
accepted with four explicit one-instruction residuals. The separate
[consuming research](consuming-gates.md) records passing rollback/reuse controls
and two rejected ordinary-operation policies. The [ordered constructor gate](ordered-authoring-gate.md) is accepted with
explicit empty/singleton setup and small later-operation residuals. The [final combined migration gate](final-combined-gate.md) passes against
selected SDK inventory 08c42ef5 through four identical fresh Wasm builds,
including 128 MiB rollback/success and a fresh/default stable control. Root owns final normal/native/canonical qualification.

The [IC constraints](ic-constraints.md) distinguish installation continuations,
rollback, finite tracking budgets, live allocation, backing extent and metric
boundaries. Prior authoritative provenance and rejected results remain in the
[preceding experiment](../../2026-10-17-store-next/ic-migration/README.md).

`evidence/resource-preflight.json` records initial resources and build discipline.
Actual Wasms, caches, build inputs and runners stay ignored under `artifacts/`.
