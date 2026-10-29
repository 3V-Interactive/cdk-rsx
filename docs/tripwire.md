# Tripwire

Tripwire is the SDK's explicit header-first message format. An endpoint loads a
small compiled header and accesses named fields; large payloads stay in the IC's
argument storage until requested. It uses fixed-width values and message-relative
offsets, without Serde, Rust pointers or a full-message decode.

```rust,ignore
use cdk_rsx::tripwire::message;

#[message]
pub struct Submit {
    user_id: u64,
    nonce: u64,
    body: Bytes<1048576>,
}

#[cdk_rsx::update(tripwire, max_arg_bytes = 2 * 1024 * 1024)]
fn check_header(request: Submit<'_>) -> [u8; 8] {
    if request.user_id() == 0 {
        return 0u64.to_le_bytes();
    }
    request.nonce().to_le_bytes()
}
```

This example checks the header and replies without fetching `body`, regardless
of its supplied size. Integer and inline-byte-array getters read the already
loaded header. Boolean getters check their value representation.

## Selective reads

Selecting a variable field checks its declared byte bound and source range,
without reading its contents. Fetch a complete field, a range, or one chunk into
caller-owned storage:

```rust,ignore
let body = request.body()?;
let mut workspace = [0u8; 4096];
let first = body.read_chunk_into(0, &mut workspace)?;
// Process first before reusing workspace for another range or field.
```

`Bytes<MAX>` and `Text<MAX>` bounds are byte counts. Text is checked for UTF-8
when fetched; splitting a code point in a text range returns an error. Unselected
payload contents are neither copied nor validated. Invalid selected ranges and
short destination buffers fail before an IC copy. Previously fetched bytes may
be kept in ordinary owned buffers.

For a message already in caller-owned bytes, use the generated
`Submit::with_slice(&bytes, limit, ...)` entry or an existing `SliceSource`.
Byte fields expose `field.as_slice()` to borrow the validated original range
without a payload copy. Sources opt into this through `Source::borrow_range`;
current IC arguments and default custom sources return `None` without fetching
data. The borrowed range keeps the request's scoped lifetime. A selected byte
field forwards this optional borrowing access for nested messages.

Payload reads are explicit: reading the same field twice copies it twice. Fetch
once into caller storage and reuse that slice when the same bytes are needed
again. A `BytesView` also implements `Source`, so a nested generated message can
open directly over a selected field with `Inner::with_source(&field, limit, ...)`.
This copies its fixed header and fetches only selected child payloads, without a
temporary complete frame or an automatic cache.

`body.slice(start..end)?` creates a checked child view without fetching bytes or
allocating. Its offsets are relative to the selected field, and it keeps the
same source lifetime. A packed batch can select one item's span and call
`read_in(allocator)` on that child to copy only that item into its final buffer.

## Owned reads and persistent destinations

`BytesView::read_in(allocator)` copies a complete selected byte field into a
buffer owned by the chosen allocator. With the pinned compiler, enable
`#![feature(allocator_ext)]` in the consuming crate. Ordinary computation can
use `body.read_in(std::alloc::Global)?`; the returned Vec does not borrow the
request and can outlive its scope.

For a Nyxus owner, select its allocator before the copy and adopt that exact
buffer through the native collection wrapper:

```rust,ignore
use cdk_rsx_collections::nyxus;

let body = request.body()?;
let bytes = body.read_in(nyxus::Nyxus)?;
let retained = nyxus::Vec::from_std(bytes);
```

The IC copy writes directly into the final retained allocation. `from_std`
moves its ownership without copying the payload; inserting that carrier into
the owner's Data also moves its ownership. Perform authentication, capacity and
other expected business checks first, then publish through the owner's service
inside its existing `root::with` frame. Ordinary Global buffers cannot become
retained by moving their headers into Data or relabeling their allocator.

IC and slice sources initialize the final allocation directly, without a
preceding zeroing pass. Before publishing the Vec length, `read_in` checks that
the returned initialized slice covers exactly the requested allocation span.
Custom `Source` implementations can use the zero-initializing default instead.
Allocation refusal returns `Error::Allocation`; a failed source copy drops the
unpublished output. Native Rust object construction
is still application work: bytes are not automatically reconstructed as a Rust
record, pointer graph or arbitrary container. For byte fields explicitly holding
UTF-8, `nyxus::String::from_utf8(retained)` validates and adopts the same buffer.

For immutable shared bytes, fill the combined owner-and-payload allocation
directly after admission checks:

```rust,ignore
use cdk_rsx::tripwire::Source;
let retained = nyxus::SharedSlice::<u8>::from_reader(body.len(), |destination| {
    body.copy_range_uninit(0, destination).expect("request body copy")
});
```

The constructor checks the returned initialized span before publishing an owner;
copy failure traps and releases the unpublished allocation during native unwind.
`nyxus::SharedString::from_utf8(retained)` validates UTF-8 and adopts those same
immutable bytes without another allocation or payload copy.

When several queued fields belong to one retained packet, use
`nyxus::SharedBytes` and `SharedText` to keep checked nested ranges on that owner.
For sequential admission, `SharedBytesBuilder` copies each accepted field
directly into one bounded chunk's unused tail and returns its immutable span
immediately. Nested generated messages can open transiently with
`Inner::with_slice(span.as_slice(), limit, ...)`; their scoped views still cannot
escape. No message-relative offset becomes a native pointer. See the
[collection ownership rules](collections.md#nyxus) for exact initialization,
capacity and Drop behavior. A retained span pins its whole packet, so explicitly
copy a small subset that must outlive packet processing.

IC argument storage is a read-only source outside the canister's Rust memory.
A field's message-relative offset is not a native pointer or a borrowed Rust
slice. Reads always copy selected bytes into the chosen destination.

### Stable blobs

Stable memory cannot be the destination of an IC argument-copy call. Stream
through one reusable linear-memory buffer. Within the owner's Hylix write frame,
`hylix::Blob::from_reader` allocates one stable blob, fills each requested span
and writes it before reusing scratch. Here `hylix` is
`cdk_rsx_collections::hylix`, and `HylixError` is
`cdk_rsx_engine_hylix::Error`:

```rust,ignore
let mut scratch = [0; 4096];
let blob = hylix::Blob::from_reader(body.len(), &mut scratch, |at, dst| {
    body.read_range_into(at..at + dst.len(), dst).map(|_| ())
        .map_err(|_| HylixError::InvalidInput("Tripwire body read"))
});
```

Validate expected business rejection before calling this constructor. After
allocation, fill, storage and publication failures must trap so the IC rolls
back the update; returning an ordinary error does not undo persistent writes.
The constructor returns a completed Blob only after every span succeeds. Move
it into the owner's record using its normal Hylix ownership rules, including
retiring a displaced owner. The stable engine may use further bounded heap
cache space in addition to this 4 KiB scratch. No complete transient payload is
assembled by this path.

## Layout and generated code

Every message begins with 24 bytes: `TPW1`, a little-endian `u32` header length,
and a 128-bit compiled schema identity. Fixed fields follow in declaration order
without padding. Generated builders emit the compiled schema as two immediate
scalar words, without requiring a separate read of its byte-array constant.
Integers are little-endian. Variable fields occupy two `u32`
words: offset from the start of the message and byte length. There are no pointer
fixups or runtime field-name lookups.

The macro rejects unsupported fields and headers larger than 2 KiB during
compilation. Supported declarations are fixed-width signed/unsigned integers,
bool, inline `[u8; N]`, `Bytes<MAX>` and `Text<MAX>` with literal bounds. The
schema identity hashes the canonical generated descriptor at build time. Header
admission checks the identity and fixed length. Coordinate producers and
consumers when a declaration changes. There is one format and no fallback decoder.

`SubmitArgs` is the generated client builder. It borrows variable data and offers
`encoded_len`, `encode_into` for reusable storage, and fallible `encode` for owned
output. `Submit::DESCRIPTOR` and `FIELDS` are native-only client metadata; they
are absent from Wasm. Standalone users import `message` from
`cdk_rsx_tripwire`; SDK applications use `cdk_rsx::tripwire::message`.

## Execution boundary

Tripwire endpoints use the ordinary SDK guards and executor context. They must
be synchronous: scoped source and field handles cannot escape into a later
execution. Higher-ranked callbacks and Rust lifetimes enforce this, without an
epoch table or per-access ownership registry. Copy selected data into owned
storage before queuing work that needs it later. A source handle, field handle,
Store scope, data guard or streaming scratch loan must never cross `await`.

Replies implement `AsRef<[u8]>`, allowing fixed arrays without a reply allocation.
Their bytes are explicit application protocol output, without an automatic
Wire wrapper. The canonical builder records these endpoints as raw methods,
separately from typed Wire methods. Use the matching Tripwire schema/builder on
the client; automatic Wire client generation does not encode Tripwire messages.
Root initialization remains the existing bounded Wire constructor.

The [crate](../ver1/crates/cdk-rsx-tripwire/) contains copy-bound tests and
compile-fail lifetime examples. See the [entry path](initpath.md) for SDK work
and [measurement guide](benchmarks.md) for complete-call instruction/page costs.
