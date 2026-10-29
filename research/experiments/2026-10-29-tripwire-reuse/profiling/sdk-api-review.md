# Frozen SDK API source review

Reviewed the main SDK checkout `/srv/shared/code/newstack/cdk-rsx` at base `fe0bd48d72c939c81a5babd545b6d72027561d87` plus the frozen uncommitted API changes below. No correctness or soundness blocker was found; no code change is required by this review. This was a read-only source review. Cargo, native execution, Wasm builds and workload qualification remain owned by the root.

| Reviewed file under `ver1/crates/` | SHA-256 |
| --- | --- |
| `cdk-rsx-collections/src/nyxus/shared.rs` | `3f632741eb043d5947727eb1d4726312d1979f951366cd41a1b7a23d54dd3915` |
| `cdk-rsx-collections/tests/shared.rs` | `2e73f7dbd6979a06b89aafe72a4f9a2e7cc9ac823b8fe46b5c8a681b11895040` |
| `cdk-rsx-tripwire/src/view/mod.rs` | `ee68e6cf0d7cbcbba9aca05d865cdc11d0be8f0dd5fe41d3a393a68ecb46744e` |
| `cdk-rsx-tripwire/tests/nested_source.rs` | `113603ba2a9e4e66a6c1ebdbb8406de03e8ade1d01736b099916465d0305bb13` |

## SharedSlice byte construction

`SharedSlice::<u8>::from_reader` reuses the existing checked `Building<u8>` layout and allocation guard. The allocation contains a fully initialized private header and a checked, aligned byte tail. The new unsafe block forms a mutable slice of `MaybeUninit<u8>`, not a slice of initialized `u8`; it therefore does not expose uninitialized Rust bytes. The checked Layout bounds also satisfy the slice's size/allocation requirements.

The callback receives only that tail. Its higher-ranked argument/result lifetime prevents a safe callback from retaining a usable mutable reference beyond the invocation. It can still return a safe foreign or short initialized slice, so the exact pointer **and** length checks are necessary. Both are present. A valid returned `&mut [u8]` with exactly the original tail's address and length proves initialization of the whole byte tail. The callback/result borrow ends in the inner lexical scope before `initialized` is promoted to `len` and `finish` publishes an immutable shared owner.

Until that promotion, `Building::initialized` stays zero. Partial writes followed by a panic, or a panic from rejecting a foreign/short returned span, drop zero byte elements and release the original allocation using its original layout. Header metadata is private and cannot be overwritten through the bounded tail slice. No shared owner exists during filling. After promotion, only non-panicking metadata assignment and the existing checked finish path remain. Empty input allocates the ordinary empty shared owner and deliberately does not invoke the callback.

The three new tests cover final pointer identity and ownership, empty behavior, partial-write panic, short span, foreign safe span, observable large-allocation release, valid UTF-8 owner adoption and invalid-input owner release. I inspected these tests but did not execute them. The constructor's panic contract is intentional: callers perform expected business rejection before allocation and use trapping failure for a persistent fill. Native unwind cleanup and IC rollback are different mechanisms; this review does not equate them.

## SharedString adoption

`SharedString::from_utf8` validates the immutable `SharedSlice<u8>` before storing that same owner. There is no mutable projection that can later invalidate UTF-8, and success adds neither a second payload allocation nor a payload copy. On invalid UTF-8, `?` drops the consumed owner; `Utf8Error` retains no reference to the dropped bytes. Existing aliases remain valid and their reference count is preserved. The existing unchecked `as_str` invariant therefore remains justified.

## Nested BytesView source

The new `Source for BytesView` reports the selected field's bounded length. Initialized reads check `offset + destination.len()` and reuse the existing range-read path, which checks the child endpoint before translating it through the checked parent start. Uninitialized reads independently check the relative addition, child bound and absolute start addition. Empty valid reads return an empty initialized span without touching the parent. Opening a nested Request therefore cannot use a child descriptor to read bytes outside the selected parent field.

The adapter borrows its original source and never caches a full field or creates a new owned payload. Its uninitialized method returns the underlying source's initialized span directly. A safe hostile parent can return a foreign/short valid span, but the adapter does not publish owned bytes: the unchanged `BytesView::read_in` or new `SharedSlice::from_reader` checks exact pointer and length at publication. Thus the adapter does not weaken the already audited initialization proof. Its lifetimes retain the source scope; nested higher-ranked generated callbacks cannot turn a current-message handle into a later-execution owner.

The two new nested-source tests check exact header/payload read ranges, leave an unused sibling unread, verify owned output outlives both request scopes, and reject overflowing/out-of-field requests before any parent read. No protocol layout, range-admission rule, current-IC-source constructor or `read_in` unsafe block changes here.

## Scope of the conclusion

These APIs support direct filling of one immutable shared Nyxus allocation and nested header-only access. They do not by themselves prove instruction savings, allocation counts in the full workflow, or elimination of any charged heap region. The separate schema-word-writer prototype is outside this review. The shared carrier remains source-qualified by the existing policy mechanism; new exact artifacts and normal qualification are required rather than relabeling the old e5 images or reusing their measurements as new results.
