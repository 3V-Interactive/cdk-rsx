# Split-byte resources and concrete receiver observations

This continuation starts from factory `430ec478` and SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. Product source is unchanged.
The current implementation checkpoint is **not yet qualified**: strict source
translation passes, but actual-owner rejoin and the combined core proof still
need to close after the initialization/payload merge.

## Resource interface

The page-pool proofs now borrow only metadata bytes `[512,65536)` through an
actual `Perm<*const [u8]>`. Their u64 image decodes unaligned little-endian bytes;
indices below 512/8 are mathematical zero padding, not Store-root contents.
There is no fabricated aligned `Perm<[u64]>` for an arbitrary byte Vec.
Read/write admission requires the exact metadata extent and valid relative word
positions. Physical readiness also bounds the full observed numeric extent.

The opaque generic backing key is replaced with `ResourceBacking` models for
actual base, page observation, present payload bytes and the ultimate payload
borrow image. Physical binding includes the receiver count, so a receiver with
the same base and a different cached count cannot consume an unrelated resource.
Metadata mutators frame present payload values and its ultimate borrow separately.
The control token likewise exports exact byte values, fat identity and ultimate
reference frames, rather than only equality of a decoded-word abstraction.

The proof-side fixed `BorrowedBacking` owns an actual disjoint mutable payload
slice. Its page/base/no-growth bodies have strict-erasure-checked shadows. The
admission client obtains the original full image permission and liveness,
splits root/metadata/payload authority, and binds the actual receiver to those
observations. It calls real source-erased Pool methods while a root reference
remains live. The external guarded metadata loan carries owner identity through
that scope; the temporary PhysicalState borrows the guard's inner permission.

This is a new proof-side implementation of the production generic Backing trait,
not a replacement or verification claim for SDK VecBacking or WasmBacking.
The whole payload reference makes this a quiescent native admission scope; it
must not be promoted to a proof with arbitrary outstanding app payload loans.
Numeric bounds alone supply neither allocation provenance nor payload authority.
Raw read/write/grow/zero semantics and model correspondence remain explicit
physical trust leaves; the actual native full-image constructor demonstrates
its own concrete origin, not every possible ResourceBacking implementation.

## Development observations

Putting a Guarded token inside PhysicalState and returning its bare mutable
inner reference correctly left a guard-invariant VC open. Retaining the owner
Guarded loan outside and borrowing its inner permission avoids that API error.

The actual image consumer also exposed missing interfaces that a conditional
word-only client could not detect: byte equality does not follow merely from an
opaque decoded-word equality, and reference-prophecy transport must reconnect
mutations to the original owner. These frames are being checked rather than
introduced as new high-level trust. An initial combined constructor probe left
two owner-rejoin/guard leaves open; it is not counted as a successful proof.

The next coordinated step links actual payload bytes to clean-page facts, proves
the fixed provider zero body, and checks a dirty three-page Store-claim client.
It must preserve dirty roots and the adjacent payload page while clearing exactly
the claimed page, then consume the backing/loan and read the real bytes.
Generated translations, reports and diagnostics stay ignored and are removed
once the final qualified source and limits are recorded.
