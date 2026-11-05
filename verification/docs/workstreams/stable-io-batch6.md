# Stable I/O using symbolic native objects

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The SDK is unchanged. This extends
the [finite stable-byte checkpoint](stable-bytes.md) beyond its sixteen-byte
image and eight-byte copy population. This note distinguishes the admitted
writer/reader/rejection fragments from separately selected composition research.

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
| `reader` | Every admitted copied/output-tail byte and stable-source frame over large native objects, with read request count explicitly bounded to **255 bytes**. Exact operands, one import and capacity preservation. |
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

All three required controls run by default. The frame control performs a real
sixteen-byte write, checks its first/last copied bytes, then falsely claims an
excluded neighbor changed. The bounds control calls the actual wrapper with a
nonempty symbolic slice at physical capacity, then falsely claims success.
A separate reader control performs a seventeen-byte read, checks its copied
endpoints and falsely claims its excluded output-tail byte changed. Each
control must retain its named reachable witness and fail only its one designated
assertion; unrelated import/compiler/safety failures cannot qualify it.

## Separately selected research

`roundtrip-research` and `copy-research` are outside default admission. They use
the same symbolic objects but bound roundtrip/copy requests to **255 bytes**.
Their output is explicitly
`EXPERIMENTAL_UNQUALIFIED`; a successful optional probe is not silently counted
as an admitted writer theorem or an arbitrary-length I/O result. Roundtrip/copy
research is not automatically promoted by admitted reader and writer checks.

An initial standalone unrestricted generator/copy experiment closed, but had no
registered obligation inventory and remained unqualified. The complete
`1337bceb` attempt was refused: three wrapper traces failed Kani's pointer-add
address check for unconstrained huge generated objects, and rejected-I/O hit
its unchanged 90-second cap. Only two of six harnesses closed.

The `57b89dc1` 4-GiB-minus-one attempt closed actual write/frame and empty-endpoint
checks. Read, roundtrip, rejection and standalone-copy cases each hit the same
90-second cap; the whole suite was again refused. A selected one-MiB copy probe
also hit its 30-second research cap. An explicitly unqualified selected
255-byte read probe then closed in 2.974 seconds. A fully registered isolated
reader-research replay at `6c22c202` also closed in 2.963 seconds, while remaining
explicitly unqualified. Its useful tractable scope is now selected as a separate
reader suite with its own required read-frame control. These results motivate the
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

A frozen intermediate qualification at factory
`6c22c202ff9f202c61a9bff2466ccec70301dfc2` passes both writer harnesses/five
covers (6.364 seconds), the rejected-I/O harness/two covers (1.145 seconds), and
both then-required frame/bounds controls (1.215/0.694 seconds). All 54 shared and
focused admission tests pass. This checkpoint is retained separately from the
new combined qualification that adds the reader and its dedicated control.

## Final qualified checkpoint

The complete default replay at factory
`9d8bd66fcc307623031ad277990600ad2ee7b478`, SDK identity above, passes all
**four positive harnesses and ten mandatory covers**. Writer/empty take 7.306
verifier seconds, reader takes 3.302 and rejected-I/O takes 1.150. All three
exact controls pass: write frame 1.143 seconds, read frame 1.198 and bounds
0.709. Each has one satisfied cover and exactly its designated failed assertion,
with every other property successful or legitimately unreachable.

Every default phase passes clean factory/SDK, source/staging, installed-tool,
role-configuration, complete obligation/report and diagnostic rechecks. All
**54 focused/shared admission tests** pass, including nine new role/source/
inventory regressions. Documentation checks pass 1,474 local links in 224
Markdown files; research indexes and the complete `ee1a0883` baseline whitespace
check pass. This later note does not relabel the actual prover source identity.

The positive counts retain the asymmetric bounds above: **writes through
4 GiB minus one, reads through 255 bytes**, with native object sizes through
4 GiB minus one. These are scoped native-model results, not arbitrary-length,
Wasm or actual VM theorems. No production bug was found.

All source/models stay outside SDK builds: no runtime state, branch, instruction
or Wasm-size cost is added. Generated reports and diagnostics remain ignored.
