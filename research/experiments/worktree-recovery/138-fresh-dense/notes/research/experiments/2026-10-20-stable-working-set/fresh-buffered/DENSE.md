# Dense segment payload experiment

This branch starts from the frozen dirty-only candidate `e0f94465` rather than
the main integration. Its control is the ordinary Codec-backed RRts application:
673,429,448,936 complete instructions / 108 rounds; admission latency
p50/p95/max 47.4/57.0/60.0 seconds; request-receipt latency 49.2/58.2/60.6
seconds. Receipt latency covers 18,000 root requests and excludes the IC ingress
queue; admission latency covers 19,200 root and child executions.

Only transient buffer placement changes. An exact 65,536-byte
`Box<UnsafeCell<MaybeUninit<[u64; 8192]>>>` owns payload bytes. Its Rc, masks and
segment length live in a separate small allocation. No 64 KiB stack value or
whole-pool initialized reference is created. Reserving a slot initializes only
that segment's complete bytes before creating a slice or passing it to
`Memory::read`. Reused slots remain fully initialized, including failed fills.
Each segment owns one slot until its last Rc pin drops; other slots remain
disjoint while a callback holds a byte or Plain view. Eviction refills an
unpinned victim's slot directly. All-pinned nested reads retain the existing
callback-local initialized scratch fallback.

Pool count is bounded by `ceil(max_segments * segment_bytes / 65,536)` because a
new pool is allocated only when every older pool is full and another resident
entry is allowed. The ordinary 256-by-4-KiB cache reserves at most 1 MiB of
payload backing; a partly occupied pool reserves 64 KiB while initializing only
its used slots. Pool control, Rc/hash/FIFO and dirty-key backing are additional.
The existing `discard` replacement drops all tables, segments, pool owners and
payload boxes on query exit, unwinding, inactive raw mutation and provider
teardown. Only clean, stable-backed cache entries can survive committed update
frames. Stable bytes remain authoritative.

IC Global's exact-64-KiB direct allocation uses one native 64-KiB page without an
in-band allocator header. Ordinary native allocators promise only u64 alignment.
The previous separate 4-KiB payload allocations can fit up to nine buffers per
native page through their small-allocation spans; a dense payload fits sixteen.
That density ratio does not predict net heap fees: control metadata is separate,
few live buffers may need an extra payload page, and every execution still pays
its actual touched/dirty regions. Actual native trace page lists describe heap
only, not stable API traffic or stable page fees.

The dirty-key membership/finalizer, arena format, frozen geometry, codecs,
transport behavior, root composition and flush order stay at the control. Native
tests cover disjoint slot initialization, pinned-neighbor eviction and reuse,
failed-fill initialization/release, and complete discard/Drop. The existing
cache coherence, query, ordinary error, panic, Plain and module tests remain
required. This experiment does not qualify arbitrary Rust private layouts or
Plain upgrade conversion. Full performance and lifecycle selection use an exact
ordinary artifact; native tests alone do not qualify it.
