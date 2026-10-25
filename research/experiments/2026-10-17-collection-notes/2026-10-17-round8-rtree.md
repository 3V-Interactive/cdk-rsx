# Round 8: caller-owned RTree removal results

Baseline: `80b18c3`, including the qualified Round 7 caller-owned node loader.
This isolated candidate changes only removal's transient result passing. It is
provisionally selected for the final composition after source review, 26 passing
native checks and a 132-case PocketIC screen with 36 improvements, 96 ties and no
regressions. Final composition and lifecycle qualification remain separate.

Round 7 removed Node return copies from loading and search, but recursive removal
still returned `Option<Node>`. Its actual Wasm retained two 440-byte child-result
copy sites and a 448-byte successful return; the removal frame grew from 144 to
1488 bytes. The final combined small-tree remove32 cost remained +6.00% retained
and +5.64% stable against the pre-Round-7 baseline. These are the concrete target,
not evidence that removing source-level copies must improve IC performance.
See the [Round 7 codegen record](2026-10-17-round7-wasm.md).

`remove_at` now takes a caller-owned `&mut Node` and returns `Result<bool>`.
The root caller supplies its working node. Every branch owns one separate child
buffer and reuses it across candidate subtrees; only a `true` result authorizes
consuming that output. The existing decoder resets the leaf flag and occupied
length and replaces the occupied prefix. An error propagates before output is
consumed, while a false subtree performs no persistent mutation or reinsertion.
The root's existing buffer is reused during collapse after reinsertion.

Traversal order, first matching duplicate, node-budget charge sites, occupancy,
condensation, reverse reinsertion, root collapse, revision publication and the
400-byte persisted representation are unchanged. Search, insertion and splitting
are byte-identical source. No new unsafe code, dependency or omitted guarantee
is introduced. The private output buffers cannot alias their live parent.

The [submitted Wasm inspection](2026-10-17-round8-wasm.md#rtree-removal-caller-output-removes-aggregate-returns)
confirms that both placements remove all three old bulk-copy sites (440, 440 and
448 bytes), and the recursive removal frame shrinks from 1488 to 592 bytes.
The remaining 441-byte child-buffer initialization occurs after the non-leaf
check and before the child loop. Leaves skip it and unsuccessful candidate
children reuse it; a branch still initializes it when no child bounds match.
Search, insertion and split retain the control's emitted shapes.

Recursion remains bounded by 64. Individual function frames do not establish
peak Wasm stack or charged region counts. Node source ranges are unchanged,
while transient heap/stack history can still affect IC instructions. The
measured improvements are consistent with removing result materialization,
without attributing every saved instruction to the static copy sites.

The frozen [source, patch and manifest](../2026-10-17-round8/rtree/manifest.json)
are isolated under `experiments/2026-10-17-round8/rtree/`. Production source hash:
`9e6b12c9e4982d81e4758d324d32fd0e7480ba3c18931b28742efd22043b10c4`.
The focused test uses 131 equal rectangles with unique values, so a late match
must traverse earlier overlapping subtrees unsuccessfully. In both placements,
full misses preserve persistent bytes and cursor validity; every insufficient
budget restores both backings and the cursor; successful removal preserves the
remaining multiset after reopening and invalidates the old cursor.

The [native receipt](../../archive/artifacts/2026-10-17-round8/rtree/native-execution.json)
records 26 passing executions across spatial, spatial_condense, spatial_private,
tree_access, spatial unit tests and the new spatial_remove_output test. Existing
cases cover duplicates, extreme bounds, multilevel condensation and every
reinsertion budget boundary. Independent source, focused-test and IC reviews
passed the frozen source.

The [131508 screen](../../archive/benchmarks/results/2026-10-17-131508/merged/api.json.gz)
covered the complete unchanged 132-case RTree catalog at 100, 10000 and 100000
entries in both placements, using one candidate trial against three control
trials. The [matched summary](../../archive/artifacts/2026-10-17-round8/rtree/comparison/summary.json)
records **36 improvements, 96 ties and zero losses** for both whole-body and
inner instruction counters. All 7920 available operation-memory fields tie;
these snapshots do not measure transient allocation traffic or intra-call peaks.

| Remove 32, whole-body instructions | Retained control → candidate | Stable control → candidate |
| --- | ---: | ---: |
| 100 entries | 1,166,754 → 988,988 (−15.24%) | 1,375,956 → 1,198,190 (−12.92%) |
| 10000 entries | 5,250,528 → 4,842,306 (−7.77%) | 5,425,072 → 5,016,850 (−7.52%) |
| 100000 entries | 22,592,174 → 21,975,964 (−2.73%) | 20,101,098 → 19,484,888 (−3.07%) |

Single removals improve 0.84–2.79% retained and 1.02–1.53% stable across sizes.
The catalog's unsuccessful removals improve by 10–12 instructions despite the
retained branch initialization. Search/insertion and other controls tie. The
[complete instruction table](../../archive/artifacts/2026-10-17-round8/rtree/comparison/instructions.csv)
retains both counters for every case; no repetition-qualified or final composed
result is claimed here.

The candidate is selected for final composition. No split experiment is needed
this round; insertion's separate owned split results remain unchanged. Final
acceptance still requires the composition's repeated measurements and actual
canister lifecycle/rollback qualification. Frozen sources and manifests remain
the original screen inputs rather than being rewritten after execution.
