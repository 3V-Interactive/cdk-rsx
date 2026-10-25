# Recorded round-four tools

These are the actual round's orchestration, comparison and publication scripts.
They do not replace the [canonical build guide](../../../../docs/building.md)
or [measurement rules](../../../../docs/benchmarks.md). Paths and source IDs in
the plans intentionally identify the recorded local inputs.

`build-cohort.py` leases one warm target for five canonical artifacts;
`run-cohort.py` starts five independent suites as their artifacts become ready.
`check-main.sh` records the combined native checks. The benchmark implementations
remain in `bench/minima/` and `bench/minima-papers/`.

`compare-round.py` and the Main plan compare the existing 378 cases using the
earlier shared comparison helper. `compare-batches.py` checks the new 48-case
lane, including primary raw charges. Independent bounded-profile and raw
reviewer receipts are separate. `check-compare-round.py` records fail-closed
comparison checks without running a canister.

`render-report.py` publishes the saved Main comparisons. `pack-evidence.py`
freezes this round only; the [previous packet](../../2026-10-22-minima-round-three/evidence/README.md)
is reused. `verify-evidence.py` checks stored archive bytes, not omitted raw,
source or toolchain inputs. The packet is not a self-contained runner environment.
