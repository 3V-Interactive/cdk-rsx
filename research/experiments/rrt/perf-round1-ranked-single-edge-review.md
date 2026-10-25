# Inline ranked edge: independent source review

Reviewed integrated `3a2c1606ce0dbcf23fadbaeb92777dd63c060ead` on
2026-10-18–19 against [the proposal](graph-allocation-2026-10-18.md), then
reconciled against integrated `8efd07be` and the complete
[degree evidence](graph-degree-2026-10-19.md), probe `ec5a2844` and report
`4399d007`. This is a source/evidence review, with no implementation, build, IC
qualification or measured speedup. Reviewed graph source is unchanged from
`38a2a499` through `8efd07be`.

**Recommendation:** retain inline first edges as a bounded candidate for
immutable child/result payloads. The complete parallel trace establishes a
useful eligible population that the earlier sequential/Reactor-only review
missed. It does not solve hot owning-payload replacement: positive-before-negative
apply briefly makes a nominally one-child resource own two targets. A narrow
atomic replacement could address that separate case without a transaction
layer. No layout or replacement implementation is selected in this review.

## Observed distribution, not performance evidence

The Takt lane's completed native diagnostic records these eligible populations:

| Workload | Extent bytes attributable to lifetime-single-ranked sources / all graph extent bytes | Bound |
| --- | ---: | ---: |
| Tiny singleton work, including setup | 8,704 / 29,952 | 29.1% |
| External 304-byte / fallback loops | 4,608 / 115,968 | 4.0% |
| Four workflows, three four-way parallel rounds | 25,088 / 118,016 | 21.3% |
| Eight real two-peer Reactor roundtrips | 5,120 / 58,624 | 8.7% |

The denominator is cumulative graph allocation extents, including setup. These
are conservative finite-trace populations, not a policy simulation, instruction
savings, live bytes or total backing reservation. Some setup sources survive
and may acquire additional targets in future work.

Each external-control/local and fallback-control/local case independently runs
16 executions with eight transitions. Its 16 reused Node Cells have committed
degree at most one but lifetime peak two. Their repeated changes allocate 144
leaves and 128 branches, or 69,632 cumulative extent bytes per case; all four
traces have the same structural counts. In the roundtrips, eight Node Cells
retain the original dynamic input with multiplicity two while also retaining
request/result targets; repeated aliases do not make these singleton sources.

The parallel case changes the interpretation materially: 48 child Node Cells
and 48 StoredOutcome Cells remain singly linked through their entire observed
lifetime. Their 96 leaves account for 24,576 work bytes; two setup singletons
bring the numerator to 25,088. Reused parent Nodes and execution/node/result maps
remain multi-target sources. The probe's child step returns its unchanged input,
and ordered join validates all four results before decrementing the parent's
input. First-inline storage can serve those child/outcome records without the
atomic replacement extension. This observation is not a static promise that
every Node/StoredOutcome type or future workflow stays singleton.

Independently reviewed the hooks and analyzer, verified all archived
probe/evidence hashes against the [receipt](qualification/owning-degree-2026-10-19/receipt.json),
and replayed the three compressed raw event logs in memory. All eight full
summaries match the archive exactly, including descriptor degree, lifecycle and
`2n-1` live-trie-block checks at checkpoints. This replays recorded evidence; it
does not rerun or rebuild the native workflows. Hooks record target counts after
successful edge writes, so transient second targets are included rather than
inferred only from message-boundary snapshots.

These source-derived library cases omit full Fourcans/Chat graphs, tracing,
unresolved timeouts, errors, upgrades and actual IC scheduling/wire wrappers.
The parallel result supports a useful first-inline hypothesis; the sequential
and Reactor cases still limit extrapolation to complete application throughput.

## Smallest representation surface

Eligibility depends on a **ranked target**, not necessarily a ranked source.
[Raw retain](../../ver1/crates/cdk-rsx-store/src/storage/graph.rs) admits both
complete ResourceIds, rejects self-retention, and requires every ranked source
to point strictly downward to another ranked resource. Thus a ranked target's
closure cannot return into an unrestricted graph. Ranked targets already omit
incoming reverse links; unrestricted targets must continue to use real leaves.
This proof uses saved descriptor ranks and the raw API, not a typed-slot promise.

Use one internal outgoing-state abstraction: empty, inline-ranked target with
multiplicity, or trie root with distinct-target count. Preserve the logical
`edge_count`: zero, one or trie degree; multiplicity N is still one distinct
target. Route outgoing-root consistency checks, lookup, insertion, removal and
reclaim through that abstraction. Do not disguise a target identity as a BlockId
or let old `edges.is_some()` checks interpret inline bytes as an allocation.

The minimal implementation would touch descriptor encoding/decoding,
`storage/graph.rs`, and the outgoing-edge branch of `reclaim_units`. The buddy
allocator, payload slots, private pools and unrestricted reverse-list algorithm
can stay as they are. Use existing `save_descriptor` cache invalidation and
revision publication. Allocation can change descriptor heads/revisions: reload
the source after allocating promotion nodes, as current retain already does.

The [descriptor](../../ver1/crates/cdk-rsx-store/src/storage.rs) is exactly 240
bytes, with no unused 16-byte area. Its 16-byte outgoing root and eight-byte
distinct count can hold slot/serial/multiplicity only after adding a mode.
A separate eight-byte mode gives a 248-byte stride: `64*248+64 = 15,936` bytes,
still the same 16-KiB buddy allocation class as today's 15,424-byte descriptor
page. Rounding the stride to 256 instead gives 16,448 bytes and doubles that
class. Packing named mode bits into an existing flag word is another option,
with extra decode/masking invariants. The larger stride also changes descriptor
write bytes even within the same allocation class. The useful eligible parallel
population justifies a future bounded comparison; it does not select a layout
or make page arithmetic a cost measurement.

## Identity, promotion and bounded lifetime

Inline storage may omit the store qualifier only because descriptor admission
first proves both resources belong to this Store. Existing leaf serialization
already stores target slot/serial and reconstructs the local StoreId. Keep full
identity equality, owner/liveness admission, nonzero multiplicity, checked count
and inbound arithmetic, and revision overflow behavior. A reused target slot's
different serial must never match. Existing trie nodes and all reverse pointers
retain complete BlockIds, including allocation incarnation and backing checks.

On a second distinct target, materialize the original inline target/count into
an ordinary leaf without adding that old multiplicity to its inbound count
again. Then insert the new target with the existing rules, including a reverse
link if it is unrestricted. A repeated alias of the inline target updates only
its count and inbound total. Do not introduce positive-degree demotion in the
first experiment; specify separately whether an emptied trie resets to empty.
Eligibility and promotion remain generic dynamic graph operations. Do not
special-case measured workflow types or infer a lifetime degree guarantee from
their successful trace; other steps, errors or child graphs can add targets.

Reclaim must choose the inline target directly or the existing first trie leaf,
release its whole multiplicity in one work unit, and keep child disposal on the
current deferred/bounded path. Do not scan descendants or reclaim children
eagerly. Last detach followed by reattach in the same Write scope must still
survive `finalize_disposals`. Stable and retained resources can point across
backings; inline identity is independent of placement, while remaining trie
blocks still use the source's checked backing and incarnation.

## Replacement without a transaction layer

[`ReferenceChanges::apply`](../../ver1/crates/cdk-rsx-store/src/retained.rs)
coalesces deltas by complete ResourceId, adds every positive delta, then applies
the negatives. Replacing A by B therefore briefly creates two distinct targets.
A one-way promotion retains that cost even when each committed payload has one
child. Separate raw `retain(B)` and `release(A)` operations must preserve their
ordinary intermediate state; silently merging them later would change the API.

A narrower operation can be explicit inside one coalesced `ReferenceChanges`
batch: the source is currently inline A, its full count N is removed, exactly
one distinct ranked B with count M is added, and there are no other nonzero
deltas. All other batches use ordinary apply. Before mutation, validate complete
identities, owner/liveness, exact old membership/count, rank/no-self conditions,
inbound bounds and revision arithmetic. A=B is ordinary net-count adjustment,
not promotion or replacement.

Within one synchronous Store mutation, acquire B's counted ownership before
dropping A, replace the inline source identity/count, reduce A's inbound count,
and defer A's disposal if required. No await, callback, cross-command buffer or
new journal is needed. Intermediate writes are private to this operation and
any mutation failure must abort through the existing IC rollback boundary.
Preserve cache invalidation and monotonically advancing revisions; the current
contract uses revisions for conservative cursor invalidation, not an exact
operation counter. Keep normal end-of-Write disposal finalization so another
operation in that same scope can reattach A.

This option avoids allocation for the measured one-to-one replacement pattern.
It does not help the measured multi-target roundtrip resources. Its extra API
and branch cost need evidence against ordinary promotion before selection.

## Format and qualification boundary

Current source has `FORMAT = 11`. Either a changed descriptor stride or a new
interpretation of its outgoing fields requires a deliberate fresh Store format
for retained and stable anchors. Reject the old format before decoding; do not
add an abandoned-format reader or a kernel migration chain. This is separate
from application payload schemas and workflow-definition versions.

Existing [graph model tests](../../ver1/crates/cdk-rsx-store/tests/graph_scaling.rs)
cover mixed backings/ranks, strict raw rank checks, aliases, same-scope reattach
and budget-one reclaim across reopen. A candidate must extend those models for
inline/promoted transitions, count overflow, stale resource/BlockId reuse and
failures during promotion/replacement. Actual IC rollback and same-new-format
KEEP remain required, followed by unchanged matched SDK/RRT workloads and total
metadata reserve accounting. None of those candidate gates was run here.
