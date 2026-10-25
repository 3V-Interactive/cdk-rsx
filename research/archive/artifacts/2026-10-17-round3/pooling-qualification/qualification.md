# Final pooled-value qualification

Both wasm64 canisters passed on PocketIC 16, using the final 1024-byte Radix pooling cutoff. Retained and stable placements independently passed the same checks.

| Check | Retained | Stable |
|---|---|---|
| Complete encoded sizes 1024→1025→256→2048→2049, exact payload/reference multiplicity | Pass | Pass |
| Mutation, ownership replacement and move followed by trap; exact rollback and retry | Pass | Pass |
| Bounded reclamation followed by same-contract KEEP and fresh bindings | Pass | Pass |
| Bounded clear releases map-owned references/private slots | Pass | Pass |
| 191 directed Hash keys: growth, stale cursor, leaf pruning, refill, clear/reuse | Pass | Pass |

The pre-KEEP snapshot is taken after bounded reclamation settles the intentionally retired old Cell; values and reference counts are checked again. Trap assertions precede this cleanup and remain exact. KEEP verifies restoration of the same contract, not type conversion. The Hash control uses the selected ordinary 16-group geometry. Retained evidence checks logical payloads, reference counts and Store counters; it does not claim a complete Wasm-memory image.

[Summary and receipt hashes](summary.json), [execution and owned cleanup](execution.json), [compiler closures](compiler-inputs.json) and [verified source archive](source-archive.json) preserve the actual evidence. Both owned workers and servers were cleaned. Final active private slots and retired resources are zero; 16 KiB remains reserved for pool reuse. The earlier 2048 discovery failure remains separately documented in [its preserved notes](../width-2048/qualification-notes.md).
