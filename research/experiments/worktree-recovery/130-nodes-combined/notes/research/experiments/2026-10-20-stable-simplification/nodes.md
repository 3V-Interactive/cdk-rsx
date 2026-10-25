# Small stable workflow node sets

Candidate based on combined control `c5750e15` (887,044,844,143 complete
Heavy16 instructions /145 rounds, artifact `0f7f0d31…`). Native Takt already
uses a small sorted live-node container. The stable port used a general B+tree
for the same normally singleton set. This experiment replaces that container
with a sorted stable Vec, reserving one row initially, geometric growth for
larger sets and retiring its empty buffer after the final removal. IDs retain
their full sparse u32 domain, ordering and inclusive/exclusive range semantics.

Stable Vec gains compile-selected `get_field`, using the existing typed Field
proof plus normal slot and provider liveness checks. Multikey searches decode
only node IDs; singleton access fuses key/payload into one full row read.
Physical reads can include allocator headers or prefixes; this does not imply
only four raw bytes per key or suppress first-touch charging.

Focused validation passes: seven stable-sequence tests and twelve Takt tests.
The counted 1,024-byte cold-field test checks zero unrelated decodes, eight
logical field bytes, 24 provider bytes including header, no writes and no I/O
for an out-of-bounds slot. Existing owner-count and sparse/range tests pass.

Canonical build and complete matched Heavy16 are pending. This is a candidate,
not a promoted performance result; no behavior, work or budget changes.
