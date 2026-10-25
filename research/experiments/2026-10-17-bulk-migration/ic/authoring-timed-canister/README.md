# Public ordered-construction IC fixture

One immutable source tree per case, generated typed lifecycle, one opaque Catalog
owner and ordinary bound collection methods. There is no private SDK builder
access or custom transport. Build both SDK revisions from this exact fixture;
`stable` places Catalog and its collections in stable storage. Default is retained.
No schema conversion is performed by this canister.

Operations:

| `op` | Existing public operation | Source | Result |
|---:|---|---|---|
| 0 | `Map::copied` | `Map<u64,u64>` | scalar copy |
| 1 | `Map::copied` | `Map<u64,BoundedBytes<4096>>` | heterogeneous payload copy |
| 2 | `Set::copied` | left Set | copy |
| 3 | `Set::union` | left + right | union |
| 4 | `Set::intersection` | left + right | intersection |
| 5 | `Set::difference` | left − right | difference |

Endpoint schema (all integers are Candid `nat64` except `op: nat8`):

- `seed(start,count)` update; each call accepts at most 512 rows, with
  `start+count <= 100000`. Insert the specified window in descending order.
  Scalar/payload/left keys are `4*i`, right keys `6*i`. All four sources are seeded.
  For population zero, no seed call is necessary.
- `construct(op) -> nat64` update. Counter includes prior-result detachment,
  complete bounded reclamation of that result, source traversal, target
  construction, attachment and final reclamation. The target is attached in the
  same root write scope that creates it. It returns after every scope finalizes.
  The counter excludes endpoint Candid decode/reply but includes owner access.
- `info(op) -> (nat64, vec nat8)` query: result length and exact encoded handle.
- `dump(op) -> vec nat64` query: all result keys in ascending order, including
  empty outputs. At population4096 the largest union has fewer than8192 keys.
- `verify(op) -> vec nat64` query checks every fresh scalar/payload value and
  every payload byte against the seed formula, returning
  `[count,key_sum,payload_bytes,value_or_byte_sum]`. Set sum fields after key_sum
  are zero. Run before altered-value edit controls; it is not a timed operation.
- `read(op,key) -> vec nat64` query returns `[instructions,found,value,checksum]`.
  Scalar value/checksum equal the stored integer; payload value is its length and
  checksum is the sum of all bytes; Set value is `found` and checksum is its key
  when found. Misses return zeros after the instruction field.
- `edit(op,remove,key,large_variant) -> nat64` update, measured through root
  finalization. Removal must find the key. Otherwise insert/overwrite it.
  `large_variant=true` adds1000003 to the scalar formula, or writes4096 payload
  bytes. The flag has no meaning for Sets. Mutations target results only.
- `stats() -> vec nat64` query uses the existing13-counter IC fixture order:
  live resources, retired resources, allocated blocks/bytes, retained
  physical/logical bytes, stable physical/logical bytes, descriptor pages,
  group reserved bytes, private slots/slot bytes and pool reserved bytes.

Read-only source diagnostics use the same `info`, `dump` and `read` endpoints with
bit128 added to `op`:128 scalar,129 payload,130–133 left,134 right. `construct`
and `edit` reject that bit. These diagnostics let the runner assert source
identities/contents remain unchanged after target mutation and replacement.

Seed scalar formula is `key*3+7` with wrapping integer arithmetic. Payload lengths
are `[8,17,513,2048,3001][(key/4)%5]`; byte`j` is `(key*17+j*29)&255`, except
the first eight bytes store the little-endian key. The large edit keeps that
pattern and length4096. `BoundedBytes<4096>` has raw canonical bytes bounded by
4096; its object representation is separate from that canonical size.

Qualification should restore a seeded snapshot for each construction, then a
constructed snapshot for each later operation. Use population0/1/4096, both
placements and both SDKs. Compare complete construction counters, fresh result
IDs, exact keys/data, independent source identity, later hit/miss/overwrite/gap/
maximum/remove costs and all13 memory counters. Reconstructing an existing
result additionally tests cleanup and source capacity reuse. Neither a lower
live count nor a checksum establishes replica peak memory.

Independent IC lane adds scan(op)->[instructions,count,keysum], timing complete
owner access plus public key iteration and Vec collection; sum/reply excluded.
Package identity differs to isolate this9-endpoint fixture from original8.
