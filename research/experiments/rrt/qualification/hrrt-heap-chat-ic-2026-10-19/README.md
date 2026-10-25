# First heap-only HRRT Chat qualification

See [the report](../../hrrt-heap-chat-2026-10-19.md). Candidate 1's full64 run
confirms a 60.05% instruction regression with exact successful work and empty
tails. Candidate 2 qualifies failure text and the 15 API checks only; it has no
full64 performance result.

`receipt.json` pins every preserved producer and decoded hash. Raw runs and
larger manifests/comparison are deterministic gzip copies; selected persistent
controls are referenced by hash rather than copied. `independent-review.json`
recomputes complete-entry deltas and callback closure. These are experimental
heap-only results, not production persistence or KEEP qualification.
