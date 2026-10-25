# Four-way IC Map comparison

From the repository root:

```sh
bash bench/four-way/run.sh
```

This builds minimal RSX retained/stable/ordinary-heap Map canisters with the
current SDK, plus pinned upstream ic-cdk/ic-stable-structures stable and auxiliary
heap controls. It runs the typed PocketIC16 client at 100, 10,000 and 100,000 entries,
three trials, twelve independent workers. It then automatically runs the
whole-instruction observer phase on those exact compiled inputs. All maps are
populated in earlier committed updates. Source and actual Wasm hashes are
checked before and after. Follow the [measurement guide](../../../../../docs/benchmarks.md)
when comparing or summarizing results.

The observer phase automatically adds representative traces: 1,024 separate
updates for hits, misses and same-value replacements, and `min(N, 1024)` distinct
new-key inserts, each with three different fixed seeds. Every control receives
the same ordered keys. A trace restores the committed population once, runs one
no-op, then performs its calls without intervening queries or resets. Insert
keys occupy shuffled odd gaps among the existing even keys; at most one is just
above the maximum. Initial/final populations and unique-key counts are recorded.
For size 100, reads/replacements revisit shuffled permutations; insertion ends
at 200 entries. The new traces run only in the observer phase.

The report leads with complete endpoint totals divided by actual trace call
counts. Observer totals are read only outside each trace, so whole-endpoint
median/p95/max are unavailable. Any reported percentiles are explicitly
body-only profiles. Three different trace seeds provide input diversity, not
repeatability trials or coverage of different population insertion histories.
`BENCH_TRIALS` still controls repetitions of the existing point diagnostics;
representative traces always use their three documented seeds.

The complete suite includes ordinary scalar/batch/same/near/far reads, 32 separate
calls, insertion/replacement/scan, separately labeled fixed-stack diagnostics,
and same-Wasm/business-change/repeated upgrades. Plain heap resets on upgrade;
it is repopulated before each upgrade so inputs remain matched. Retained/stable
preservation and latest writes are verified exactly. Upgrade and ordinary costs
are separate; first post-upgrade lookup follows only the required pure noop.

Results are placed under `research/experiments/2026-10-18-four-way-comparison/`,
with the observer evidence in a dated `whole-instructions-*` child. The command
writes two root reports: **`bench-*-whole-instructions.md` is the primary ordinary
endpoint instruction comparison**; `bench-*-four-way.md` retains body/hot,
whole-call cycle, memory, raw diagnostic and upgrade tables. Upstream is wasm32,
RSX uses wasm64 exclusively. The runner verifies actual module width and
records the target for each control. IC instruction-cycle pricing differs by target. Keep
cycle debits separate from metered instructions. The auxiliary upstream heap row
helps reveal runtime/target effects.

To run only the observer phase against an existing qualified archive:

```sh
FOUR_WAY_ORIGINALS=/absolute/path/to/the/four-way/archive \
  bash bench/four-way/instructions.sh
```

This verifies the original compiled inputs and appends a benchmark-only Wasm
observer after each actual generated update wrapper. Direct instruction counters
include argument decoding, application work, reply and cleanup, with a small
observer cost; scheduler-only round accounting remains outside them. Noop and
32-call totals are collected without a diagnostic query between measured updates.
The command checks original body/hot/results for changes and writes a dated
`bench-*-whole-instructions.md` table plus compact evidence. See the
[observer protocol](../../../../experiments/2026-10-18-whole-instructions/protocol.md)
and [IC accounting](../../../../experiments/2026-10-18-memory/2026-10-18-ic-instruction-accounting.md).
Use these direct counters when comparing instruction limits: cycle debits and
body-only timers do not measure the complete endpoint's instruction consumption.
The endpoint accepts `Request { kind, operation, keys: Vec<u64>, repeat }`;
one key in that request is not a scalar `get(u64)` call. Complete totals include
in-method warmups. Per-lookup batch averages are not separate-call costs.

`BENCH_SIZES`, `BENCH_TRIALS`, `BENCH_JOBS`, `FOUR_WAY_ARCHIVE` and
`CARGO_TARGET_DIR` can select a focused run or output/cache location. Use a short
in-repository `TMPDIR` if running in a deeply nested worktree. The pinned compiler
and PocketIC16 binary follow the normal repository setup in `ver1/tools/env.sh`.
Exact artifact reuse is optional through `FOUR_WAY_REUSE_RSX` and
`FOUR_WAY_REUSE_UPSTREAM`; mismatched source digests are rejected.

[Protocol](../../../../experiments/2026-10-18-four-way-comparison/protocol.md)
and [upgrade boundaries](../../../../experiments/2026-10-18-four-way-comparison/upgrade-protocol.md)
state measurement boundaries and correctness requirements. This fixture changes
no SDK implementation. Historical archives must be audited at their frozen
source revision; current source guards intentionally reject changed inputs.
