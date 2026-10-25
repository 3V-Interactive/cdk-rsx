# Stable allocation foundation

`cdk-rsx-stable` supplies stable64 allocation, fixed positional codecs and a
synchronous byte-access context underneath Store. It is not another application
runtime or module ownership system. Store owns one arena and lends its capability
while an actor scope is active. Native retained data keeps its existing path.

`Arena<M>` exclusively owns a platform `Memory` provider. Its fixed anchor holds
the compiled 32-byte contract, allocation high-water, generation counter, optional
root and free-list heads. Opening checks that anchor and optional root in constant
work. It never reconstructs schemas or scans all allocations. Stable growth does
not fill unused payloads.

Every allocation has a 16-byte packed header. A nonowning `Block` stores its
stable64 offset and generation in another 16 bytes. Requests use power-of-two size
classes starting at 32 total bytes; freed blocks are reused within their class.
There is no coalescing or physical stable-memory shrink. Resize preserves existing
bytes, keeps the identity within capacity, and otherwise copies through a bounded
4 KiB buffer. New or newly exposed bytes must be initialized before publication.

Reads and writes validate the allocation generation and logical bounds. Reads
whose header and requested range fit within 4 KiB combine both in one provider
read; initialized stack buffers have 256-byte, 1 KiB and 4 KiB tiers. `Buffer`
provides reusable transient codec workspace. Store's decoded module workspace
belongs to one synchronous frame; stable bytes own every committed record.
Mutation failures abort through the provider; the IC owns rollback.
The arena contains no journal or local transaction engine.

`Codec` fixes a compiled record size and exact positional byte interpretation.
`StableValue` adds explicit owning-edge retirement. Ordinary decode, reads,
snapshot clone and Drop are inert. New resources start with one owner; insertion
transfers it, removal transfers it back, and unchanged record writeback does not
change ownership. Shared carriers add a second owning edge only through explicit
share/retain. Retiring the true owner recursively releases its compiled fields.
`retain` is never an automatic attach hook for record or collection writes.

These are trusted infrastructure contracts. A nonowning snapshot must not be
retired or persisted as a second owning alias. Collections implement algorithms,
sharing and transfer APIs; Store implements module ownership and lifetimes. The
foundation deliberately has no per-entry reference graph or schema registry.

`Storage::write_with` validates the live allocation, exact range and writable
capability before lending initialized mutable bytes to one infallible encoder.
The arena uses its coherent working segment directly when the span fits; a
crossing or unframed span uses the existing exact-size transient workspace.
`write_value` zeroes exactly the codec span before encoding, preserving custom
codec padding. Store frame publication and collection edit guards use it.
Cell/Shared construction, Queue pushes and Vec insertion also encode directly
into this checked workspace. Empty Cell/module records still initialize their
one-byte allocation. The callback cannot escape its exclusive provider loan or
reenter Store; encoder panics rely on frame discard and IC rollback.
`with_encoded` remains available for consumers that need an operation-local
encoding: an initialized stack prefix up to 4 KiB and one exact-size transient
buffer above that bound. Neither path compares records or infers ownership.

Named-struct `Codec` derives also emit `Record::FIELDS` typed spans. Each token
uses the same declaration order and complete field codec as encode/decode and
preserves the original field visibility. It separately proves the current
native offset with offset_of!. Store's
`memory.field(Record::FIELDS.counter).write()` borrows that field of the current
frame value under the existing whole-module borrow. `Field::then` composes both
offsets; enums have no unconditional field projection. A token is not an
allocation capability and does not bypass generation, bounds or scope checks.
Store decodes a module once per frame and publishes each remaining dirty record
once at successful frame finalization. Collection row `Edit` guards continue to
publish on Drop. Retirement/conversion consume the current module value before
freeing its allocation.

`Codec::decode_slice` and `with_encoded_slice` retain exact positional element
formats. Bytes decode through a bulk copy and encode by lending the original
input slice. Other nonzero-size elements use their ordinary compiled codecs;
partial records are rejected and zero-size elements require a separate count.

Collection guards retain a `ContextLoan`, separate from the short byte-provider
borrow. Each synchronous frame has a distinct epoch. An edit checks its epoch
before publishing, and frame finalization panics before returning any result if
guards remain. Native execution then stays quarantined until its test host
restores the complete snapshot and calls the unsafe rollback reset; IC execution
uses whole-message trap rollback. A stale guard never becomes valid in a later
frame, including one for a different arena.
