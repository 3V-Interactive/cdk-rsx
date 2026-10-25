# Round8 collection qualification

PASS: 12 freshly built wasm64 artifacts, 10 PocketIC 16 cases, both retained and stable placement. Eight collection cases check mutation/readback, query discard, late-trap rollback, retry and same-contract KEEP. Two changed-artifact V1→V2 cases convert attached HashMap, RadixMap and Map values, including four 4096-byte Radix keys.

The added Map uses derived records stored as canonical wire values (28→44 bytes). Both revisions exercise edit, replace and put before a late trap, compare complete sorted key/value/tag results and IC capacities, retry the same input, and reopen through KEEP. This is generic record coverage; the rejected automatic object-value Map format is not included.

All source, compiler-input, artifact and archive checks passed. Ten drivers were reaped, ten temporary directories removed, and no owned live server remained. See [summary.json](summary.json), [execution.json](execution.json), and [source-archive.json](source-archive.json) for exact hashes and counts.

Rollback compares the complete stable image and logical retained values/counters/capacities, not a full retained-memory image. Temporary boundary resources are not persisted across upgrades. Bloom entry cardinality remains unavailable. Current V1/V2 contracts are built together; this does not test migration from a historical internal format.
