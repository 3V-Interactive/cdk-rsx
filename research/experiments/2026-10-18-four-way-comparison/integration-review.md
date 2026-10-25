# Main integration and minimal RSX fixture review

2026-10-18. Independent read-only source review; no SDK edits or builds performed
by this reviewer. Main merge: `c5bc5b7`. Qualified source: `b12e473`, whose SDK
matches measured `827e275` and selected `83ef596`.

## Integration

- Main's complete `ver1/crates`, `ver1/Cargo.lock` and `bench/retained-native`
  have zero diff against `b12e473`; SDK/lock also have zero diff against `83ef596`.
  Main tracked files were clean during review; the only untracked work was this
  new comparison research directory.
- The existing uncommitted native implementation, including untracked files,
  matched snapshot `2cbf820` before integration. No newer main SDK edits were lost.
- No merge markers were found in SDK, canonical docs, benchmark source or the
  policy file. The existing AGENTS measurement policy is preserved: committed
  population, untimed no-op before the measured sequence, no between-call warmup,
  and separate body-instruction/whole-cycle reporting.
- Main's compact research, gzip baseline packets, copy receipt and adapted report
  links are preserved. Approximately 41 MB of intermediate/redundant experiment
  archives were not restored wholesale.
- Canonical retained documentation describes the selected Map/Hash layouts,
  sorted control index, ownership/coherence and working-set limits. The dated
  experiment overview explicitly preserves its pre-merge narrative as history.

The initial local-link check found two historical whitepaper links to omitted
notes. Documentation-only commit `7ad288f` resolved them by using the preserved
selected-qualification report and baseline evidence. A repeat check of 275 local
links in the main entry points, whitepaper, conventions, retained guide and
related benchmark/research indexes found no missing target. SDK source is
unchanged by that correction.

## Minimal RSX fixture

Reviewed frozen `0ea54ff52cb4596573d0eb77cb9b384ed42f6793` in the isolated upgrades
worktree, specifically `bench/four-way/rsx-canister` and `upgrade-protocol.md`.
The source author reports native and wasm64 compilation for all three variants;
this review did not repeat those builds. Actual four-way IC receipts remain a
separate runner responsibility.

No static correctness or fairness blocker found:

- Exactly one retained/stable/heap feature is allowed. Durable variants use one
  actor root, one opaque module and one map. The ordinary heap control uses
  transient TLS and bypasses Store; its loss of data on upgrade is explicit.
- Ordinary body timing begins after argument decoding/validation and includes
  root scope and collection admission. Native batch hot intervals reuse admitted
  readers/writers; allocation preparation remains in the enclosing body.
  WarmGet's warmup remains inside that body interval.
- The no-op endpoint touches neither root nor map. The raw diagnostic is a
  separately labelled canonical 15-byte Nat64 request/33-byte reply path, using
  stack buffers and actual public root/collection access for durable variants.
- V2 changes business logic while retaining the same memory contract. Arbitrary
  sentinel replacement plus `verify_exact` can distinguish preserved latest state
  from accidentally rebuilding the initial population.
- Trap-after-insert relies on actual IC rollback. There is no local transaction,
  snapshot restoration or persistence adapter added to the heap control.

Runner requirements were sent directly to its author: commit all population
before measurement; after upgrade execute one no-op then the first sentinel lookup
without intervening canister queries/snapshots; check the custom sentinel value
rather than `value(key)`; then verify every key, fresh writes/deletes and trapped
writes. Upgrade debit, startup-prefix counters, body counters and whole-call cycle
debits have different boundaries and must remain separately labelled.
