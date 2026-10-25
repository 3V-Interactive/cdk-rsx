# Group-backed growth hints: actual IC result

Correctness passed on both placements: 324 core timings, 66 interleaved observations and 54 separately granted one-million-record timings. Six core cases checked policy persistence, allocation-free setters, late-trap rollback, retry, actual hinted refill, same-artifact KEEP, growth beyond 100k, and bounded clear/refill. Empty, one-entry and 100-entry allocations matched across estimates.

The hints did not improve this companion. At 100k, population cost rose about 0.26–0.27%, bounded clear rose 34–35%, and the directed split rose 18–19%. Eight-map interleaving added 1 MiB backing; retained get32 rose 83.45%. At one million records, population rose 0.114% retained and 0.144% stable, with unchanged backing capacities. The 100k and 1m estimates produced identical measured costs and capacities.

[Core tables](core-summary.md) and [large-map tables](large-summary.md) keep these ascending, actual-query workloads separate from the ordinary benchmark suite. Pool and group reserve counters overlap in this candidate and must not be added.

[Qualification receipts](qualification.json) identify the two Wasms, source archive, compiler closures and both execution stages. All drivers were reaped, no owned live servers remain, and temporary directories were removed. Rollback covers complete stable bytes and retained logical values, policy, statistics and capacities; it does not compare a complete retained Wasm image. KEEP uses the same contract, not a historical-format migration.
