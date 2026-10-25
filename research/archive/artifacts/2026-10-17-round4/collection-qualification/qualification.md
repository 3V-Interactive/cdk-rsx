# Final inline and pooled-value qualification

Both wasm64 canisters passed on PocketIC 16 against the final inline-value, specialized traversal and private-release composition. Retained and stable placement passed the same checks.

| Check | Retained | Stable |
|---|---|---|
| Unit and all-zero fixed16 terminal presence, exact payloads and prefix order | Pass | Pass |
| Fixed17 and variable16 remain external: three extra value slots each | Pass | Pass |
| Populated inline maps survive same-contract KEEP; budget-1 clear preserves exact survivors | Pass | Pass |
| Reference-bearing encoded values 1024→1025→256→2048→2049 | Pass | Pass |
| Ownership replacement and move followed by trap, exact rollback and retry | Pass | Pass |
| Bounded reclamation, KEEP rebinding and releasing map-owned references | Pass | Pass |
| 191 directed Hash keys: growth, stale cursor, pruning, refill, clear/reuse | Pass | Pass |

Each inline profile uses the same three keys: empty, `a`, `ab`. Unit and fixed16 each add three structural private slots (272 bytes). Fixed17 and variable16 each add six slots (464 bytes), proving three separate value slots. These are fixture allocation deltas, not an allocation-free map claim.

The reference probe retains its exact trap assertions and settles intentional retirement before its KEEP snapshot. Both upgrades reopen the same selected FORMAT3 contracts; this does not demonstrate migration from an earlier internal Radix format. Retained evidence covers logical values, reference counts and Store counters, not a full Wasm-memory image. The Hash control uses ordinary 16-group leaves.

Final active private slots, active private bytes and retired resources are zero. The expanded fixture leaves 48 KiB reserved for pool reuse; reserved capacity is not live payload. [Summary and receipt hashes](summary.json), [execution and owned cleanup](execution.json), [compiler closures](compiler-inputs.json), [verified source archive](source-archive.json) and [final source alignment](../qualification-alignment.json) preserve the evidence. Both workers and their owned servers were cleaned.
