# New collections: actual IC qualification

**PASS: 10 cases using 12 wasm64 artifacts on PocketIC 16.0.0**, in retained and
stable storage. This records correctness and lifecycle qualification, not
performance results. The [summary](summary.json) provides exact counts, hashes
and links to each case receipt.

| Fixture | Cases | Additional evidence in both placements |
|---|---:|---|
| RadixMap | 2 | Iterate 4,097 terminal prefixes with keys through 4,096 bytes; longest-prefix lookup and deepest-key removal |
| HashMap | 2 | Grow a value to 4,080 bytes and shrink it to 17; a shared 128-byte Blob remains readable after removing one reference |
| HashSet | 2 | Insert 64 deliberately colliding keys, remove 32, verify the remaining 32 |
| BloomFilter | 2 | Saturate all 512 bits, clear to zero, then insert 256 keys without false negatives |
| Typed HashMap/RadixMap conversion | 2 | Install different V1/V2 artifacts, convert values from 8 to 16 bytes, persist 4,096-byte Radix cursors, mutate and reopen V2 |

Each ordinary collection case populates 1,024 entries, commits additional
mutations, exercises query discard and mutation followed by a trap, and retries
successfully. Rollback assertions compare the complete IC stable image, IC
memory capacities, Store counters and logical values. Bloom queries are compared
before and after rollback; absent keys are never assumed to return false.

The eight ordinary cases also perform a same-artifact KEEP upgrade through the
normal SDK lifecycle, verify preserved data and rebuilt transient bindings, and
commit a further mutation. Exact collections finish with 1,152 entries. Bloom
reports no exact cardinality (`None`). These upgrades establish restoration of
the same compiled contract; the separate conversion cases establish actual
schema conversion.

The conversion fixture keeps its root declarative and composes an opaque child
module upgrade through the public HashMap/RadixMap rebuild helpers. It verifies
all converted values and their new fields, actual placement after conversion,
post-upgrade writes, and a subsequent V2 reopen. The full-length Radix cursors
exercise the shared upgrade engine's compiled cursor-sized frames in actual
Wasm execution.

Temporary boundary collections are disposed within their probe and are not
claimed to survive an upgrade. Retained payload checks cover logical values and
Store counters, not a complete Wasm-memory image. These successful conversion
cases do not establish interrupted nested conversion recovery or failed
conversion rollback; those remain separate native and SDK qualification evidence.

The [build receipt](build-execution.json) records a successful build. The frozen
[source manifest](sources.json) covers 432 inputs; [compiler inputs](compiler-inputs.json)
record 12 local dependency closures; the [artifact manifest](artifacts.json)
identifies all 12 Wasms and their interfaces/profiles. The
[source archive receipt](source-archive.json) verifies all 435 members of
`source-snapshot.tar.gz`, including three supporting files. Its SHA-256 is
`cb84deba567d51311eb3dd491d8ca7871e49f4704f3a51cecd8998df81b489c4`.

The [execution receipt](execution.json) records ten successful workers, ten
reaped drivers, ten removed temporary directories and zero remaining owned
servers. Independent evidence review verified the source/archive hashes,
compiler closures, artifact identities, case provenance and cleanup.

Two earlier attempts remain separate: the [initial build](../qualification/)
found a fixture's native call to a generated query endpoint, fixed by sharing
its revision constant; the [first execution](../qualification-retry/) passed
eight cases but rejected two HashMap probes that appended 128 bytes to a
BlobBuilder configured for 64-byte chunks. Splitting that append into two
64-byte chunks fixed the fixture. Neither correction changed production Store
checks or collection behavior. The [lineage receipt](../qualification-lineage.json)
preserves their readiness-manifest provenance; this directory contains the
complete corrected rerun.
