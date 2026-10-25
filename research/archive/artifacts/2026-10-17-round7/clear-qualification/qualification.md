# Round7 targeted collection IC qualification

**Both wasm64 artifacts and both retained/stable cases passed** with the final
selected source and reviewed 32-group fixture `49c7dc59`. No fixture or production
fix was needed during execution. This is correctness evidence, not performance.

| Probe | Passed in each placement |
|---|---|
| Committed inline Hash | Prepare 32 groups with zero last; promote a true collision and add group 33 during a late-trap call; exactly 34 pairs after retry and populated KEEP |
| Collision removal and reuse | Check the remaining collision member, remove it, reinsert zero; 33 entries; budget-one clear, full drain and refill |
| Map/HashMap/HashSet clear | Exact survivors/payloads/references, three late-trap/retry checks, partial KEEP, drain/refill; Hash Map 65 private releases and Set 112 |
| Packed Map and Radix publication | Exactly 31 Map pairs and 66 Radix keys survive their late traps, retries and KEEP |
| Existing boundaries | Unit/fixed16 inline, fixed17/BoundedBytes16 external, pooled/ordinary values, duplicate references, move/retirement and 191-key Hash growth |

The selected leaf starts full with 32 groups but remains unsplit. The collision preserves 32 groups;
the next key makes 33 groups and 34 entries, exercising the split during the
trapped operation. This geometry and the release counts (Map 64+1, Set 64+48)
follow from frozen source, not runtime tracing. Reference clear starts with 114 Hash
entries and preserves 23 ordered entries, eight HashMap/HashSet entries each and
79 Cell references at KEEP. The budget-one inline clear checks a valid 32-key
subset without prescribing which key is removed. Collision removal/reinsertion
does not separately claim automatic conversion of a one-entry external chain.

All traps occur after scope finalization. The host checks logical state,
references, Store statistics, capacities and complete stable bytes before retry.
KEEP uses the same current-format artifact and rebuilds transient bindings;
it does not migrate historical internal formats. Retained checks are logical
state and capacity, not a full Wasm memory image. Unaffected Radix-key checks do
not instrument pointer identity.

Final active private slots, private bytes and retired resources are zero.
**84 KiB remains reserved in reusable pools.** All workers, owned servers and
temporary directories were cleaned up.

See [summary.json](summary.json), [execution.json](execution.json),
[compiler-inputs.json](compiler-inputs.json), [source-archive.json](source-archive.json)
and the [final-source alignment](../qualification-alignment.json).
