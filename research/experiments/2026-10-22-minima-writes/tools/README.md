# Final v3 evidence invocations

Selected compiled source: `2512e70ea26cf466d612e3302151fc38eafeec0d`.
Guest/result root: `playground/minima-writes-20261022/results/final-main-v3`.
Hosts run from Main; manifestRoot and hostRoot are independently pinned as Main.
No invocation below builds code, invokes a canister or reruns a native test.

The prepared final426 plan and RRT reuse proof have already passed. Do not rerun
source preparation against a later documentation commit; the plan pins the exact
frozen compiled sources and canonical manifests must match it.

After all five existing gates have `PASS` result files and owned shutdowns:

```sh
python3 -B /srv/shared/code/icrustmem/playground/minima-writes-20261022/results/papers/main-v3-existing-tools/compare-existing.py --out /srv/shared/code/icrustmem/playground/minima-writes-20261022/results/papers/final-existing426-comparison
```

This audits fresh v3 and saved qualified round-four primary traces, exact public
interfaces, compiler settings, source closures, hosts, all business replies,
lifecycle/profile counters and runtime identities. It produces the complete426
function CSV, JSON and family coverage. Never substitute C or f8 statistics.
Copy the resulting three files into study `existing426/` only after PASS.

The f8 cohort is preserved independently under study `intermediate/main-v2/`;
its paired156 raw audit, report and old426 outputs are immutable intermediate
evidence. Full f8 artifacts/results remain in `results/final-main-v2`.

When parent comparison/report and independent paired v3 write audit are complete,
copy the audit unaltered to study `reviews/final-write-audit.json`. Recheck that
study `writes/comparison.json` and the report name v3, then freeze study tools.
The compact packer is adapted from r4 and includes only this round's captures,
source/native/review history and derived products. Old controls are referenced
by hashes in `reused-controls.json`, not repackaged.

After all final cohorts/owned runners ended and final report source is frozen:

```sh
python3 -B /srv/shared/code/icrustmem/playground/minima-writes-20261022/results/papers/final-packet-tools/pack-evidence.py
python3 -B /srv/shared/code/icrustmem/playground/minima-writes-20261022/results/papers/final-packet-tools/verify-evidence.py /srv/shared/code/icrustmem/research/experiments/2026-10-22-minima-writes/evidence
```

Packer refuses an existing evidence directory and unfinished gates. Preserve
failure statuses: baseline/C original131 rows failed, initial Main54 build/native
compile failed, retry144 and both completed f8/v3 cohorts remain distinct. It
validates gzip/raw trace receipt hashes and omits only top-level `modules`.
Every other parsed JSON value, including discarded-attempt costs, survives.
Raw/debug/source wrappers/server binaries stay at pinned omitted paths. Stored
members are independently stream-verified; this is not full source/environment
reconstruction. No cleanup is authorized. Protected user files are never inputs.
