# Source selection and qualification boundary

Selected Main source: `17c8cec7`. Reusable control: accepted `b20da386` Main
artifacts with their frozen source, workload and result receipts. Main native
checks, canonical artifacts and all four actual suites passed. Final matched
numeric comparisons belong to the [dated report](../../benchmarks/minima/optimization-2026-10-22-round3.md).

| Layer | Selected source decision | Evidence and limit |
| --- | --- | --- |
| Shared Minima engine | Opaque Collection borrow plus admitted block base; raw Block uses its separate liveness-checked path | [Source proof](author-notes/collection-borrow-proof.md), [independent review](reviews/engine-430ece69.json); source/native proof alone is not an IC saving |
| Indexed/frozen | Bound group scans by remaining records; avoid duplicate validation on fetched paths; narrow key-only/scan prefixes; add sorted `get_many` | [Author scope](author-notes/indexed-frozen.md); preserve no-fetch Root checks and original-position output |
| Shared hashing | Reuse the seed-independent second XXH64 lane | Exact input bytes, seeds and arithmetic; no replacement hash or encoding |
| Sketch/filter | Lazy CountMin rows/full-span preparation, singleton counting/fuse scratch, bounded Cuckoo snapshot | [Author scope](author-notes/sketches-filters.md); global rejection preflight, actual traffic and exact BFS remain required |
| Paper families | Exact Exa coefficients, active Set/Q spans and observation batches, graph-prefix accumulation | [Author scope](author-notes/paper-families.md); exact scalar ranks/results and measured preparation retained |
| HLL | Restore the baseline production histogram loop; keep public-estimate correctness/corruption coverage | [Rejected experiment](rejected-hll/README.md); HLL gains cannot be attributed to a new selected histogram algorithm |

The combined API review at `adbbacc8` found no remaining source blocker after
fixing the new late-fault wrapper and its byte counter. The selected engine
source is byte-exact to reviewed `430ece69`. The selected production `hll.rs` is
byte-exact to the baseline. Other API/algorithm source changes are unchanged
from that reviewed combined source; later HLL tests/docs do not retroactively
qualify its earlier Wasm.

Candidate semantic/lifecycle gates passed, yet the source-level HLL unroll was
rejected after actual Wasm costs regressed. Native equality did not waive that
result. The archived loop fragments describe generated syntactic operators,
not a weighted IC ledger or a complete causal decomposition of endpoint cost.

Keep every positive instruction/page delta and unmeasured path in the final
per-function data. Do not hide regressions in a mixed-family sum, subtract a
no-op as a universal base, or treat the bulk API's reduced provider calls as
its complete cost. Ordinary-engine/SDK protection needs exact dependency/output
proof; this Minima matrix is not a new Heavy workload execution.
