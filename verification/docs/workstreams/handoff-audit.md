# Provisional initialization/resource handoff audit

Read-only interim review, 5 November 2026. Review worktree baseline:
`2505e4cd0fe69205ea5db492d00d3e7cae6b084a`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The reviewed resource branch was
`571e03985c643c66c29caeb6df4b77ed37f7dc25` plus uncommitted changes; the
initialization branch was `894e7db1fee7361a3715611aa5c0cde0936a029c` plus
uncommitted changes. Reads spanned the addition of the receiver payload/future
view. This is advice on evolving interfaces, not a verdict on a stable merged
snapshot, a solver run or the requested final independent reviews.

## Checked design and remaining handoff

The real full-image permission is split into root, metadata and payload loans.
Metadata uses a byte permission, with decoded little-endian words and explicit
virtual zero padding below the metadata offset. That padding is not the root's
contents. The external guarded owner and ultimate-reference frames are the
right means to reconnect mutations to the original image. Receiver binding now
includes its actual page-count observation as well as its base address.

The claim branch exports a precise zero-request event and conservative clean
flags. Those flags alone do not establish physical bytes. Its separate actual
Vec zero body has an explicit standard-library fill contract; that producer
must be connected to the concrete receiver before claiming an actual byte-zero
handoff. The resource branch is adding receiver-derived current payload and
ultimate-borrow views for this purpose.

## Minimal completion conditions

- Derive the payload view from actual receiver-owned bytes. Its relative range
  is `[PAGE_BYTES, image.len())`, with length `(pages - 1) * PAGE_BYTES`.
  Connect clean page `1 + i / PAGE_BYTES` to payload byte `i`; page zero is not
  a payload page.
- Metadata-only calls preserve current payload contents and the original inner
  borrow's future/reference prophecy. Base/count equality alone is insufficient.
  The future frame reconnects the same owner; it must not freeze current bytes
  across an actual clear.
- Clear exactly the requested relative byte interval and frame its complement.
  Fixed native growth preserves bytes and rejects requests beyond capacity.
  General growth still needs explicit old-prefix and new-zero semantics.
- Derive the byte-zero result before clearing knowledge for application use.
  The ghost-only forget helper may conservatively dirty any bounded range; real
  byte lending requires the claimed run's ownership and lifetime. A stale flag
  must not re-establish the receiver relation after external writes.
- Use a dirty three-page owning witness: claim one Store page, read its first
  and last actual bytes as zero, and preserve the next payload page and root.
  This exercises absolute Pool offsets versus payload-relative indices.

## Scope that must remain explicit

The full-image constructor establishes a legitimate concrete native client.
Metadata permission plus a numeric address bound does not independently prove
general full-image provenance for raw `ptr::add`; generic raw primitives and
unsafe Backing validity remain stated premises. The new payload owner is a
quiescent fixed native proof adapter. A whole-payload mutable slice must not be
promoted into a production Wasm reference spanning live application loans.
Wasm admission, relocation/growth and arbitrary live payload capabilities remain
separate from this witness and from the metadata theorem.

These conditions were sent to both proof owners and the integration owner.
No implementation or shared tool was changed, no generated evidence was
created, and no owned solver/server process was launched.
