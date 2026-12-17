# Heavy16 cost of composing Store reducers through Rechain

The [recorded Store reducer](../../../benches/rrt/controls/rechain-owner.patch)
cost **0.01691% more replicated instructions** than the
[direct ledger](../../../benches/rrt/canister/src/ledger/mod.rs) on the
same SDK. The difference was 16,033,200 instructions across 27,600
dispatches, about 581 per dispatch. Work, simulated latency, page costs
and memory capacity matched. All four images passed their individual
lifecycle checks. The unqualified upgrades between revisions were
rejected and left the old applications usable.

| Ledger | Replicated instructions | Cycles | Wasm bytes |
| --- | ---: | ---: | ---: |
| Earlier direct ledger | 94,810,626,822 | 365,378,032,644 | 2,435,180 |
| Earlier Rechain owner | 94,826,853,222 | 365,410,485,444 | 2,435,523 |
| Current direct ledger | 94,810,709,622 | 365,378,198,244 | 2,435,169 |
| Current recorded Store owner | 94,826,742,822 | 365,410,264,644 | 2,435,483 |

Compared with the earlier SDK, the current recorded owner used 110,400
fewer instructions, averaging four fewer per dispatch. The direct ledger
used 82,800 more, averaging three more per dispatch. These are differences
in complete runs. They do not measure an individual function in isolation.

The [earlier adapter](bench-2026-12-16-owner-transition.md) built a private
transition in Rechain. The current version builds it with Store's
`pure(work.state, decide, apply)` and passes it through Rechain's
`recorded` before replay admission. Both controls and both direct ledgers
used the same Nyxus work record, action, replay checks, listener and seven
workflow graphs. This workload updates one small record. It leaves the
cost of nested tuples, Ashroot indexes and deep collection operations
open.

## Work, latency and memory

All four full trace audits passed. Each checked 44,216 executions and
1,024 canonical blocks. Each run completed 18,000 roots, 1,200 children,
594,000 steps, 202,800 attempts, 180,000 endpoint messages, 360,000 Wire
items and 2,418 physical calls. Per-canister totals, counters, workflow and
transport results, metrics and retry-byte checks matched. No ingress was
rejected, no frames were reoffered and no workload execution trapped.

All four fleets drained in 48 simulated rounds (28.8 seconds). None
needed a maintenance tail.

| Simulated latency | Median | p95 | Maximum |
| --- | ---: | ---: | ---: |
| Request receipt to workflow start | 0.6 s | 0.6 s | 1.2 s |
| Workflow admission to completion | 4.8 s | 11.4 s | 18.6 s |
| Root receipt to completion | 4.8 s | 12.0 s | 19.2 s |

Each fleet ended with 481 MiB of Wasm capacity and zero stable bytes.
The 25,041 replicated executions accessed 317,201 and dirtied 280,141
64 KiB regions. Their 47,787,360,000 page access instructions are
included in the totals above. The 19,175 queries used 8,908,251,746
instructions. All Wire descriptors were byte-identical. Across revisions
the static data end, heap base and startup reset size decreased by 32 bytes
for the direct ledger and increased by 16 bytes for the owner control.
All other memory descriptor fields matched.

Each build passed 21 default Rust tests, 45 Tripwire tests, nine Python
checks and 45 host tests using its own generated Wire runtime. The Tripwire
corpus printer stayed ignored. The formatting check reported six existing
regions in five files. After stripping source locations the diffs were
byte-identical across all builds.

Each image passed all five [lifecycle checks](../../../benches/rrt/tools/lifecycle.mjs).
The checks covered typed blocks, populated KEEP, new work after KEEP,
rejection with pending work, and resumption followed by a drained KEEP.

## Populated upgrades between revisions

**The unqualified successor rejected KEEP.** All four ordinary lifecycle
suites used the same image before and after each upgrade. Two additional
local trials installed the earlier direct ledger and the earlier owner
control, then tried each matching successor on four populated canisters.
After 60 roots, every upgrade trapped with `unreachable`. On each canister
the installed module hash, durable state and the block response for
the first 20 positions matched the pre-upgrade values. The original
Wire clients completed 60 more roots in each group, reaching 120 roots
and 128 admitted workflows including children.

The raw and installed policy inventories matched in every measured build.
Each exposed 26 scopes with no aliases. The effective identity equaled the
raw identity in every scope. The compiler and Store identities changed
between revisions. The [compiler fingerprint](../../../cdk-rsx/crates/cdk-rsx-memory-abi/build.rs)
includes the physical source paths in `CARGO_ENCODED_RUSTFLAGS`. All four
workers used the same compiler, logical path mappings, options and package
features. Their absolute paths differed. The portable compatibility
context changed only in the Store files covered by its tooling digest.

The Store source identity changed from
`401560b99ef66afae2b2fb10cabc19564a0984eaca27ff353f7d2b226b39fe01` to
`3fb35bf91f0cfeff59f1aeaaa76b9bf6d3760eeeb3b2e467407843d39564226f`.
Among the files named by [Store's source policy](../../../cdk-rsx/crates/cdk-rsx-store/src/lib.rs),
the only change was adding `pub mod reducer;` to `lib.rs`. Even a module
declaration can change a retained implementation identity.

A third trial rebuilt the current direct ledger at the earlier direct
ledger's physical paths, with the same cache and target, and a fresh
artifact directory. We verified each build against its own source before
switching archives. The successor's relative source inventory matched
the current direct ledger above. The compiler path, Wasm tool hash and
Rust flags now matched the earlier direct build exactly. The compiler
identity still changed from
`1c92c4bfccf5180d8f8d66ab6daeebf914e708e80ef9ee58cd736bbf2ec0fd43` to
`09cdc0e367c8b6dca02cb6923e62d9feccfcd40e1f9a9706f72e52134edc0353`.
The compiler policy also hashes the tooling digest, which covers Store
sources, tests and documentation. All four canisters again rejected KEEP,
retained the original module hash, durable rows and block responses, and
completed the second group of 60 roots with the original client.

This additional successor was used only for lifecycle testing. Its
source closure SHA-256 was
`e8e8999180bea93404b949a4f1d3e0279f0fc2eb20989559b5d8a61bb8d86818`
and its Wasm SHA-256 was
`e7e3cfa08a1c7f1c75afd4ccfde678a756b07ad58d24893457c9161e344fc538`.

These prototype builds establish no supported upgrade path. The trap
message did not identify a particular failing check. No identity aliases
or registry changes were applied. A production upgrade with a changed
implementation identity needs [compatibility qualification](../../../docs/compatibility.md)
and an actual [release KEEP rehearsal](../../../docs/release-keep.md).

To repeat the rejection controls, use the four-canister
[lifecycle fixture](../../../benches/rrt/tools/lifecycle.mjs) in isolated
PocketIC sessions. Verify each manifest while its frozen source is in
place. Retain the old Wire client, constructor, block verifier and
predecessor image. Require byte-identical Wire descriptors and verify
the successor Wasm hash before substituting only its gzipped bytes in
the upgrade calls. Read `canister_status.module_hash` around each attempt,
compare the fixture's durable fields and block responses, then repeat
the 60-root workload through the original actors.

## What can roll back

[Store](../../../cdk-rsx/crates/cdk-rsx-store/src/reducer.rs) prepares
every child in a tuple before committing the first one. A refusal drops
the prepared plans. [An ordinary return](../../../cdk-rsx/crates/cdk-rsx-store/src/scope.rs)
can still persist writes, even when it carries an error. Decisions and
dropped plans must therefore have no effects. A failed Store commit traps
the turn. Do not retain a plan across an await or give another writer
access to a prepared owner.

[Rechain](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs) keeps
the prepared Store plan private and checks the admitted chain before
committing it. In this workload, [replay bookkeeping](../../../cdk-rsx/crates/cdk-rsx-rechain/src/idempotency/mod.rs)
precedes the business write. A subsequent commit or listener failure
must abort the turn to undo both. Expose only the recorded service when
history is mandatory. Handing out its underlying Store reducer would
allow local dispatch without history.

The source review used committed `dfinity/ic` files at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The Wasm executor returns
memory deltas and globals on success (`rs/embedders/src/wasm_executor.rs`,
lines 1086–1122). The execution environment applies those changes after
validation and memory checks (`rs/execution_environment/src/execution/common.rs`,
lines 1022–1088). A trap rolls back application writes in that turn.
Earlier turns and peer effects can survive. A cleanup handler can commit
its own writes while the original callback error is reported (`response.rs`,
lines 557–627 and 671–691 in the same execution directory). KEEP takes
the preserved state after `canister_pre_upgrade` (`upgrade.rs`, lines 295–315).
The source review did not establish that the measured PocketIC executable
was built from that revision.

## Reproducing the four builds

Use two fresh archives of each revision. Keep one direct ledger per
revision. Apply that revision's [control](../../../benches/rrt/controls/rechain-owner.patch)
to the other ledger. The two build inventories within each revision
differed only in `benches/rrt/canister/src/ledger/mod.rs`.

| Revision | Unified commit | SDK tree | Control SHA-256 |
| --- | --- | --- | --- |
| Earlier | `ea5fcc890a0e43836ac6adda8275cfb264e21c9c` | `59ec4809b81fc2e9929eca7eb3e088faf4a261bd` | `ae1455300c5324f2159c00990a23b8d6d7bcc5215286ddd99b9984a375332d88` |
| Current | `f580d861397bc9c46dbc91d8056098244b21ef27` | `b74a59fb3f00a244333e63c57541f3dc612a9bdd` | `8173691abf5ab3d4c5b97c376630fb26f953391a5521d7ae7e53ee9256cf2ef2` |

Follow the [Heavy16 procedure](../../../benches/rrt/README.md#rechain-reducer-comparison).
Each worker had a private Cargo cache, target, Wire runtime, artifact,
result and PocketIC state directory. In a frozen copy, pass
`--source-root "$PWD" --source-revision "$revision"` to
`benches/rrt/tools/run.py` with the full unified revision. Use the
canonical default Wire and Nyxus build with typed roots, wasm64,
Rust `nightly-2026-10-15`, thin LTO and one codegen unit. The PocketIC
16.1.0 executable had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The fixed workload used sixteen same-subnet canisters, thirty 600 ms
arrival rounds at 1,000 roots/s, batches up to 1,024 items and 1.9 MB,
500 million instructions per turn, concurrency 4,096 and 40 callback
permits. Only simulated time is comparable across parallel workers.

The earlier inventories recorded 1,867 inputs including 1,781 SDK files
with digest `82b365175fcf524447abff7c2a14b12762f87feee5c8eed77961ddc061934bd8`.
The current inventories recorded 1,868 inputs including 1,782 SDK files
with digest `b3377c96e70f3b33b8de1d3d281ab1a89b15e4eb513ddcf9e85d711a41b534ac`.
For each digest, hash the SDK input lines in path order with SHA-256.
Each line contains the lowercase file SHA-256, two spaces, the relative
`cdk-rsx/…` path and a newline. Full source closure hashes retain the
original build paths. Each Wasm identity refers to this run's installed
bytes.

| Build | Source closure SHA-256 | Wasm SHA-256 |
| --- | --- | --- |
| Earlier direct ledger | `5157648ea4ed9d7b0a759563b929190e452205b5e9b372147f00d71e63100c62` | `cbd5109a85c104615826c9e8252f1cb27c73b0bc473c8fb7bd79f9701e0fdf6f` |
| Earlier Rechain owner | `ccb97db00c3dde80e9b3c841bb3e60a58dd85cfc1293fc951a732ae3d6a6f813` | `ea483d661354e023fb78094a7d59807cfd2e82ad78634c80f7a19435bf228147` |
| Current direct ledger | `b2b7425e50f06561ecfae800f995a86ab6771b1e79142f0c77e729d34dc6fd54` | `9ab245596612d332118644b208dcf8236e98459f9d8105a9201fba50e0b47c14` |
| Current recorded Store owner | `4206969ff90ab3a1bac4646e617765f1068c3ee4b9d323ec1ccbd5eb3cbcb23a` | `d6707f853bbee6f54142af2cceb20e118f41a4b4ee2f8d4d090fbae3fadf93de` |
