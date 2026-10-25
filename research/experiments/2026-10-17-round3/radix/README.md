# Radix small-value pooling candidate

Baseline: commit `1f0076f`, accepted benchmark `022339`. This is an isolated
candidate; production files and heavy builds are owned by central measurement.

The benchmark's scalar Radix values currently each use an ordinary allocation:
16 initialized bytes (eight-byte value header plus `u64`) occupy the allocator's
256-byte minimum. Its 100,000-record map consequently has 100,000 ordinary value
blocks as well as its private radix nodes. Key-only and value traversal differ
substantially, but that difference also includes decoding and output work; it is
not an attribution of all excess instructions to allocation admission.

This patch changes only value allocation and access. It preserves the compressed
adaptive radix routing, child capacities, node header size, reference ledger,
public API, immutable capability and cursor revision rules. The Radix format
changes to `_0002`; there is no compatibility reader for `_0001`.

A value's existing sixteen-byte slot now contains `ValueRef { location, detail }`:

- Low location bit zero: ordinary `BlockId` offset and complete incarnation.
- Low location bit one: private pool address and actual encoded byte length.

Both public allocator alignment contracts are checked at compile time. Values
whose complete encoding is at most 2048 bytes use private size classes 64, 128,
256, 512, 1024 or 2048. Larger values retain ordinary allocation. Power-of-two
classes avoid creating a pool class for every short variable encoding. The
existing Store pool owns and reclaims all slots; no Radix-specific Store path or
new allocator is added.

A scalar value now occupies a 64-byte slot and can share a pool slab with 64-byte
leaf nodes. The full slot is initialized by `alloc_private`; its descriptor keeps
the actual encoding length. Reads request only that prefix through the public
private-descendant API after resource admission and trusted structural descent,
or the cursor's current resource/revision proof. Padding never reaches codecs.
Large ordinary values retain their existing checked read and generation checks.

Every replacement still allocates a new payload, retains its new reference
occurrences, publishes through the existing mutation path and releases the old
payload/reference occurrences. Growth and shrink may cross pool classes or the
ordinary boundary. This first candidate does not add in-place replacement or
change radix insertion algorithms; those would need separate measurements.

The approach uses established fixed-size allocation reasoning rather than a new
allocator design; [Bonwick's slab allocator paper](https://www.usenix.org/conference/usenix-summer-1994-technical-conference/slab-allocator-object-caching-kernel)
is a primary reference for reuse through fixed object caches. Our classes and
persistence/ownership rules are specific to Store.

IC caveat: denser packing changes which adjacent reads overlap an OS 4 KiB page
and which physical 64 KiB tracking regions become accessed or dirty. A stable
single-point improvement does not establish the same traversal improvement.
The IC advisor is reviewing both placements and the final evidence.

Qualification plan:

- Existing Radix, scoped Radix, conversion and compile-contract tests.
- Exact class boundaries and ordinary fallback, including reference-bearing
  payloads, reopen, movement, disposal and rollback after persistent mutation.
- Both placements, all Radix benchmark functions at 100, 10000 and 100000 keys.
- Compare `contains` with `get`, keys with value/full scans, single insert,
  replacement, removal, bounded clear, population and committed memory.
- Actual Wasm lifecycle and rollback qualification before accepting the candidate.

Status: the complete two-file patch passed independent source review, including
all four supplemental test sources. Execution qualification and performance
measurement remain pending. `manifest.json` pins the exact source/test hashes and
`candidate.patch` (SHA-256 `0d57fefcd30d05394233cc412c774289347662434fc4043d9445d59c860e8cb3`).
The manifest status records its pre-review freeze; this paragraph records the
subsequent source approval without rewriting that frozen evidence.

## Standalone scalar screen

The [matched screen](../../../archive/artifacts/2026-10-17-round3/radix-pooled-values/report.md)
records 40 passing native executions and 306 measured cases: 284 improve,
18 remain unchanged and four retained 100-entry replacement cases regress by
at most 0.510% body instructions. This is one exploratory candidate trial per
case against the three-trial baseline, not the final combined qualification.

At 100000 keys, committed allocated bytes fall from 33853952 to 14860800.
Single-hit get improves by less than 1%; full value traversal improves much more.
This distinction matters: packing and private admission do not eliminate the
remaining fixed IC access costs.

Before final acceptance, measurement is screening variable encoded widths. In
particular, a 2048-byte pool stride fits one slot per 4096-byte backing slab, while
an ordinary 1025-byte payload plus 64-byte allocation header fits a 2048-byte block.
The encoded 1025..1984 range can therefore lose capacity despite scalar wins.
Exact 2048/2049 controls alone miss that geometry. Instruction effects need both
backings measured: a larger stride may also keep separate stable reads on
separate 4 KiB source pages. The cutoff remains 2048 until those results arrive.

## Next investigation after this round

Source inspection confirms that value-only iteration still materializes an owned
key and immediately discards it. `RadixValues::try_next` delegates to the ordinary
entry iterator and maps `(_, value)` to `value`; `RadixCursor::next_payload` clones
`self.key` before returning every terminal entry. That is one unnecessary owned
key allocation/copy per selected value, including the scalar full-value workload.
The current patch intentionally leaves this path unchanged.

A narrow follow-up can separate advancing to a terminal payload from creating an
owned result key. Entries and key streams would clone only when their public
result needs a key; value streams could decode the selected payload directly.
Prefix/range value streams still need the cursor's working key for bounds, but
need not clone that key into a discarded result. A callback/lending API is a
separate possible extension, not required for this first internal improvement.
Node loading also constructs owned prefix/child vectors for cursor frames; this
is another possible traversal cost, not a measured attribution yet.

Metadata is not reread once per element on the measured immutable scoped stream:
`RadixIter::try_next` uses the sealed immutable capability and calls
`next_admitted`. Mutable scoped streams and public raw cursor steps instead call
`check`, which obtains current typed metadata and checks revision. The Store
metadata cache currently clones the scalar `ResourceMeta` snapshot for that
operation, but the cached descriptor itself need not be cloned on this path.
That cost must not be attributed to the immutable full-scan measurement. Retain
revision/liveness checks for mutable streams; profile their separate workload
before proposing a narrower generic metadata projection.

A separate future point-read experiment could inline compiled fixed-size,
reference-free values of at most 16 bytes in the existing sixteen-byte value
field, using presently unused header flag bytes to distinguish presence/layout.
This would preserve node size and avoid a separate selected payload allocation
and read. It would require a new persistent format and dedicated boundary,
ownership and IC measurements; the current candidate does not implement it.
Unlike the iterator key-copy change, this hypothesis targets the remaining
selected-value read itself. The present measurements do not establish its gain.
