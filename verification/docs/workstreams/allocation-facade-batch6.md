# Direct-run resize and failure composition

Starting factory `ee1a0883eb9a471da6a64cd913e7da20d3a3c270`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work changes no SDK source or
production layout. It extends the [allocator foundations](../foundation.md)
with complete actual direct-run allocation/resize/release executions.

The runner retains the entire production `transient.rs` prefix verbatim and
appends only the proof module. Actual `AllocatorHeap::allocate`, `resize_layout`,
`resize`, `release` and geometry functions execute without high-level stubs,
experimental contracts or replacement algorithms. Both ordinary Heap and Hinted
policies are checked. This does not execute the Wasm RuntimeAllocator startup
wrapper, slab paths, or `alloc_zeroed`.

## Owned inputs and intended contract

Two authenticated Kani unbounded-slice generators supply separate fresh native
objects. Each admitted object is at most `u32::MAX` bytes, with a real base
pointer constrained to the physical alignment it offers. The old run is first
obtained by actual allocation through the fixture, rather than declaring an
arbitrary integer to be a live pointer. A successful replacement grants the
second object's exact page-rounded extent. Failure returns None without
changing live ownership. Release must consume the original exact base/count
once, after replacement grant. Provider bookkeeping is test infrastructure,
not a proof of the production page source.

Layout sizes are symbolic within the explicit Layout/run and object bounds.
Both old and new alignments range over 64 and 131,072 bytes. The direct-run
contract checks unchanged geometry returning the old pointer without provider
activity; failed/invalid replacement preserving the old owner and a selected
old byte; successful replacement copying a selected byte of
`min(old.size,new.size)` and preserving the destination outside that prefix;
exact release ordering/identity; correct new alignment; and an independently
selected unchanged slab/bin coordinate. Separate actual `resize` clients check
invalid Layout rejection without provider calls or old-byte changes.

Queries are symbolic over each admitted native object, not a fixed-size byte
window. The object bound and conditional native-base alignment remain explicit.
Mandatory covers include each old/new alignment choice, copy prefix and suffix,
alignment changes, failed replacement, same geometry, page-rounding rejection,
and zero logical size. The sequence is finite, not arbitrary-history induction.
Reading a still-owned old byte after failure is distinguished from accessing
released memory; no post-release old-byte guarantee is asserted.

## Qualification

```sh
python3 verification/tools/allocation_facade.py all
python3 -m unittest discover -s verification/tools -p test_allocation_facade.py
```

The complete actual-source assertion/cover inventories are declared before
execution. Source and staged hashes, exact factory/SDK revisions and clean
status, the original `inputs.json` bytes, diagnostic logs and authenticated tool
inputs are rechecked before report consumption. Required provider checks are
listed per reachable operation: an invalid-layout trace does not claim a
replacement or release theorem by registering unreachable helper assertions.

The controls falsely claim that failed resize releases the original owner, or
that successful resize omits its byte copy. Only the designated fault may fail.
Frozen-source solver results and exact source identities are recorded after
qualification. Generated reports, binaries and logs stay ignored.

The native pointer/allocator model, standard raw-copy semantics and assumed
provider-input alignment remain trust boundaries. Object-generation feasibility
does not prove Rust aliasing in general, physical Wasm addresses, a real
PageSource, arbitrary direct-run histories, zeroed allocation or the complete
allocator facade.
