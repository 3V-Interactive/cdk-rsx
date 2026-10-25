# Current RRT and RRts controls — 23 October 2026

Both fresh, complete actual Heavy16 runs pass and match their previously
qualified exact artifacts in every compared instruction, work, round, call,
latency and capacity field. No RRT behavior or implementation changed. The clean
source reference is `07652039`; unrelated dirty Main files were excluded.

| Engine and exact prepared artifact | Prior complete instructions | Fresh complete instructions | Change |
| --- | ---: | ---: | ---: |
| Nyxus RRT, `27c8881e` | 91,322,796,854 | 91,322,796,854 | 0 (0%) |
| Hylix RRts, `bd0064ee` | 370,685,292,676 | 370,685,292,676 | 0 (0%) |

These are fresh runs of the existing binaries, with source and artifact identity
proved before execution. There is no separate rebuilt or synthetic candidate
binary. Full artifact hashes, original build commits and source receipts are in
the [Nyxus identity](nyxus-identity.json) and [Hylix identity](hylix-identity.json).

Every value below also equals the corresponding prior exact-artifact run.
Capacity is the aggregate grown memory of all 16 canisters, in bytes.

| Complete Heavy16 metric | Nyxus RRT | Hylix RRts |
| --- | ---: | ---: |
| Complete rounds, including ordinary maintenance | 49 | 68 |
| Simulated duration, ms | 29,400 | 40,800 |
| Deterministic IC workflow latency p50 / p95 / maximum, ms | 4,800 / 11,400 / 18,600 | 20,400 / 28,200 / 31,200 |
| Physical calls | 2,434 | 2,058 |
| Replicated executions | 25,091 | 24,202 |
| Heap tracking instruction field | 47,282,480,000 | 53,132,080,000 |
| Separate discarded observer-query instructions | 8,705,789,874 | 16,901,310,887 |
| Grown Wasm capacity | 269,484,032 | 269,484,032 |
| Grown stable capacity | 0 | 279,773,184 |

These latencies use PocketIC's simulated IC clock and the workload's 600 ms
rounds. They do not measure host wall-clock request time. The percentiles describe
the completed workflows in each deterministic run.

Each run completes exactly 18,000 admitted roots, 1,200 children, 19,200
workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages, 27,600
dispatches and 360,000 wire items. Rejections, traps and reoffered frames are
zero. The unchanged harness verifies 1,024 sampled canonical blocks, certified
tips, exact saved retry bytes and drained workflow/transport/scheduler state.
Per-canister replies/counters, publication state, full round series and all
three latency summaries also equal the prior run, with digest bindings in
[comparison.json](comparison.json).

The workload uses the unchanged seven JSON graphs, 16 canisters, 30 arrival
rounds at 1,000 requests/second, 600 ms rounds, batch 1,024, 1,900,000 bytes,
500M instruction budget, concurrency 4,096 and 40 callbacks. It uses pinned
PocketIC SHA-256
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`.
The native metadata-only checks compile nothing and take no shared build target.

The [input audits](nyxus-input-closure.json) and
[Hylix input audit](hylix-input-closure.json) compare complete locked offline
metadata, selected dependency/features, build/generator/configuration inputs and
interpretation sources. There are 436/456 selected local source rows and 774/705
matching captured local inputs, respectively. The canonical Wasm tool has the
same 56-package closure. Neither canister nor tool closure reaches Minima. Six
stale Minima files in each original builder's broader inventory remain explicit,
exact-byte snapshots from its immutable capsule; they are outside these closures.

The frozen SDK experiment `49250116` changes exactly five Minima files. Its
[source exclusion receipt](candidate-source-exclusion.json) and the frozen forum
candidate `bf45d776`'s [complete source check](selected-source-exclusion.json)
independently check the selected local rows and 703/634 broader non-Minima
source/build/configuration rows against the reused controls. All match. The
forum candidate's 28 changed files from `07652039` are confined to the private
forum application and Minima. The proof binds canonical prepared forum artifact
`7b34b7a0`, all 504 captured sources and 14 outputs. The entire moderation
owner matches the full-feature baseline; the optimization adds only five SDK
files and two engagement caller/test files. Its application
performance/lifecycle selection remains separately governed by the complete
forum measurements. The rejected chunk-log variant `66bb7dbe` and packed Map
variant `12f373db` do not qualify the selected original Map artifact; their source
passes remain separate provenance.
Any later reachable source, feature, tool, generator, configuration or
interpretation change requires a separate selected artifact build and actual run.

The run manifests adapt source locators only. Every original executable/output
byte and canonical source inventory/capsule is retained by hash; unchanged
sources point into clean controls. Hylix's first post-run audit encountered a
preexisting one-README locator repair. The strict failure is preserved in
[its receipt](hylix-strict-audit-v1-failure.json). A separate
offline audit verifies that exact historical receipt, true original manifest,
capsule hash and sole path-only difference before repeating all workload and
ledger checks. Its [successful receipt](hylix-post-run-reaudit-receipt.json)
records the resolution. No guest workload or production guard changed.

The [IC source review](ic-source-review.json) pins eight read-only files from
the dirty local replica checkout `ee8086a` and a fresh `explain` catalog from the
measured binary. Local source is supporting research, not a claim of binary
source equality. It distinguishes 64 KiB growth pages, 4 KiB logical stable
granules and aligned 64 KiB mapped tracking regions. Direct first stable reads
retain API/copy and heap-destination costs; the heap tracking field is not all
stable-memory charges, and subtracting it does not isolate CPU work.

The [compact packet](comparison.json) retains all 87,900 original
finished execution rows, per-shard hashes and phase/function/page ledgers, both
current/prior audits, source identities and exact result/work digests. Run
`python3 verify.py` to check it. Original full traces, artifacts and
source/debug capsules remain at the paths in those receipts; the packet omits
their payloads and runtime dictionaries. One deterministic fresh run per engine
does not establish a statistical latency distribution. This trace generation
does not expose aborted DTS attempts or scheduler-only accounting.
