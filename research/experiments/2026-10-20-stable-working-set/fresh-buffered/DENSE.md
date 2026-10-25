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

## Qualified component result

Frozen source `25904736`, ordinary Wasm `9109af10`, passes matched complete
Heavy16 at **653,114,199,925 instructions /105 rounds**, **3.01669% below** the
qualified dirty-only 673,429,448,936 /108 main control. This is **12.34076% below**
the earlier 745,060,274,341 stable backend. Admission latency improves from
47.4/57.0/60.0 to **43.8/55.2/58.2 seconds**; root receipt latency improves from
49.2/58.2/60.6 to **45.0/56.4/58.8 seconds**. These are different populations and
exclude the IC ingress queue from receipt latency.

Included heap page fees fall **17,519,920,000** to **72,279,600,000**. The remainder
falls 2,795,329,011 but includes stable fees, API/copies and codecs, not pure
computation. Physical calls fall from 3,226 to 3,218. Grown fleet heap remains
269,484,032 bytes; stable falls by 3,866,624 to 295,043,072 bytes. These are logical
capacities, not live memory or RSS. The complete max reactor turn rises from
509,319,389 to **510,945,792**, including flush after the unchanged cooperative
500M threshold; max receive falls to 156,794,071. Timer-executor total rises
2.629B, so the improvement is not uniform across functions.

All exact work, graphs, public Wire, block samples, source/archive/output hashes,
47,409 raw rows and five same-artifact application lifecycle checks pass, with
zero errors. The SDK component suite passes 160 tests/docs. Independent review
caught and fixed a shared-pointer-to-mutable-Vec derivation before any Wasm
performance build; the selected implementation uses Vec::as_mut_ptr under its
exclusive scoped borrow. The rejected unbuilt freeze is not a measured variant.

Evidence: `rrt/tmp/stable-round4/fresh-dense4k-heavy16-receipt.json` (SHA-256
`ff6f1938c126346863af072cdb9f31f38cb8679c7795e3a4f5865f3a3a35cbb1`), full/raw
output under `fresh-dense4k-heavy16/` and lifecycle under `fresh-dense4k-lifecycle/`.
Owned instances 199/200 are deleted. This source remains frozen. Final main integration subsequently passes on ordinary artifact `c2e7ccce`,
reproducing these instructions, latency, page sets and capacities. Native
`c19253dc` exactly preserves the qualified 105,264,785,076 /49 result. Both actual
main artifacts pass all five lifecycle checks, with independent audits and 160
selected SDK tests. See [current combined qualification](../integrated.md).
The separate opt-in diagnostic has its own instrumented artifact and partial
scope; component evidence alone was not substituted for main qualification.
