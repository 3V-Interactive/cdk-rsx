# Runtime memory and serialization costs

RSX separates persistent Store resources from ordinary Rust runtime allocations.
Retained and stable collections belong to the Store's root-owned graph. Ordinary
`Vec`, `String`, futures, service objects and codec temporaries use the runtime
heap. The current wasm64 profile reserves a **1 GiB runtime address span**, from
2 MiB to 1026 MiB. Retained data starts at 1026 MiB. The 32 KiB codec area,
allocator metadata and the protected 64-byte bootstrap share that runtime span,
so usable allocation payload is slightly smaller than 1 GiB.

The fixed 64-byte bootstrap remains at 16 MiB. General allocation uses separate
arenas below and above that range, so neither allocation nor coalescing can
cross it. Requests try the lower arena first; the upper arena initializes only
on its first use. This keeps small allocations on the original fast path while
allowing large objects and overflow to use the additional capacity. Free and
realloc route by pointer origin; growing an allocation may move it between
arenas. Ordinary allocation APIs remain unchanged. The largest contiguous free extent is just under
1010 MiB before allocator rounding; aggregate heap capacity is not a promise that
one 1 GiB Vec will fit.

The Wasm profile permits 6 GiB total main memory, leaving just under 5 GiB for
retained data. The IC's default 3 GiB canister memory setting leaves just under
2 GiB instead; raise that setting when the application needs more. Stable memory
has its separate limit. The high retained base contributes to reported linear
memory size and IC memory accounting even while most heap pages are untouched.
It does not imply a gigabyte of live Rust objects or eager physical page writes.

## Why a tiny Candid message can be expensive

Candid handles public endpoint arguments and replies; controlled internal
protocols use [Wire](wire.md). Neither codec fetches or serializes the application
heap or Store graph. Candid's temporary buffers and type
structures allocate ordinary Rust memory. When long-lived ordinary heap objects
and those temporaries share allocator free lists, a small message can touch
allocator headers and blocks spread across many memory regions.

The IC meters memory access as well as Wasm computation. Costs incurred during
allocation or freeing appear inside a Candid phase timer. A high measured Candid
share therefore does not imply a large payload or expensive byte parsing alone.
The selected [public Candid codec](wire.md) shares compiled metadata and
reuses headers separately from the allocation policy. Total heap size alone is not a fixed
per-call instruction tax: placement, allocation history and the regions actually
accessed matter.

The [matched application experiment](../../bench-2026-10-18-candid-allocation.md)
isolates this problem at its recorded Candid revision and records the selected
allocation policy and rejected alternatives. It does not measure the subsequent
Wire protocol conversion.
Its counts apply to the pinned PocketIC release and recorded workloads; they
are not universal charges for Candid or each allocation.

## Automatic compact allocation for SDK codecs

The SDK selects a reusable **32 KiB codec allocation area** at the beginning of
the existing runtime heap for argument acquisition, public Candid decoding/reply
encoding, `Call::with_arg`/`with_args`, `Response::candid`/`candid_tuple`, and each
complete `cdk_rsx::wire` operation. Normal application endpoints need no allocation
policy. Direct calls to Candid or the lower-level `cdk-rsx-wire` crate do not
implicitly enter this SDK allocation scope.

Custom serializers can use `cdk_rsx::codec_allocations(|| encode(value))`
to select that same compact area for their synchronous encoding or decoding.
This helper works in native tests too. It changes allocation placement only;
the codec still owns its format, validation and payload limits. Returned owned
buffers remain valid after the closure, including across an await. Do not pass
an async closure: creating a future would scope its construction, not the
serialization performed when it is later polled.

Both allocation areas use the same free-bin allocator. The codec area and the
general heap's beginning share one 64 KiB region in the current profile. If an
allocation cannot fit in the codec area, it falls back to the general heap;
the 32 KiB capacity is not a codec message-size limit. The IC enforces the
applicable request/reply limit. Public Candid decoding retains upstream's
10,000-unit skipped-data quota without an extra SDK-wide byte envelope,
total-decoding quota or type-table cap. Raw methods declare pre-copy argument
bounds, and Wire callers supply explicit traversal/allocation limits. Its native
decoder preserves bounded traversal and complete consumption without re-encoding
the decoded value; no
consumer-side extra pass or old Candid reader is added.

Selection affects only where new allocations originate. Nothing is cleared on
scope exit or at a message boundary. Decoded arguments, errors, cached types and
futures may keep their allocations alive; free and realloc use the allocation's
actual origin, including after an `await`. A growing codec allocation can move
to general memory while preserving its bytes. Query discard and trap rollback
remain the IC's responsibility. Binary startup clears the 2 MiB stack/static range, replays initialized data,
and reconstructs allocator ownership under the checked upgrade protocol. It
leaves old heap payload bytes unreachable instead of clearing the entire 1 GiB.
Zero-initialized Rust allocations still explicitly receive zero bytes. This is
ownership reset, not secure erasure. The fixed bootstrap and retained data stay
untouched. Saved profiles with the old retained boundary are rejected before
reset; this unreleased layout change requires a fresh installation.

The cost is a fixed 32 KiB reduction in the general heap's contiguous capacity
and small allocation-routing work. It adds no new persistent storage choice,
Store metadata or application schema. Large requests, many live decoded objects,
or long-lived codec caches can exhaust the compact area and use the fallback.
This policy limits the common small-message footprint; it does not guarantee
constant instruction cost under every allocation history.

## Measure the complete call

Populate persistent and ordinary heap data in earlier committed calls. Measure
the generated endpoint through argument handling, business work, reply and
cleanup. Use body timers only to locate work within that total. Do not subtract
a no-op as a universal base cost, or attribute every instruction in a codec
interval to codec computation. See the [measurement guide](../../bench/measurement.md).

For application data that must survive upgrades, use root-attached Store
collections. Ordinary Rust heap objects still have ordinary lifetimes and
disappear when the runtime zone is reconstructed at a supported upgrade.
