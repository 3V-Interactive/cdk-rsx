# Committed bounded-clear qualification

Small successor of the reviewed Round4 two-Wasm collection fixture. Root wiring,
SDK lifecycle, build target, source/archive guards and owned PocketIC cleanup are
reused. Historical source is pinned in `source-parent.json` and remains unchanged.
This source is not execution evidence; measurement owns all builds and runs.

The added owner-private Map, HashMap and HashSet hold reference-bearing keys or
duplicate-reference variable values. The host checks exact survivors, payloads,
reference multiplicity, stable bytes and Store counters around three real late
traps, then retries each clear successfully. A same-contract KEEP reopens the
partially cleared collections before draining and refilling them.

| Collection | Prepared state | Before trap | Trap/retry | KEEP survivors |
|---|---|---|---|---|
| Map | 48 ascending keys; minimum left/full right donor leaves | budgets 0, 8 | budget 17 | IDs 25..47 |
| HashMap / HashSet | 33 keys; 17 exact collisions and 16 node levels | budgets 0, 1, 7 | budget 17 | IDs 24..31 |

Every value is checked through ordinary scoped access; separate test diagnostics
read the actual reference count. Retained rollback evidence covers logical values,
Store counters and physical capacities, not the complete Wasm memory image.
Upgrade checks cover the same compiled contract, not an old internal format.
Native tests separately establish no key decoding/hashing during structural clear.

Use the existing helpers with `RSX_COLLECTION_QUALIFICATION_OUT` pointing to a
fresh directory under `research/artifacts/`. After a measurement grant, `build.sh`
produces two archived wasm64 artifacts and `run.py` executes both placements.
No new benchmark workload, production hook or runtime check is introduced.
