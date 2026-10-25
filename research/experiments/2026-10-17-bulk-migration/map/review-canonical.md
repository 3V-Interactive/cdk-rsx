# Independent ordinary-workload review

Reviewed provisional run `bench/results/2026-10-18-003642` against the complete
baseline `bench/results/2026-10-17-225442/merged/api.json.gz` (SDK `1eadee2`).
This review made no SDK edits, builds, benchmark calls or canonical tool changes.
It is a **research comparison of the unchanged old catalog**, not a successfully
published current-API canonical run and not qualification of the later lean
Hash source.

The canonical merger correctly refused publication: the candidate declares
`HashMap::extend_batch` and `HashSet::extend_batch`, while its frozen old inventory
does not classify those new methods. That failure and all original measurements
remain unchanged. Neither method is claimed as measured here. A separately
reviewed new catalog and its own canonical run remain necessary.

## Scope and input checks

[The limited research reader](compare_canonical_old_catalog.py) uses the existing
hash-pinned suite validator and archived reporter/checker. It first validates the
real old declarations/classifications against the canonical baseline. It then
scans the candidate's archived Rust binding sources and requires **exactly** the
two added inherent declarations, with their exact owner/source fields and no
removed or changed old declaration. The new declarations are retained in the
receipt as unmeasured; they are not filtered into a false current-API pass.

The old benchmark fixture, runner, protocol, case catalog, inventory, tooling,
lockfile and compiler flags are byte-identical. Both runs use exactly the same
runner, PocketIC16 binary/version and toolchain. All 445 candidate inputs match
their source archive and before/after build manifests (manifest SHA256
`efa23eb31b16c7b61050a7d91e23d9444d1d329beeee786f8ad65c03b880bc69`).
The provisional SDK includes the ordered-authoring follow-up: `map/bulk.rs`
SHA256 `2fb8c859...` and writer `c74c0c04...`, rather than migration-only `ad36`.

All 78 original workers completed successfully and own disjoint requested
cohorts. The reused execution verifier checks raw worker hashes, exact sample
union, plan/launcher and before/after guards, timestamps, successful process
cleanup, artifact identities and every compiler-emitted dependency closure.
The 26 provisional Wasms and their DID/inspect/memory sidecars were independently
secured before any final rebuild; the [archive receipt](evidence/canonical-003642/artifact-archive.json)
records all 105 unchanged files. Later partial or failed rebuild outputs are not
substituted into these measurements.

Negative controls reject an unrelated method addition, old declaration removal,
a missing reviewed addition, changed declaration source, missing trial and
unknown workload label. The canonical gate itself is not weakened or rerun with
altered inputs.

## Results

[The complete receipt](evidence/canonical-003642/comparison/summary.json) contains
2,940 old cases, 8,820 samples and 10,634 distinct per-case message steps. Every
instruction, complete step and memory record repeats exactly across all three
restored samples on both sides.

| Interval | Lower | Equal | Higher |
|---|---:|---:|---:|
| Aggregate body instructions | 34 | 2,742 | 164 |
| Aggregate inner instructions | 34 | 2,742 | 164 |
| Individual message body | 42 | 7,666 | 2,926 |
| Individual message inner | 42 | 7,666 | 2,926 |

Every change is in Map/Set; the other eleven families' operation costs are equal.
The greatest aggregate increase is 0.004980% body / 0.004989% inner (retained
10k Set bounded retain). The greatest individual-step increase is 0.005674%
body / 0.005712% inner (retained 10k Set bounded clear, +728 instructions).
The largest single-step absolute increase is 6,252 instructions in 100k Map
`from_iter`, less than 0.000260% body. Accumulated bounded retains therefore have
larger absolute totals without a large per-message jump. These are real
nonzero residuals, not a claim of zero regression or a precise codegen cause.

The substantial decreases are ordered copies/Set combinations: for example,
100k stable Set union improves 71.21%, and Set copied improves 70.52%.
[All aggregate rows](evidence/canonical-003642/comparison/instructions.csv),
[all aggregate increases](evidence/canonical-003642/comparison/increases.csv) and
[all increased message steps](evidence/canonical-003642/comparison/step-increases.csv)
are retained. No meaningful ordinary-operation regression was found within this
matched old workload, subject to the explicit residuals above.

All 118,464 available operation-boundary memory comparisons and 429,648
available step-boundary comparisons are equal. The 216 / 1,072 unavailable
comparisons remain unavailable; no zero is substituted. These are committed
snapshots, not allocation traffic, transient peak or tracked-region metrics.

Final SDK attribution requires the parent's separate fresh-build lineage check:
only byte-identical final old-fixture Wasms can inherit these actual measurements.
A failed or partial build is insufficient. The new API catalog and focused
Hash/Map fixture gates have independent scopes and receipts.

Reproduce with the archived artifact bytes present, using a fresh owned output
directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 compare_canonical_old_catalog.py --root /srv/shared/code/icrustmem --output <new-owned-output>
```

The completed raw workers are now preserved as deterministic tracked gzip
[shards](evidence/canonical-003642/shard-archive.json). The updated reader can
fall back to those exact decoded bytes when an original JSON file is absent;
`--archived-shards-only` verifies replay without removing any original. The
[preservation notes](evidence/canonical-003642/README.md) distinguish tracked
worker data from ignored source/binary prerequisites. The original comparison
and historical reader bytes remain unchanged; archive replay has a separate
receipt and does not change the canonical failure.
