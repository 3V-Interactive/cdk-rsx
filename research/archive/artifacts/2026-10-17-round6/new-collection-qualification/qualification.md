# Round6 new-collection IC qualification

All **12 wasm64 artifacts / 10 actual PocketIC cases passed** on the final
selected Round6 source. This is correctness qualification, not a performance
comparison. The production-source intersection is recorded separately in
`../qualification-alignment.json`.

| Cases | Retained | Stable | Coverage |
|---|---|---|---|
| RadixMap, HashMap, HashSet, BloomFilter | 4 passed | 4 passed | Committed writes, actual query discard, late trap/retry, same-contract KEEP and restored bindings |
| Root/child V1→V2 conversion | passed | passed | Value grows from 8 to 16 bytes; 4096-byte Radix keys/cursors; subsequent mutation and V2 reopen |

Boundary probes cover the 4097-key Radix prefix ladder, HashMap large-value
fallback/growth and shared-reference survival, exact HashSet collisions, and
Bloom saturation/clear/no false negatives. Those temporary boundary objects do
not persist across upgrade. Bloom has no invented exact entry count.

The eight ordinary cases reopen the same artifact and compiled contract. The
two conversion cases use distinct V1/V2 artifacts and perform actual typed
conversion. Retained rollback evidence checks logical values, Store counters and
capacities; it is not a complete Wasm memory image. Stable image comparisons are
byte-exact. All ten owned workers and their servers/temporary directories were
cleaned up.

See [summary.json](summary.json), [execution.json](execution.json),
[compiler-inputs.json](compiler-inputs.json), and
[source-archive.json](source-archive.json) for exact hashes and provenance.
