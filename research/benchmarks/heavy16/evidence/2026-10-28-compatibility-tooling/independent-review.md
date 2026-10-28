# Heavy16 performance guard: independent reconciliation

2026-10-28. Reviewer `/root/kernel_ic_review`. Read-only numeric, source,
configuration and receipt review. No builds, tests, server operations or product
edits. Existing exact-source auditors already checked every raw trace; this quick
pass rehashed critical inputs/outputs and joined all index ledgers, without
rehashing/decompressing raw execution shards. Details are in `performance-guard.json`.

**PASS: no measured instruction, page-charge, latency, call-count or capacity
regression in either matched workload.** RRT charged cycles match exactly; RRts
charged cycles increase by5,660. No cause is assigned to that small difference.
These are new captured executable cohorts, not byte-identical/source-identical
relabelled controls or a general zero-overhead theorem.

## Exact cohorts and provenance

Current results are under
`/dev/shm/newstack-compat-qualification-20261028/perf/results/{rrt,rrts}/`;
canonical/app artifacts are under the corresponding `perf/artifacts/` paths.

| Current cohort | Complete prepared Wasm SHA256 |
| --- | --- |
| RRT | `870bd05c00d98bb29c09634be687e2d2a381c9d6ea7c7882a2f3ba9a580ab4c3` |
| RRts | `f462e8d7599126ba4c112dc59cf22231b7eacd8ef01a599cc6a77e9c6421d55d` |

The SDK source is clean checkpoint
`84bfeb47f509230d073338d75b64bf7e91497359`; harness receipt commit is
`d840e6bb69e055d9daef0d9da8d7d5dd310bfd7e` at `/srv/shared/code/newstack`.
The original Nyxus helper has no synthetic identity cast. Both builds use an empty
product registry, no aliases, and15 raw/effective-equal emitted policy rows.
Experiment approval data from clone C is not used in these performance artifacts.

Control metrics are the `engines.*.candidate` values in
`/dev/shm/newstack-kernel-prep-r3-20261027/comparison.json`. RRT's retained measured
control is the explicit R2 exact-executable reference already verified for final
R3; RRts is the directly measured final R3 D executable. Controls were not rebuilt.
The old RRT/RRts prepared hashes are respectively `f1851290...` / `0c405c98...`;
both current hashes differ. Exact measured/control manifest and audit paths and
hashes remain in the JSON receipt, without replacing old source identities.

The new root comparison
`/dev/shm/newstack-compat-qualification-20261028/perf/comparison.json`
SHA256 is `6f60a8a8234d2ee61f6d4f256322e2485907b6d08b698ca2f3aaa1ec83326338`.
Every metric, delta, exact-work row and new artifact hash matches its underlying
audit and the retained control comparison.

## Numeric result

| Complete metric | RRT retained control | RRT new | RRts retained control | RRts new |
| --- | ---:| ---:| ---:| ---:|
| Finished replicated instructions | 91,443,118,419 | 91,443,118,419 | 368,554,918,082 | 368,554,918,082 |
| Recorded heap page-access instructions | 47,635,120,000 | 47,635,120,000 | 53,246,880,000 | 53,246,880,000 |
| Simulated complete duration | 29.4s | 29.4s | 36.6s | 36.6s |
| Root p95 | 12.6s | 12.6s | 26.4s | 26.4s |
| Workflow p95 | 11.4s | 11.4s | 25.2s | 25.2s |
| Physical calls | 2,434 | 2,434 | 2,160 | 2,160 |
| Wasm highwater after drain, bytes | 269,484,032 | 269,484,032 | 269,484,032 | 269,484,032 |
| Stable highwater after drain, bytes | 0 | 0 | 245,039,104 | 245,039,104 |
| Reported complete charged cycles | 364,593,148,838 | 364,593,148,838 | 914,959,909,099 | 914,959,914,759 |

RRts cycle delta is +5,660, or +0.0000006186063%. All complete replicated and
discarded trace bucket counters match their controls, including accessed/dirty
heap-page counts. Full root/workflow/queue latency objects also match, not just
p95. This does not establish that every possible IC accounting component or
workload is equal; no explanation for the measured cycle difference is inferred.

Both engines do the exact same work as their controls:18,000 root +1,200 child
workflows,594,000 steps,202,800 attempts,180,000 endpoint messages,27,600 dispatches,
360,000 Wire items and1,024 verified canonical blocks. Rejected ingress, reoffers,
traps, failed workflows and recorded execution errors are zero. All16 canisters
finish with matching retry bytes and empty business/transport/scheduler queues.
Normal maintenance finishes certified through1,724 per canister.

## Settings, source closure and artifact joins

Independently rehashed1,397 unique paths, including every967 RRT/870 RRts current
build source record, all current app/canonical outputs and full source archives.
Source-before equals manifests; every archived body resolves to the exact source
map and matches its byte/hash record. Launch source guards cover every build
source; process receipts return0 with unchanged sources and no changed inputs.
Actual result/audit/app manifest/canonical manifest/installed Wasm joins agree.

All23 runtime harness bodies/current files per engine, runner, auditor and loader
hashes match the controls. Runtime configuration is exactly equal: Heavy16,
30arrival rounds at1,000 requests/s,600ms rounds, budget500,000,000,
concurrency4,096, batches1,024/1,900,000bytes, callbacks40, same-subnet and complete
native-memory tracing, with the same DTS/default replica options. Host dependency
content hashes also match: retained vendor dcid receipts contain duplicated
lexical/real paths, while current receipts use primary paths; normalized
relative-path/content sets are equal. There is no host dependency content change.

Compiler/version/toolchain and release profile match; the only additional Wasm
flag is `-Zcrate-attr=feature(used_with_arg)`, already qualified by actual metadata
and lifecycle checks. The build path differs: current primary source paths versus
retained control worktree paths. That path change is included in this captured
candidate qualification; no executable identity is assumed from source relocation.

The captured non-SDK source closure also includes current Keccak additions in
`crypto/algo/hash` and lockfile updates. Common deltas are its Cargo manifest,
README/lib, plus each engine's Cargo.lock and Takt state-contract test lock.
New inputs include Keccak source/provenance and a vendored Blake3 lock file.
The hash crate adds Keccak APIs/dependency; the selected Rechain block sources
still use unchanged `blake3-parent-payload-v2`, and all seven heavy graph hashes
match. These differences are explicitly retained in the candidate provenance;
this is not an SDK-only source-isolation or whole-source-identity claim.

The exact server is unchanged:
`/dev/shm/newstack-schnorr-radix-r4-20261027/frozen/pocket-ic`,320,847,376bytes,
SHA256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
It was rehashed and joined to launch, result, artifact and index identities.
Dirty local IC source research is not substituted for that measured binary.

## Trace scope and limits

The recorded frozen auditor SHA256 is
`519c865e8e99ca8f804188e23601ad5754ac4d744c46858030d8b9060f5cf68f`;
loader SHA256 is
`1277b31021170740316182325823249eacd81b0b0fcbedc7948791713c6290f1`.
Both equal the controls and current source. Their full successful audits cover
44,272 RRT and43,680 RRts raw execution rows. This reviewer independently summed
all2,432/2,832 primary/completed index-ledger references and joined per-canister/
fleet totals to the audits. Shared phase prefixes are expected; those reference
counts are not unique-file counts. No raw shard was rehashed in this quick pass.

Instruction scope is finished replicated primary plus ordinary maintenance tail;
query/inspect entries are separately discarded. Aborted DTS attempts and
scheduler-only charges are absent from those instruction totals. Memory sizes
are capacities/highwaters, not live payload, RSS or economic cost estimates.

The runs use fresh benchmark installations. They do not show old pre-inventory
SDK KEEP compatibility, migration, universal compiler compatibility or mainnet
throughput. Exact source changes, different Wasm bytes and the nonzero RRts cycle
delta remain visible. Earlier frozen qualification/default evidence is unchanged.
