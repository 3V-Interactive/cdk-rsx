# Hash routing and node allocation experiments

These experiments start with two independent candidates against commit
`1f0076f4e40a2863da31446490a54646f12af445`, compared with benchmark run `022339`.
Neither patch is an accepted performance result. Both passed source review;
native tests and IC measurements belong to the coordinated measurement lane.
A later optional combination and one additional 64-group geometry candidate
also passed source review and remain unaccepted pending measurement.
Each directory contains one complete source overlay, its exact baseline patch,
and a hash manifest. Apply a candidate to its stated base, not on top of the
other candidate.

The baseline 100,000-entry ordinal workload uses 53,766 fixed 392-byte Hash
nodes plus 100,000 64-byte entries, with about 28.65 MB of allocated memory.
Its single get costs 430,708 instructions in retained placement and 275,782 in
stable placement. Stable contains costs 195,310. These observations motivate
two separate hypotheses: oversized sparse nodes waste space and bytes, while
repeated routing decoding and entry reads add work. The roughly 80,000
instruction get/contains difference alone does not prove either mechanism.

## Candidate A: adaptive private node capacity

[`layout/candidate.patch`](layout/candidate.patch) keeps the checked root at
392 bytes and gives private children a few geometric capacities:

| Private node | Initialized bytes | Pool stride |
| --- | ---: | ---: |
| Leaf, capacity 2 hash groups | 56 | 64 |
| Leaf, capacity 4 | 104 | 104 |
| Leaf, capacity 8 | 200 | 200 |
| Leaf, capacity 16 | 392 | 392 |
| Branch, 16 child links | 136 | 136 |

An aligned private address carries the capacity tag in its low three bits.
The public Store alignment constant establishes available tag bits at compile
time. Reads, writes and frees remove the tag; reads request only the initialized
extent. On growth, the collection allocates the next capacity, publishes its
parent link, then frees the old slot. The immediate parent is captured during
the existing insertion traversal. There is no second path search, callback
between capture and publication, or new Store privilege.

The ordinary root remains fixed because its checked allocation is also the
resource root. Leaves retain spare capacity after removal; empty subtrees still
prune. Geometric growth avoids reallocating for every inserted group. The
collection format changes, with no legacy reader or migration for this
unreleased prototype. Reference ownership, entry layout, hash identity,
collision handling and revision checks remain unchanged.

This is capacity adaptation inspired by the small representation family in
[Adaptive Radix Trees](https://db.in.tum.de/~leis/papers/ART.pdf), applied to our
existing hash trie. It does not implement ART or assume its native CPU results
transfer to the IC. CHAMP's compressed bitmap representation is a possible
later alternative, but changing mutable arity introduces its own allocation
costs; see [the CHAMP paper](https://michael.steindorfer.name/publications/oopsla15.pdf).

The tests deliberately drive private leaves through 2/4/8/16 capacities and
leaf-to-branch replacement, first with the checked root as parent and then
with a private parent. Every transition checks cursor invalidation, reopens
the Store, verifies all survivors and reference counts, then exercises bounded
clear and reuse. A second case varies byte-key lengths and value widths up to
3,000 bytes. Both placements are covered.

Smaller nodes should reduce memory and copies. They can also increase growth
relocation and share more 4 KiB source pages. On the IC's stable-memory read
path that sharing may promote a tracking-region mapping, so fewer bytes do
not guarantee fewer instructions. Extra pool classes also retain some slab
slack. These are measurement questions, not accepted tradeoffs.

## Candidate B: borrowed point routing and fixed entry read fusion

[`reads/candidate.patch`](reads/candidate.patch) preserves every persisted byte
and format. Point operations borrow node bytes to select one child or matching
full-hash group. They do not allocate a leaf `Vec` or decode all branch links.
The result is an owned link; the node borrow ends before reading an entry.
Mutation and cursor traversal continue to use the existing decoded nodes.

For fixed-width keys and values whose header/key/value prefix is at most
256 bytes, get reads that exact initialized prefix once. It decodes the value
only after key equality succeeds. The writer already proves the declared fixed
widths when encoding. Large or variable values retain the selected-value read
path; capacity slack and reference ledgers are never copied speculatively.
Contains reads only header and key. Distinct full-hash misses do not touch
entries; unequal keys sharing the exact hash may copy the small value prefix
on get but do not decode it.

Tests use an exact-hash collision chain containing a value whose decoder fails,
proving that unrelated values are not decoded. They also cover zero-width
types, reference-bearing fixed values, large fixed-value fallback, reopen and
both placements. No reference counts change during reads.

The IC hypothesis is that fusing header/key/value can avoid promoting a stable
mapping on a second overlapping read. Its benefit depends on preceding reads
and page placement. Borrowed routing also changes Rust scratch/heap work.
This candidate leaves persistent layout and allocation unchanged so its effect can be
distinguished from the adaptive layout.

## Measurement and acceptance

The planned first screen runs the unchanged complete HashMap and HashSet
catalogs at 100, 10,000 and 100,000 entries in both placements: 12 cohorts,
522 cases, one trial against `022339`'s three-trial medians. The measurement
lane first runs meaningful native tests, pins source and final Wasm artifacts,
then records whole-body instructions and memory. A favorable screen still
needs repeated confirmation and IC boundary qualification.

Judge point hits/misses, contains, partition-boundary insert, batch locality,
overwrite, iteration, clear and memory together. A lookup win cannot conceal
an unacceptable mutation regression. Exact 64-bit hash collisions retain
linear chain cost; neither candidate changes that contract.

If both candidates survive independently, their merge needs another review:
the borrowed node callback must use the adaptive tag's masked address and
initialized extent, and the borrowed leaf count must fit that extent. Applying
both overlapping patches mechanically is insufficient.

An optional [combined overlay](combined/README.md) prepares that reviewed merge
without changing either standalone candidate. It remains unaccepted until
individual screens and combined qualification justify it.

## Additional geometry experiment

The directory fanout and leaf group threshold need not both be 16. A separate
[64-group adaptive candidate](geometry64/README.md) now tests that idea, without
lean point reads. It retains 16-way routing, adds capacities 32 and 64 and uses
a 1,544-byte checked root. It may avoid sparse subtrees at 10,000 and 100,000
entries, at the cost of larger scans, writes and root reads. This is the final
additional geometry candidate in this round; it remains isolated from the
earlier freezes and must pass the same mixed-workload gate.
