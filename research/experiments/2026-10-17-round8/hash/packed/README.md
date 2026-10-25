# Packed inline Hash mutation

Candidate against `80b18c3`; current source and tests are pinned in `v4/manifest.json`.
The first unbuilt freeze remains recorded in `manifest.json`; `v2/publication.patch`
contains the narrow successor using batched metadata publication. V4 changes
only the test expectation for a rejected edit: the test now handles the error
inside `Store::write`, whose outer boundary intentionally traps on any escaped
error. Production bytes are identical to V2. V3 is an unbuilt rejected edit whose
text replacement accidentally removed preceding test assertions; V4 restores
those and contains only the intended rejection-boundary change. The original native failure and
confirming backtrace remain under `research/artifacts/2026-10-17-round8/hash-packed/`.
The standalone `135116` screen passed with 58 native executions and all 522 IC
cases. This candidate is provisionally selected pending combined qualification;
see [the measured comparison](../../../../archive/benchmarks/reports/bench-2026-10-17-135116-comparison.md).
The rejected growth-hint overlays are not included.

The current 32-group leaf stores an eligible fixed, reference-free object pair
in sixteen bytes. Ordinary mutation decodes the whole leaf into a `Vec<Group>`,
then encodes and writes its 776-byte node even when one pair changes. This
candidate walks admitted node bytes and retains only the matching key/pair or
an append position. A fitting replacement writes sixteen bytes; a fitting
new hash writes its 24-byte group and eight-byte header. Both payload ranges and updated metadata publish together through the existing
public Store author API. Root writes remain checked allocation writes; child
writes use the admitted private ranges. One revision publication suffices for
the operation, instead of revisions for each internal write plus metadata.

Lookup still compares decoded keys using `Eq`, and replacement encodes the
stored key representative. Value observation and user callbacks precede all
writes. Full leaves, exact-hash collisions and external profiles retain the
existing mutation algorithm; fallback decodes the already-read leaf without a
second directory traversal. Missing branch creation retains the existing full
branch publication. Removal, structural clear, cursors, physical layout,
contract fingerprints and reference ownership are unchanged.

The new routing callback does not return a whole node. A rare missing branch
boxes its child array; common routing returns a child address, selected inline
pair or append position. This avoids repeating the large returned-aggregate
problem observed in the rejected Round 7 RTree experiment.

Tests cover full-leaf hits, reused group positions, exact collisions and splits,
all mutation API return values, stored Eq representatives, bounded object strings,
decode/encode ordering, callback rejection, mixed churn, reopen, cursor revision
and bounded clearing in both storage placements. The existing inline, canonical,
reference, upgrade and scoped suites remain part of qualification.

This changes temporary decoding and persistent write extents, not allocation
geometry. A smaller write does not guarantee a proportional IC instruction
saving; region history and generic fallback code generation remain measured
controls. The standalone screen is all 522 HashMap/HashSet API cases at
100/10,000/100,000 entries in both placements.
