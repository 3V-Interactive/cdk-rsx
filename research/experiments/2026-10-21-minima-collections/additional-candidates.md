# Additional approximate collections — native checkpoint

These four candidates were explicitly requested after the qualified original
collection matrix. Their notes and native screens are preserved independently.
The separate sketches runner passes its v4 control and selected v5 IC gates;
the [selected report](../../benchmarks/minima/benchmark-2026-10-21.md) records
qualification and limitations, retaining the [v4 control](../../benchmarks/minima/sketches-v4-control.md).
Numbers
below are provider traffic, payload arithmetic or one native process, not
replica instructions, page fees or IC latency.

## Count-Min Sketch

`CountMinSketch<K>` fixes four rows of 2,048 LE `u64` counters into one private
64 KiB block, with an immutable retained seed. It accepts positive weighted
updates and returns the four-counter minimum. Compatible merge adds counters;
repeated merge adds the source again rather than behaving as an idempotent
union. Every arithmetic rejection precedes allocation/writes, and mutation
faults trap. The batch bound is 4,096 updates; dense/merge paths borrow 64 KiB
of staged next values plus one node buffer, and sparse staging uses 64 bytes per
input. The original convenience dense crossover was an engineering choice. A
later same-fixture IC probe finds dense useful at 256/512 and selects threshold
256 for v5; it remains a measured policy for this setup, not a universal optimum.

The native screen uses 100,000 even keys with weights `i % 7 + 1`. Across 32
groups of 1,000 updates, scalar performs 128,000 reads/writes each, sparse 512
reads and 62,396 writes, and dense 512 reads/writes each. Their read bytes are
1,024,000 / 2,084,272 / 2,097,152 respectively. Dense grouping reduces calls by
copying and staging much more state. All modes' complete estimates agree with
the independent matrix, with no underestimates before/after additive merge.

The useful role is fixed bounded storage for approximate positive frequencies,
not key enumeration or exact counters. The theoretical
[`epsilon=e/width`, `delta=exp(-depth)` reference](https://doi.org/10.1016/j.jalgor.2003.12.001)
assumes suitable random independent hashes. The implementation's four practical
XXH64 row seeds are not proved universal/independent, so it preserves positive-
update no-underestimation but does not claim that probability guarantee.
An exact counter or small direct domain array can be cheaper; actual map
controls belong to the separate IC fixture.

## Blocked counting Bloom

`BlockedCountingBloom<K>` replaces each 32-byte bit block with eight banks of
32 LE `u16` counters: 512 bytes per logical filter block. Scalars read/write a
whole such block. Batches preflight all overflow/underflow and stage only changed
counter runs, bounded to 1,024 keys; worst-case mutation patch capacity is
128 KiB plus the node workspace. It neither wraps nor saturates counters.

The exact index authorizes every transition: insert only after a distinct exact
insertion, remove only after a successful exact removal. A filter positive must
never authorize deletion or suppress a distinct key. Duplicate/absent
transitions are skipped. If the filter rejects after the exact transition, the
combined message must trap so the IC rolls both owners back; a returned error
is not a local transaction. These are safe-Rust semantic coupling requirements,
not a hidden receipt cache or memory-safety precondition.

At 100k members, 4,096 blocks occupy 32 physical blocks / 2,097,152 bytes,
versus additive Bloom's two / 131,072 bytes with the same bank mapping. Both
give 995 positives among 100,000 deterministic odd nonmembers. Counting's
batched queries read fewer spans but copy more bytes than scalars. A 1,024-key
removal batch writes only 16,324 counter bytes through 8,103 small calls; this
is not automatically cheaper than scalar full-block writes on the IC. The
measured role must justify deletion and its sixteenfold logical counter space.

## Cuckoo filter

`CuckooFilter<K>` has four nonzero LE `u16` fingerprints per eight-byte bucket,
a power-of-two bucket count and retained seed. Alternate-bucket XOR is an
involution over the partial fingerprint. Equal fingerprints consume separate
slots. Exact-index presence authorizes deletion; deleting an absent key may
remove a colliding member's fingerprint. A positive alone cannot authorize a
mutation. See the [original filter paper](https://www.cs.cmu.edu/~dga/papers/cuckoo-conext2014.pdf).

Insertion first plans a bounded breadth-first relocation path with at most 64
distinct bucket probes and 512 bytes of search links. It writes only after
finding an empty slot. `Full` means this finite search exhausted, not that the
filter is globally saturated; it preserves both bytes and descriptor state.
There is no stash, automatic growth or destructive partial-eviction fallback.

In the native 32,768-bucket screen, four seeds first reach bounded `Full` at
roughly 89.72–90.71% load. The failing attempt reads 64 eight-byte buckets and
writes nothing. At about 76% load, successful insertion averages roughly
1.195–1.201 reads and 1.037–1.038 writes. This 262,144-byte filter has a useful
mutable approximate role if its bounded failure/deletion discipline is suitable;
these native counts are not an IC cost or guaranteed load limit.

## Frozen binary fuse

`FrozenBinaryFuse<K>` is a 16-bit, three-consecutive-segment binary fuse filter.
It uses bounded peeling/reseed attempts, then verifies every source key against
the complete transient array before allocating stable ownership. Duplicate
canonical keys and full 64-bit input-hash collisions reject explicitly; a
bijective reseed mixer cannot fix the latter. It is immutable: replacement
constructs a complete candidate before swapping, so stable peak ownership holds
both filters. Default bounds include one million keys, sixteen attempts and a
128 MiB requested construction-scratch ceiling, excluding caller input and
allocator overhead.

The [Apache-licensed author reference](https://github.com/FastFilter/xor_singleheader/tree/5b6b321aa5c0c8ef5b5fb3145206f07f3754a0a1)
and independently rebuilt C vectors verify full arrays at ten sizes and exact
address/fingerprint cases. Original Apache/BSD licenses and oracle vectors are
preserved; this layout is not upstream serialized-format compatibility.

For 100,000 even keys and one million odd nonmembers, the native sizing screen
observes:

| Filter | Reserved stable blocks | Positive nonmembers |
| --- | ---: | ---: |
| Binary fuse 16 | 4 | 19 |
| Bloom, 4,096 splits | 2 | 10,092 |
| Bloom, 8,192 splits | 4 | 350 |
| Bloom, 12,288 splits | 6 | 34 |
| Bloom, 16,384 splits | 8 | 12 |

These are finite empirical counts, not calibrated equal-FPR guarantees. The
strict Bloom sizes roughly bracket the fuse sample, motivating a space role
despite worse native query time. At 100k keys the fuse stores 237,568 logical
bytes and requests 3,838,112 extra construction bytes. Scalars read one covering
span for each of one to three source pages. Grouping reduces calls but copies
more than the six scalar cell bytes and adds sorting. Its native default-Bloom
comparison does not establish a universal speed win; the IC extension retains
both the original Bloom and a higher-accuracy Bloom control.

## Preservation and selection

Each owner's original notes, locks, native test logs, source hashes, independent
drivers/vectors and reference licenses will be in the final packet. Copyrighted
downloaded papers, unlicensed Ertl reference headers, executables, targets and
caches remain outside it. Actual family-specific measurements retain speed,
accuracy, space and batching tradeoffs; passing the gate alone does not make
an optional candidate preferable for every workload.
