# Final geometry screen: 64 groups per leaf

This independent candidate is based on the frozen adaptive-layout source and
the same `1f0076f` benchmark baseline. It keeps 16-way routing but separates
that fanout from the leaf's maximum of 64 distinct full-hash groups. It does
not include borrowed point routing or fixed-value read fusion. It is an
unaccepted experiment; no new application configuration or legacy reader is
introduced.

Tags 0 through 5 select capacities 2, 4, 8, 16, 32 and 64. Tag 7 identifies
the 136-byte private branch; tag 6 is invalid. The two larger leaf extents are
776 and 1,544 bytes. The checked ordinary root grows to 1,544 bytes so it can
hold a full root leaf. It stays that size after becoming a branch. This root
cost is part of the experiment, including for small collections.

Uniformly distributed hashes produce about 24.4 groups per depth-three prefix
at 100,000 entries, and about 39.1 per depth-two prefix at 10,000. A 64-group
threshold may avoid many sparse subtrees and their dependent memory reads.
It also scans/copies larger leaf vectors, writes larger prefixes, grows through
more capacity classes and may span or revisit stable source pages. The IC's
first-read copy shortcut requires every source page covered by the read to be
new, so a larger initialized extent can lose that shortcut. These are reasons
to measure the complete unchanged catalog, not predicted wins.

The structural mutation still moves only hash-group links. A split handles at
most 65 distinct groups at that node; shared prefixes can create a bounded
directory path, and exact-hash chains retain their separate linear cost.
Entry allocation, reference ledgers, revision checks and owner admission are
unchanged. The prototype format changes to identify the different geometry.

The transition test starts with 64 keys whose identity hashes populate prefix
zero only once. It grows that child through every capacity and splits it,
then repeats growth under the resulting private branch. Its 191 distinct keys
exercise both parent publication paths. At each insertion the test checks
stale cursors, reopens storage, verifies every surviving value and inbound
reference count, and finally clears one entry per step and reuses freed slots.
The existing varied-byte-key and variable-value test remains included.

`candidate.patch` is the complete baseline delta;
`geometry-from-layout.patch` isolates this geometry change from the reviewed
16-group adaptive candidate. The manifest pins both. The ordinary catalog's
existing partition-boundary key was chosen for the old 16-group layout and
must not be described as a guaranteed split under this geometry. If selected,
the IC qualification lane must use a deliberate 64-to-65 group boundary probe.

`shape-model.py` independently groups the frozen ordinal hashes by nibble. Its
analytical counts include the root and exclude allocator overhead and entries:

| Entries | Nodes, capacity 16 | Nodes, capacity 64 | Mean leaf depth, 16 → 64 |
| --- | ---: | ---: | ---: |
| 100 | 17 | 17 | 1 → 1 |
| 10,000 | 4,010 | 273 | 3 → 2 |
| 100,000 | 53,767 | 4,369 | 3.9713 → 3 |

The 100,000-entry capacity-16 model matches the observed 53,766 private nodes
plus the root. This explains the candidate's mechanism without predicting
instruction savings: its larger leaf scans, copies and root remain real costs.
The script emits its reproducible counts in `shape-model.json`; it performs no
Store operations and is not a substitute for either native tests or IC timing.
