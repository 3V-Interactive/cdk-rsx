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

## Layout and generated code

Every message begins with 24 bytes: `TPW1`, a little-endian `u32` header length,
and a 128-bit compiled schema identity. Fixed fields follow in declaration order
without padding. Integers are little-endian. Variable fields occupy two `u32`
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
storage before queuing work that needs it later.

Replies implement `AsRef<[u8]>`, allowing fixed arrays without a reply allocation.
Their bytes are explicit application protocol output, without an automatic
Wire wrapper. The canonical builder records these endpoints as raw methods,
separately from typed Wire methods. Use the matching Tripwire schema/builder on
the client; automatic Wire client generation does not encode Tripwire messages.
Root initialization remains the existing bounded Wire constructor.

The [crate](../ver1/crates/cdk-rsx-tripwire/) contains copy-bound tests and
compile-fail lifetime examples. See the [entry path](initpath.md) for SDK work
and [measurement guide](benchmarks.md) for complete-call instruction/page costs.
