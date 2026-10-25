# Write descriptor cache IC review, 19 October 2026

Frozen candidate `5388e6d2fa06e0b8d96e30b5f869261abbf8d427` has no
source-review blocker for the matched provisional IC screen. It is isolated on
adopted phase-four `e44b8efd`, without the rejected Cell bypass or NativeMap.
This review runs no builds or tests and does not select the candidate. Exact
reviewed file hashes are in the [source receipt](qualification/write-descriptor-cache-ic-review-2026-10-19.json).

## Source facts

Store retains a lazy boxed array of 64 decoded descriptors between successful
Write scopes. A hit compares the full slot key, then checks Store identity,
serial, owner, liveness and supported storage. Collisions replace derived
metadata only. Read, block/object admissions, scratch, private-pool controls and
pending disposals remain fresh. A Write returns the cache only after its normal
`finalize_disposals` succeeds; cached IDs do not keep resources alive.

Full descriptor saves update the cache. Narrow root, metadata, allocation-head
and revision writes update the corresponding cached fields. Those narrow paths
follow admission of the same resource without an intervening cross-resource
admission; graph paths use canonical records and full saves. The focused author
tests exercise colliding slots across both storage backings and owners, root and
revision replacement, counted edges, detach/reattach, retirement and serial reuse.

The unsafe `Memory` contract now requires unique authority over its byte domains
for the capability's lifetime, truthful initialized reads and exact writes.
Wrappers preserve that authority; shared telemetry does not authorize payload
mutation. IC retained/stable constructors already require exclusive authority.
The author audited current implementations and corrected two dishonest test
backends. This is a backend API change, not a new journal or lifetime boundary.

The existing SDK `HostedStore` returns its Store to thread-local storage between
returning entries, so this is populated cross-message descriptor reuse, not only
box recycling. Open/format and checked new-binary startup clear the cache. IC
rollback restores cached heap and backing together. Native abort tests reopen
the Store; they do not independently qualify a warmed cache after an IC trap.

## IC cost interpretation

The native layout is Descriptor 280 bytes, cache wrapper 8 bytes, boxed entries
18,432 bytes aligned to 8, and Store<VecMemory> 256 bytes versus 248. Compile-time
64-bit assertions also check the wrapper and boxed layout during Wasm64 builds.
The first box allocation/initialization and later memory tracking are real
costs. These bytes are transient runtime metadata, not reduced persistent usage.

The [fresh phase-four coarse profile](phase4-coarse-profile-2026-10-19.md)
records 9,033,873 metadata-category calls and 18,338,969,731 exclusive instructions
(14.98% of its instrumented short total). That category includes public metadata
and descriptor projections in both admission modes; invocation counts are not
cache misses or backend reads. Removed cache construction/destruction can also
fall outside it. These numbers establish a useful target, not a savings bound.

The author's fixed-cache host screen improves hot sets and stays near parity for
the deliberate 128/1,024-resource collision cases. Those timings precede the
final authority/test additions; exact-freeze evidence is separate. RRT's hit
rate, descriptor-copy code generation, allocator traffic and budget-dependent
packing must be measured on IC. The earlier reused B-tree and fresh-array
variants are distinct rejected mechanisms.

## Remaining gates

Keep the exact short workload, timing, budgets, callbacks and complete drain.
Compare complete-entry instructions, placement, latency and final work/tails
separately; fewer instructions alone do not establish greater throughput. The
existing phase-four observer remains the control. A selected candidate also
needs the broad SDK application regression screen.

For focused actual IC safety, warm descriptors in returning Write updates, then
exercise colliding root/revision changes, retire/serial reuse, a late trap without
reopening Store, and KEEP/reset/incompatible-contract rejection. The existing
ValueSlot lifecycle fixture supplies a small starting point, but its assertions
must explicitly traverse a previously warm Write path. Preserve bounded cleanup
and per-scope stale access; no view may cross await. Existing unchanged controls
need no rebuild.
