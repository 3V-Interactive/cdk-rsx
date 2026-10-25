# Reuse the current root's allocation-start proof

Status: isolated shared Store candidate. Exact source and focused tests passed
independent review; executable qualification is pending. Baseline is
`0ad1dd5d2ebc913f440fab974686982b75f28477`, measured by
`2026-10-17-045958`. This experiment is independent of scratch reuse and has no
Hash-specific or Map representation change.

Every replacement resource root is admitted before Store publishes it. Freeing
that exact allocation clears the persisted and cached root before clearing its
live bit, coalescing or reusing its address. Resource admission also checks the
current owner, resource incarnation and active state. Therefore the exact root
of a freshly admitted descriptor already proves that its allocation start is
live. Reading its live bitmap again repeats that proof.

The candidate carries a boolean from the existing descriptor projection only
when the requested complete `BlockId` equals the current root. Ordinary and
bounded reads skip the bitmap for that case. Cold fixed-object reads already
receive this exact root directly from their admitted descriptor. No callback or
mutation intervenes between this projection and the allocation-header read.
Read and Write scopes preserve their existing cache and invalidation rules.

The allocation header still supplies current incarnation, resource identity,
flags, geometry and initialized length. All those checks remain. Root liveness
alone does not establish payload kind: an internal allocator promotion can change
an allocation into control metadata, which still must be rejected. The candidate
does not reinterpret a saved arbitrary `BlockId` as a current root, cache payload
bytes, extend capability lifetimes, or introduce an API or persisted field.

Nonroots and former roots still require the independent bitmap on cold admission.
Raw graph access, free/reclaim, allocation-group access and validation of a
proposed replacement root retain their bitmap checks. In particular, metadata
being proposed for publication cannot authorize itself.

This proof assumes Store's supported writer transitions. Independently rewriting
raw backing bytes can violate the relation between descriptors and allocation
authority. Clearing just a published root's live bit while preserving its
descriptor and header is no longer diagnosed by a root read. Store already does
not claim comprehensive corrupted-image validation. Header corruption remains
checked, and ordinary stale handles, reused addresses and forged interior
headers must remain rejected. If selected, the whitepaper's unconditional
live-bitmap wording needs reconciliation with this specific current-root proof.

Read cache hits gain no extra work. Write already admits the changing descriptor
on hits; it now also compares the complete root identity. That scalar comparison
is the expected downside for already-warm repeated operations. Cold reads avoid
one byte request and its bookkeeping. Whether removing that request avoids or
merely moves an IC tracking-region charge depends on the remaining reads and
must be measured on ordinary complete operations.

The independently audited baseline
[native range trace](../../../archive/artifacts/2026-10-17-round6/range-trace-retry/trace.jsonl)
supports this mechanism for a stable Map point lookup: its only observed overlap
within a 4 KiB source page is the pair of live-bitmap reads at offsets 512 and
644. The fused module window at 25,344 (136 bytes), Map root at 295,424 (3,456
bytes), descendants and value use distinct source pages. HashMap has an additional
overlap between its module and root windows on source page 6, so removing bitmap
reads alone leaves another opportunity for mapping. These are fixture-specific
Store-author ranges, not complete SDK instruction measurements or a promised
80,000-instruction saving.

Frozen inputs:

| Input | SHA256 |
| --- | --- |
| `source.patch` | `b0823d182b45a5792204126cc5f709d2cdae39801886ee8da327d32a5ee5997b` |
| `tests.patch` | `ed1df3bd8ce76c142f0580fa44fd66414726dbf855c654a31334993b14c1e757` |
| `tests/root_admission.rs` | `134041b0e7ede0b4e87c2c66f5023a557ece2add0848b1f4b4ae31d1135773f6` |

Three focused tests cover cold current roots versus siblings and former roots,
root replacement, ordinary/bounded/fixed-object Read and Write paths, freeing
the root and reusing its address with a new incarnation, aliases, owner checks,
retirement, descriptor reuse and reopening. Their native trace warms descriptor
admission before clearing the event log; it establishes the Store author path's
actual allocation-read ranges, not the cost of a complete SDK call. Existing
pool promotion, forged-interior-header and object corruption tests are part of
the required regression gate.

Focused command:
`cargo test -p cdk-rsx-store --test root_admission -- --nocapture`.
Pinned formatting and patch application checks passed without building.
