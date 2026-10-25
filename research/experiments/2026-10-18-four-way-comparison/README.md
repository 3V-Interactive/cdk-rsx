# Matched Map comparison

The final suite uses the integrated SDK from main commit `c5bc5b7` (its compiled
SDK inputs equal selected `83ef596`), and benchmark source `f70aa64`. Eight fresh
Wasm artifacts cover three minimal RSX canisters and one upstream canister with
stable and heap modes; each has V1 and changed-business V2 code.

The [protocol](protocol.md) and [upgrade boundaries](upgrade-protocol.md) define
the comparison. Run `bash bench/four-way/run.sh` from the repository root to
rebuild and repeat all five controls, three sizes and three trials.
The [dated tables](../../archive/benchmarks/reports/bench-2026-10-18-130710-four-way.md) include all sizes,
operation bodies, complete-call debits, memory and upgrades.

[Complete compressed results](final-2026-10-18-130710/results.json.gz) contain
15 ordinary cohorts, 545 committed population updates, 765 isolated points,
5,760 consecutive calls, 1,440 fixed-stack calls and 45 actual upgrades. All three
isolated trials have identical body/hot instruction counts and cycle debits.
Three durable controls preserve every record and the latest custom sentinel;
two plain heap controls reset. Every upgrade starts with the same N+2 entries.
No new trap/failed-upgrade qualification is claimed for this upstream fixture.

The [audit receipt](final-2026-10-18-130710/audit.json) recomputes outcomes and
balance accounting. [Artifact identities](final-2026-10-18-130710/artifacts.json),
[build lineage](final-2026-10-18-130710/build-lineage.json), and the three source
inventories identify exactly what ran. All 300 inputs match before build, after
build and after execution. Wasm binaries and caches remain untracked; compressed
JSON preserves the full observations without duplicate per-cohort files.

After measurement, the parent added the report generator and its final invocation
to `run.sh`. The [reporting-only receipt](final-2026-10-18-130710/post-run-reporting.json)
records that delta; SDK, fixture and runner inputs remain unchanged. The strict
historical `audit.py` compares source against its current checkout, so rerun it
from frozen benchmark commit `f70aa64`, rather than treating a later reporting
revision as the measured orchestration. The original audit receipt is preserved.

Operation-body and hot-loop instructions, observed complete-call cycle debits,
wall time and memory capacity have separate units. The wasm32 upstream and
wasm64 RSX runtimes have different variable instruction-cycle prices. The
ordinary Request-vector wrapper and separate fixed-stack diagnostic must not be
combined into one instruction interval. Whole-canister memory includes runtime
and root overhead; it is not live collection bytes.
