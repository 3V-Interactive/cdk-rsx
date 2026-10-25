# Adopted const SHA-256: qualification and replay

The SHA-256-only fixed-rotation fork is qualified at `988761be`, based on selected
main `830e9b5f`; `00a82795` updates five additional benchmark lockfiles only.
Root adopted these as `5a371b65` and `dacd875f`. No build tools, validation,
workflow definitions, contract framing, graph limits or persisted versions change.

`cdk-rsx-const-sha256` mechanically specializes the pinned upstream SHA-256 arm,
keeps its constants/update/padding/rounds, and replaces ten nonzero fixed rotations
with equivalent unsigned shifts/OR. It removes unused SHA families and the
redundant 32-byte outer digest copy. Store changes one dependency and import.
The graph implementation is byte-identical to the base; the framing module differs
only in that import. The crate includes upstream authors, exact provenance,
modification notice and standard declared MIT/Apache license texts. Its NOTICE
explicitly distinguishes the empty upstream license file from the supplied
standard template; no copyright holder/year was invented.

| Gate | Result |
| --- | --- |
| SHA / Store / derive, all features | **353 passed**, one existing ignored doctest; 17.75 s |
| Independent const SHA-256 vectors | **24 cases**, including padding/block edges and split updates; plus cloned-state branches |
| Unmodified static codec/root/derive/graph harness | **101 checks passed**; 32.18 s |
| Ordinary quickstart canonical control and candidate | Both passed fresh native Candid, Wasm preparation, inspection and final Candid validation |
| Populated SDK screen | **96 rows / 288 intervals / 2,568 measured calls passed**, sizes 100 and 100,000, three trials |

The SDK screen reuses the qualified runner, observer, upstream artifacts and
selected NativeMap control. Every interval's whole-entry metered instructions,
actions, outcomes, inspections and reported memory match exactly across retained,
stable, heap and upstream controls. All 96 case means therefore have zero
instruction change; there is no runtime speedup claim. The native/Wasm SDK builds
take 11.13 / 5.42 / 4.02 seconds; execution takes 18.88 seconds. The independent
[IC audit](qualification/const-sha-product-2026-10-19/independent-ic-review.json)
rechecks the raw comparisons without rerunning the gate.

## Artifact identity and limits

The small canonical pair has identical fresh 189-byte DID, all four root/module
value/object contracts, memory metadata and inspection output. Graph bounds remain
depth 256 and 16,384 visits. Both prepared Wasms are 842,129 bytes, but their hashes
**differ**: control `e409db1d…`, candidate `05d68495…`. Static operator counts match
(259,921 operators, including 5,801 SIMD operators); these are not execution counts.

Pinned `wasmparser 0.262.0` inspection finds differences in function-type ordering,
elements, code, data and names, rather than only custom metadata. Comparing bodies
by numeric index finds 447 differences among 1,162 defined functions; indexes were
not normalized by function identity. Rust crate disambiguators also change in the
name table, consistent with dependency-driven compiler ordering. This is not a
complete code-equivalence proof. No prepared-byte or function-body identity is
claimed; actual SDK behavior and metering were measured instead.

Small canonical control/candidate wall times are 60.66 / 14.84 seconds with
different dependency-cache temperatures, so they are operational costs, not a
matched speedup measurement. The separate [larger fixed-rotation prototype](const-sha-four-native-2026-10-19.md)
measured a matched Fourcans native build reduction of 48.89%. That experiment is
distinct from this product qualification and from the older rejected unrolled
experiment. No new heavy RRT build or IC throughput gate was run in this lane.

## Frozen inputs and replay

All **355 SDK input hashes** match before build, after build and after execution.
Both `ls-tree` and `git show` pin every SDK crate file to `988761be`; both Cargo
checksum freshness and content fingerprints are enabled. The three SDK builds
generate fresh native interfaces with the ordinary feature sets and verify all
18 completion-marker outputs. The small pair verifies another 12 outputs.

The [lock audit](qualification/const-sha-product-2026-10-19/lock-audit.json)
covers five SDK/workspace/fixture locks and five benchmark-consumer locks. Each
changes only the registry SHA package to the local prefixed package and Store's
dependency edge; all other package records, including duplicate names/versions,
are preserved. The benchmark preflight permits exactly that substitution in its
one affected pinned lockfile; every other benchmark input remains byte-identical.
Historical research/control locks are retained as evidence, not runtime aliases.

The [receipt](qualification/const-sha-product-2026-10-19/receipt.json) indexes
compact candidate results/source guards, producer/Cargo provenance, marker hashes,
the small canonical pair, inspection helper and replay launchers. It references
the existing SDK control by SHA-256 `da5c58e3…` rather than duplicating its packet.
Candidate results hash is `644c837f…`. Full digests and paths are in
[proof.json](qualification/const-sha-product-2026-10-19/proof.json).

Replay uses the archived `run-sha-sdk-app.py` and comparator from a clean checkout
of `988761be` plus `00a82795`, sourced `ver1/tools/env.sh`, the qualified runner/
observer/upstream files at their recorded hashes, and exclusive warm SDK targets.
The launcher records exact commands, three trials, four runner jobs, sixteen build
jobs and a short temporary directory. The static harness runs unchanged. Both
SDK targets were released after the pass; no further builds were run for this
report. Counted-ownership plus SHA integration is qualified separately.
