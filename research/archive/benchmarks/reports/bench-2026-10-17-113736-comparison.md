# Radix object-ABI screen: scalar costs unchanged

This candidate generalizes inline Radix values to fixed, reference-free **object layouts up to 16 bytes**, including derived and padded records. It is an authoring/representation improvement, not a measured scalar speedup. Root selection and final qualification remain pending.

The complete scalar Radix catalog covers 100, 10,000 and 100,000 entries in both placements: one exploratory candidate trial versus three accepted `cf3cede` / `055802` control trials.

| Comparison | Result |
|---|---:|
| Body instruction cases | 306 exactly unchanged |
| Inner instruction cases | 306 exactly unchanged |
| Operation-memory metrics | 18,360 unchanged |
| Population-memory metrics | 120 unchanged |
| Body-or-inner regressions | 0 |

57 native checks passed, including five new object tests covering layout/padding/fallback selection, selective reads and cursor behavior, encoding rejection before persistent writes, object-contract identity, and rooted conversion. The fresh 12-Wasm IC conversion qualification is still pending. These native tests establish correctness for their cases; this scalar benchmark establishes no derived-record performance result.

Candidate repeatability is unestablished with one trial. Memory records committed boundaries, not temporary peaks, traffic or dirty pages. Reads execute inside updates: body includes scope entry/finalization, inner excludes it, and both exclude Candid/host verification. Neither interval is whole billed-call work. Source guards and cleanup closed.

All instructions · memory · raw run · candidate/source identity · patch · comparison provenance.

Comparison SHA-256: `e7aaa67e374256f429c9c52ce3c9fe51e9b3d5962bbed353197b1c57e259ba03`. Source SHA-256: `96c6ce8cdd99c878ec4783ff693b9408e54c93fa3863c370ea773eb0ee9b2a82`.
