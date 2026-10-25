# Memory32 retained-region review

This is an independent source review of runtime commit
`5d673a2401b035e301f21ff2251a1d38fbb4377e`, performed on 2026-10-18. The reviewed
source hashes are in `runtime-review-source.json`. No remaining source safety
blocker was found after the correction below. This does not qualify a Wasm
artifact or establish performance.

The proposed design removes the whole-arena Rust slice. A retained region carries
a raw pointer, a checked extent and a borrow lifetime; collections resolve their
own bounded node/slot ranges. This permits a memory32 backing larger than 2 GiB
without constructing an invalid slice of that size.

Raw construction accepts a `u64` extent and proves that the address plus extent
fits `usize`. The capability then stores that proved extent as `usize`, keeping
its representation to two machine words on either target. Limits and persisted
logical lengths remain `u64`; local bounds do not need wider arithmetic after
admission.

## Finding and correction

The first pass left `HashMapWriter::set_hash` using `base.add(slot.hash)`.
`slot.hash` is an offset from the whole retained arena and can exceed
`isize::MAX` on memory32. This was reported to the runtime author and changed to
`wrapping_add`, matching the other whole-arena resolution paths.

The remaining `.add` calls in retained Map operate from an already resolved
node or directory pointer. Their offsets fit the admitted allocation, bounded
by the Store's allocation limit, rather than the whole arena. Native array and
record writes likewise advance within their admitted value slot.

This distinction matters: [`add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.add)
requires its byte offset to fit `isize`, whereas
[`wrapping_add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.wrapping_add)
defers pointer validity to actual access. Wrapping arithmetic does not establish
ownership or permit dereferencing an arbitrary address.

## Proof boundaries checked

| Boundary | Source reasoning |
| --- | --- |
| Physical limit | Profile limits and logical lengths remain `u64`. Memory32 declares exactly 4 GiB but excludes its final 64 KiB from retained allocation. Anchor plus runtime prefix are excluded from logical payload length. |
| Adoption | The transformed upgrade wrapper checks target width and the other fixed anchor words before reset. Its memory32 saved-length bound precedes every Rust call. `RetainedMemory::reopen` additionally checks complemented length and actual physical capacity. |
| Whole backing | `RetainedMemory::with_retained_region` constructs a raw capability. It does not call `from_raw_parts` for the complete backing. HybridMemory delegates to that implementation. |
| Bounded slices | `get`/`get_mut` reject reversed or out-of-bounds ranges and lengths above `isize::MAX`. Region construction checks the address plus extent for overflow. Ordinary platform byte windows also check their individual length. |
| Aliasing | Mutable regions are not Copy. `as_region()` borrows the mutable capability for the shorter shared lifetime; mutable slices and raw mutable pointers originate from unique authority. A Map writer retains an exclusive lifetime marker after taking the region's raw pointer. |
| Scope | Store callbacks borrow the backing while allocation, disposal and growth require the unavailable mutable Store access. Collection readers and iterators retain that callback lifetime. Returned element values are copied. |
| Selected links | Map still bounds the selected complete node before typed reads. Hash/Vec admit the directory and selected segment, then compute slot offsets inside that span. No new unchecked public address input is introduced. |
| Growth | Retained growth uses `u64` end addresses, checks the usable limit and clears only existing unexposed capacity in page-sized chunks. Newly grown Wasm pages supply zero initialization. No long-lived native pointer survives growth. |
| Stable memory | Stable offsets remain 64-bit. Every parameter of `stable64_read` and `stable64_write` remains an i64 IC argument on both targets. |

The unsafe raw-region constructors now explicitly require appropriate pointer
provenance for the claimed address space and that every produced slice lies in
one underlying allocation. Numerically adjacent initialized allocations are not
enough. This documentation clarification was requested and verified. Rust's
[`from_raw_parts` safety contract](https://doc.rust-lang.org/std/slice/fn.from_raw_parts.html#safety)
also requires each individual slice's byte length to fit `isize::MAX` and its
address range not to wrap.

This review relies on the existing trusted collection-author contract: private
links identify live payloads of the admitted resource. Range checks prevent
out-of-backing accesses; they do not prove an entire graph's semantic integrity.
No graph-wide runtime scan is proposed.

## Tests and remaining qualification

The tool lane passed 13 transformer and 11 platform tests. Its committed golden
fixture verifies byte-identical memory64 transformation of the original input,
including startup instructions and metadata. This does not imply that compiled
runtime code is byte-identical.

All three retained collections retain compile-fail examples preventing a reader
or iterator escaping its callback. The new capability adds compile-fail cases
for direct region escape, a shared reborrow used after attempted mutation, and
overlapping mutable windows. These were read independently and target the actual
API. The runtime lane reports 807 native tests across 115 groups passed on the
frozen source, including these compile-fail cases. It also compiled SDK,
Collections, Management and Timers for wasm32. These were the runtime lane's
runs; this review independently inspected the source and test cases.

Before claiming supported memory32 execution, run actual newly built PocketIC
artifacts through same-width KEEP, incompatible native-layout rejection,
cross-width rejection, failed-upgrade rollback, normal mutation rollback and
query discard. A sparse high-offset probe above 2 GiB is particularly valuable:
ordinary 100,000-element tables do not exercise the signed-offset boundary.

The collection algorithms and persistent geometries are unchanged by the
capability conversion. It introduces no scratch copy or per-node schema lookup.
Nevertheless, removal of LLVM in-bounds pointer assumptions and new admission
arithmetic can change generated code. A fresh matched memory64 performance run
is required before claiming no regression; source similarity is insufficient.
