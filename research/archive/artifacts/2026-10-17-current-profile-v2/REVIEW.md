# Independent review — accepted

The read-only `current_profile_review` agent verified the final corrected run and
its report. A second read-only reviewer checked the collector/allocator borrow
paths. No production source changes or additional builds were performed by review.

- All 205 current source hashes and all 205 archived input bytes match the frozen
  manifest. The only frozen-source change from the rejected first checkpoint is
  the corrected collector `profile.rs`.
- All six compiler dependency records include the corrected collector. Their
  union contains 98 source paths, all covered by the frozen manifest.
- Build logs show Store recompilation. All six final Wasm hashes changed and match
  the installed artifacts and the launcher's before/after execution receipts.
- Runner, PocketIC, results and source hashes match their recorded values.
- All 144 samples form 48 groups with three identical repetitions. Both exclusive
  ledgers reconcile exactly; no overflow, unclosed span or dropped event occurred.
- Paired output values, Node IDs, full before/after Store statistics and IC memory
  capacities match. Independent host factories check mutations and unchanged
  sentinels; populations are fully verified before snapshots.
- Every measured body/inner interval, phase ledger and ordered memory event matches
  the first checkpoint. Only the broader profile start/end interval changed.
  This repeatability does not retroactively qualify the rejected collector.
- The report's eight measurement rows, observer percentages, production comparison,
  structural counts, event costs and relative links were independently checked.

The collector now disables capture and copies its fixed counter arrays and scalar
metadata into owned locals before allocating output vectors. No reference into
phase state remains live across allocator callbacks. Review also checked prepare,
start, current-phase access, span entry/drop, trace event/drop/snapshot, the runtime
allocator and memory-growth call graph; no analogous aliasing overlap remains in
this single-threaded Wasm diagnostic.

Accept `2026-10-17-current-profile-v2` as the canonical current diagnostic. The
original checkpoint remains preserved and rejected; production performance
acceptance still uses ordinary benchmark artifacts.
