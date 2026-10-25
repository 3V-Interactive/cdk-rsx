# Descriptor-cache cold construction trial

This isolated candidate starts from `a44f211a`: selected NativeMap/Takt plus the
64-entry decoded write-descriptor cache and startup cleanup. That cache remains
on hold after the complete N100 collection API screen found four Cell/Blob
population regressions of 12.8–15.3%, despite a slightly lower instruction sum.
The benchmark runtime-root fix from `410c0310` affects host orchestration only.

## Source observations

The measured original Cell Wasm allocates 18,432 bytes directly on the heap and
writes 64 empty `Option` tags. It has no 18 KiB stack temporary or bulk array
copy. Replacing `Box::new` with an explicitly initialized array therefore does
not address a demonstrated extra copy.

The trial replaces empty tags with one 64-bit occupancy mask and uninitialized
metadata slots. Insertion writes the whole `(key, Descriptor)` before setting
its bit. Lookups test the bit before reading a tuple, then retain the existing
full-key comparison. A compile-time `needs_drop` assertion prevents silently
omitting future metadata destructors. Dynamic identity, owner, liveness,
revision, cache coherence and scope-finalization paths are unchanged.

The outer cache stays eight bytes. Its allocation grows from 18,432 to 18,440
bytes; both use the same 20,480-byte transient allocator size class. Allocator
header/tail writes can still touch tracking regions, so eliminating empty-tag
stores does not establish that any 80,000-instruction tracking charge vanishes.

## Qualification

Focused native tests cover partially occupied caches, collision replacement,
mutable metadata, startup release, ordinary scope reuse, stale resources and
current-root/revision coherence. The first IC gate is the unchanged N100 Cell
and Blob suites in both placements: four independent shards, 62 cases. It uses
the frozen full API control and original candidate for comparison. No warmup,
population, measured operation or original observer oracle is changed.

This is an experiment, not a selected runtime or a performance claim. Native and
IC receipts are added as each gate completes; a failed cold screen stops further
application/RRT qualification.

## Early IC decision: rejected

The four population regressions remain. No application or RRT gate follows.
All 62 outputs, aggregate memory rows, 124 step-memory boundaries and four DIDs
match both preserved controls; all observer oracles, source guards and process
cleanup checks pass. Build time was about 58 seconds and measurement 3.779 seconds.

| Population | No-cache control | Original cache | Occupancy mask | Mask vs control |
|---|---:|---:|---:|---:|
| Cell retained | 1,040,121 | 1,199,105 | 1,198,918 | +15.267% |
| Cell stable | 1,194,820 | 1,353,872 | 1,353,678 | +13.296% |
| Blob retained | 1,240,306 | 1,398,896 | 1,398,752 | +12.775% |
| Blob stable | 1,225,295 | 1,383,958 | 1,383,807 | +12.937% |

These are complete endpoint instructions, without noop subtraction. Across all
62 cases the mask uses 64,303,070 instructions, +0.77253% versus the no-cache
control and +682 instructions versus the original cache. Thirty-eight cases
regress versus control, including the four above 10%. Every selected row is in
`cases-vs-control.csv.gz`; the second CSV preserves the original-cache comparison.
Cycle totals remain separate in the receipt.

The new emitted insert function allocates 18,440 bytes and initializes only the
occupancy word before writing its first tuple. The 64 empty-tag stores are gone,
and there is still no stack temporary. Their removal saves only 144–194
instructions per population. This rejects the initialization-loop explanation
for the roughly 160,000-instruction gap. Allocation footprint and tracking are
still possible causes, not a measured address attribution. The unique raw
inputs and artifacts remain under the ignored path in `ic-receipt.json` until
final evidence cleanup; this early rejection commits only compact records.
