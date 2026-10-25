# Radix mutation descent and terminal writes

Baseline: `80b18c3`. The isolated candidate is
[round8/radix](../2026-10-17-round8/radix), with its exact source and
focused-test hashes in the [successor manifest](../2026-10-17-round8/radix/successor/manifest.json).
The patch changes no persisted format, object/wire selection, allocation policy,
public API or root ownership convention. The original `70fee65b…` patch passed
independent source and focused-test review. Its test-only successor `30d1ba28…`
corrects the explicitly intended byte-array type; production source is identical.
The successor passed all 40 focused native tests and the 306-case actual-IC screen
`140600`. It is provisionally selected; final combined-build qualification and
emitted-code review are separate gates.

## Avoided work

Previously, insert and remove decoded every visited node into an owned prefix
vector and child vector. A dense ancestor copied all live children even when the
operation only followed one edge. A terminal overwrite then encoded and wrote
the entire node, although only its presence and sixteen-byte value field changed.
That node can be 2112 bytes wide.

The candidate reads each visited node once and returns one of four owned results:
a child link plus parent-slot information, a terminal value descriptor, a complete
node for a structural edit, or absence. Prefix comparison uses the lent inline
bytes and overflow bytes. No collection-owned prefix or child vector is created
for an ordinary descent or terminal update. The backing's existing scratch and
metadata mechanisms still operate; this is not a claim of zero transient
allocation throughout Store.

Structural edits materialize a node directly from the same read callback. They
do not first route and then reread that node. Overflow prefixes retain their
existing one additional checked allocation read. Splits, new child insertion,
leaf deletion and unary compression keep the established repair algorithms.
The ordinary query route is unchanged. The owned decoder used by cursors retains
its prior allocation order when factored into the shared materializer.

Dense descent records the selected edge byte and physical child-slot offset. It
does not scan earlier children merely to compute a sorted-vector index. The
sorted index is derived only if an actual child removal later materializes that
ancestor. Sparse nodes retain their existing sorted slot index. The parent record
remains 32 bytes, and its authority is still limited to the same exclusive write
traversal. Descendant edits cannot move a live ancestor or change its slot layout.

## Terminal publication

A terminal write replaces bytes 4 through 23: the presence flag, three already
reserved zero bytes and the sixteen-byte inline value or external descriptor.
Prefix length, child count, overflow identity, inline prefix and child routing
bytes remain untouched. This is a 20-byte write instead of re-encoding the whole
node. Zero-width/all-zero object values still use the separate presence flag.

Removing a terminal with at least two children uses the same narrow write to
clear its presence. The node still branches, so it needs neither deletion nor
unary compression. Removing a leaf or unary terminal continues through structural
repair. Root/length publication and normal resource revisions still invalidate
cursors; an overwrite does not silently become an untracked write.

The old value is never decoded merely to overwrite or remove it. External values
keep their saved reference ledger and existing allocation/free paths. Replacement
encoding happens before mutation; new references are retained and the new payload
allocated before old references are released. Every lent byte slice has ended
before any write or release. Failure after mutation traps and relies on IC
rollback, with no local undo layer.

This candidate does not reuse a located terminal across `swap` or `edit`. That
would be a separate change and measurement.

## Qualification

The new three-test fixture covers root and internal terminals at every node
capacity, zero-width and all sixteen object bytes, long overflow prefixes,
subsequent compression/reuse, external pooled/ordinary resizing with duplicated
references and an intentionally failing decoder, stale cursors and whole-message
rollback. Existing object-profile, parent-link, upgrade and 4096-depth tests remain
included in the passing native gate.
The existing actual-IC fixtures already cover dense edge 254 replacement and
collapse, long prefixes and 4096-byte keys, reference-bearing resize, late-trap
rollback, explicit derived-record conversion and populated KEEP upgrades. The
qualification audit found no need to add another Radix fixture for this change.

The unchanged-source native
[diagnostic](../2026-10-17-round8/radix/diagnostic/radix_mutation_diagnostic.rs)
uses a dense 65-child node and a 97-byte prefix. Twelve cases cover both placements,
root/internal location and overwrite/terminal insertion/terminal removal. It
records successful backing requests and byte counts before logical checks, plus
before/after memory statistics. Those are traffic measurements, not IC instruction
counts or physical page faults.

The measurement lane owns all builds and the complete Radix API screen, including
the fixed 32-key prefix/range corpus. A smaller write does not avoid a dirty-region
charge if that region still receives a write. Expected savings here are reduced
collection decoding, copying, temporary vectors and output bytes; their instruction
effect is measured below. Exact attribution to transient allocation or memory
regions still requires separate evidence.

## Native diagnostic and fixture correction

The same twelve-case diagnostic passed against baseline and candidate, including
complete-map/reopen checks. Each selected dense terminal write fell from 2112 to
20 bytes. All other request counters and all thirteen allocation-statistic fields
were unchanged. Retained total requested write bytes fell from 2128 to 36 for
overwrite, and from 2168 to 76 for terminal insertion/removal. Stable placement
changed its selected-backing write from 2112 to 20 bytes; retained metadata traffic
stayed unchanged. These counters do not measure transient allocation, IC region
charges or instructions. Exact receipts are in
[radix-diagnostic](../../archive/artifacts/2026-10-17-round8/radix-diagnostic).

The first product native run passed 25 prior tests and two new tests, but the
remaining fixture's slot-count assertion exposed a test type-inference error.
Its generic `[0; 16]` closure inferred `[i32; 16]`: a 64-byte object using an
external value slot. A two-child root therefore had three structural slots plus
two value slots before adding the missing terminal, and correctly gained a sixth
slot. The successor explicitly instantiates `terminal_shapes::<[u8; 16]>`, the
intended inline sixteen-byte profile. All four allocation assertions, exact
contents/reopen checks, reference counts and rollback checks remain unchanged.
The original failing source and execution receipt are retained as provenance,
not as an alternate implementation.

## Matched ordinary-IC screen

The unchanged benchmark catalog ran 306 cases over both placements and sizes
100, 10,000 and 100,000. The candidate has one exploratory trial per case against
three `114639` control trials: 206 body/inner improvements, 90 ties and 10 losses.
All 18,360 compared committed-memory metric observations tie. This does not
establish repeatability, transient peak memory or allocator traffic.

At 100,000 entries, measured method-body instruction totals are:

| Operation | Retained control → candidate | Change | Stable control → candidate | Change |
| --- | ---: | ---: | ---: | ---: |
| Populate | 7,096,466,167 → 5,288,113,888 | −25.48% | 7,498,072,736 → 5,689,719,862 | −24.12% |
| Insert 32 new keys | 2,817,252 → 2,289,897 | −18.72% | 2,853,183 → 2,341,599 | −17.93% |
| Insert one new key | 642,811 → 626,599 | −2.52% | 650,216 → 634,004 | −2.49% |
| Replace existing key | 542,980 → 502,871 | −7.39% | 392,184 → 352,075 | −10.23% |
| Remove one key | 664,457 → 626,286 | −5.74% | 754,812 → 716,641 | −5.06% |
| Clear all, summed bounded calls | 13,283,412,819 → 10,252,095,965 | −22.82% | 14,397,521,641 → 11,366,204,787 | −21.05% |
| Find one existing key | 336,830 → 336,830 | unchanged | 105,712 → 105,712 | unchanged |

The read-only lookup controls are unchanged. The fixed auxiliary 32-key prefix
and range corpus has no regression; its 100,000-main-entry cases improve by only
25–38 instructions. Its corpus still contains 32 keys, not 100,000.

All ten regressions occur at size 100. Both placements add 695 instructions for
single new-key insert/put/swap, 22,240 for 32 new inserts, and 78,697 for population.
Body regressions range from about 0.18% for single inserts to 2.70% for retained
population (2.65% stable). The small-map structural path retains its repair work;
these losses remain disclosed rather than being averaged away by large-map wins.
The screen does not isolate the emitted cause of each extra instruction.

The candidate is provisionally selected on the large mutation gains with unchanged
lookup costs and committed memory. Final combination results can differ and remain
the acceptance gate. Sources:
[matched comparison](../../archive/artifacts/2026-10-17-round8/radix-retry/comparison/summary.json),
[instruction rows](../../archive/artifacts/2026-10-17-round8/radix-retry/comparison/instructions.csv),
[all regressions](../../archive/artifacts/2026-10-17-round8/radix-retry/comparison/regressions.csv),
[native execution](../../archive/artifacts/2026-10-17-round8/radix-retry/native-execution.json), and
[ordinary benchmark report](../../archive/benchmarks/reports/bench-2026-10-17-140600.md).
