# Encoded ordered-map leaf operations

Isolated candidate against `0ad1dd5d2ebc913f440fab974686982b75f28477` and the
accepted `045958` benchmark. The manifest freezes source and tests. It has not
been built or measured by the author. Canonical source and targets belong to
the measurement lane.

The current source release is `candidate-v2.patch` with `manifest-v2.json`.
It adds only an explicit closure Result annotation to the original frozen
candidate, avoiding ambiguous error inference. The original patch and manifest
remain available as immutable review evidence; the algorithm and tests match.
Independent source/test review passed for exact v2 patch
`56ae3c3a3736a637c05ef98e2df8a032c5873490f1a34c613d219263681d3f1d`.
Native execution, performance and actual-Wasm qualification remain pending.

## Source finding and selected change

Fixed-width branch separators already remain encoded. Leaf lookup still parses
each preceding key's metadata sequentially. Leaf insertion constructs an owned
`K` and `EncodedBytes` for every entry, searches that vector, and serializes the
leaf again, even when the existing index and fixed-value slab have room.

This candidate keeps fixed-key searches and fitting fixed, reference-free
inserts in their encoded leaf representation. A compiled `12 + key_width`
stride permits binary search through `Codec::compare_encoded`, preserving Rust
`Ord`, including reverse/custom order and ordering-equivalent representations.
`get_key_value` decodes only the selected stored representative. Misses and
key-only lookups do not request value bytes. Variable-key lookup retains its
linear parser.

For insertion or replacement, a statically selected profile requires both key
and value to have fixed widths and zero reference depth. The operation copies
one bounded index into an owned byte vector, moves its suffix for a new key,
and writes the new key record and selected/free value slot. Existing slot
offsets are preserved, including holes and offsets that differ from key order.
Zero-width values use only the index, covering Set. The insertion observer now
receives the payload it actually needs: `swap` reads the selected old value
before publication; `put` and `insert` do not decode old keys or values.

Full-leaf insertion, insufficient slab capacity, variable encodings and
reference-bearing mutation continue through the existing general algorithm.
These are the remaining cases of one implementation, not compatibility paths.
Fallback occurs before any persistent write. Split, merging, clear, ownership,
payload-ledger accounting, Store APIs and public collection APIs are unchanged.
The existing physical format, allocation geometry and initialized extents remain
unchanged, so no format migration or duplicate representation is introduced.

The inspected mo:fast generator similarly searches an existing fixed-capacity
entry array and shifts its entry suffix without decoding other key/value
objects. RSX applies that principle to its encoded index and existing separate
payload slots; this is not a claim that it has Motoko's object representation
or measured cost.

## Bounds and lifetime proof

The compiled codec contract validates fixed widths against maximum bounds.
Runtime count and used-extent checks remain. A fitting new index stays within
the compiled leaf capacity; compact roots promote in `put_inner` before they
outgrow their reserve. Existing stored slot offsets were emitted by the leaf
writers. Free-slot selection uses the saved exact slab capacity and checks the
slot bitmap shift; selected replacement ranges must fit that capacity.

The borrowed node callback returns only owned bytes and scalar positions, so
no backing slice survives the subsequent writes. Reference-free selection
removes no ownership work from reference-bearing cases. All persistent writes
use the same public Store author interface and publish the resource revision;
saved cursors therefore retain their existing invalidation contract.

## Tests and measurement gate

New tests cover non-Clone custom reverse-ordered keys whose fixed width is
smaller than their maximum bound, alternate equal-key representations,
key/value decoder counts, full-leaf replacement, compact promotion, holes,
slot reuse, exact survivor values, split fallback, large fixed-value slab
growth, Set's zero-width values, zero-width keys, stale cursors and reopening.
They run against both placements. Existing `map_slots`, `map_packed_branches`,
Map topology/bulk/navigation tests and scoped Map/Set/NodeStore tests cover
reference-bearing and variable fallbacks and the ordinary public access model.

The requested screen uses every Map, Set and NodeStore operation at 100,
10,000 and 100,000 entries in both placements, with the unchanged harness.
Cold single insertion/find, batch finds, all scan/clear controls and the
previous NodeStore 10k residuals stay visible. Decoder counters establish
avoided work, not an IC instruction ratio. The IC advisor notes that retained
borrowed search can touch fewer source bytes, while stable copies retain the
requested extent; changed temporary allocations can also shift later heap
access history despite unchanged persistent geometry. Whole-body/inner
measurements, memory controls and actual-Wasm qualification decide acceptance.

## Separate findings, not bundled changes

Read-only comparison of archived NodeStore Wasm from `041451` and `045958`
found unchanged instruction sequences in the main insertion, node decoding and
scan loops, apart from relocated data constants. The Write Map get/put path
changed from descriptor-field to metadata access. The earlier 10k residuals
remain unattributed; this does not establish an extra traversal or an 80k
mapping event. The shared-access lane received this finding.

The archived baseline also leaves the small `Decoder::take/u16/u32` helpers
out of line, repeatedly updating decoder state and an indirect Result buffer.
Inlining those helpers is a separate possible experiment. This patch does not
include it, add a cache, or revisit the rejected pooled/adaptive node layouts.
