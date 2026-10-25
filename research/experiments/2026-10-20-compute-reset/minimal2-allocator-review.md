# Review of the explicit retained allocator

No source blocker was found in `d84ea6cf` plus `1b5bafbf`. The
[review receipt](minimal2-allocator-review.json) verifies the peer's 16 listed
source pins against the frozen commit, all five native log/metadata hashes,
three existing test binaries and the pinned compiler. The
[compact native packet](minimal2-arena-native/receipt.json) preserves the receipt
and compressed logs/metadata. These are focused native checks, not a complete
canonical build inventory or actual target allocator qualification.

Retained is an explicit, inert allocator value. Ordinary Global allocations
remain transient. Native support serializes one process-wide Heap and its pinned
page map; both backing pages and map nodes use System directly, avoiding Global
allocator recursion. Wasm support uses one nonreentrant provider capability and
short exclusive Heap/provider loans. Returned payload pointers do not borrow
the provider; disjoint pinned page growth preserves them.

Allocator resize preserves the old allocation on failure. Alignment changes
allocate a new block before copying the fitting prefix and freeing the old
block. Zero-size paths return appropriately aligned dangling slices, and
grow_zeroed clears only the new extent. The reviewed follow-up asserts the
absolute protected Heap address's alignment at compile time as well as its size
bound. Reopen stays unsafe and requires complete prior ABI/handoff admission;
matching the allocator magic alone never authorizes Heap interpretation.

The data facade admits recursively retained ownership, independently of ABI
approval. Its derive checks every field, including recursive records; Global
carriers, references, code pointers and ordinary Cell/RefCell/UnsafeCell are
rejected. Thin native collection wrappers preserve allocator types through
growth, clone, split and drop. Immutable Rc metadata remains infrastructure;
this does not approve arbitrary shared interior mutation. The explicit
ic_principal 0.1.5 exception was inspected as inline Copy length+29 bytes, with
no allocation or cell, and tested for exact bytes at every supported length.
It is not blanket admission of opaque dependency types.

The final native run records 28 distinct passing checks: 10 Heap tests, three
allocator tests, four collection tests and 11 compile-failure checks. A focused
rerun also passes the final Principal byte assertions. The reviewer checked this
evidence without rebuilding. Native ordinary enums/unsized data admitted by the
ownership marker still need separate supported ABI recipes; admission is not a
promise that the current closed certificate can describe every such type.

Follow-up `6d6c6be1` adds only the wasm64 feature gate needed by the trap
intrinsic. Its recorded pinned wasm64 release source/type check passes; the
receipt and log are included in the compact packet. This does not execute the
allocator on the IC and does not extend the native result to a lifecycle claim.

The allocator certificate must include Heap, Slab, FreeBlock and the arithmetic
PageHeader root, plus allocation algorithms and provider interpretation policy.
Actual Wasm allocation/growth/drop, trap rollback and repeated KEEP remain
integration gates, together with the fresh clean marker and full certificate
before retained Heap access. No Heavy16 performance conclusion follows from
these native checks.
