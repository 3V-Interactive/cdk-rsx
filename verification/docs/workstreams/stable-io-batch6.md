# Stable I/O over symbolic-length native objects

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This extends
the [finite stable-byte checkpoint](stable-bytes.md) beyond its authored
16-byte image, eight-byte buffer and copy-loop bound.

## Actual implementation and real objects

The [runner](../../tools/stable_io.py) preserves the complete actual range
checker, StableMemory declaration, acquisition and Memory implementation. It
also stages all production `stable_capacity.rs` bytes. The actual read/write
methods retain their pointer-to-i64, offset and size conversions and are called
directly; no convenient replacement implements their bounds or result handling.

Kani's authenticated `any_slice_ref_unbounded::<u8>` and
`any_slice_mut_unbounded::<u8>` generate fresh native allocations with symbolic
lengths and contents, with an explicit per-object bound of `u32::MAX` bytes
(4 GiB minus one). These generators assume valid native slice sizes and
successful allocation. Distinct calls provide disjoint real native objects.
The proofs do not fabricate a slice whose pointer addresses an unrelated small
array, invent an independent ghost image, or equate a native pointer with a
real VM stable address.

The explicit System API model connects one logical stable window to a real
native slice: its base and extent fit the independently supplied physical page
count, and its pointer comes from that same owned object. Modeled read/write
imports use actual native `copy_nonoverlapping` from/to that object and the
actual buffer pointer passed by the SDK wrapper. The complete copy has symbolic
length; there is no per-byte loop or small array/window bound to unroll.

Each frame/result assertion selects an arbitrary byte before and after the
same copy execution. This checks every admitted byte position without replacing
the operation with a separately chosen byte result. The source and destination
objects are disjoint; standard library and Kani native-memory semantics remain
trusted. The separate generator/copy qualification harness checks copied and
untouched bytes with required witnesses exceeding one complete 64-KiB page.

## Proof scopes

| Actual operation or client | Checked result |
| --- | --- |
| Read | Exact copied bytes, output-tail preservation, unchanged stable bytes, exact pointer/offset/size bits, one import and unchanged capacity. |
| Write | Exact target bytes, every excluded stable byte preserved, unchanged input, exact operand bits, one import and unchanged capacity. |
| Write then read | The actual two wrappers roundtrip the same arbitrary-length range and preserve the output tail. |
| Rejected read/write | Exact Bounds/Overflow choice, no import and unchanged selected bytes in both actual native objects. |
| Empty endpoint imports | Both wrappers import exactly once with size zero, preserving arbitrary objects; includes zero physical capacity and all-empty slices. |

Read/write and roundtrip cases cover copies larger than a page. Separate covers
exercise high stable-offset bits, excluded bytes and rejected multi-page
requests. Nonempty queried-object premises in the main frame checks are
complemented by the empty-object harness.

The frame control performs a real sixteen-byte write, checks its first/last
copied bytes, then falsely claims that its excluded neighbor changed. The
bounds control asks the actual wrapper to write a nonempty symbolic slice at
physical capacity, then falsely claims success. Each control must retain its
named reachable witness and fail only its one designated assertion.

## Explicit limits

These are native64 implementation checks under the pinned Kani memory model,
successful symbolic native allocation and the supplied stable64 copy semantics.
The explicit object bound is 4 GiB minus one, replacing the earlier sixteen/
eight-byte populations; it must not be promoted into an arbitrary-length
theorem. This is not an assertion that
every native allocation size is available on a real host or canister. Page
counts, logical window locations and request positions retain their admitted
scalar domains; actual slices obey native validity and model allocation limits.

The System API bodies are models, not verified IC implementations. The work
does not construct production stable-domain exclusivity, verify the Wasm ABI,
provide actual VM pointer provenance, prove growth zeroing or rollback, cover
concurrent aliases, or establish Hylix/Minima correctness. The source's unsafe
acquisition requirement remains a caller premise. A checked native window
cannot grant permission over arbitrary actual stable bytes.

Creusot's pinned frontend rejects the pointer-exposing casts in the actual
wrappers. This work uses its already pinned Kani implementation path rather
than adding a frontend patch or assuming a high-level Memory method. An initial
isolated generator/copy experiment passed, but remained explicitly unqualified.
The first complete replay at `1337bceb` was correctly refused: three actual
wrapper traces failed Kani's native pointer-add address check on unconstrained
huge generated objects; rejected-I/O verification exhausted its unchanged
90-second cap. Two harnesses closed, which did not qualify that suite. The new
explicit object bound avoids claiming those unsupported huge-object executions.
No timeout budget, primitive safety check or report validator is relaxed.

## Admission and reproduction

Each suite independently requires complete source-declared harness, helper,
assertion and cover inventories. Factory/SDK status, selected product/support
inputs, complete staged files, installed Kani inputs and diagnostic logs are
checked before accepting reports. Missing obligations, unreachable semantic
helpers, altered source items and unrelated negative failures are rejected.

```sh
python3 verification/tools/stable_io.py
python3 -m unittest discover -s verification/tools -p test_stable_io.py
```

Final committed-source qualification is pending. Proof source and models stay
outside SDK builds, with no added runtime state, branch, instruction or Wasm
size cost. Generated reports, translations and diagnostics remain ignored.
