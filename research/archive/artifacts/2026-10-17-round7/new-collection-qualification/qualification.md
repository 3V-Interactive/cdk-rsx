# Round7 collection IC qualification

**12 wasm64 artifacts and all 10 cases passed** on PocketIC 16.0.0 with the
selected Round7 source. Both retained and stable placements ran through the
ordinary SDK. This qualifies correctness, not performance.

| Cases | Passed coverage |
|---|---|
| Eight collection lifecycles | Population/readback, query discard, mutation then trap, same-input retry, same-contract KEEP and later mutation |
| Two typed root/child conversions | Distinct V1/V2 artifacts, value-field conversion, four 4096-byte Radix keys, mutation and V2 reopening |
| Boundary probes | Deep 4097-prefix Radix traversal; Hash large-value fallback and shared Blob; HashSet collisions; Bloom saturation, clear and no false negatives |

The compiled object profiles make the ordinary derived Value records (object
width 8→16) traverse inline→external Hash storage with u64 keys, and inline→inline
Radix storage during the typed conversion. Both artifacts use the current
prototype formats; this is not migration from an older internal storage format.

Temporary boundary resources are disposed within their probe call and are not
claimed persisted across upgrade. Retained rollback checks logical values,
reference state, Store counters and capacities; the full stable image is checked
separately. Bloom cardinality remains unavailable rather than being invented.
All ten worker processes, owned servers and temporary directories were cleaned.

See [summary.json](summary.json), [execution.json](execution.json),
[compiler-inputs.json](compiler-inputs.json), [source-archive.json](source-archive.json)
and the [final-source alignment](../qualification-alignment.json).
