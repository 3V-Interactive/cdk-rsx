# Terminal executions without an empty node-map owner

This isolated prototype starts from trimmed-head source `87e836c4`, with no
descriptor-cache change. The node-map handle moves from every Execution into
StoredStatus::Running and StoredStatus::DefinitionChanged. Terminal success and
failure own no current graph. Public statuses and snapshots retain their existing
types; input, result, history, expiry and the independent physical-call ledger
remain attached as before.

The [terminal ownership audit](takt-terminal-node-ownership-2026-10-19.md), source
commit `6181a64c`, found no supported root-completion path with live descendants.
The prototype keeps the explicit empty-map check after root removal, before
publishing the terminal status. An inconsistent private graph is rejected rather
than silently detached; this is stronger private-state validation than the old
guard, not a new supported cancellation path. All valid-state transitions retain
their existing semantics. Running-to-DefinitionChanged recovery carries the same
map identity, including unresolved addresses. Typed migration allocates a node
map only for a live destination execution. Forget/expiry still detach independent
owners in constant-size operations with ordinary bounded Store reclamation.

The focused source gate passes 52 native tests: 45 engine, two embedded-payload,
one native-migration, two saved-payload and two result-retention tests. Existing
cases cover physical handlers after terminal expiry, exact durable addresses,
definition recovery, ordered parallel joins, failures, retries and large payload
fallback. The new regression retains eight terminal results, drains budget-one
cleanup and verifies that live resource count returns to the empty-engine count
while results remain readable. It then reopens, forgets one result independently,
expires the others and drains cleanup again. All 410 guarded source/build inputs
remain unchanged during the final gate. Two earlier compile-only draft mistakes
are retained separately; neither is a passing result.

The matched native screen passes all 40 fresh processes and 190 result rows.
Both alternatives use the unchanged native-head-engine workload, standalone
lockfile, thin-LTO release profile, pinned compiler and exclusively owned target.
Five pairs rotate control/candidate order. Each serial case completes eight
transitions per execution, retains exact input/results, then expires every result
and drains bounded cleanup; the parallel case completes three four-way ordered
joins per execution. Empty setup, verification and process startup are outside
the timed work. The primary duration adds timed work and complete expiry/cleanup.
These are host measurements, not IC instructions or throughput projections.

| Executions | Data slot | Median paired duration change, control/local | Allocated bytes after work, control → candidate |
| --- | --- | --- | --- |
| 1 | 8 B | −9.91% / −16.86% | 49,152 → 48,640 |
| 1 | 304 B + external bytes | −7.41% / −4.19% | 51,200 → 50,432 |
| 1 | 1,024 B fallback | −5.40% / −2.40% | 54,272 → 53,504 |
| 16 | 8 B | −11.50% / −14.25% | 78,336 → 66,304 |
| 16 | 304 B + external bytes | −11.26% / −7.51% | 119,808 → 107,520 |
| 16 | 1,024 B fallback | −10.25% / −8.32% | 176,640 → 164,352 |
| 128 | 8 B | −13.67% / −18.52% | 359,936 → 229,120 |
| 128 | 304 B + external bytes | −6.54% / −8.83% | 622,592 → 491,520 |
| 128 | 1,024 B fallback | −14.58% / −9.87% | 1,080,832 → 949,760 |
| 4, parallel | 304 B + external bytes | −14.42% | 61,184 → 63,232 |

All command counts, expiry counts, steps, data-slot widths and initial live
resource counts match. Serial cases retain exactly one fewer live resource per
execution: for 128 tiny-data results, 159 → 31, the initial empty-engine count.
The execution private-slot capacity falls from 968 to 936 bytes. This is a
32-byte head saving, not evidence that immutable payloads in Motoko are inline
bytes; Motoko can retain references to immutable objects instead.

The parallel memory result is mixed. At the after-work sample, private pool
reservation rises from 4,096 to 8,192 bytes, while other allocated extent bytes
fall by 2,048; the net allocated-byte change is +2,048 (+3.35%). Live resources
are 44 → 41 and pending retired resources 7 → 4, so this pre-drain sample is not
an exact one-map-per-execution count. Final allocated bytes are equal at 49,664.
Both alternatives have the same backing capacity, 1,328,128 bytes in every case;
allocation savings have not crossed its growth threshold. Pool/private counters
overlap allocated bytes and must not be added to them. The persistent byte
figures are snapshots, not cumulative allocation traffic. After full cleanup,
native assertions require zero retired resources and the original live count;
free collection/pool capacity can remain reserved.

Logic source is `13a5bb780401bb7e7161a018e94e7b195270f1b8`; exact measured source
freeze is `65afd0b4`, which separately records two cargo-fmt changes already
present in the 410-input build/test receipts: module/re-export formatting/order
in `lib.rs` and whitespace in `inspector/mod.rs`. They were not mid-build edits.
All guarded compile inputs at this freeze exactly match the candidate build and
focused-test receipts. The unchanged control is
`87e836c42a64d11b16ab4bc604e124b378662d75`. Native baseline/candidate builds take
144.071/103.666 seconds; the final focused gate takes 72.183 seconds including
compilation. All use both checksum-freshness environment flags; no Cargo target
is shared concurrently. The standalone perf lockfile and the workspace test
lockfile differ, but both perf alternatives use the same standalone lockfile.

Independent read-only Rechain review of `13a5bb78` found no normal-state blocker:
live/DefinitionChanged ownership, conditional terminal lookups, separate physical
calls, root-completion publication and typed migration topology remain intact.
It confirms the inconsistent-private-graph boundary and changed-contract KEEP
limitation below. The review did not build or independently replay this screen.

[The evidence receipt](experiments/native-head-engine/evidence/status-nodes/receipt.json)
indexes both build receipts, the focused gate, all raw CSV/stderr, 190 rows,
19 paired summaries, binary hashes and the exact guarded candidate source. The
raw executables remain in the ignored work directory and are identified by hash;
they are not redistributed in the packet. Parent authorized a fresh canonical
Fourcans build and matching short ordinary/observer IC screen after these native
results. [That separate short IC gate](takt-terminal-nodes-ic-screen-2026-10-19.md)
subsequently passed exact work but saved only 0.28145% instructions and required
19 rounds against 18; the candidate is rejected for runtime selection. No full
performance or lifecycle gate follows from the native figures.

This changes the private compiled Native contract. It is an unreleased layout
experiment, not an adapter for old internal bytes or proof of cross-layout KEEP.
Selected layout, callback/KEEP, typed migration and actual IC costs would require
their own frozen qualification. The existing unported rich history/inspection
coverage gaps remain separate from these tests.
