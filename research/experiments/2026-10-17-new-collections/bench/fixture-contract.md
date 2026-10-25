# New collection benchmark fixture contract

This campaign adds independent `hash-map`, `hash-set`, `radix-map`, and
`bloom-filter` canisters. Each has one root attachment, an opaque module memory
handle, a once-bound service, and ordinary scoped collection operations.

Main population uses deterministic shuffled integer ordinals `0..size`. Map
values equal their keys. Radix keys are the eight big-endian bytes of that
integer, preserving numeric order. This is explicitly a different key/value
trace from the older BTree Map's full-width alternating-key workload; comparisons
must name that difference. All timed cases restore the same populated snapshot.

## Shared wire rules

Existing API Request and Output records suffice. `keys` carry numeric keys;
`offset` is an insertion value delta, mutation delta, or lower bound;
`limit` is a bounded traversal/removal count. `bytes` carries a radix prefix or
an arbitrary longest-prefix query. `ids[0]`, if present, is an exclusive radix
page continuation key. Map insertions write `key.wrapping_add(offset)`.

- `get` returns values (Set and Bloom return the key when present).
- `contains_key` / `contains` return `Some(0 or 1)` per requested key.
- `len`, `is_empty`, and `capacity` return one numeric value where applicable.
- `put` returns an empty output; `insert`, `swap`, `take`, and `remove` return
  their real public return values, one per key.
- HashMap and Radix `insert` return whether the key is new; `swap` returns the
  previous value. HashMap `upsert` returns whether it inserted a new key.
- `edit` adds offset to each present value and returns the resulting value.
- Hash traversal has no ordering promise: the timed digest uses wrapping sum
  and a count, with additional untimed membership checks. Map pair digest is
  `key.wrapping_mul(17) ^ value`. Keys and values digest their own integers.
- Radix traversal uses ordered `checksum_step`, first over the numeric key,
  then over its value. Returned pages carry exact key bytes in `ids` plus values.
- `clear` is bounded for exact collections and may use multiple timed messages;
  Bloom clear is one epoch-clear operation and retains capacity.
- `new_empty` constructs a new empty scratch collection through the module's
  constructor capability and attaches it to module memory. `scratch` verifies it.

Bloom is approximate. `insert` reports changed bits, not distinct membership.
Its known-present queries must never be negative; absent queries report observed
positives separately from instruction counts. No exact cardinality is inferred.
Bloom reports `State.entries = None`; exact collections report `Some(len)`.
Its configured capacity and occupancy are separate named counters. No comparison
labels configured capacity as live distinct elements. `info` values are capacity, bit capacity, set bits,
blocks, and seed, in that order. Defaults are 12 bits per capacity item and seed 0.

## Diagnostic corpus and boundary probes

Radix cases prefixed `corpus32_` operate on a separate, fixed 32-key auxiliary
map prepared outside the timed interval. The ordinary size column still names
its unchanged numeric main map. These diagnostics exercise long shared byte
prefixes, terminal prefixes, broad branching, empty keys and non-UTF8 keys; they
are not a claim that 100,000 text keys were populated. Request `ids` contains
arbitrary byte keys and `keys` contains their values for `prepare_corpus`.

Hash `insert_partition_boundary_probe` inserts key 100123. The independent
workload selector identifies a 16-to-17 hash-group leaf split only at the
100,000-key population; at the smaller populations it is an ordinary new-key
probe. This is algorithm-specific workload selection, separate from the logical
result oracle. The default integer hash is well distributed. Deliberate exact
hash collisions are correctness-tested in collection tests; this benchmark does
not measure adversarial collision-chain costs.

The bounded Hash clear check reads every original key outside the timed interval,
in chunks of at most 512. Each present value must equal its requested key; the
combined replies must contain exactly 32 missing keys, and the independent
collection length must equal `size - 32`. The SDK's argument and reply envelopes
are 128 KiB, below the IC's platform limits. Each encoded verification request
and reply is checked below 8 KiB. The earlier full-survivor response failed this
SDK bound during actual PocketIC smoke; see
[the correction record](bounded-survivor-followup.md).

Every new canister adapts population requests in `prepare` before either
instruction counter. Timed population still includes public method dispatch,
scoped access, collection work, and normal result construction. Read-labelled
workloads execute through an update endpoint so PocketIC can report comparable
metered instruction counts; this is not query-instruction metering.

The expanded 13-family campaign is a new source/protocol/runner baseline. Its
new families have no previous results and receive absolute tables, never an
invented improvement percentage. The separate optimization-only nine-family
campaign preserves its exact previous runner and baseline lineage.
