# Hash construction and conversion research

Baseline SDK: `1eadee26811bbee62521ae24abee52154adda695`.

[Bagwell, Ideal Hash Trees](https://lampwww.epfl.ch/papers/idealhashtrees.pdf)
routes entries by successive hash prefixes and describes local splitting and
allocation effects. It supports grouping by the directory's existing hash bits;
it does not require changing this implementation's geometry. Its historical CPU
measurements are not evidence for IC instruction costs.

[Steindorfer/Vinju, OOPSLA 2015](https://michael.steindorfer.name/publications/oopsla15.pdf)
shows that traversal, data/node placement and allocation matter for hash tries.
Changing the ordinary representation here would broaden the risk and is outside
this lane's initial design: keep the compiled sixteen-way directory, 32-group
leaves, 776-byte nodes and inline/external entry policies.

[Scala parallel HashMap combiner source](https://github.com/scala/scala-parallel-collections/blob/main/core/src/main/scala/scala/collection/parallel/immutable/ParHashMap.scala)
partitions inputs by root hash bits and constructs subtries within those buckets.
Its whole-input buffers and parallel runtime do not meet this task's bounded
transient-memory requirement. Adapt the grouping principle to a fixed input
window and use existing source hash-prefix traversal; do not sort or collect a
100k source. Exact fetched source/PDF byte hashes are in
`evidence/primary-sources.json`.

## Baseline source cost

`HashMapConversion::next` decodes a cursor key. `read` then calls `source.get`,
rehashing that key, rereading its directory and testing equality before reading
the value. `insert` calls `target.contains_key`, then `target.put`; both hash and
route again. Source cursor stepping also reacquires metadata/revision each entry.
The source is frozen during a conversion session, so a private located-entry
capability and one admitted traversal can remove those repeated reads. Persisted
continuations must remain logical keys; private addresses stay session-local.

Scoped `HashMap::extend` and `HashSet::extend` currently perform single inserts
while advancing input outside the Store borrow. Preserve that streaming/reentry
contract. An owned-array batch can hold one writer while preserving ordinary insertion
order and Eq duplicate semantics without exposing callback reentry.

## Rejected grouped design

- Add a private frozen scan using existing natural hash-prefix traversal. Keep a
  located payload and stored hash rather than rerouting a just-visited key.
- Stage at most 64 converted entries. Partition only that window by the current
  node's nibble, visit each selected existing node once and publish each changed
  leaf/branch once. Ordinary point operations and persistent layout stay intact.
- Conversion knows its frozen source keys are unique, so it may use saved hashes
  and skip a destination duplicate lookup. Replay reconstructs from logical keys;
  every bounded return flushes staged output before persisting progress.
- Public `extend_batch` takes an owned array with a compile-time maximum of 64,
  preserving first stored equal-key representatives and last Map values. HashSet
  skips duplicate mutation and shares the grouping engine.
- Retain/release ordinary reference ledgers and allocate fresh owner-bound slots.
  Source-preserving conversion cannot hand source private-pool slots to another
  owner, and regular Map allocation-group transfer is inapplicable.

Native memory/hash/codec counters profile path changes only. The initial grouped
implementation passed correctness but failed actual IC later-operation gates.
Keeping node geometry and final resource totals did not preserve allocation
history or the pages accessed by ordinary operations. Narrow writes and static
profile fallbacks did not qualify the general grouped path. Source patches and
all emitted measurements are preserved under `evidence/`.

## Selected implementation

`1c4f90aae6c602d7cf6060ce4b9767a3b799ab2b` removes grouped construction
entirely. A private session admits the frozen source once and returns its located
entry; decoding its selected value does not reroute or hash the key again. A
logical key still persists across bounded conversion turns, and active replay
uses the ordinary source lookup. Target writes use the existing `put` in original
cursor order without the redundant `contains_key`: the fresh key-preserving
source protocol already establishes uniqueness. No private address survives a
session, no source-pool ownership moves, and ordinary operations gain no new
metadata, policy or check.

Public `extend_batch` owns at most 64 entries before the scoped writer borrow,
then calls existing inserts in input order. It amortizes scoped borrowing only;
it promises no grouped traversal, hashing reduction or changed geometry. The
Map preserves its first equal representative and last supplied value; the Set
preserves duplicate no-op behavior. Larger streams retain their existing input
callback contract.

Acceptance requires complete IC conversion/build costs and later operations.
The final gate reruns the exact baseline and candidate artifacts under one
frozen typed-client binary, across eight disjoint cohort shards. Raw page
tracking steps, charged-cycle intervals and allocation/backing measures remain
separate; no normalized instruction counts are accepted.
