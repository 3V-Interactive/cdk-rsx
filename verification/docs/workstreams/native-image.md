# Retained image admission bug

The second verification round reproduced a reachable implementation bug at SDK
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`, through the safe public
`VecMemory` API. A plain image of `PAGE_BYTES + 1` bytes, with a nonzero final
byte, was accepted by `initialize_retained_storage`. Its physical page count
rounded down to one, although the Vec retained a partial second page. Immediate
retained validation rejected its length. A later one-page Store claim grew the
Vec to two pages but preserved the old trailing byte; the authority considered
that page newly grown and relied on the backing contract for zero contents.
The first returned Store byte was therefore `0xa5` instead of zero.

SDK `409a7176096c06c2dd9b7e491e8dc630951e83b4` rejects non-whole-page lengths
before formatting or changing image mode. Empty images and whole-page images
remain admissible. `from_bytes` continues accepting arbitrary plain byte images.
Reopen already checks whole-page length, and sparse growth can extend the Vec
only through page claims. Together these boundaries preserve the private
`VecBacking` length invariant without adding a check to each allocation.

Two production regression tests cover four poisoned partial lengths, exact
rejection without byte or mode changes, root preservation for an aligned image,
valid initial authority, and an entirely zero new Store page. All **44 platform
tests** pass on the pinned production Rust compiler, including allocator churn,
resize, page authority and existing plain byte-image behavior. The module was
compiled as the actual platform crate with its actual page-profile dependency;
this was not an extracted implementation model. An independent source reviewer
checked the reproduced path, boundary sufficiency and final diff.

The actual `page_pool.rs`, `transient.rs`, `allocation.rs`, `profile.rs` and
`wasm.rs` files are byte-identical across this repair. Normal IC retained-memory
providers do not use the changed initialization body; explicit `VecMemory`
users, including on Wasm, do receive the check. No matched instruction, latency
or Wasm-size measurement is claimed for this boundary repair.

This bug was outside the existing formal theorem: the narrowed platform checks
exclude allocating/relocating Vec growth and initial physical permission
provisioning. The authority's proof assumes the backing contract. Passing that
conditional proof does not establish that every provider construction satisfies
it; inspecting the unproved native boundary exposed this violation. Those
physical implementation obligations remain explicit follow-up work.

The following authored public-API reproducer targets the pre-fix SDK `ff9fdbd3`.
The repaired SDK rejects its initialization call; current passing regressions live
in the SDK platform test module.

```rust
use cdk_rsx_platform::memory::{Memory, VecMemory};
fn main() {
    let page = cdk_rsx_platform::memory::page_pool::PAGE_BYTES;
    let mut bytes = vec![0u8; page+1];
    bytes[page] = 0xa5;
    let mut memory = VecMemory::from_bytes(bytes);
    println!("initialize={:?}", memory.initialize_retained_storage());
    println!("validate_before_growth={:?}", memory.validate_retained_storage());
    let offset = memory.allocate_retained_extent(page as u64, page as u64).unwrap();
    let mut first = [0u8];
    memory.read(offset, &mut first).unwrap();
    println!("new_store_offset={offset}, first_byte={}", first[0]);
    assert_eq!(first[0], 0xa5);
}
```
