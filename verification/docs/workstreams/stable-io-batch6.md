# Stable I/O using symbolic native objects

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This extends
the [finite stable-byte checkpoint](stable-bytes.md) beyond its sixteen-byte
image and eight-byte copy population. This note distinguishes the admitted
writer/rejection fragment from separately selected reader research.

## Actual implementation and owned objects

The [runner](../../tools/stable_io.py) preserves the complete actual range
checker, StableMemory declaration, acquisition and Memory implementation. It
also stages all production `stable_capacity.rs` bytes. Actual wrapper bodies
retain their pointer-to-i64, stable-offset and size conversions; they are called
directly, not replaced with an assumed high-level Memory operation.

Authenticated Kani `any_slice_ref_unbounded::<u8>` and
`any_slice_mut_unbounded::<u8>` supply fresh native objects of symbolic length
and content. Proof-side helpers explicitly limit each object to `u32::MAX`
bytes, **4 GiB minus one**. The generators assume valid native slices and
successful allocation. Distinct generations own disjoint native allocations;
no large slice is fabricated over a small unrelated array.

The System API model connects one logical stable window to its same real native
object. Its base and extent fit the independently supplied physical page count;
its pointer comes from the actual borrowed image. Modeled imports perform native
`copy_nonoverlapping` between that image and the actual SDK buffer pointer.
They model the imports, not the IC VM. Copying is symbolic-length, with no
per-byte loop to unroll. The native memory model and copying primitive remain
part of Kani's trusted semantics.

Each result/frame assertion selects an arbitrary byte before and after the
**same actual wrapper/copy execution**. This checks every position in the
admitted native object without inventing an independent byte result. Logical
stable page counts and window base offsets retain their admitted full-width
scalar domains; native object and copy bounds remain explicit.

## Default admitted scope

| Suite | Actual behavior checked |
| --- | --- |
| `writer` | Every copied byte and excluded byte of the owned model window; input preservation; exact pointer/offset/size operands, one write import and unchanged capacity. Copy count can range through the 4-GiB-minus-one object bound. |
| `writer`, empty client | Exactly one empty read and write at the window endpoint, with unchanged objects; includes zero capacity and all-empty slices. |
| `rejected` | Actual checked read/write return the precise Bounds/Overflow alternative with no import and unchanged selected bytes in both real objects. |

Required write witnesses include a copy larger than one 64-KiB page, a high-bit
stable offset and an excluded byte outside the target. Empty endpoint witnesses
include multi-page native images. Rejection witnesses include overflow and
out-of-bounds requests larger than a page.

The dedicated rejection configuration supplies read/write imports that panic
if called. Proving the actual wrappers cannot reach those imports avoids
encoding unreachable bulk-copy effects. Successful writer/empty suites keep the
complete native-copy primitive model. This is a direct no-call proof, without
experimental function-contract stubbing. Compile-selected roles and their exact
harness populations are checked by the runner and regression tests.

Both required controls run by default. The frame control performs a real
sixteen-byte write, checks its first/last copied bytes, then falsely claims an
excluded neighbor changed. The bounds control calls the actual wrapper with a
nonempty symbolic slice at physical capacity, then falsely claims success.
Each must retain its named reachable witness and fail only its one designated
assertion; unrelated import/compiler/safety failures cannot qualify it.

## Separately selected research

`reader-research`, `roundtrip-research` and `copy-research` are outside default
admission. They use the same symbolic objects but bound read/roundtrip/copy
requests to **255 bytes**. Their output is explicitly
`EXPERIMENTAL_UNQUALIFIED`; a successful optional probe is not silently counted
as an admitted writer theorem or an arbitrary-length I/O result. Reader and
roundtrip proofs need their own complete fresh qualification and controls.

An initial standalone unrestricted generator/copy experiment closed, but had no
registered obligation inventory and remained unqualified. The complete
`1337bceb` attempt was refused: three wrapper traces failed Kani's pointer-add
address check for unconstrained huge generated objects, and rejected-I/O hit
its unchanged 90-second cap. Only two of six harnesses closed.

The `57b89dc1` 4-GiB-minus-one attempt closed actual write/frame and empty-endpoint
checks. Read, roundtrip, rejection and standalone-copy cases each hit the same
90-second cap; the whole suite was again refused. A selected one-MiB copy probe
also hit its 30-second research cap. An explicitly unqualified selected
255-byte read probe then closed in 2.974 seconds. These results motivate the
separate scopes rather than a larger solver budget. Failed attempts never
qualify the admitted subset by subtraction; the subset needs its own frozen
run with exact inventories and required controls.

## Limits and reproduction

These are native64 implementation checks under successfully allocated native
objects, the pinned Kani memory model and the supplied stable64 semantics. The
4-GiB-minus-one object bound must not be promoted to arbitrary-length coverage,
and does not promise that real hosts/canisters can allocate every modeled size.
Frames range over the modeled owned window, not unrepresented actual VM bytes.

This does not construct production stable-domain exclusivity, verify the Wasm
ABI or actual IC VM, establish VM pointer provenance, prove growth zeroing or
rollback, cover concurrent aliases, or establish Hylix/Minima correctness.
Unsafe acquisition's lifetime-exclusive authority remains a caller premise.
Creusot rejects the actual wrappers' pointer-exposing casts; this work adds no
frontend patch or trusted high-level algorithm to bypass that limitation.

Each run requires complete source-declared harness/helper/assertion/cover
inventories. Factory/SDK status, product/support inputs, complete staged files,
role flags, authenticated installed Kani inputs and diagnostic logs are checked
before report consumption. Missing obligations, unreachable semantic helpers,
altered source items and unrelated negative failures are rejected.

```sh
python3 verification/tools/stable_io.py
python3 -m unittest discover -s verification/tools -p test_stable_io.py
```

The frozen writer/rejection/control qualification is pending. All source/models
stay outside SDK builds: no runtime state, branch, instruction or Wasm-size
cost is added. Generated reports and diagnostics remain ignored.
