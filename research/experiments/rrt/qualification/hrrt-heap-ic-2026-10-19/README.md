# First heap-only HRRT IC qualification

See [the report](../../hrrt-heap-fourcans-2026-10-19.md). The source and artifact
identity, preserved producers and decoded hashes are in `receipt.json`.
`short-review.json` and `full8-review.json` are independent IC audits.

Raw results are deterministic gzip copies of the new ordinary/observer runs.
Existing persistent controls are pinned in the comparisons rather than copied.
The runtime is frozen Git revision `cbd5bc27`; later workspace additions do not
describe the executed artifact. No persistent production changes are adopted by
this packet. Heap upgrades, the archive fleet and Reader remain unsupported.
