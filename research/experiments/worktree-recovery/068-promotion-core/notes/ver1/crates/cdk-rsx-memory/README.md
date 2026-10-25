# Explicit retained memory

`cdk-rsx-memory` owns the permanent `Retained` allocator, its initialization and
reopening, and the recursive `RetainedData` whitelist/derive. Ordinary Rust
Global allocations remain transient. Retained container facades live separately
in `cdk-rsx-collections`; the module engine lives in `cdk-rsx-store`.

The allocator uses Platform's actual shared Heap algorithm and explicit pinned
page provider. It owns bootstrap+64..80 and bootstrap+256..4096. Unsafe `reopen`
requires complete platform/allocator ABI admission before interpreting private
Heap metadata; matching magic or compiler identity alone is insufficient.
`contains` checks page-domain membership, not object liveness or access rights.

`allocator_layout_types()` supplies the actual Heap, Slab, PageHeader and
FreeBlock physical roots. A closed catalog must include all four: arithmetic-only
headers are not all reachable from stored links. `ALLOCATOR_POLICY: [u8;32]` is
computed on the build host from the allocator/data/derive and complete Platform
provider/Heap sources. Compose it with the compiler/physical/semantic contracts;
source text and source hashing are absent from the running canister.

The whitelist rejects transient containers, references, callbacks, raw pointers,
trait objects and ordinary interior-mutable cells. Exact-version
`ic_principal::Principal` 0.1.5 is an explicitly reviewed inline scalar. A
`RetainedData` implementation is not itself a physical ABI certificate.

Native allocations use pinned System page runs. Native byte-image copying does
not serialize/rebase these raw pointers. This crate selects no all-retained
Global allocator and introduces no allocation-mode switch.

The implementation is promoted from the selected minimal-runtime experiment at
repository revision `e2e6dd70`. Heap and allocator algorithms are unchanged by
the production dependency split; Platform is the sole source of the Heap.
