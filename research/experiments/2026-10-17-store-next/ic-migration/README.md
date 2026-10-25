# IC migration qualification, 17 October 2026

The final integrated implementation streams the frozen source into ordinary
target insertion and passes the migration and ordinary-operation gates. This lane changes no SDK
core code. The measured SDK source is commit
`00fd490426f612f3987d1d3580110691a30a2f5f`, inventory SHA256
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
The baseline is `28a1d8d`. [final-summary.json](final-summary.json) is the compact
receipt; all raw results and operation deltas remain adjacent.

The authoritative final fixtures were freshly compiled and their intended
method inventories checked against generated Candid and actual Wasm exports.
Both frozen semantic and payload baseline rebuilds are byte-identical to their
earlier measured artifacts. Final upgrades install the **identical baseline V1
binary** used by the matching control. See [BUILD-FRESHNESS.md](BUILD-FRESHNESS.md)
for the repaired research snapshot timestamp bug and the explicitly limited
attribution of an earlier mixed-fixture scalar result. That earlier result is
not the final scalar proof.

## Final performance gates

| Gate | Cases / operation rows | Lower / equal / higher |
| --- | --- | --- |
| Scalar map, 100 / 10k / 100k, both placements | 6 / 42 | 12 / 30 / 0 |
| Payload map, 100 / 4,096 / 49,152, both placements | 6 / 60 | 12 / 48 / 0 |

Scalar target allocation and both backing extents equal baseline. Payload
operations have three snapshot-restored repeats per case: every instruction
and memory sample repeats exactly, and every operation's thirteen Store
counters equal baseline. These repeat the same population, not three fresh
independent populations. Timed operations include hit/miss, scan, changed
overwrite, new maximum and interior-gap insertion, and removal. Payload checks
also cover a prepared 31→32-entry slab growth, 32→33 split, and all sixteen gap
insertions in one scope. Mutation cases restore independent snapshots.

At 100k scalar entries, the measured post-upgrade prefix falls from
8,657,623,219 to 3,180,434,740 instructions for retained placement (−63.264%),
and 11,974,560,761 to 3,918,300,486 for stable placement (−67.278%). The full
payload gate's largest prefixes fall 7.517% and 9.608%. See
[comparison-final.json](comparison-final.json) and
[comparison-payload-final-repeat3.json](comparison-payload-final-repeat3.json).
These are post-V2 versus post-V2 ordinary costs; V1 and V2 have different value
widths. The parent lane's separate full thirteen-family suite also reports zero
increases; [IC-METERING.md](IC-METERING.md) records this lane's cost review.

## Actual 128 MiB conversion and rollback

The large semantic fixture stores 49,152 changed 2 KiB records (96 MiB) and
16,384 unchanged records (32 MiB), plus a 100-entry scalar map. V2 adds a
key-derived stamp and XORs every changed payload byte. Bounded queries verify
every source/target entry, ascending keys, cardinality, stamps and all bytes,
outside the installation measurement. The unchanged map preserves its durable
identity and exact content. The changed map receives a new identity.

A failure artifact traps in startup binding **after** the generated actor
installation has converted, activated and drained obsolete source resources.
Both placements restore the V1 executable hash, all business values, identities,
thirteen Store counters, retained capacity and stable capacity. The complete
source-byte oracle runs again after this failure. The successful upgrade then
passes the complete transformed/adopted-data oracle.

| Placement | Baseline prefix | Final prefix | Reduction | Final charged cycle interval | Reply ticks |
| --- | ---: | ---: | ---: | ---: | ---: |
| Retained | 31,312,577,590 | 28,961,808,189 | 7.507% | 35,022,891,207 | 15 |
| Stable | 32,980,765,410 | 29,814,880,319 | 9.599% | 35,875,984,129 | 15 |

All fourteen queries while each successful installation was pending observed
V1. An update submitted while pending returned V1 after the deliberate failure
and V2 after success. These are observations of atomic installation and queued
execution; client ticks are **not DTS slice counts**. See
[final-large-results.json](final-large-results.json).

The 128 MiB is logical payload. Live allocator bytes are 541,098,752 before and
541,102,848 after conversion. Final backing extent is 955,990,528 retained bytes,
or 956,039,168 stable bytes for stable placement; these equal baseline exactly
and remain reusable after cleanup. Management Wasm capacity is 972,816,384
bytes for retained placement and 18,153,472 for stable placement. These are
post-run capacities, **not measured peak memory**. The stable address extent
is below 0.9 GiB, conservatively bounding this fixture's possible distinct
stable-page coverage well below the 8 GiB allowance. Actual accessed/dirty
sets are not exposed. The observed prefix uses about 10% of the 300-billion
installation allowance; excluded phases still consume budget. Neither ratio
predicts the largest safe migration.

The prefix counter starts at `post_upgrade` entry and is captured during bind
after conversion/activation/cleanup. It excludes the lifecycle tail,
`pre_upgrade` and compilation. A counter inside the converter alone would miss
the eventual traversal. Charged cycles cover the observed installation interval,
including the queued observer and idle rounds; they are not an exact conversion
instruction count. Local wall time is not a mainnet latency qualification.

## Configuration and large-item progress

Controlled A/B runs retain the Production instruction profile and stable-page
limits, while explicitly disabling `canister_execution_rate_limiting`. This is
a scheduling exception. Earlier default-config snapshot/repeated-install trials
hit install-code rate gating, including 160 empty ticks and 160 advancing-time
ticks; their failure receipts are retained under `evidence/`.

A separate fresh default-configured instance makes one stable-placement 128 MiB
upgrade attempt, without snapshots or a prior intentional failure. It succeeds
with every byte verified: prefix 29,814,880,319, charged interval 35,875,984,129
cycles, fifteen reply ticks, fourteen pending V1 queries and a V2 queued update.
See [final-default-control-results.json](final-default-control-results.json).
This finite control separates the earlier harness rate gating from a successful
single installation; it remains a local PocketIC observation.

The separate B1 Stack fixture has three values with actual string lengths 1 or
40,000. Checked static source-plus-target charge is 80,052 bytes per item.
Baseline fails all four placement/length combinations with `BudgetExceeded`,
preserving the V1 executable, exact values and both capacities. Final integrated
V2 succeeds in all four, with exact order, content and tag 77. See
[stack-baseline-stack-results.json](stack-baseline-stack-results.json) and
[stack-final-stack-results.json](stack-final-stack-results.json). This qualifies
installation-only first-item admission on actual Wasm; strict staged budgets
remain separate.

## Rejected experiments

| Policy | Reason rejected |
| --- | --- |
| Dense leaves, group 8 | 13/42 ordinary increases; stable 10k gap insert +246.2%. |
| 3/4 leaf headroom, group 8 | 15/42 increases; retained 10k hit +47.5%. |
| Ordinary key topology, compact slabs, group 128 | Payload growth regresses all six 31→32 boundaries, up to +96.84%; full gap fill +19.74%. |
| Actual-payload-scaled slab reservation, group 128 | Capacity matches, but four repeated payload rows rise 3.09–8.01%. |

The compact policy saved exactly 3,070 completed left-leaf slabs × 65,536 bytes
in the large case, then paid for that missing capacity at 31→32 growth. The
reservation experiment fixed the known growth boundary but still regressed
other real IC costs. Tracking-step patterns are source-supported interpretations;
they do not remove measured costs. All rejected receipts remain labeled;
their faster conversions or smaller capacities do not override regressions.
The final SDK removes the sorted builder and uses ordinary target insertion.

## Limits and runtime provenance

The current official [resource limits](https://docs.internetcomputer.org/references/resource-limits/)
list 300 billion installation instructions, 8 GiB stable read and 8 GiB stable
write per upgrade. The [upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#canister-upgrades)
provides atomic pre/post-upgrade and KEEP. Pinned replica source tracks distinct
4 KiB accessed/dirty stable pages; writes also count as access. Disjoint source
and destination therefore consume their union. Reusing a page cannot erase its
earlier footprint, and DTS preserves finite totals. These pages differ from the
64 KiB unit of Wasm growth. See [fc21803c-limits-source.json](fc21803c-limits-source.json).

[PocketIC 16.0.0's official release](https://github.com/dfinity/pocketic/releases/tag/16.0.0)
pins IC source `fc21803c3c3a8dd452b3b58b959751c41fecb89c`.
[provenance.json](provenance.json) verifies the freshly downloaded compressed
asset against GitHub's digest and its decompressed bytes against the measured
local binary, SHA256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
[ic-source-review.json](ic-source-review.json) separately identifies the newer
read-only nearby checkout `60344996b38c27481445fb45b8f4372cb2673768`; its changed
cost model is not substituted for release 16. This qualifies a local measured
release, not a currently deployed mainnet replica.

PocketIC 16 exposes instruction profiles but no public stable-page-limit
override. No custom lower-limit server or production-boundary experiment was
performed. No 8 GiB or 200 GB rewrite was attempted. Larger adopted graphs can
require much less work than a full rewrite. A rewrite beyond one installation's
budget requires a separate committed progress/recovery protocol; a successful
atomic case does not supply that protocol. General consuming/chunk-reuse
migration remains unimplemented.

## Reproduce and inspect

Source `ver1/tools/env.sh`; clear native `RUSTFLAGS` and
`CARGO_ENCODED_RUSTFLAGS`, use six jobs, incremental off and native debug info
off. Pin the nightly from `ver1/rust-toolchain.toml`. The frozen baseline SDK
must be `28a1d8d`, and final SDK inputs must hash to `19e0ccf8…`.
`build.py MODE --sdk PATH --fixture FIXTURE --versions ...` invokes only the
selected SDK's canonical `build-app.py` and checks source inventories before
and after. Use `evidence/semantic-fixture-source` for scalar/large, `canister`
for payload, and `stack-canister` for B1. Build baseline V1/V2 (plus semantic
`fail`); build final V2 (plus semantic `fail`), and copy the matching frozen
baseline V1 into each final mode as recorded in its build JSON.

The exact build environments and V1 copy hashes are in
[final-build-commands.json](evidence/final-build-commands.json); final execution
commands and runner hashes are in
[final-execution-commands.json](evidence/final-execution-commands.json).
Scalar, large and Stack use the frozen `controlled-runner-v1.rs` executable;
payload repeat3 and fresh/default use the recorded current runner. Both use
the existing Rust `pocket-ic = 16.0.0` typed Candid helpers. To rebuild a runner,
use the pinned compiler, `--offline --locked`, explicit
`--target x86_64-unknown-linux-gnu` and the archived matching source. Native
runner profile is debug with debug info disabled; actual canisters use the
canonical Release Wasm build. No new client framework is introduced.

`*-build.json` records fixture/SDK/artifact hashes; `evidence/sdk-inputs/`
deduplicates inventories. `evidence/build/*/reports.json` contains canonical
reports and generated interfaces; useful compiler/execution logs are compressed.
Actual Wasms, native executables, caches and build-input snapshot trees stay
ignored. The runner deletes each canister and kills/reaps its owned server;
all 23 recorded servers are absent afterward and no owned short temp directory
remains. [CLIENT.md](CLIENT.md) gives the tested typed-client and diagnostics
recipe and explains Candid argument tuples and overlapping memory metrics.
