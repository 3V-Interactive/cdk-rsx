# Round 8 matched comparisons

The accepted control is commit `80b18c3033a065ad1305d2163fa5f6d3c4932197`,
full run `114639`: 13 families, 2,940 cases and 8,820 samples. The pin derives
from frozen archives and exact git objects, never moving candidate source.
`bench/run.sh` continues to own builds, measurement, publication and cleanup.
No new launcher, fixture or archive format is introduced.

This is a narrow successor of the reviewed round-7 adapter. Its suite reader,
archive validation and comparison arithmetic remain unchanged. The baseline has
424 recorded source inputs: 422 match the accepted commit exactly. The remaining
two are the already approved post-qualification changes recorded in
`round7/post-qualification-wording/applied.json`:

- A Sequence comment clarifies that a requested logical window does not bound
  allocator capacity. It does not change executable collection code.
- The runner's `hash_split_probe` description now calls key100123 a historical
  baseline16 partition probe, not a selected32 split guarantee. Requests,
  timed fixture code, oracles and catalog remain unchanged.

The baseline's source, description and runner binary retain their original
identities. Candidate source must match the exact successor benchmark manifest;
only `runner/src/bin/api.rs` differs from the measured benchmark manifest.
Comparison permits only the exact old-to-new `workload.hash_split_probe` string
replacement. Every other workload field is equal. Both the old and rebuilt host
runner have exact binary pins, with the controlled successor build receipt
included in the baseline inputs. An arbitrary internally consistent runner hash
is rejected. No raw data is rewritten or relabelled.

After canonical publication, run from the repository root:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 research/experiments/2026-10-17-round8/reporting/matched.py \
  --baseline-metadata research/artifacts/2026-10-17-round8/baseline.json \
  --candidate bench/results/CANDIDATE/merged/api.json.gz \
  --profile research/experiments/2026-10-17-round8/profiles/hash.json \
  --candidate-metadata research/artifacts/2026-10-17-round8/CANDIDATE/candidate.json \
  --mode screen \
  --output research/artifacts/2026-10-17-round8/CANDIDATE/comparison
```

Screens require one candidate trial versus three control trials, with
repeatability unavailable/null. Confirmation requires three trials. Each selected
family must cover all three sizes (100, 10,000, 100,000), both placements and its
complete catalog. Profiles are explicit rectangular `[kind, placement, size]`
arrays. Full mode derives all 78 cohorts and three trials; omit `--profile`.
Outputs must be new repository directories.

The frozen reader verifies source archives, compiler input closures, actual Wasms,
gzip shards, exact sample unions, source/runner guards and completed cleanup.
PocketIC, toolchain, protocol, timed fixture, catalog and oracle requirements
remain exact. Optional candidate metadata records owner context, not acceptance.

Outputs remain instructions, all body-or-inner regressions, population memory,
operation memory, memory changes, repetition and the comparison summary. Only
opaque NodeStore request identities are normalized across layouts; their widths
and counts stay equal. Existing per-run logical oracles still verify results.
Bloom cardinality stays null; absent memory counters are never zero-filled.

Read workloads execute inside updates, not queries. Body includes scope entry
and finalization; inner excludes them. Neither interval is a whole billed-call
cost. Memory figures are committed snapshots and maximum observed message-boundary
snapshots, not allocation traffic, intra-call peaks or dirty pages. RTree full
paged loops use one update and an in-memory cursor.

Offline checks do not build or execute canisters:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s research/experiments/2026-10-17-round8/reporting -p 'test_*.py' -v
```
