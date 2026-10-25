# Round 3 measured candidates

The control is clean commit `1f0076f4e40a2863da31446490a54646f12af445`
and the complete `2026-10-17-022339` thirteen-collection benchmark. The
[baseline receipt](../../archive/artifacts/2026-10-17-round3/baseline.json) pins its
compressed raw data, 411 source inputs, 26 Wasms, runner and qualification.
Do not use the historical nine-collection controls for this round.

Candidate owners prepare isolated patches against that commit. The measurement
owner alone applies reviewed patches to the canonical tree, runs the relevant
native checks and freezes the exact source before building. Record the patch,
compiler inputs, actual Wasms, ordinary runner and source guards for each
standalone candidate. Reverse the candidate patch before screening the next
independent proposal; combine selected changes only after source review.

The ordinary benchmark requests, timed workloads, protocol, fixtures and
verification stay unchanged. The existing `bench/run.sh` supports complete
selected catalogs without a new canister or measurement endpoint:

```sh
BENCH_KINDS=hash-map,hash-set BENCH_SIZES=100,10000,100000 \
  BENCH_TRIALS=1 BENCH_JOBS=24 bash bench/run.sh
```

The [profiles](profiles) initially select HashMap/HashSet (12 cohorts,
522 cases), RadixMap (6 cohorts, 306 cases), or every family at sizes 100 and
100,000 (52 cohorts, 1,960 cases) for shared-layer changes. Every selected
cohort runs its complete catalog in both placements. A one-trial screen is
exploratory and compares its sole observation with the three control trials;
it does not establish repeatability. Inspect whole-body and inner costs,
all residuals, committed memory and the actual operation semantics.

The final reviewed combination runs the unchanged full 8,820-sample suite at
three trials. Run relevant actual IC qualification as well as native/static
checks; storage and runtime changes require the existing application/SDK and
new-collection lifecycle fixtures. Independent validation gates acceptance.

Reuse `bench/target` and `ver1/target`. Source changes and canonical artifacts
stay frozen while a guarded benchmark executes. Under the final freeze,
application qualification in `ver1/target` may overlap immutable benchmark
execution. Use the official launcher's short owned temporary paths and cleanup;
retain compressed raw evidence and remove verified plaintext duplicates only
after archive validation.

The earlier round-two profiler provides a reviewed collector and paired
ordinary/prepared/instrumented design, but its copied source and addresses are
historical. Port only a justified uncertain case to current source. Instrumented
phase/event costs disclose perturbation and never replace ordinary benchmark
acceptance. A native ordered-address test can establish an access sequence,
but cannot prove which access incurred an IC tracking charge.
