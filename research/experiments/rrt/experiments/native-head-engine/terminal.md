# Terminal-only empty node-map retirement

This isolated child of the [untrimmed screen](results.md) replaces a node map
with a fresh typed empty map only after root completion has removed the root and
only when that map is empty. Normal owning replacement retires its old backing.
Active maps retain the existing warm-pool policy. The nonempty guard preserves
the existing port behavior and avoids discarding any remaining addressed nodes;
this does not claim every cancellation/terminal path now mirrors Motoko clear.
There is no Option field, public API, Store or payload-bound change.

Seven rotating orders compare corrected Cell, frozen untrimmed NativeMap and
terminal trim in **84 fresh processes / 399 exact result rows**. All exact input,
result, command, expiry, pending/logical/physical and bounded cleanup checks pass.
All timings include work+cleanup with the same exclusions as [README](README.md).
Ratios below are terminal /comparison model; below 1 means faster. Control-only
and local-operation scenarios are separate workload modes, not ratio directions.

| Data slot | Executions | Time /Cell, control + local | Time /untrimmed, control + local | Allocated bytes, Cell → trim |
|---|---:|---:|---:|---:|
| 8B | 1 | 0.925 / 0.886 | 1.133 / 1.116 | 48,128 → 49,152 |
| 8B | 16 | 0.848 / 0.872 | 1.148 / 1.123 | 116,480 → 78,336 |
| 8B | 128 | 0.849 / 0.851 | 1.155 / 1.148 | 710,912 → 359,936 |
| 304B /96B body | 1 | 0.905 / 0.856 | 1.026 / 1.035 | 50,432 → 51,200 |
| 304B /96B body | 16 | 0.852 / 0.906 | 0.999 / 1.103 | 158,208 → 119,808 |
| 304B /96B body | 128 | 0.876 / 0.887 | 0.979 / 1.043 | 973,824 → 622,592 |
| 1024B fallback | 1 | 0.883 / 0.879 | 1.042 / 1.034 | 55,296 → 54,272 |
| 1024B fallback | 16 | 0.912 / 0.881 | 1.055 / 1.073 | 216,832 → 176,640 |
| 1024B fallback | 128 | 0.881 / 0.845 | 1.074 / 1.072 | 1,433,856 → 1,080,832 |

The four-branch case is 0.821 versus Cell and 0.987 versus untrimmed, with allocated
bytes 87,808 → 61,184. Trimming costs up to 15.5% extra native work+cleanup compared
with untrimmed NativeMap in these cases, while remaining 7.5–17.9% faster than
Cell. It is a memory/time tradeoff, not the fastest native variant.

The empty node-map slab backing disappears: reserved pool bytes are now exactly
4096 × ceil(N/4), containing the 968 × N live Execution slot bytes. At N = 128, this is
131,072 reserved / 123,904 used, versus 655,360 reserved before trimming. Retained
allocated bytes fall below Cell at N = 16 / 128. The medium N = 128 native backend extent
stays 1,328,128 bytes, matching Cell, instead of untrimmed 2,376,704. Final reclaimed
resource counts match all controls. Singleton allocation still costs 1,024 extra
bytes for tiny data and 768 for medium; fallback saves 1,024. Backing extents are
native Store statistics, not actual IC memory charging or RSS.

The frozen trim also passes **48 focused native tests**: 45 engine tests including
terminal expiry with outstanding physical callbacks, early logical handler reply
while physical ownership remains, caught failure metrics and dynamic IDs; two
large-data/error fallback tests including terminal failure/reopen/cleanup; and
the new result-retention regression. The prior 52-test adoption gate and exact
adapter/primitive gates remain separately scoped to their recorded sources.
[Evidence](evidence/terminal/) contains all raw outputs, binary/source hashes,
530 unchanged guarded runtime/build/harness inputs, content fingerprints, the
16-job build and the complete focused log. Library `e757e488` remains unchanged.

This candidate is nominated only for a short provisional actual IC Takt screen.
A small independent primitive IC fixture uses the unchanged library, so its
result cannot choose between terminal trim and untrimmed real engines. Canonical
DID equality, full lifecycle gates and heavy app totals still gate promotion.
No conclusion here compares RRT throughput with Motoko.
