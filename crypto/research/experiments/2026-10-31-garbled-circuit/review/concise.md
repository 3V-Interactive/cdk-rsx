Accepted for the measured garbling functions and fixed equality fixture. The
independent audit checked saved bytes only, without compiling Cargo or starting
a server. [The machine-readable receipt](ic-audit.json) and
[reproducible auditor](audit_ic.py) retain the checks.

Run 004 completed the one-command path, including CSV output and the separate
instrumented image. Run 003's measurements also pass, but its later CSV
serialization failure remains recorded. Both runs used the identical 363,034-byte
canonical Wasm, SHA-256
`56ab2178f86f24bac36cce0ad81d0b63dd1d576324552a2aec8321446d4db189`,
and produced identical cost rows and native reference bytes.

- Each primary run contains 34 body rows, 34 harness rows and 52 explicit blocked
  rows. All 136 measured samples agree with their saved traces. Every body output
  matches the native portable-AES reference: 19,868 individual checksum
  comparisons per run, plus the 1,024-pair installed-Wasm equality probe.
- All 550 primary traces and the separate instrumented trace pass completeness,
  module identity, instruction, page-region, slice and cycle-ledger checks.
  There are no dropped, truncated or discarded executions. All are one-slice
  executions. Raw body and authoritative whole-update costs remain separate;
  page fees remain included. Every saved median and per-operation fraction
  recomputes correctly. Run 004's CSV agrees with JSON in all 120 rows and fields.
- All 21 canonical outputs, 10,527 archived source files and 10,534 debug source
  entries pass their byte/hash checks for each of the three images. The 9,658-file
  SDK source closure is identical between primary runs. Generated codecs and
  the factory adapter retain their exact bytes; the copied artifact helper
  differs only in its one adapter import. The actual normal13 binary and catalog
  identities match the pinned measurement contract. Owned sessions exited cleanly.
- The instrumented image produces zero primary performance rows. Across 1,024
  queries it confirms 28 Alice hashes, 14 Bob hashes, seven ANDs and eight
  XORs/NOTs per party per query.

Every repeated body, prelude, check and page counter is identical. The sole
whole-update difference is equality evaluation at N10: 1,594,163 versus 1,594,208
instructions. Saved fixture IDs 126 and 128 cross the Wire varint boundary,
growing the request from two bytes to three. Both output cohorts and body costs
match. Integer median calculation floors the midpoint to 1,594,185; both exact
samples remain retained.

These are function-stage costs. For example, N1000 equality garbling costs
277,910,345 body instructions and 406,178,063 whole-update instructions;
evaluation costs 122,624,335 body and 129,157,532 whole-update instructions.
Neither includes OT or a complete private protocol. The 52 unavailable OT/full
protocol rows retain null costs and resources. Transport, framing, rounds,
qualified wall time and peak live heap also remain null.

The traces include complete charge ledgers and IC charge-rule source identities,
with exact application source archives. Dynamic instruction profiles were not
captured, so no per-block source attribution is claimed. Fixed-key concrete
security and malicious-garbler security retain the limits in the
[primary-source review](primary-source-review.txt).
