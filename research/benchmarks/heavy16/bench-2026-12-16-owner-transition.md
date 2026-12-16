# Heavy16 cost of a private Store transition in Rechain

The original [ledger](../../../benches/rrt/canister/src/ledger/mod.rs)
used the same instruction count before and after the SDK change. Switching
its work owner to [`reducer::pure`](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer/pure.rs)
added **16,226,400 instructions (+0.01711%)**.
Across 27,600 dispatches, that averages 588 extra instructions per
dispatch. The comparison covers one small, frequently updated record.
Multi-owner decisions, Ashroot index work and deep collection operations
need measurements on their own populations.

| Build | Replicated instructions | Cycles | Wasm bytes |
| --- | ---: | ---: | ---: |
| Previous SDK, direct ledger | 94,810,626,822 | 365,378,032,644 | 2,435,180 |
| New SDK, direct ledger | 94,810,626,822 | 365,378,032,644 | 2,435,188 |
| New SDK, owner transition | 94,826,853,222 | 365,410,485,444 | 2,435,521 |

The two candidate source inventories differed only in the ledger module.
The adapter borrows the current owner record, validates an action and
returns a compact change for the same owner to apply. Replay, publication,
memory fields, maintenance and all seven workflow graphs stayed intact.
The [earlier prototypes](bench-2026-12-16-rechain-pure.md) have been retired.

## Work, latency and memory

All three full audits passed. Each completed 18,000 roots, 1,200 children,
594,000 steps, 202,800 attempts, 180,000 endpoint messages, 360,000 Wire
items and 2,418 physical calls. The audits checked 1,024 canonical blocks
and 44,216 trace entries per run. There were no rejected ingress requests,
reoffered frames or traps. Per-canister counts, totals, workflow results, metrics
and saved retry byte checks matched across all three runs.

All three runs drained in 48 simulated rounds (28.8 seconds). Workflow
admission to completion took 4.8, 11.4 and 18.6 seconds at p50, p95 and
maximum. Root receipt to completion took 4.8, 12 and 19.2 seconds. These
are PocketIC simulation times. Parallel workers make elapsed host time
unsuitable for comparison.

Each run had 25,041 replicated executions and 47,787,360,000 page access
instructions, already included in the table. Replicated execution accessed
317,201 and dirtied 280,141 64 KiB heap regions. The 19,175 queries used
8,908,251,746 instructions. The fleet ended each run with 481 MiB of Wasm
capacity and zero stable bytes. The two direct builds had identical memory
descriptors. The adapter moved the static data end and heap base by 32 bytes
and increased the startup reset span by 32 bytes. All other descriptor
fields and the public Wire bytes matched.

Each build passed 21 default Rust checks, 45 Tripwire checks, 9 Python
checks and 45 host tests using its own generated Wire runtime. The Tripwire
corpus printer stayed ignored. All five lifecycle checks passed for each
build. They covered typed blocks, populated KEEP, new work after KEEP,
rejection with pending work, and resumption followed by a drained KEEP.
Each used its own image on both sides of the upgrade. Cross-version
upgrades require separate evidence.

The workspace formatting check failed on the same six existing regions
in all three archives. After removing source locations and line numbers,
the three diffs were byte-identical.

## What a refusal or a trap means

The [Store write scope](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs)
finishes on ordinary returns, including returned errors. Prepare every owner
and check replay and log admission before the first write. The
[owner transition](../../../cdk-rsx/crates/cdk-rsx-store/src/binding/transition.rs)
holds a read loan on the selected binding until the plan commits or drops.
Application code must keep routing stable, avoid mutable aliases and ensure
that applying an admitted plan cannot return a business refusal. The
[replay wrapper](../../../cdk-rsx/crates/cdk-rsx-rechain/src/idempotency/mod.rs)
commits replay bookkeeping before the business write. The
[dispatcher](../../../cdk-rsx/crates/cdk-rsx-rechain/src/lib.rs) traps
on a subsequent storage failure so that both writes roll back together.
No prepared change may cross an await.

IC source review used the committed files from `dfinity/ic` revision
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The execution engine emits
tracked heap and stable deltas on success (`rs/embedders/src/wasm_executor.rs`,
lines 1086–1122). The execution environment applies memory and globals
after checking the deltas (`rs/execution_environment/src/execution/common.rs`,
lines 1022–1088). A trap discards the executing turn's provisional application
state. It leaves earlier committed turns and remote effects intact. A successful
cleanup can commit its own changes while reporting the original callback
error (`response.rs`, lines 557–627 and 671–691 in the same directory).
KEEP draws the preserved heap and stable memory from the state after
`canister_pre_upgrade` (`upgrade.rs`, lines 295–315). The measured PocketIC
executable has its own identity below. The source review establishes no
correspondence between that binary and the IC checkout.

## How to reproduce the comparison

Use fresh `git archive` copies for each row and follow the
[Heavy16 instructions](../../../benches/rrt/README.md#rechain-reducer-comparison).
The baseline was unified commit
`2bec26c64e677e4d5bebfcafc2ac4a2e14d67713`, SDK tree
`c9c1108afbc944f8595b7c4b29b1d6140e6a4f71`. Both candidates were
`0ead763d24cb58a8b1d396821b727a95c6222f17`, SDK tree
`59ec4809b81fc2e9929eca7eb3e088faf4a261bd`. Apply
[the control patch](../../../benches/rrt/controls/rechain-owner.patch)
only to the third copy, using `git apply` inside the unpacked archive. Its
SHA-256 was `ae1455300c5324f2159c00990a23b8d6d7bcc5215286ddd99b9984a375332d88`.
For a frozen copy, pass `--source-root "$PWD" --source-revision "$revision"`
to `benches/rrt/tools/run.py` with the full unified commit.

Each worker owned a private target, Cargo cache, Wire runtime, build,
PocketIC state and result directory. The canonical build used Rust
`nightly-2026-10-15`, wasm64, typed roots, default Wire, Nyxus, thin LTO
and one codegen unit. The PocketIC 16.1.0 binary had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The workload used sixteen same-subnet canisters, thirty 600 ms arrival
rounds, 1,000 roots/s, batches of up to 1,024 items and 1.9 MB, 500 million
instructions per turn, concurrency 4,096 and 40 callback permits.

The SDK digest covers the SDK entries in the canonical build record. Hash
lines of lowercase file SHA-256, two spaces, the relative `cdk-rsx/…` path
and a newline, in path order. Source closure hashes use the original
absolute paths. The original and candidate workers passed the same five
disjoint path remappings in different orders because of their directory
names. Both candidate builds used the same ordering. Build locations
can affect the Wasm bytes.

Each build recorded 1,867 source files including 1,781 SDK inputs.

| Build | SDK SHA-256 | Original source closure SHA-256 | Wasm SHA-256 |
| --- | --- | --- | --- |
| Previous SDK, direct ledger | `b1104e74c4bdacd5a1312688cb9bc5164fabb07066703f26ea62c2edac3e88f0` | `8b597ed38a0c110ed22b886ff2ccdeeca50d4e188ac9d9645ab3d4e0c137eb98` | `0c23d9954d3f835b1f3042845ff3ecea870baddeb92ed2d511eb1b272bfd1c8c` |
| New SDK, direct ledger | `82b365175fcf524447abff7c2a14b12762f87feee5c8eed77961ddc061934bd8` | `531b314f8e97b5fa001d0b8c694747467b718f30e298cc3397349de0316d7a04` | `feada34278f99770908ab408b044c1e923e86187a1c4b7c850e6b88f9b1c4158` |
| New SDK, owner transition | `82b365175fcf524447abff7c2a14b12762f87feee5c8eed77961ddc061934bd8` | `02ef35aa88fa25f2715bb1fa5b77110b34c687b78ace3b6dbe796dcefce19984` | `0f472ae5d6c651aec9049fca9ba7137aa93a3b91b450efd992f3b1fb894ce4ff` |
