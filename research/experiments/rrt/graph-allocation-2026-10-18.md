# Smaller ownership-index allocation: source review

This is an independent research proposal, not an implemented or measured
candidate. Compacting existing counted graph metadata is simpler than replacing
it with a typed trace interpreter. The next frozen combined RRT benchmark still
has priority.

## Why the minimum is 256 bytes

There is no IC requirement that Store allocations use 256-byte extents. It is a
chosen persistent allocator geometry. The initial Store (`dac7bd2e`) already used
`MIN_BLOCK = 256`, `MAX_ORDER = 12` and 1-MiB arenas, with a **96-byte** block
header. Its 64-byte edge and 48-byte branch therefore required 160 and 144 bytes,
so neither fit a 128-byte extent. Commit `acbb2d7b` compacted that header to 64
bytes, retained the minimum and arena geometry, packed live-start authority into
bands, and exposed `ALLOCATION_ALIGNMENT = 256` to collection authors. Today a
leaf/header is exactly 128 bytes and a branch/header is 112 bytes.

That history explains why the current index has an opportunity; it does not
prove the earlier choice was an IC optimization or that reducing it now wins.
[Current geometry and allocation_order](../../ver1/crates/cdk-rsx-store/src/storage.rs),
[historical physical-header trace](../../research/2026-10-16-map-memory-attribution.md).

## Global 128-byte extents are a broad layout candidate

Keeping `MAX_ORDER = 12` would halve the largest allocation and arena to 512 KiB,
rejecting currently supported large slots. To preserve the current 1-MiB maximum,
a 128-byte minimum instead requires `MAX_ORDER = 13`. That changes:

| Per arena / band | Current 256-byte minimum | 128-byte minimum, same 1-MiB arena |
| --- | ---: | ---: |
| Minimum extent/header/payload for an edge | 256 / 64 / 64 B | 128 / 64 / 64 B |
| Allocation-start bits per arena | 4,096 | 8,192 |
| Live-start bytes per arena | 512 | 1,024 |
| Buddy-state bytes per arena | 8,192 | 16,384 |
| Live band for 32 arenas | 16 KiB | 32 KiB |
| First data offset within band, before bootstrap | 24 KiB | 48 KiB |
| Distinct edge-trie storage for positive n targets | 256(2n−1) B | 128(2n−1) B |

The authoritative live bits and buddy tree double. One extra tree level can add
allocation/coalescing work. The first data/descriptor allocations move relative
to 64-KiB metered regions, so cold instruction costs can change even when live
payload uses fewer bytes. The current descriptor-page address is encoded in
minimum-block units inside resource IDs; it cannot retain its old interpretation.
Free-head array widths, group-control head counts/size, arena/band arithmetic,
private-pool preflight bounds, allocator geometry assertions and every consumer
of the public alignment guarantee need review. A clean Store format bump is
required; do not add an abandoned-format compatibility reader.

The singleton free-head proof uses bit zero and would still fit 128-byte
alignment. The pool's bounded header-plus-16-byte preflight needs 80 initialized
bytes and also fits 128. These two proofs do not require 256 specifically, but
they are not a complete allocator audit. Native collection compressed links must
retain their own alignment/range proofs. The global candidate should preserve
largest-allocation support, exact liveness/incarnations, group domains, rollback,
sparse addresses and fresh-format KEEP.

## Reusing the existing private pool for graph nodes

The existing resource-private pool already provides 64-byte minimum headerless
slots inside 4-KiB slabs. It has a 256-byte class control and keeps one empty slab
per used class until resource reclamation. A full 64-byte class has 62 slots;
its control plus first slab is 4,352 bytes. It can cheaply pack many nodes, but a
new pool **per small source resource** costs 4,352 bytes where one ordinary
edge costs 256. It is not a safe assumption that a native Cell or small immutable
slice has enough outgoing targets to amortize that overhead. A distribution of
source outdegrees is missing from the existing profile.

The current graph uses complete BlockIds with allocation incarnations, including
persistent reverse links for unrestricted targets. A private slot is only a
payload address; it has no public per-slot generation. Replacing BlockId with an
address and checking only its live bit would weaken stale/reuse checks. A graph
pool needs a graph-node identity/generation and source authentication, or a proof
that every stored link is removed before reuse and meets the existing supported
stale-pointer contract. Cross-source reverse links make that proof harder than
ordinary collection-private links. Ranked targets have no reverse links in the
new candidate, so they are the narrower starting scope.
[Pool implementation](../../ver1/crates/cdk-rsx-store/src/storage/pool.rs),
[slot authority contract](../../ver1/docs/storage-format.md).

A shared kernel-owned graph arena can amortize its controls across sources while
retaining source resource slot/serial, node kind and generation. Such metadata
would stay inside Store, not become an application live root. It could use
separate checked backing domains when required. An illustrative 32-byte identity
prefix plus the existing 64-byte leaf gives a 96-byte slot: 41 slots per 4-KiB
slab, or 106.15 reserved bytes per node including the first control at full
occupancy. That arithmetic is not a chosen layout or a performance measurement.
It removes much padding but adds an allocator/authority design, shared-pool
retirement rules and potentially different metadata traffic. Preserve exact
counted edges and generic reclaim; there is no need for payload tracing here.

Small per-source pools that grow only after several targets could avoid some
slack, but promotion/demotion and mixed node representations add cases. Do not
introduce several policies before measuring the source degree distribution.

## An even narrower first-edge representation

With ranked targets, a one-target counted edge needs only target slot, target
serial and multiplicity. The descriptor already has 16 bytes for its outgoing
root and eight bytes for `edge_count`; an explicit descriptor mode could use
that 24-byte area for one inline ranked-target edge. No source leaf allocation
is needed. The second distinct target promotes it to the ordinary trie; the
existing generic counted reclaimer can still release all repeated aliases of a
single child in one unit. The descriptor's source identity already authenticates
the inline slot, and no incoming reverse list may point to it because its target
is ranked.

This is a layout sketch, not a patch. It needs an explicit mode instead of
ambiguous pointer/sentinel encodings, exact target identity/rank checks,
checked multiplicity and inbound overflow, coherent revisions and cache
invalidation, and full promotion/removal/reclaim cases. Existing `edge_count`
semantics must not be accidentally reinterpreted by cycle checks or statistics.
A deliberate format bump is necessary. Restrict the inline form to ranked
targets; unrestricted targets still need their real reverse-link identity. A
one-way promotion can avoid oscillation; whether to demote a one-leaf trie is a
separate measurement decision.

This first-edge sketch removes more than halving one 256-byte extent for the
one-target case, keeps the current generic graph and old-payload independence,
and has no per-source slab tax. It is therefore a reasonable smaller experiment
after the current combined candidate, provided source degrees show that case is
common. It does not claim most graph traffic disappears.

## Previous evidence and rejected policies

No completed global 128-byte-minimum or dedicated ownership-edge-pool measurement
was found in the searched source history/research. The older migration analysis
explicitly proposes packing fixed alias/ledger/ownership records into private
slabs; it reports about 1.5 KiB of temporary bookkeeping per changed resource in
that different migration workload, and does not implement this proposal.
[Upgrade attribution and proposal](../../research/experiments/2026-10-17-trial-investigation/upgrade/report.md).

Several related placement policies **were** tested and rejected. Round-eight
Map group-backed and embedded/direct-return slab hints regress bounded clear and
interleaved reads; one retained get32 rises from 1,916,503 to 3,515,845
instructions (+83.45%) and adds one MiB. Those policies keep existing node
representations and alter refill placement, so they are not a direct test of
smaller graph nodes. They warn against equating density/locality hypotheses with
IC improvement and against resurrecting a rejected hint API.
[Measured rejected growth policies](../../research/2026-10-17-round8-growth.md).
The rejected terminal-first/near-frontier general allocator policies are in the
**transient Rust allocator**, not Store's buddy graph allocator; their population
and capacity regressions must not be presented as a previous graph-pool result.
[Allocator locality evidence](../../research/experiments/2026-10-18-candid-allocation/allocator-locality.md).

Keep the existing typed payload-pool proposals distinct too: they group logical
objects/resources and change external identity/lifetime accounting. A compact
Store graph node preserves those public resource identities and counted edges.
The latter can be an independent simpler candidate without selecting the former.

## Measurement order

Finish the currently frozen combined RRT build and screen first. Then choose one
compact-index experiment, measure native exact graph models and allocation bytes,
and qualify actual rollback, rank/unrestricted boundaries, stale reuse, shared
aliases, budget-one reclaim and same-format KEEP. Compare unchanged populated
SDK cases plus short/full RRT work, including empty/one/few-target sources and
many repeated aliases. Report total metadata reserve, not only live slot bytes.
Do not change batching, scheduling budgets, admission limits or workload to make
a smaller allocator look faster. The persisted trace-plan proposal remains a
larger independent alternative if compact counted metadata does not address the
measured bottleneck.
