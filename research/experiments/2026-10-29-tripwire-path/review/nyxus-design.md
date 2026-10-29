# Tripwire fields into final Nyxus storage

Source audit: SDK `2b4884840bb97e8851d8d8a4b4a3203848e83606`, 29 October 2026.
No build, test, server, allocation measurement or lifecycle qualification was run
for this design review. A subsequent root instruction authorized the small
Tripwire-only implementation described below; it is pending root validation.

## Recommended boundary

Allocate the field's final buffer with the caller-selected allocator, copy the
selected IC field into that allocation once, then move its owning header into
the owner's private Nyxus Data. Keep Tripwire independent of Collections,
Nyxus/Hylix, and Store.

The shortest useful API is:

```rust
pub fn BytesView::read_in<A: Allocator>(
    &self,
    allocator: A,
) -> Result<alloc::vec::Vec<u8, A>, tripwire::Error>;
```

Its safe implementation is `new_in`, `try_reserve_exact`, `resize(len, 0)`, then
the existing `read_into`. This uses one final allocation and one payload copy.
It deliberately retains a zero-initialization pass. It does not create a full
encoded-argument Vec, a decoded payload Vec, or a second retained payload copy.
`read_in(Global)` is also useful for owned computation results.

The root subsequently authorized this implementation in
`cdk-rsx-tripwire/src/view/mod.rs`, with `allocator_api`, allocation-error docs,
and focused tests. No engine or persisted memory schema was changed.

## What already exists

- Nyxus has `nyxus::Vec<T>` wrapping `std::vec::Vec<T, Nyxus>` transparently.
  `from_std` moves that exact allocator-qualified Vec into the carrier; it does
  not copy elements. `DerefMut` already exposes normal Vec operations, including
  fallible reserve and initialized mutable slices. See
  [collections.rs](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus/collections.rs),
  lines 18–22, 43–62 and 98–120.
- `nyxus::Vec::from_transient(Vec<T, Global>)` allocates retained backing and moves
  the elements. It cannot adopt a Global allocation. Calling this after an
  ordinary payload read introduces the payload transfer this task wants to
  avoid. Use `from_std(Vec<T, Nyxus>)` instead.
- There is no SDK `PVec` alias or Nyxus `Blob` carrier in this revision. The byte
  carrier is `nyxus::Vec<u8>`, optionally `nyxus::Box<[u8]>`. `Blob` belongs to
  Hylix. Do not design against a removed name.
- `SharedSlice::from_vec` allocates a separate header-plus-tail allocation and
  moves elements into it. For bytes this is another copy. Its current public
  constructors cannot expose the final immutable tail for a direct source fill.
  `SharedString` has the same immutable-construction concern. These are not the
  initial target for the minimal API. See
  [shared.rs](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus/shared.rs),
  lines 53–86 and 126–168.
- Nyxus `String::from_utf8(nyxus::Vec<u8>)` validates the bytes and stores that
  exact vector; it does not copy the payload. Avoid passing through ordinary
  `std::String`. See
  [string.rs](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/nyxus/string.rs),
  lines 10–16 and 39–46.

## Owner-local use

The following is application integration pseudocode, not a new engine API:

```rust,ignore
fn upload(request: Submit<'_>) -> Reply {
    // Authenticate and validate ordinary business rejection before allocation.
    if !authorized(request.user_id()) { return rejected(); }
    let body = request.body().expect("selected bounded field");
    root::with(|app| app.documents().put_body(request.id(), body))
}

impl View<'_, Scope<'_>> {
    fn put_body<const MAX: usize>(
        &self,
        id: u64,
        body: cdk_rsx::tripwire::BytesView<'_, MAX>,
    ) -> Result<Reply> {
        // Finish any owner checks before changing the published record.
        let bytes = body.read_in(cdk_rsx_engine_nyxus::Nyxus)?;
        let retained = cdk_rsx_collections::nyxus::Vec::from_std(bytes);
        self.memory.write()?.documents.insert(id, retained);
        Ok(accepted())
    }
}
```

Use the application's own error conversion/trap policy in real code. The
Tripwire source remains inside its synchronous callback. The service binding,
Store frame, Data and key remain private to their existing owners; no ancestor
opens a child's Data. Store still depends on engines, not Collections or
Tripwire. `MemoryView::write` checks the existing frame and yields the normal
`DataMut` loan; inserting moves the buffer owner without a payload copy. See
[binding.rs](../../cdk-rsx/ver1/crates/cdk-rsx-store/src/binding.rs), lines 122–153,
and [Store guards](../../cdk-rsx/ver1/crates/cdk-rsx-store/src/lib.rs), lines 187–201
and 238–256.

For text declared as `Text<MAX>`, a companion allocator-selecting text API needs
a considered representation: ordinary `String` has a Global byte buffer. The
small implementation adds only byte-field `read_in`. An application explicitly
using byte fields for text can adopt `read_in(Nyxus)` through Nyxus
`String::from_utf8` with one UTF-8 scan and no payload copy. Do not bypass the
text view's validation contract or relabel an ordinary String allocation.

## Why the zeroing pass stays initially

`BytesView::read_into` and its public safe `Source::copy_range` accept initialized
`&mut [u8]`. A source can legally return an error after partially modifying that
slice. Safe code must not manufacture that slice from uninitialized Vec capacity.

The low-level facility already exists:
`cdk_rsx_sys::msg_arg_data_copy_uninit(&mut [MaybeUninit<u8>], offset)`. The SDK's
private `api::copied_bytes` shows the audited full-initialization-then-`set_len`
pattern. See [system API](../../cdk-rsx/ver1/crates/cdk-rsx-sys/src/lib.rs), lines
36–43, and [copied_bytes](../../cdk-rsx/ver1/crates/cdk-rsx/src/api.rs), lines 27–41.

That IC guarantee does not automatically apply to arbitrary implementations of
the current safe `Source` trait. Adding a safe `copy_range_uninit -> Result<()>`
and trusting `Ok` before `set_len` would be unsound: a safe implementation could
return `Ok` without initializing all bytes. A future no-zero implementation
needs an audited initialization-proof boundary, such as a sealed platform source
capability or a write cursor tracking the initialized prefix. Keep that follow-up
separate unless measurements establish that the zero pass matters. Do not add
raw-pointer or allocator-relabeling escape hatches to application code.

Also distinguish explicit buffer zeroing from existing provider work. Nyxus's
page authority clears already committed pages claimed for Store; new Wasm pages
are supplied zeroed. Small freed slab slots can be reused without clearing every
payload byte. Neither physical condition grants a safe initialized Rust Vec or
justifies removing provider clearing. See
[page_pool.rs](../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs),
lines 328–343, and
[transient.rs](../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs), lines
149–203.

## Stable destination boundary

Current Hylix `Blob::from_slice` allocates one block and writes from an already
materialized slice. `Blob` keeps its block and length private and exposes no
public incremental constructor; `Owners::blob` likewise takes a complete slice.
See [shared.rs](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/shared.rs),
lines 388–411, and
[ownership.rs](../../cdk-rsx/ver1/crates/cdk-rsx-collections/src/hylix/ownership.rs),
lines 352–354.

Hylix's underlying `Storage` does support allocating a block and writing bounded
ranges, but it writes `&[u8]` from linear memory. There is no direct IC argument
storage-to-stable-memory copy API in these wrappers. Use one reusable 4 KiB
scratch buffer and a collection-owned streaming Blob constructor. That constructor
should allocate once, accept a generic fill callback, write each filled span,
and publish its Blob owner only after all spans succeed. It should not depend on
Tripwire. Integrate with `Owners` pending ownership so a read failure disposes an
unpublished block; do not synthesize Blob descriptors outside their owner or
create a per-chunk Store object. Stable implementation is separate from the
Nyxus `read_in` change.

## Focused proof and measurement plan

The added `read_in` tests check full byte equality, empty/no-allocation behavior,
typed allocator refusal before payload access, cleanup after a partially modified
failed source copy, selected-field bounds before allocation, returned allocator
identity, and source destination pointer equal to the returned Vec's final data
pointer. Existing compile-fail request/field/future escape tests remain relevant.
No engine dependency is needed for these proofs.

For application integration, additionally verify a Nyxus field retains the same
data pointer before and after `from_std` and insertion, reads through the owner
after the request ends, releases displaced owners normally, and survives an
actual populated KEEP cycle. Confirm unauthorized/header-only rejection makes
zero payload copies and zero new payload allocations. Test typed read failure
without publishing a partial replacement; persistent mutation failure must trap
for IC rollback rather than return a misleading success/error mixture.

Measure complete endpoint calls for 0, 32, 512, 4096, 32768, 262144 and 1048576
bytes. Separate compute-only scans, owned Global reads, final Nyxus insertion and
stable streaming; vary content/seeds so responses are checked byte-for-byte.
Record exact artifacts, raw/prepared sizes, complete replicated instructions,
page costs, destination allocations/copies and explicit zeroing. Native pointer
and allocation tests are not IC performance evidence. A code-only API change
does not change persisted layouts, but allocator/collection source contract
changes still require normal admission/compatibility review; do not waive them
or add a migration.
