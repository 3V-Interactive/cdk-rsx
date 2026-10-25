# Final new-collection qualification

All ten cases passed on PocketIC 16 with twelve newly built wasm64 artifacts from the final selected source. Each collection ran in retained and stable placement.

| Case | Retained | Stable |
|---|---|---|
| RadixMap: mutation/query discard/trap/retry/KEEP, 4096-byte deep prefix ladder | Pass | Pass |
| HashMap: lifecycle plus large-value fallback/growth and shared Blob ownership | Pass | Pass |
| HashSet: lifecycle plus exact-hash collision-chain removal | Pass | Pass |
| BloomFilter: lifecycle, saturation, epoch clear and no false negatives after reinsertion | Pass | Pass |
| Changed V1→V2 root/child conversion of Hash and Radix values, persisted 4096-byte cursors, V2 reopen | Pass | Pass |

The eight collection lifecycle cases test same-contract KEEP restoration and transient rebinding. The two conversion cases install a distinct V2 artifact and convert values from 8 to 16 bytes through the normal SDK root/child upgrade path. Temporary boundary resources are not claimed to persist across upgrades. Retained payload evidence is logical values and Store counters, not a complete Wasm-memory image. Bloom membership does not imply exact cardinality; its entry count remains absent.

[Summary](summary.json), [execution and owned cleanup](execution.json), [compiler closures](compiler-inputs.json), [source archive](source-archive.json) and [final source alignment](../qualification-alignment.json) preserve the evidence. All ten workers and their owned servers were cleaned. The separate [clear/inline/pooled-value lifecycle run](../clear-qualification/qualification.md) covers the final 1024/1025 allocation boundary and persistent duplicate-reference ownership, plus unit/fixed16 inline terminals and fixed17/variable16 exclusion and committed Map/Hash bounded-clear rollback.
