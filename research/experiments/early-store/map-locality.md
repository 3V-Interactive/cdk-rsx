# Interleaved map insertion and read locality

Three maps receiving alternating inserts A, B, C raise two independent concerns:
which bytes a lookup requests, and which memory regions contain those bytes.
Our kernel can address both without assigning a library memory slot per map.
This note records the original grouping rationale; current behavior is defined by
[Map](../crates/cdk-rsx-collections/src/map.rs),
[placement](../crates/cdk-rsx-store/src/storage/placement.rs) and
[the whitepaper](../design/kernel.md). Historical benchmark results retain their
own source fingerprints.

## Baseline and selected implementation

The original V1 shared global buddy free lists for every collection. Each lookup
followed only its map's tree, but A/B/C nodes could be physically interleaved.
Leaves stored keys beside values, so reading a bounded leaf also copied values
that key comparisons did not need. Logical ownership checks did not provide
placement affinity or payload-independent requested byte counts.

The current Map separates bounded leaf key indexes from packed payload slabs. Entries
store payload offsets and lengths. Misses, membership tests and key cursors read
no slab bytes. A successful get requests only the selected encoded value;
mutation and structural rebalancing can rewrite bounded affected slabs. Packing
small values avoids a minimum allocator block per scalar.

Collections may request resource-owned allocation groups. New empty maps have
only their descriptor. The selected Map policy keeps never-promoted compact maps in the shared
pool and introduces index/payload groups on tree promotion. Growing groups
refill at 1, 4, 16 and 64 KiB, with larger individual allocations allowed. Groups
share the global allocator but keep their free fragments and compatible
coalescing local until trimmed or reclaimed. This is not a permanent equal
partition of available memory.

Previously promoted maps can retain their groups after emptying and reuse them
on refill; returning to a small entry count does not discard all group controls.

The initial grouped implementation reserved groups on the first insertion.
Measuring 1,000 eight-entry maps exposed disproportionate reservation overhead;
delaying grouping until tree promotion addresses that evidence. Index/payload
separation applies to compact maps too, so this policy changes placement without
requiring membership checks to copy values again.

Group handles carry the qualified resource identity at runtime. Persisted local
group words are reconstructed in that resource's context. A foreign group cannot
silently identify a local group with matching physical offsets.

## What locality does and does not mean

An A lookup follows A's root and child block handles, plus kernel validation
metadata. It never walks B/C's entries. Small unrelated allocations may still
share an operating-system page or a larger mapping region. A successful selected
byte read may therefore cause the platform to map bytes that were not requested.
The kernel cannot equate byte-range isolation with zero physical amplification.

Separate indices and values also trade compact co-location for less unwanted
payload traffic. A workload touching all maps and their values can prefer shared
placement; one-map key traversal can prefer grouped indexes. Neither policy is
universally faster. Look at per-operation region counts, region unions, bytes,
allocation overhead and reuse together.

The 64-KiB Wasm growth unit is distinct from 4-KiB OS pages and the replica's
mapping behavior. Region intersections in a native harness are layout metrics,
not actual IC faults or disk reads. See [IC execution research](../design/research/ic-execution.md).

## Evidence and reproduction

[The locality tests](../crates/cdk-rsx-collections/tests/map_locality.rs) discover the actual stored payload locations and trace
backing reads. Compact and multi-leaf tests verify selected values, misses,
membership, range bounds, key-only traversal and cursor continuation after
reopen. [Map tests](../crates/cdk-rsx-collections/tests/map.rs) cover reference ledgers through splits, replacements,
merges and zero-byte encoded values.

The [locality benchmark](../benchmarks/run-locality.sh) alternates insertion into
three 4,096-key maps, then runs one-map and mixed-map accesses. Identical keys with
16- and 1,024-byte values separate index traffic from payload traffic. A shared
placement baseline uses the same map representation. The harness attributes
exact requested bytes to metadata, index and payload, and computes distinct
4-KiB/64-KiB regions without calling them observed faults. Published result
artifacts, including source fingerprints, are linked from the benchmark report.

Sources: [map implementation](../crates/cdk-rsx-collections/src/map.rs),
[placement implementation](../crates/cdk-rsx-store/src/storage/placement.rs),
[identity and upgrade design](../design/automatic-locality.md).
