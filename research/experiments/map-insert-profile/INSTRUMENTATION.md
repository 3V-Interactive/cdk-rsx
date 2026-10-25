# Insertion instruction attribution

This experiment copies the current Store, Collections, platform and SDK sources
into an isolated workspace. It changes no production algorithm. The original
158-file copy inputs are hashed in `base-source-sha256.json`; diagnostic span
locations are listed in `phase-sites.json` and the Store function mapping in
`store-phase-locations.json`. The added `profile_leaf_shape` helper only reads
an untimed candidate leaf to distinguish a genuine split from a non-split case.

The Store `profile` feature enables nested `performance_counter(0)` intervals.
Each completed span records its inclusive instruction interval and subtracts
its immediate children's inclusive intervals once to obtain its exclusive
interval. Recursive calls are valid; inclusive totals for a phase can therefore
exceed the outer operation interval and must never be summed. Exclusive totals
partition the covered intervals. The difference from `Snapshot.total` is the
uncovered outer interval and profiler work outside the outermost span; it is
not assigned to an invented production phase.

The final collector also keeps an operation-subtree ledger. Every frame inherits
whether it is inside `Operation`; its completed counts contribute to both the
global and operation ledger. In this fixture there is exactly one `Operation`
root per measurement, so the operation ledger's exclusive totals must equal that
root's inclusive interval exactly. They describe the measured operation without
mixing in earlier root admission or later scope finalization. The runner rejects
an inconsistent partition. The global and operation ledgers are overlapping
views and must not be added together.

`Span::enter` and `Drop` use fixed static arrays and allocate nothing. An overflow,
unclosed stack or inconsistent stack makes the profile invalid. `finish` disables
profiling before building its result vector. The fixed phase buffer is aligned to
64 KiB to avoid prewarming unrelated SDK state. Its active bytes are explicitly
touched before timing in both enabled and disabled artifacts; the static buffer
is retained even when spans compile to no-ops. Its reported byte count covers
the active state, while the aligned static reserves a 64 KiB region.

The `profile-memory` feature separately records bounded, ordered physical-backend
operations. That collector has its own fixed, prewarmed buffer and reports dropped
events. Trace output allocations occur only after capture and timing stop. Its
intervals can include nested operations (especially retained byte lending), so
raw event durations are not additive. Retained logical offsets and actual Wasm
addresses are distinct; stable offsets and scratch addresses are likewise distinct.

These are **instrumented interval attributions**, not exact estimates of the
uninstrumented functions' CPU cost. Spans add counter calls and bookkeeping,
change code generation, and may change transient allocation addresses. Parent
exclusive time includes enter/drop work outside a child's measured interval.
The paired feature-off artifact and paired empty-scope control make this
perturbation visible. A dedicated empty/nested-span calibration is not currently
implemented. Subtracting a universal per-span constant would not recover exact
uninstrumented costs. Absolute buffer/arena addresses and backend
access ranges are necessary evidence when discussing first-access charging.

The counter combines executed Wasm work, IC system API charges and applicable
first-access accounting. Backend attribution therefore does not by itself mean
that an operating-system read consumed that many CPU instructions. A retained
lend's exclusive backend interval can be small while first loads in its callback
receive the charge. Ordered traces provide addresses and chronology, not a
complete trace of every machine load. Report cold independent-message inserts,
warmed inserts and batches separately.

Warmup is excluded from an operation profile by starting capture after warmup
inside an already entered root scope. Guards entered while capture was inactive
remain inert. Consequently a warm profile can include scope finalization but
cannot attribute the root's earlier admission; its independently measured body
interval is a different interval. Cold whole-body profiles begin before entering
the root and include admission and finalization.

Map phases distinguish descent, complete index-node decode, key comparison,
payload gathering/repacking, node allocation and actual leaf/branch splits.
Store phases distinguish descriptor lookup/admission, directory traversal,
block admission, checked/private reads, publication, descriptor/revision writes,
allocator groups/pools/buddy allocation, reference handling and scope finalization.
For a scalar `u64 -> u64` Map, a `MapReferences` interval can contain empty-list
checks; this is not evidence of durable reference-edge updates.
