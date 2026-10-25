# NativeMap primitive SDK regression screen, 2026-10-19

The frozen `e757e488` NativeMap primitive passes the existing populated SDK
application behavior and observer audit. All actions, replies, setup actions,
before/after inspections and reported memory capacities match the qualified
phase4 control. There is a small, reproducible instruction increase in ordinary
retained Map operations: six instructions per successful transfer and ten per
successful checkout or preview. Root accepted the result as **no material
regression**; this is not literal instruction equality for the retained backend.
The primitive was not changed or rebuilt to remove those costs.

| Backend | Compared case/size rows | Rows with increased instructions | Largest increase | Change in sum of interval means |
| --- | ---: | ---: | ---: | ---: |
| RSX retained | 24 | 16 | +0.0012854% | +0.00054293% |
| RSX stable | 24 | 0 | Exact equality | Exact equality |
| RSX heap | 24 | 0 | Exact equality | Exact equality |
| Upstream stable | 24 | 0 | Exact equality | Exact equality |

The retained differences repeat exactly in all three trials at both population
sizes. A distributed transfer interval of 32 calls adds 192 instructions; a
distributed checkout or preview interval adds 320; the three-call mixed sequence
adds 26. Its other eight case/size rows are unchanged. The retained sum rises
from 329,326,068 to 329,327,856 instructions. This sum combines scenario interval
means with different call counts; it is a comparison statistic, not a weighted
application mix, per-call mean or throughput measurement. Complete per-case
instructions and separate cycle debits are retained in the
[comparison](qualification/native-map-sdk-2026-10-19/comparison.json).

## Matched scope and provenance

The unchanged typed transfer, checkout and preview benchmark runs with 100 and
100,000 accounts and inventory entries, plus respectively 10 and 10,000 receipts.
It checks all populated records. Twelve scenarios cover successful, duplicate and
rejected operations, available/missing previews, a three-call sequence and three
32-input distributed sequences. Three trials produce 96 case/size/backend rows,
288 observer intervals and 2,568 measured endpoint calls. The distributed traces
repeat the same 32 inputs across trials; they are not 96 independent inputs.

Population commits in earlier calls. Each measured interval follows one untimed
no-op, which is not subtracted. Consecutive calls inside mixed and distributed
intervals have no intervening observer/state query. The existing observer counts
through the original generated wrapper's return, including decoding, collection
work, reply and teardown. Its small matched overhead and prepaid block tail are
included; scheduler-only round work is excluded. No operation-body timing or
conversion of cycles to instructions is used.

All SDK crate bytes match `e757e488`; all benchmark sources and lockfiles match
the phase4 control `3a2c1606`. The candidate contains neither the rejected direct
Cell optimization nor a descriptor-cache candidate. This benchmark uses ordinary
Map, so it specifically checks the shared helper refactor rather than adopting
NativeMap in its business schema. The source snapshot contains 352 guarded
inputs, including the exact ignored launcher; they match before build, after
build and after execution. The runner, PocketIC binary and pinned compiler match
the qualified phase4 screen exactly. The upstream original and observed modules
are reused only after their saved phase4 hashes are checked.

Three new retained/stable/heap modules use full canonical native
`root::candid()` generation with the same features as their Wasm compilation.
Each passes final transformation, Candid validation and all six completion-marker
hashes. Their fresh public DIDs match phase4. Reviewed `552ea` tooling overlaps
native-interface and raw-Wasm stages in separate exclusive targets with 16 Cargo
jobs per stage; it does not reuse a saved interface or omit contract evaluation.
Both checksum freshness and content fingerprints are enabled. Size-100 runs also
compare all twelve scenarios against original and observed artifacts, verifying
exact business state/outcome identity. Observer receipts preserve original
bodies, imports, data, memory, table positions and custom sections.

The ordinary Map source diff only forwards its existing compiled kind/schema/
depth through a private `TreeContract` and helper wrappers. It adds no intended
admission, assertion, allocation or ownership mutation to these methods. The
author and independent source review identify extra generated arguments or
changed inlining as a plausible cause of the tiny cost, **not a proved
instruction-level attribution**. No check or guarantee was removed to improve
the result.

## Evidence and limits

The [packet receipt](qualification/native-map-sdk-2026-10-19/receipt.json)
indexes raw per-trial results, phase4 comparison inputs, all canonical and
diagnostic modules, observer proofs, Cargo-stage evidence, source contents,
tool identities and logs. An independent IC review verifies all 352 inputs,
12 artifact hashes, 18 canonical marker outputs, all 288 paired intervals and
the explicit six/ten-instruction increases. That is a read-only audit of this
execution, not a second run.

Canonical build wall times were 14.604, 7.588 and 4.790 seconds, 26.982 seconds
total. Building the existing observer tool took 17.658 seconds. The complete
population/management/snapshot/measurement runner took 19.559 host seconds.
These times are separate from the endpoint instruction and cycle measurements.
The first reporting attempt rejected an archive outside its own worktree root.
The unchanged raw files, controls and source receipts were copied to an in-tree
audit directory and the unchanged reporter passed there. The failure and recovery
are preserved; there was no rebuild, IC rerun or checker bypass.

Reported memory equality covers committed main/stable capacities, not live
payload allocation, intra-call peaks or private-pool slack. The separate
[large-alias lifecycle gate](native-map-lifecycle-ic-2026-10-19.md) checks exact
2 MB ownership, rollback, KEEP and bounded cleanup on the same primitive.
The [native-head mechanism matrix](native-map-heads-ic-2026-10-19.md) retains
its singleton regression. These gates do not establish real Takt throughput or
asynchronous workflow/delivery behavior; those use the separate application
candidate and its matched qualification.
