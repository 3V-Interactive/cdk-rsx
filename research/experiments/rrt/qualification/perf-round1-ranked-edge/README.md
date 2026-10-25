# Ranked-edge focused IC qualification

Frozen candidate `4f255682` passes eight grouped checks on PocketIC 16 using
ordinary endpoints from the existing native-safety V1 fixture. The 203 SDK,
tool and fixture inputs stay unchanged across the canonical build. SDK prepare,
Wasm inspection and typed Candid checks pass.

The gate covers 1,100,001 stored bytes and 17 external strings, shared child
identity in Cell/Map/Deque, alias movement and partial detachment, both numeric
inline/external rollback directions, a late endpoint trap preserving the full
snapshot and logical memory size, format 11 KEEP and later writes, replacement
of the old graph and a second KEEP. Both format 10→11 and 11→10 upgrades reject
with `UnsupportedFormat`, preserving the complete old snapshot and module hash.
The format 10 canister accepts a subsequent normal write.

The five rejections are deliberate qualification cases: two numeric traps, one
late publication trap and two unsupported-format upgrades. They are not a
throughput benchmark. The small build takes 78.32 host seconds and the final
execution 2.61 host seconds. No full Fourcans rebuild was needed.

The first host runner expected a plain array for Candid `vec nat64`; PicJS
returns a typed array. Its harness and failure log are preserved. The corrected
runner normalizes the assertion without changing the artifact. The final run
also checks exact format errors and old-graph replacement.

[Receipt, source guard, raw runner and artifact hashes](receipt.json). The
production candidate remains separate from the measured phase-three RRT
artifacts; native graph-model tests and future combined RRT qualification have
their own scope.
