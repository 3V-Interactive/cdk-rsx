# New collections: sources, choices and IC qualification

Research and implementation review on 2026-10-17. These four collections are now
integrated and passed native/build and actual-IC correctness qualification.
The [integration record](2026-10-17-new-collections.md) links the frozen source,
independent review, executed suites and the audited
[absolute benchmark baseline](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md). Published
native benchmarks do not predict RSX instruction costs.
Earlier isolated proposals remain under `experiments/2026-10-17-new-collections/`.

The relevant target is the [measured IC memory cost model](2026-10-17-ic-memory-cost-model.md):
64-KiB tracked regions, 4-KiB stable source-page overlap, requested-byte copying,
and independently charged destination accesses. A compact node can save bytes
without eliminating a charged region. One bounded read can beat successive
header/body reads of fewer bytes. All recommendations below are design
inferences for this target unless explicitly attributed to a source.

## RadixMap: compressed byte paths and adaptive nodes

Leis, Kemper and Neumann's ART combines byte-wise routing, path compression and
locally selected node representations. Original capacities are 4, 16, 48 and
256; Node48 uses a byte-to-slot index, while the largest node indexes children
directly. Its ordered operations require binary-comparable key representations.
The paper also explains the extra traversal introduced by separately allocated
single-value leaves. These are transferable layout ideas; the native cache/SIMD
results are not IC measurements. [ART, ICDE 2013](https://db.in.tum.de/~leis/papers/ART.pdf)

The RSX implementation uses `RadixMap<V, const MAX_KEY: usize = 1024>` with unsigned
byte lexicographic ordering. Sparse capacities 4/16/64 and dense capacity 256
are an RSX variant, **not the original ART layout**. Sixteen prefix bytes are
inline; longer prefixes use an overflow allocation. Private tagged links encode
the initialized node extent, allowing one complete-node read after resource
admission. Values and their reference ledgers remain separate from routing.

This supports prefix/range operations without pretending that an arbitrary
`Codec` encoding preserves Rust `Ord`. Unsigned integer keys can use big-endian
bytes; signed numeric order needs an additional sign-bit normalization. UTF-8
byte ordering is not locale collation. An explicit terminal value distinguishes
empty keys, a key and its extension, and embedded zero bytes.

Binary compressed tries/crit-bit trees are a smaller-node alternative, but more
dependent nodes can touch more cold regions. The first experiment should compare
actual depth and touched regions, not equate fewer node bytes with faster reads.
ART's discussion of compressed tries and fanout supplies the relevant tradeoff;
[Langley's crit-bit implementation](https://github.com/agl/critbit/blob/master/critbit.w)
provides an explicit critical-bit branch representation.

Qualification: long shared prefixes diverging on either side of the inline
boundary; empty/prefix/binary keys; all 256 edges; capacity transitions and
alternating insert/remove at those transitions. The implementation keeps spare child
capacity on ordinary removal, avoiding immediate shrink/grow churn; unary-node
compression still removes redundant structure. A lower-bound or prefix cursor must prune
earlier subtrees before loading them; filtering a full traversal would defeat
the API's intended access pattern. Key-only misses/scans should not read values.

## HashMap/HashSet: bounded growth before global table tricks

| Source technique | Useful mechanism | RSX implication and limitation |
| --- | --- | --- |
| [Bagwell's hash-array mapped trie](https://lampwww.epfl.ch/papers/idealhashtrees.pdf) | Consume hash digits through compact branches; grow locally | Avoid a full-table rehash, but measure dependent directory reads and sparse-node space |
| [CHAMP, OOPSLA 2015](https://michael.steindorfer.name/publications/oopsla15.pdf) | Separate data and child occupancy bitmaps and pack their arrays | A later compact-node experiment; immutable path copying is unnecessary for IC atomic mutation |
| [Litwin's linear hashing, VLDB 1980](https://hackthology.com/pdfs/Litwin-1980-Linear_Hashing.pdf) | Split one bucket at a time using evolving address masks | Promising shallow lookup; an arbitrarily long overflow bucket still needs bounded/resumable splitting |
| [Fagin et al.'s extendible hashing, TODS 1979](https://research.ibm.com/publications/extendible-hashinga-fast-access-method-for-dynamic-files) | Directory plus locally split buckets | Flat directory doubling still moves global metadata; the paper's page-fault claim is not our Store/IC cost |
| [Abseil Swiss tables](https://abseil.io/about/design/swisstables) | Dense control bytes and short hash fingerprints filter candidates before equality | Borrow bucket-local filtering; global probing/resize and native SIMD speed are not automatically suitable |

[PostgreSQL's hash-index implementation](https://raw.githubusercontent.com/postgres/postgres/master/src/backend/access/hash/README)
is an authoritative example of incremental bucket growth, overflow handling and
split state. Its locking, WAL and crash recovery are not requirements for RSX.
Likewise, [Robin Hood displacement](https://cs.uwaterloo.ca/research/tr/1986/CS-86-14.pdf)
can improve probe distributions but may move
many entries; imposing a page boundary needs an explicit overflow/growth design,
not an assumption that all insertions stay within one page.

The implemented RSX hash trie uses a sixteen-way hashed directory. Each leaf has
at most sixteen **distinct full 64-bit hashes**, whose entries form exact-hash
collision chains. Splitting routes at most seventeen group descriptors including
the incoming group, through at most sixteen hash digits; it does not move their
payloads or rehash the full table. Equality still compares full decoded keys.
`HashSet<K>` reuses `HashMap<K, ()>`.

This bounds directory height and local split descriptors, **not collision-chain
length**: equal 64-bit hashes can have arbitrarily many unequal keys. Deliberate
collisions remain correct but linear in that group. A fixed noncryptographic
hash offers no collision-attack guarantee; a different explicit key projection
can be selected when an application needs one. This does not require another
runtime policy or a second transaction layer.

The implementation stores routing metadata separately from entries; an entry holds
header, key, value and references. Header, key and hit-value reads are separate.
That is a specific IC profiling target: stable header/key overlap can incur a
mapping charge before the value is reached. Combine safely bounded fixed-key
reads or pack small entries locally if the evidence supports it. Also measure
duplicate routing on insertion after a miss and sparse directory occupation.
These can dominate before any more elaborate hash-table algorithm helps.

## Persistent hashing is an explicit format contract

Rust documents that `DefaultHasher`'s algorithm is unspecified and that ordinary
`Hash` input streams are not portable or stable across compiler versions. Equal
keys must nevertheless hash equally. A stored hash index therefore needs both
a fixed algorithm and an equality-consistent, stable input projection.
[DefaultHasher](https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html),
[Hash](https://doc.rust-lang.org/std/hash/trait.Hash.html)

The integrated `StableHash` defaults to explicitly opted-in
canonical codec bytes and XXH64 seed zero. It is not a blanket implementation
for all codecs: equality can intentionally ignore encoded fields. Composite
projections frame child hashes so custom child equality remains respected.
`HASH_SCHEMA` participates in collection contracts; changing the projection or
algorithm requires rebuilding an installed index/filter. Compile-time contracts
do not prove user-written equality/hash semantics.

The implementation is checked against the
[XXH64 v0.8.3 specification](https://raw.githubusercontent.com/Cyan4973/xxHash/v0.8.3/doc/xxhash_spec.md).
The [reference receipt](../2026-10-17-new-collections/integration/hash-reference/receipt.json)
records 8,193 native differential cases for lengths 0 through 8,192 against the
official C implementation, including long-input boundaries. This is algorithm
evidence, not a substitute for wasm64 execution or custom-projection tests.

## BloomFilter: one split block, honest sizing and clearing

Parquet specifies a 32-byte split block: eight 32-bit lanes, one selected bit
per lane, fixed multiply/shift salts, upper hash bits selecting a block and lower
bits generating its masks. Jim Apple's paper studies this design and its native
implementation. RSX borrows the block construction; different key encoding and
seed mixing mean it is not a Parquet file-format implementation.
[Parquet specification](https://parquet.apache.org/docs/file-format/bloomfilter/),
[Apple, Split block Bloom filters](https://arxiv.org/abs/2101.01719)

Kirsch and Mitzenmacher show how two hashes can generate Bloom probes with
asymptotically equivalent false-positive performance under their assumptions.
That does not prove arbitrary finite blocked probes or poorly mixed inputs have
the same behavior. The fully specified split-block construction is a simpler
first choice than inventing a double-hash variation.
[Less hashing, same performance](https://www.eecs.harvard.edu/~michaelm/postscripts/rsa2008.pdf)

The RSX implementation fixes block count and seed at creation. Twelve bits per expected
item is a sizing default, not a promised false-positive rate or admission limit.
Exceeding the expected population remains valid and raises false positives.
Changing block count would change routing and lose memberships without replaying
keys; the filter does not retain those keys. There is no individual deletion.

Each block adds an eight-byte epoch. Clearing increments the filter epoch and
resets logical occupancy; old blocks read as empty and are reused on insertion.
This is constant-work **logical clearing with retained physical capacity**, not
constant-work physical disposal. Epoch exhaustion must reject before wrapping.
Sparse radix-32 directory pages avoid eagerly initializing the whole capacity,
but add dependent reads; eight epoch bytes also add 25% to raw bit-block space.
Compare this with directly indexed segments if directory traversal dominates.

Seed mixing does not repair collisions already present in the input hash.
Measure no false negatives and empirical false positives using independent
absent probes, sequential/structured/random inputs, and populations at half,
equal to and twice expected capacity. Report sample sizes and actual allocated
bytes, not only bit capacity. Reopen and logical-clear/reuse tests must preserve
these semantics. `insert` reports changed bits, not exact first insertion.

## Measurements that can select the next change

For both backings, record 100/10,000/100,000-entry construction; single hit/miss
and insertion into committed 100,000-entry state; replacement, deletion and
churn; key-only versus value-returning scans; bounded clearing and reclamation.
Separate one cold canister call from a batch sharing its access history. Include
large/variable values and reference-bearing values, not only scalar entries.

Trace directory, node, key, value and ownership/allocator work separately. Count
requested bytes, logical reads/writes, physical tracked-region footprints and
stable source-page overlap. Bloom needs absent-probe/FPR rows; Radix needs prefix
and lower-bound rows; Hash needs deliberate full-hash collisions and local split
boundaries. Acceptance requires actual instructions and memory behavior, plus
ownership, stale-cursor and rollback tests through the normal Store interface.

The common recommendation is compact typed routing, initialized private nodes,
separate expensive payloads, local growth, and no redundant admission per
descendant. No source above justifies adding a journal, GC, concurrency protocol,
global rehash requirement or privileged built-in collection access.

The IC-target reviewer checked the target-specific claims in this note. Read-only
source review confirmed the Radix cursor prunes earlier subtrees before loading
them, and Bloom's checked epoch clear retains allocations. Hash header/key read
splitting was reported to its implementer for measurement. These reviews do not
replace the implementation agents' tests or integrated PocketIC qualification.
