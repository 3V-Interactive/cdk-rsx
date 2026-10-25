# Round 7 matched comparisons

This directory contains read-only archive validators and reporting code. The
unchanged `bench/run.sh` owns compilation, PocketIC, canonical selected/full
publication, process cleanup and recovery-journal cleanup. No custom launcher or
alternate benchmark API is added here. Historical tools and evidence stay intact.

This is the minimal successor of the reviewed round-6 adapter: the suite reader
and its archive tests are byte-identical; comparison arithmetic and provenance validation are unchanged. This successor
updates only the baseline pin and round labels; the existing all-three-size requirement remains unchanged. No canonical benchmark files change.

Every comparison requires the exact round-7 `baseline.json`: accepted commit
`cf3cede10a7d253714afdfe66b6c6769ceaaffb4`, full `055802` gzip raw, 13 families,
2,940 cases and three trials. The adapter requalifies archived sources, compiler
closures, catalog coverage, actual Wasms, worker sample unions and cleanup. The
candidate must preserve the control's runner, PocketIC/toolchain, benchmark
source/protocol/fixture/catalog, measurement intervals and workload. Production
Store/Collections/SDK changes may alter Wasms; changing the benchmark itself
invalidates this matched comparison.

After canonical publication, run from the repository root:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 research/experiments/2026-10-17-round7/reporting/matched.py \
  --baseline-metadata research/artifacts/2026-10-17-round7/baseline.json \
  --candidate bench/results/CANDIDATE/merged/api.json.gz \
  --profile research/experiments/2026-10-17-round7/profiles/hash.json \
  --candidate-metadata research/artifacts/2026-10-17-round7/CANDIDATE/candidate.json \
  --mode screen \
  --output research/artifacts/2026-10-17-round7/CANDIDATE/comparison
```

`--mode screen` requires one candidate trial versus all three control trials;
repeatability is unavailable/null. `--mode confirm` requires three trials for
every selected cohort. Both modes require sizes **100, 10,000 and 100,000** for
each selected family. Profiles are explicit rectangular arrays of
`[kind, placement, size]` triples; both placements are required, and every selected
cohort must contain its full frozen operation catalog. `--mode full` requires
all 78 cohorts and three trials; omit `--profile`. The output directory must be
new. No partial samples or fake merged full suites are accepted.

Optional `--candidate-metadata` records the exact frozen owner-supplied identity
JSON, binding its patch/source/native declarations as context. It does not infer
acceptance or replace the measured source archive, compiler and execution proofs.

The comparison preserves operation counts, units, timed message count, requests,
preparation/finalization/check requests and exact logical entry counts. Only
opaque NodeStore request identity bytes are normalized across implementations;
their count and encoded widths stay exact. Each run must still have passed its
unchanged frozen runner's logical oracles. Raw outputs need not be byte-identical:
those existing oracles allow allocated NodeIds and population ID hashes to vary,
unordered Hash prefix subsets, and RTree ordering/visited costs. The comparison
does not replace or weaken these per-run checks with a new permissive oracle.

Outputs:

- `instructions.csv`: independent medians for body and inner, absolute old/new,
  deltas, percentages, trial ranges and counts.
- `regressions.csv`: every case that increases in either interval, including
  inner-only regressions; never just a top-worst list.
- `population-memory.csv` and `operation-memory.csv`: committed snapshots before,
  after and maximum observed at message boundaries, with exact metric availability
  and repetition. These are not allocation traffic, temporary peaks or dirty pages.
- `memory-changes.csv`: all changed metrics/availability, separately from unchanged
  and unavailable values. Bloom cardinality remains null; absent counters are not
  zero-filled.
- `repetition.csv` and `summary.json`: complete counts, explicit screen/full scope,
  exact pinned inputs and output table hashes.

Read cases execute inside updates with immutable scopes, not actual queries. Body
includes scope entry/finalization; inner excludes it. Both exclude Candid and
host verification, and neither is whole-call billed work. RTree full paged loops
use an in-memory cursor within one update, not decoded pagination across messages.

Offline checks (no builds or canister execution):

```sh
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover \
  -s research/experiments/2026-10-17-round7/reporting -p 'test_*.py' -v
```

The pin derives source identities from frozen 055802 archives and git objects at
`cf3cede`, never from moving candidate source. Exactly one measured source differs
from that commit: the already reviewed `tree_access.rs` test-expectation correction
recorded in the pinned round-6 successor receipt. All 420 other measured inputs
match the commit. Production and benchmark inputs are unchanged by that lineage.
