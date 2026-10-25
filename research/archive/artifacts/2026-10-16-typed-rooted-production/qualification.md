# Qualification plan: rooted typed objects

Native/build and actual-IC qualification completed successfully on 16 October
2026. The previous production artifact and source remain frozen under `before/`.
`source-frozen.json`/archive identifies the first 333-file candidate, including
the matched module-fields cohort. `final-source.json`/archive differs only in
Shop's generated banner setter; the full app suite was rebuilt and rerun after
that change. Final reports, executed artifact archives and runner/server hashes
are in `final/`.

Results: 489 workspace all-feature tests, four Shop V1 tests and 246 Store
no-derive tests passed (739 overlapping executions, three ignored doctests).
The strengthened three projection tests passed again. Sixty-eight static invalid
programs plus four isolated nested object-layout programs were rejected; the
valid controls and scoped Wasm example compiled, and three invalid Wasm programs
were rejected. Format/naming/source policy checks passed.

All four actual apps and the async fixture passed, including Shop V1→V2,
64 callback-trap cleanups, upgrade drain gates and reconstructed timers. Low-level
IC qualification passed all old cases plus the new generated-field rollback
probe. Its retained-byte comparison covers the exposed Store extent, not the
platform anchor/runtime/spare Wasm capacity; stable-image comparison is complete.

All performance cohorts are complete: module-fields baseline/final 180 samples,
Map/control 336, collections 846 and fresh matched mo:fast 432. Every operation's
outcome was verified; three repeated trials agree exactly within each case. The
matched cohort used the original frozen Motoko controls and the new prepared
production RSX artifacts. Its README transparently records a socket-path startup
failure and cached-runner replay; the original evidence hashes remained exact,
and a distinct runner binary generated the accepted candidate results.

The native `final/store-trace.csv` is a structural diagnostic using an already
open Store and native allocator, not IC instruction evidence. One existing-chunk
Deque push falls from six reads/514 bytes/one allocation to two reads/288 bytes/no
allocation. The current Map trace remains unchanged. The main dated report records
all IC improvements and regressions, including the retained 10k AppendLog pruning
case; the separate prune diagnostic examines shared allocator placement.

## Native contracts and ownership

- Full workspace tests and compile-time invalid-contract fixtures.
- Existing actor_root, bindings, hybrid_modules, module_ref_upgrade,
  structural_schema and storage_invariants suites.
- Generated adjacent-field integrity across fixed/variable/reference fields,
  dynamic growth/shrink, exact-version rejection and reopened state.
- Two service aliases observe updates immediately; move/reattach and final
  removal preserve graph reference multiplicity. Transient services do not pin.
- Instrumented retained and copying backends prove bounded fixed-field reads and
  writes; malformed layout bounds never access neighboring allocations.
- Sequence randomized behavior, fixed/variable values, chunk reuse, cursor
  invalidation, external value reclamation and both placements.

## Actual wasm64 canisters

- Rebuild and execute all normal apps through existing `run-examples.sh`: Shop
  composed V1→V2, unchanged-root upgrades, mixed retained/stable modules, aliases,
  nested branches, generated root binding, callback quiescence and async traps.
- Existing low-level `smoke.sh`: >4-GiB addresses, nested graphs/backlog, malformed
  root/anchor rejection, wrong source contract, allocator reuse, real multi-round
  DTS, queued calls and late failure restoring both backing images/executable.
- New `typed_projection.rs` native regressions use a fixed object with an 8-KiB
  neighboring array, bounded string and duplicate Cell attachments. A separate
  dynamic-record fixture exercises grow/shrink fallback and alias coherence.
- New `typed_projection_probe.rs` exercises generated-field writes to retained
  and stable children followed by a trap,
  verifying unchanged fields/payloads after rollback.

## Performance

Only start final fingerprinted builds after production source is frozen. Execute
Map and collection scripts sequentially because they share manifest/artifact
paths. Preserve old cohorts and artifacts instead of overwriting their evidence.

- Existing Map and Cell/Deque/HistoryRing/AppendLog/Set/NodeStore/RTree/Blob
  canisters retain their rooted service APIs and body/inner counter boundaries.
- Fresh matched mo:fast Map/Queue cohort reuses exact frozen Motoko Wasm, keys,
  100/10,000/100,000 populations, 3 trials and per-point snapshot restoration.
- A dedicated generated module-field workload is needed alongside collection
  handles bound directly at startup. Its root must contain only attachments and
  wiring; the owner module owns operations and private memory.
- Record instructions, capacities, allocated bytes and all regressions. Keep
  isolated probe ratios separate from complete rooted application results.

Performance tables belong in a dated repository benchmark report and linked raw
artifacts, not the whitepaper.
