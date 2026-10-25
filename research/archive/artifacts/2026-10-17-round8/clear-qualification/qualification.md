# Round8 targeted collection qualification

PASS: two freshly built wasm64 artifacts and two PocketIC 16 cases, one retained and one stable. The unchanged reviewed fixture checks pooled/ordinary payload transitions, reference ownership, inline zero/fixed/variable boundaries, bounded clear, scalar packed Map mutation, Radix dense-child publication/collapse, and Hash collision promotion plus the committed 32→33 group split.

Both placements pass late-trap rollback, identical retries and populated same-contract KEEP. The clear cases include six trap/retry checks across Map, HashMap and HashSet, exact survivors and reference multiplicity, partial KEEP, bounded drain and refill. Final active private slots/bytes and retirement counts are zero; each placement retains 84 KiB of reusable pool reserve.

All source/artifact/archive guards and both driver/server/temporary-directory cleanups passed. See [summary.json](summary.json), [execution.json](execution.json), and [source-archive.json](source-archive.json) for exact counts and hashes.

Release-batch and split geometry are source-derived rather than runtime tracing; unaffected-key checks do not instrument pointer identity. The one-entry clear proves a valid remaining subset. Stable rollback compares the complete stable image; retained checks compare logical values, references, counters and capacities. KEEP uses the current contract and does not establish historical-format migration. Derived-record wire conversion is covered separately in the [12-artifact suite](../new-collection-qualification/qualification.md).
