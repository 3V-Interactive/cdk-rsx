# Research notes and reports

For the implemented system, start with the [SDK documentation](../docs/README.md).
Research records investigated designs, measured revisions and rejected or
incomplete approaches; its APIs and conclusions may have been superseded.

| Subject | Catalog |
| --- | --- |
| Recorded SDK performance and measurement scope | [Benchmarks](benchmarks/README.md) |
| General designs, profiles and implementation attempts | [Experiments](experiments/README.md) |
| Cryptography investigations and algorithm measurements | [Crypto research](crypto/README.md) |
| Formal-method feasibility, risk assessments and source reviews | [Verification research](verification/README.md) |
| Superseded guides and older written reports | [Archive](archive/README.md) |
| Notes recovered from removed worktrees | [Worktree recovery](experiments/worktree-recovery/README.md) |
| Compute and memory design note | [Game of compute and memory](game_of_compute_and_memory.md) |

All authored research belongs under this directory, grouped by subject and then
by experiment or recorded benchmark. Keep method, source identities, findings,
limits and useful summary tables. Active product documentation belongs with its
crate or in `docs/`; active formal specifications and proof harnesses belong in
`verification/`.

New generated results, traces, receipts, binaries, copied source snapshots and
archives stay untracked in ignored `tmp/` or disposable `playground/` output and
are removed after findings are recorded. Reusable benchmark source and genuine
test vectors belong with their benchmarks or tests.

Historical reports retain their recorded revisions, paths and hashes. Those
identities do not imply that raw files or original checkouts are still available.
Reproduce measurements with fresh runs rather than reinterpreting old receipts.

To inspect a cited SDK file in a public checkout, look up the original commit's
published counterpart and use the same path with `git show`. The two reviewed
commit mappings are recorded in the [documentation checker](../tools/check-docs.py).
