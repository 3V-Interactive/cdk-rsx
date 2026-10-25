# SDK entry placement and transient allocation — 22 October 2026

This round follows actual first-fault instructions through executor entry, Wire,
Store access, collection workspace and reply. Its selected product source is
`c865965a5a028c2f96784f5da9d60b70188fcf50`, applied to Main `7516eaf4`.
The current authoring surface remains the root-attached Store with private
Nyxus/Hylix memories. These experiments change shared implementation and placement.

The later [combined Runtime recovery/priority follow-up](bulk-recovery/README.md)
has its own actual Main qualification and [current report](../../benchmarks/sdk-runtime-2026-10-22.md).
The c865 records and follow-up requirements below describe that earlier revision.

The [benchmark report](../../benchmarks/sdk-entry-2026-10-22.md) summarizes all
590 cases and both complete Heavy16 runs; [qualification records](qualification/README.md)
retain exact per-function means, regressions, raw audit and source/build proofs.

Selected changes combine a generational inline first method context with dynamic
overflow, scoped small Wire scratch, pure-read Store borrowing, once-attached
Hylix providers and four typed stack-adjacent control partitions. The generated
root App header uses its partition when it fits, otherwise a Box. Runtime payloads
retain ordinary allocation. Moving the existing Global live-block counter into
the runtime allocator header removes its otherwise separate first-touch region.
Ownership, callback accounting, frame loans and checked KEEP remain in place.

The [maintained entry path](../../../docs/initpath.md) owns the current walkthrough.
The [diagnostic packet](diagnostic/README.md) preserves exact RootHot and census
captures, both complete artifact/debug bundles, source snapshots, scoped patches,
images and native receipts. Its original gzip/dictionaries are lossless. Verify
it with `python3 diagnostic/packet.py verify`. Physical-stack and runtime-origin
truncation stays explicit even where page events and instruction ledgers are complete.
The [publication receipt](diagnostic/publication.json) records whitespace-only
cleanup of the external reader; the archive and its original helper stay exact.

Matched qualification uses pinned PocketIC `2e1dae35…`; source-attributed snapshots
use separately pinned `48c5543e…`. Never mix their instruction totals or infer
runtime equivalence from the shared version string. Canonical artifacts, actual
IC lifecycle tests, native tests and complete Heavy16 runs establish different
scopes. The selected source improves instructions but has an explicit Hylix
Heavy16 latency tradeoff; original nonregression gates remain unchanged.

## Other attempts and follow-up boundaries

| Attempt | Recorded conclusion |
| --- | --- |
| Smaller stack without co-locating controls | Removed a stack region in small gets, but added a region in larger writes. Integrated placement was required. |
| Replacing the pure-read carrier with an ordinary Ref | No established page benefit; not selected. |
| Broad Global slab preference | No meaningful page-fee improvement; not selected. |
| Separate ordinary Hylix buffer heap | Private working-set control allocations opened an extra region. The combined probe added 80k fees to reads and 160k to writes; not selected. |
| Shared transient Hylix allocation lane | Follow-up experiment; no current-engine claim until its matched qualification completes. |
| Nyxus write-affinity hints | Hybrid shared cold/default page bins beat fully separated bins in the fixture. Independent Heavy16 and ABI rejection qualification is required before integration. |
| Bulk-discard transient residue at KEEP | Follow-up prompted by leaked-buffer upgrade availability. Build-time persistent-data admission and real quiescence/flush/loan checks must justify it; it is not part of c865. |

The [affinity follow-up](affinity/README.md) preserves its exact optional-hint
and no-hint measurements, source patches and admission evidence. Integration
with the independent transient-recovery change requires fresh qualification.

The unrelated earlier [Minima access/scratch round](../2026-10-22-minima-access-scratch/README.md)
remains qualified independently. Its accepted collection changes are present
under this SDK work; no prior collection evidence is relabeled as a new run.
The [research catalog](../README.md) links the full experiment history.
