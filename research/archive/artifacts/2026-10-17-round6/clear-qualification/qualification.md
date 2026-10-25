# Round6 targeted collection IC qualification

Both **wasm64 artifacts / retained and stable cases passed** using the final
selected Round6 source and reviewed fixture `f499b3d7`. No fixture or production
fix was needed. This qualifies correctness, not performance.

| Probe | Passed in each placement |
|---|---|
| Committed Map/HashMap/HashSet clear | Zero budget, exact survivors/payloads/references, three late trap/retry checks, partial KEEP, drain and refill |
| Shared release batch | HashMap queues 65 slots (64+1); HashSet 120 (64+56) before late trap/retry |
| Fitting scalar Map leaf | Prepared30 entries; insert1 into freed payload slot10, replace22; exact31 pairs survive trap/retry and KEEP |
| Radix child publication | Dense65-child parent, edge254/index64; child promotion and41-byte prefix collapse; exact66 keys survive trap/retry and KEEP |
| Existing boundaries | Inline unit/fixed16, external fixed17/variable16, pooled/ordinary reference values, alias move/retirement and191-key Hash growth control |

The release counts follow from the frozen source and controlled geometry; they
are not runtime trace counters. Radix unaffected-key checks do not instrument
pointer identity. Hash128 populations preserve mixed ordinary3000-byte payloads
and duplicate references; partial KEEP checks23 ordered entries,8 HashMap
entries,8 HashSet entries and exactly79 inbound references.

All traps occur after normal scope finalization. The host checks exact logical
state, Store statistics, capacities and complete stable images before retry.
KEEP uses the same artifact/contract and newly bound runtime; it does not claim
migration from an old internal format. Retained evidence is logical values,
references, counters and capacity, not a complete Wasm memory image.

Final active private slots, active private bytes and retired resources are zero.
**76 KiB remains reserved in reusable pools**; this is not active payload use.
Both workers, servers and temporary directories were cleaned up.

See [summary.json](summary.json), [execution.json](execution.json),
[compiler-inputs.json](compiler-inputs.json), and
[source-archive.json](source-archive.json). The final-source intersection is in
[qualification-alignment.json](../qualification-alignment.json).
