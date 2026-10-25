# Final committed-clear qualification

Both wasm64 placements passed on PocketIC 16 against the final Round5 composition. The new checks use committed reference-bearing Map, HashMap and HashSet data through the ordinary SDK root/service pattern.

| Collection | Prepared entries | Successful partial clear | Late trap and retry | Survivors across KEEP |
|---|---:|---|---|---|
| Map | 48 | budgets 0, 8 | budget 17 | IDs 25..47 (23 entries) |
| HashMap | 33 | budgets 0, 1, 7 | budget 17 | IDs 24..31 (8 entries) |
| HashSet | 33 | budgets 0, 1, 7 | budget 17 | IDs 24..31 (8 entries) |

The ordered shape exercises donor borrowing, merge and root collapse. Each Hash shape contains a 17-entry collision chain and 16 node levels. Map values hold two Cell references; HashMap keys and values hold three combined; HashSet keys hold one. Exact keys, short/3000-byte payloads, reference counts and iteration agree after every step. The shared Cell has 229 references initially and 79 when partial state crosses KEEP.

All six new clear traps occur after root-scope finalization. They restore exact stable bytes, logical survivors, Store counters and physical capacities. Retrying the same budget succeeds. Bounded reclamation precedes KEEP; zero-budget calls preserve state. Maximum-budget drain and refill both pass, returning the Cell to its one deliberate saved pin. Query methods provide read-only diagnostics; this is not a query-clear mutation test.

The unchanged inline, pooled-value and 191-key Hash controls also pass: unit/all-zero fixed16 presence, fixed17/variable16 exclusion, 1024/1025 reference-bearing allocation boundaries, ownership rollback, bounded clear and KEEP. These upgrades reopen the same compiled contracts; actual V1→V2 conversion remains in the separate [12-artifact suite](../new-collection-qualification/qualification.md). Retained rollback evidence covers logical values and counters, not the complete Wasm-memory image.

Final active private slots, active private bytes and retired resources are zero; 64 KiB remains reserved for pool reuse. [Summary](summary.json), [execution and cleanup](execution.json), [compiler closures](compiler-inputs.json), [source archive](source-archive.json) and [final source alignment](../qualification-alignment.json) preserve the evidence. Both workers and their owned servers were cleaned.
