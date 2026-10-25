# Hold source indices until cutover: diagnostic P1

Frozen source `2c0564e706ca54f64747df37eb055b2535a5506c`; full SDK inventory
SHA256 `11bbd6e2648a82d6153a415f45c529dc8887677a3c4b59ed97b12dd93cbee41a`.
This is a diagnostic after the original `6c8f999` failed the IC ordinary-operation
gate. It is not accepted and has no opaque-child extension.

## Why this experiment

The original flat prototype passed actual IC first/middle/final post-release
traps at 16/64/100 entries, source alias rejection, target-source adoption
rejection, declaration read proof `[100,0,50,99]`, and kept-reference count two,
for both placements. Independent raw receipts live in the IC lane; the derived
[gate summary](evidence/ic-original-gate-summary.json) pins their hashes and
checks restored module hashes/statistics and callable V1.

The matched ordinary-operation gate has 60 comparisons, each repeated three
times from the same restored population snapshot: 18 higher, 33 lower, 9 equal.
Stable 49,152-entry maximum insertion increased 484,178 instructions (21.28%),
the 32-to-33 split increased the same count (18.54%), and removal increased
160,009 (4.55%). Retained 100-entry maximum insertion increased 84,055 (6.45%).
These remain real costs; no page-charge subtraction or normalization is applied.
The lower complete installation prefixes (4.29–9.34%) and roughly 956 MB to
550 MB grown backing at the 128 MiB source cohort do not override that failure.

The recorded group reservations match at every base and post-operation state.
Candidate allocated blocks/bytes are consistently two/512 lower, while every
recorded ordinary-operation change in live/retired resources, allocated blocks,
allocated bytes, descriptor pages, group reservation and private-pool counters
matches. Thus these measured cases do not exhibit the earlier deferred payload
capacity-growth mechanism. This does not prove identical individual slab sizes
or physical footprints.

Several costs differ by about 80,000-instruction quanta. The IC peer has confirmed
that retained-region access and dirty tracking can each produce such charges in
the measured replica. Physical addresses, including both persistent metadata and
surviving Rust heap/stack placements, can differ after a different conversion
history. The arithmetic alone cannot identify which regions were touched or
attribute every residual instruction. Native logical 4 KiB/64 KiB traces exclude
Wasm heap/stack and do not establish the actual IC tracked union.

## One narrow policy

P1 keeps every source leaf index and branch block live on the source allocation
list until existing post-cutover generic disposal. During traversal it releases
and trims only whole source payload slabs, after their values are in the target.
It never trims the source Index group during construction. The Store driver,
proofs, mapper, target `put`, topology and normal operations are unchanged.

This removes early transfer of the old Index fragments. It does not guarantee
coherent target index placement: globally released payload extents can still
satisfy the target Index group's refills. The next step is exact ranges and the
same worst operations, before a broad matrix or another policy. There is no new
ownership-transfer API, per-entry free, removal/rebalancing, journal, runtime
policy switch, or transient vector of held block IDs.

The research observer's ABI is unchanged. `Progress.index` identifies the
consumed index block, which is now held until cutover; `Progress.payload` is the
slab released by that step. Hooks remain after target writes and payload
release/trim. Primary instruction artifacts use `NoObserver`.

## Focused native verification and reproduction

[Seven focused native tests pass](evidence/native-payload-only.txt), including
all six previous semantic/rollback tests. The new case uses 257 fixed 2048-byte
values in each placement and checks every mapped byte, preserved placement,
target reuse of source payload offsets with fresh incarnations, exclusion of
every old source index offset from the target at cutover, and later insertion,
lookup and removal. The index assertion proves only that exclusion, not a page
coherence property. The initial compile receipt caught three test-fixture
plumbing errors; the final source and all seven tests pass.

The native command/environment is the [original report's command](README.md),
with a fresh evidence output path. Formatting and source whitespace checks pass.
The before/after SDK inventories match. The static API is unchanged; its seven
actual-build compiler contracts were qualified at `6c8f999` and were not rerun
for this allocation-order-only variant.

Main does not contain this research API. Reconstruct the pinned source using
[source/payload-only.patch](source/payload-only.patch), SHA256
`abbda5dce4d1e8eb8bc1a4a23c7b7073422f8a93eaf1adfb6fbc297d25a7ecf8`,
on baseline `1eadee26811bbee62521ae24abee52154adda695`, following the
[source reconstruction guide](source/README.md). The patch includes the complete
SDK prototype and does not require the original candidate branch. A temporary
index reconstruction matches the complete P1 SDK tree exactly.

Independent IC primary measurements and allocator/native trace work use secured
original artifacts/source snapshots. P1 source stays frozen during its gate.
