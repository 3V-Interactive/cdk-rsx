# Persistent blocked Bloom filter

This note describes the implemented Collections BloomFilter. Native/build and
actual-IC correctness qualification passed; the
[integration record](2026-10-17-new-collections.md) links the executed evidence.
The isolated proposal remains under
`research/experiments/2026-10-17-new-collections/bloom/`. This is approximate
membership with retained bit capacity, not an exact Set backed by another collection.

## Research and choice

Bloom's original tradeoff allows a compact rejection filter when false positives
can be checked elsewhere. A negative answer is definitive; a positive answer
needs the authoritative store when correctness depends on membership.
[Bloom, 1970](https://www.cs.princeton.edu/courses/archive/spr05/cos598E/bib/p422-bloom.pdf).

Blocking places a key's probes together to reduce scattered memory access.
That is attractive for IC stable memory, where crossing or revisiting mapped
source regions can dominate arithmetic. The cache-oriented literature motivates
the layout, but does not establish IC instruction savings; those require our
actual wasm64/PocketIC measurements.
[Putze, Sanders and Singler, 2009](https://ae.iti.kit.edu/english/1268.php).

The chosen bit algorithm is the specified Parquet split-block construction:
eight 32-bit lanes in one 32-byte block, one selected bit in each lane. A 64-bit
hash selects a block with its upper half and the lane masks with its lower half.
Fixed multiply/shift masks avoid eight complete key hashes. Twelve bits per
expected item is the default **sizing policy**, not a guaranteed false-positive
rate. The ordinary unblocked Bloom approximation is not advertised for this
layout. Parquet's format description and Apple's analysis explain the blocked
construction and its probability tradeoffs.
[Parquet specification](https://parquet.apache.org/docs/file-format/bloomfilter/),
[Apple, Split block Bloom filters](https://arxiv.org/abs/2101.01719).

Kirsch and Mitzenmacher show why two hashes can replace a family of complete
hash evaluations asymptotically. We considered double hashing, but selected the
fully specified split-block mask policy rather than inventing probe sequences
inside a small power-of-two block. The result does not assume that arbitrary
dependent bit selections have ideal independent-hash probabilities.
[Kirsch and Mitzenmacher, 2008](https://www.eecs.harvard.edu/~michaelm/postscripts/rsa2008.pdf).

## Store layout

The filter owns one Store resource. Resource metadata records block count,
seed, generation and expected capacity; `len` records the exact number of set
bits in the current generation. Public `info()` calls it `set_bits`, never size
or item count. The root is an ordinary checked allocation containing 32 links.
Private 256-byte directory nodes extend that radix-32 index as needed; private
640-byte pages hold sixteen filter blocks. No per-key allocations or stored
keys exist. Every allocation follows the resource's selected placement.

A stored block contains an eight-byte generation followed by its 32 bytes of
bits. One dependent lookup reads that entire 40-byte range, checks its
generation, and performs all eight bit tests locally. Insertion publishes that
range only when at least one bit changes. Directory traversal adds its own
reads; this design does not claim one total memory access. The default 100,000
item configuration has 4,688 blocks, 293 potential pages and two directory
levels. The directory can represent up to `u32::MAX` blocks in six levels,
without allocating the configured capacity during construction.

The generation adds 25% to bit storage before pool/directory overhead. Its
purpose is constant-work logical `clear()`: increment the generation and set
the bit count to zero. Old pages remain attached and are reused. Reading an old
generation produces a negative answer; its first subsequent insertion resets
all eight lanes before setting new bits. Generation overflow aborts before
publication, so obsolete bits never become current through wraparound. Retiring
or disposing the filter uses Store's bounded physical reclamation. Clearing
does **not** reclaim storage or promise a smaller memory footprint.

This geometry is an IC-focused hypothesis. Sparse directories avoid large
initialization writes, while repeated upper-node reads can cost more than a
direct contiguous layout. Benchmark block-local and scattered accesses, cold
first inserts, existing-block inserts, and the first insert after clear.

## Hash and lifetime contract

`BloomFilter<K>` requires the shared `StableHash` key contract. Its schema includes
the key codec and hash identity. A fixed SplitMix64 avalanche mixes the saved
seed with the key's stable 64-bit hash before splitting the result. This is a
deterministic permutation, not additional entropy or a cryptographic security
claim. The constants and mixing/probe policy are part of the filter format.
Changing a key projection, algorithm, seed or shape requires constructing a new
filter and reinserting authoritative keys; the filter cannot recover them.
[SplitMix algorithm paper](https://gee.cs.oswego.edu/dl/papers/oopsla14.pdf).

The handle's codec retains this resource when attached to a root-owned module.
Transient handles do not pin it. The resource has no retaining references to
the keys or other resources. Raw `from_id` handles receive ordinary Store
owner/schema/liveness checks. Private links come only from the admitted owning
resource and never escape through the application API. There is no special
Store support for BloomFilter.

## Application behavior and qualification

Scoped methods are `contains`, `insert`, `extend`, `is_empty`, `capacity`,
`info` and `clear`. `insert` returns whether any bits changed. `false` is **not**
proof that the key was previously inserted; an absent key can already match all
eight bits. Exact duplicate insertion does not change bits or occupancy. There
is no exact cardinality, key iterator, per-key removal or live resize. Expected
capacity is a hint: exceeding it preserves inserted memberships while reducing
the filter's usefulness through additional false positives.

Authored tests cover all inserted keys, duplicate stability, structured and
pseudorandom populations, capacities on directory boundaries, both placements,
reopen, root attachments, scoped service composition, generation reset/reuse,
stale and wrong-owner handles, and bounded retirement. False-positive evidence
uses disjoint absent queries at half, full and double expected load. Benchmarks
report observed positives and exact set-bit/storage counters separately from
timed operation cost. No measured performance or probability claim is accepted
until those artifacts are recorded. The frozen implementation passed independent
source review, merged native checks and actual PocketIC lifecycle, rollback,
saturation and epoch-clear tests in both placements. The [audited absolute benchmark](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md)
records measured instructions, storage and observed positives separately from
that correctness evidence.
