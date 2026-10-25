# Embedded growth hints: actual IC result

Correctness passed on both placements: 324 core timing observations and 66 interleaved observations. Six cases checked saved policy, allocation-free setters, fresh pool refill under a late trap (64 KiB extents in the four hinted cases), exact rollback, retry, same-artifact KEEP, growth beyond 100k, and bounded clear/refill. Empty, one-entry and 100-entry allocations matched across estimates.

The implementation reduced some group-backed overhead but still did not improve this companion. At 100k, hints increased population cost by 0.065% retained and 0.141% stable, bounded clear by 13.16% and 6.69%, and directed split by 18.49% and 17.39%. Eight-map interleaving increased population cost by 2.17% and 2.66%; retained get32 remained 83.45% slower and backing grew by 1 MiB. Point lookups were unchanged. The 100k and 1m estimates produced identical measured costs and capacities.

[Core tables](core-summary.md) and [qualification receipts](qualification.json) preserve the exact results. Pool reserve includes materialized slabs and spare fragments once; group reserve stays zero. Allocated bytes alone therefore omit spare capacity. The complete canister and timed requests match the prior group-backed companion; [fixture parity](fixture-parity.json) records this.

No embedded one-million-record stage or ordinary default benchmark suite was run. These ascending, actual-query workloads are separate from that ordinary suite. Rollback compares complete stable bytes and retained logical values, policy, statistics and capacities, not a complete retained Wasm image. KEEP reopens the same compiled contract. All drivers were reaped, no owned live servers remain, and temporary directories were removed.
