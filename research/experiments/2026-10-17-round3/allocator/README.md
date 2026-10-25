# Narrow allocator metadata candidates

Unmeasured isolated candidates against `1f0076f` and benchmark `022339`.
No production edits, format change, alternate allocator, journal or compatibility
path. The predecessor-stripe experiment remains rejected: it improved one free
workload but increased insertion cost and reserved capacity.

## Lean release publication

`lean-release/candidate.patch` reuses the existing 24-byte allocation-head
publisher in `free_member`, instead of encoding and replacing the complete
240-byte descriptor. A release changes only revision, allocation head, and an
optional cleared object root. The last field is published separately only when
this allocation was the resource root. The descriptor cache receives exactly
those changes in place.

The existing block/object admission invalidation remains after publication;
there is no callback or competing mutation in that interval. Ownership,
retirement, independent live-start bits, generations, group release, pool
accounting, neighbor links and coalescing are unchanged. Pool/group accounting
here changes counters or backing bytes, not other descriptor fields. The
successor's incarnation read remains when releasing the allocation-list head.
The patch adds a two-placement regression for tail/root/head release, metadata
preservation, reopen and final resource reclamation. Existing storage, group and
pool tests cover their less common release paths.

`manifest.json` pins the source and patch hashes. The expected effect is less
encoding/copying and fewer cache operations on ordinary block frees, including
private-pool slab disposal. It does not remove distant neighbor-link writes and
must not be described as solving that locality cost.

## Paired allocation counters

`paired-counters/candidate.patch` changes each adjacent count/byte pair from two
backing reads and two writes into one 16-byte read and one 16-byte write. It
covers ordinary allocated blocks/bytes and live private slots/bytes, including
retired slabs. Const assertions establish adjacency. Both arithmetic operations
remain checked; no stats field, accounting event, revision or runtime authority
check is removed. IC trap rollback remains the atomicity boundary.

This is independent of lean release and may be screened alone or composed after
both standalone measurements. It targets repeated shared allocator bookkeeping
for current and future collections, not a collection-specific shortcut. A
smaller source-call count is only a hypothesis until actual Wasm measurements.

## Qualification and acceptance

Only the measurement owner may apply patches to the canonical source window or
use shared heavy targets. Suggested native suites are Store unit tests plus
`storage_invariants`, `storage_access`, `placement`, `group_allocation`,
`private_pool`, and `storage_limits`. Use the workspace-local compiler.

Screen release-heavy NodeStore/Map/Set and pool-backed HashMap/HashSet/Radix/Bloom
cases in both placements at all three recorded sizes. Paired counters affect
allocation/population as well as release. Match the unchanged benchmark harness,
input traces and memory metrics against `022339`; inspect whole body and inner
costs separately. Final selection requires the combined broad-family run and IC
lifecycle/rollback qualification. No improvement is claimed here before that
measurement.

## Predicted backing operations (not measured IC costs)

| Path | Baseline | Candidate |
| --- | --- | --- |
| Free a non-root allocation: descriptor publication | One 240-byte write | One 24-byte write |
| Free the resource root: descriptor publication | One 240-byte write | One 24-byte write and one 16-byte write |
| Update either count/byte pair | Two 8-byte reads and two 8-byte writes | One 16-byte read and one 16-byte write |

The release candidate adds no backing reads. Counter byte ranges are identical.
Neither prediction claims that fewer IC tracking regions become cold or dirty.
The root-release path has one extra backing call, so its cost must be measured
alongside ordinary frees. All block-neighbor reads/writes remain unchanged.
