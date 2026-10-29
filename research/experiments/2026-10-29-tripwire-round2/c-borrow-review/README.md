# C optional Source borrowing review

Independent read-only review of SDK
`af763c1a6139333a26ba8edb023b2a4466843fad`, used by Newstack
`94bee885419e5d5714535d68dd4c049a7af51f8d`. No Cargo command or SDK edit was made.
The reviewed files and hashes are preserved in `sources/` and `receipt.json`.

No lifetime, bounds, ownership or initialization blocker was found in the new
borrowing hook. This is source review; the parent owns current native checks and
any actual C IC qualification.

- `Request` is byte-for-byte identical to SDK `58fe22f`. It still borrows one
  `&dyn Source`, stores its exact compiled header and remembers admitted message
  length. Selecting a byte field checks its declared maximum, u32 offset/length
  addition, start after the header and end within that message snapshot.
- `BytesView` remains the original `&dyn Source`, start and length carrier.
  No SourceRef enum or alternate request representation is retained. Adding a
  trait method changes its vtable implementation, not these instance fields.
- `Source::borrow_range` defaults to None without a copy or allocation. The IC
  CurrentSource inherits that default, so current IC arguments cannot acquire a
  native Rust slice through this method. Existing custom sources continue to use
  their copy path unless they explicitly implement borrowing.
- `SliceSource` checks offset-plus-length overflow, then uses native slice get.
  Empty end ranges work; overrun, out-of-range empty ranges and overflow fail.
  Returned immutable bytes borrow the original slice through the source borrow.
- `BytesView::as_slice` forwards only its already validated field span and
  checks the returned length. The delegated Source implementation independently
  checks field-relative addition/end, translates the start with checked addition,
  delegates to its source and checks returned length. Nested views therefore
  cannot request bytes outside their own bounded parent field.
- Generated `with_slice` creates a local SliceSource and invokes the existing
  `with_source` higher-ranked callback. Its fixed return type is independent of
  the callback's request lifetime. A returned source-bound slice therefore
  cannot escape that scope or be retained by an escaping future. The new SCOPE
  compile-fail case targets exactly that borrowed-slice escape. Returning a
  separately captured caller-owned reference remains valid Rust ownership.
- No new unsafe code enters this hook. `copy_range_uninit`, exact pointer/length
  validation before publishing an owned Vec and all prior initialization rules
  remain unchanged. Borrowing never publishes uninitialized mutable storage.

The Source contract still trusts custom implementations for byte identity and
immutable contents, as its existing copy methods already did. An incorrect
borrow implementation returning a short/long valid slice is rejected as None.
A different same-length valid immutable slice violates that semantic contract,
but introduces no unsafe memory assumption in these new methods. Rust itself
prevents returning a dangling reference from an otherwise safe implementation.
No additional parser or runtime source registry is required for this boundary.

The added tests define original-pointer borrowing, checked and empty subranges,
overflow/overrun cases, custom-source default None with header-only reads,
unchanged view shape, schema/admission failures and nested borrowing. Their
presence is recorded here without claiming this reviewer executed them. A
wrong-length custom borrowing implementation is guarded in code; adding a
specific case later would strengthen direct coverage, but is not a blocker.

RRT's reviewed ACK consumer uses the local slice source, checks exact frame
length and schema, obtains a bounded prefixes slice, checks divisibility by nine
and validates priority values before producing its owned acknowledgement.
The output vector uses the known prefix count. None of those borrowed bytes
survive the synchronous decoder. Payload/native row consumer behavior is a
separate application review scope.

`call.rs` remains SHA-256
`565b373931ba2a9aae2ead10f203a31d5941205dd0ede29b8be91873944b3ce8`,
the same u16 inline response implementation exercised by B's actual callback
gate. That prior result qualifies the unchanged call path in its B fixture;
it is not a substitute for C qualification after changing its Source/vtable
and generated reader path. No page-fee or Wasm-layout gain is asserted here.

The live `b-integration` directory now contains C. B's full/profile/callback
runs had closed before that source change. This review verified every copied
record in `frozen-b/files.json` against its bytes, including the original B
manifests/source archive/audit receipts. The separately preserved B callback
bundle remains in `callback-qualification/`. Those receipts preserve original
absolute paths and exact source snapshots; the present live C files must never
be substituted for their B build inputs or treated as a fresh B rebuild.

After this source review, the unchanged frozen C source and SDK passed the
separate actual callback gate: all 15 checks, verified 1,000 build hashes,
normal shutdown of its owned original 6a server and zero final accounting
counters. The complete canonical bundle and raw result are preserved in
`../c-callback-qualification/`; its README records exact hashes and exclusions.
No source or runner edits were made for that qualification.
