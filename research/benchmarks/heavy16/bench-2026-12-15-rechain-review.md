# Rechain storage review against main

On 2026-12-15 we compared three fresh local [Heavy16](../../../benches/rrt/README.md)
builds. The main and PR default builds retain Rechain history in Nyxus. The
third build uses the same PR SDK with the [direct recording control](../../../benches/rrt/controls/rechain-direct.patch).
It changes just the benchmark's Rechain owner, binding and Hylix arena setup,
including the catalog assertion and dependencies. The other durable state stays
in Nyxus. All three builds use the same Wire descriptor and workload.

## Results

The default path used 1.23% fewer replicated instructions and 0.64% fewer
cycles than main with the same heap page counts. Query instructions rose
0.015%. Direct recording cost 1.48% more replicated instructions and 0.77%
more cycles than the PR default, with 89 additional dirty heap regions
and 18 MiB of stable capacity across the fleet. These are measurements of
the specific builds below. Keep the existing default.

| Complete workload | Main | PR default | PR direct |
| --- | ---: | ---: | ---: |
| Replicated instructions | 95,998,321,408 | 94,815,546,492 | 96,214,788,963 |
| Heap page charge included above | 47,787,360,000 | 47,787,360,000 | 48,168,080,000 |
| Query instructions | 8,907,087,620 | 8,908,391,156 | 8,950,315,881 |
| Cycles | 367,753,421,816 | 365,387,871,984 | 368,186,356,926 |
| Heap regions accessed | 317,201 | 317,201 | 321,871 |
| Heap regions dirtied | 280,141 | 280,141 | 280,230 |
| Stable regions dirtied | 0 | 0 | 1,704 |
| Executions writing stable memory | 0 | 0 | 473 |
| Heap capacity in MiB | 481 | 481 | 481 |
| Stable capacity in MiB | 0 | 0 | 18 |
| Workflow p50 / p95 / max in ms | 4,800 / 11,400 / 18,600 | 4,800 / 11,400 / 18,600 | 4,800 / 11,400 / 18,600 |

All three runs completed in 48 simulated rounds (28.8 s). Each finished
18,000 roots, 1,200 children and 594,000 steps. Each had 202,800 task
attempts, 180,000 endpoint messages, 27,600 dispatches, 360,000 Wire items
and 2,418 physical calls. The audits checked 1,024 canonical blocks and
44,216 trace entries per run, including 25,041 replicated executions and
19,175 queries. There were no rejected ingresses, reoffered frames or traps.
Root receipt to completion p50, p95 and maximum were 4.8, 12 and 19.2 s.

## Reading the results

Each session ran sixteen same-subnet canisters, 30 arrival rounds of 600 ms
at 1,000 roots/s, 1,024-item batches capped at 1.9 MB, 500 million instructions
per turn, concurrency 4,096 and 40 callback permits. Sessions overlapped on
the host. The latency values use the simulated clock from admission to
completion. The comparison says nothing about host speed or mainnet throughput.

The complete [audit](../../../benches/rrt/tools/audit.mjs) covers the maintenance
tail. Replicated instructions already include the heap page charge. Query
instructions are separate. Heap and stable counts sum 64 KiB regions per
execution, counting a region again if another execution changes it. We verified
the stored loader, result, compressed shards and uncompressed traces by hash,
recomputed the replicated totals and summed the half-open `stable_dirty_pages`
ranges under the [same filter](../../../tests/pocketic/native-memory-trace.mjs).
The scheduler tracks changes at 4 KiB granularity. These region counts cannot
measure that delta. Capacity refers to grown memory across the fleet after
drain and includes allocator space.

Heavy16 never makes a second copy to an archive. An application replacing a
later transfer should also measure that transfer on its own traffic. A new
owner can opt in to [direct recording](../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#direct-stable-recording).
Moving populated Nyxus history to this owner would require an explicit migration.

## Rollback and upgrade checks

The [root harness](../../../tools/test.py) passed all 29 selected tasks on
clean, unchanged `081641d21ec60f3a916ec9883b464bf553451dbb` with the same PR
SDK tree. This covered static boundaries and docs, Rechain, Hylix, Store,
Collections, RRT native and host tests, compatibility tooling, installed
direct recording and [mixed-version archive and reader tests](../../../tests/pocketic/rechain-evolution.mjs).
The latter covered both continued V1 reads and refusal of altered, stale or
unsupported records and proofs. Rechain passed 71 unit tests and four
doctests with defaults and again with `tripwire-workload` separately.
The harness result SHA-256 was
`8f724f9000b759021034820d9dd3ecb5b0a876ec23c4159d4f0c320d5d111db6`.

The [installed probe](../../../tests/canisters/rechain-stable-probe/README.md)
verified two records in stable memory. Its listener required at least 64 KiB
of successful provider writes during a 140,000-byte append before trapping.
Both before and after same-image KEEP, the trap left the complete 196,608-byte
stable image and both records intact. The next append took index 2 and a
capacity refusal left the new image unchanged. Probe Wasm SHA-256
`d162402570df410815d8774a6866ed3aed887a9724dd409899c0bc4b395932d6`.

All three measured images separately passed the [four-canister lifecycle](../../../benches/rrt/tools/lifecycle.mjs).
A fourth local check upgraded populated **Nyxus to Nyxus** from main to
the PR. Build both revisions at the same physical checkout and toolchain
paths for this check, with separate outputs. Verify each manifest against
its own source before switching revisions. Keep the original artifacts,
Wire client and constructor for the lifecycle test. In the local runner
we checked descriptor equality and the verified successor digest, then
substituted the successor Wasm only at the upgrade calls.

After 60 roots, KEEP preserved counters, peers, replay state, metrics and
the first 20 blocks requested from each actor. A second 60 roots completed,
bringing total workflow admissions to 128 including children. The successor
rejected a further KEEP with pending work, continued the original wait
and accepted KEEP after drain. This used local builds and leaves the
[release archive chain](../../../docs/release-keep.md) as a separate gate.

- Main lifecycle SDK inputs (1,748) SHA-256 `f3e848438eb2a6629ec05d77a01f717103071e1657636c782e909c96d8991e31`
- Main lifecycle Wasm SHA-256 `fbedecd1bd5ca1a1c94886b24f966fd7190f3b4463c401ab3c8f892cca885d98`
- Successor SDK inputs matched the PR default below.
- Successor Wasm SHA-256 `af017a7fc82ff071f6a8e94d84f2d9d5c857141246a58d3bda974c45ff4b17fe`

## IC source review

At IC revision `49a94778d9aff90139cadc4f9c14b98b2aae42a4`,
`rs/embedders/src/wasm_executor.rs` lines 1086–1122 return heap and stable
deltas for successful tracked execution and discard changes on a trap.
`rs/execution_environment/src/execution/common.rs` lines 1070–1078 apply
both. The upgrade path in `upgrade.rs` lines 296–301 retains stable memory
and the KEEP heap. This explains the expected behavior. The installed
observations above identify the executable by digest independently.

## Reproduction and identities

Follow the [Heavy16 build, run and lifecycle commands](../../../benches/rrt/README.md)
in separate clean checkouts with independent caches, targets, server state
and outputs. Use the revisions below for main and PR default. For direct
recording, save the patch from the PR, start a disposable checkout at the
measured default revision, apply it using `git apply --index` and commit the
benchmark changes locally before building. The direct revision below identifies
the original local build. Its committed patch is the portable reproduction
input. Patch SHA-256 `d917cbff8bf0cb749151894440b5c7bdf7bd62b04578fa936f355053ebeac274`.

We used wasm64, Rust `nightly-2026-10-15` (`7df81381d`) and PocketIC
SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Wire descriptor SHA-256 `6d55636425a459c51fe4be8817e99cbe8ed7b1f642b409200febf4bdb44ced5e`.

SDK input digests hash the compact JSON array of sorted
`[repository-relative path, bytes, sha256]` triples under `cdk-rsx/` in each
canonical source manifest. The main benchmark closure included 17 extra
ignored Takt test source maps. The clean main lifecycle checkout excluded
them. The audit source closures below retain each run's own path identity.

### Main

- Unified commit `06df5eb6a45cee6f6cc7d93a0e134936b0cca840`
- SDK Git tree `71fc1302fc76dd9270cbdf5ac1b702791236fe0b`
- SDK inputs (1,765) SHA-256 `f3d56bc9cded4bffbba18018fdd0292b9d5bfea7707badeafb116d97b0423a4a`
- Audit source closure SHA-256 `5132f82654f1b85423771946de48ecae954e1c0d66885371dffd496a7f33a981`
- Prepared Wasm SHA-256 `e5f06b8355b0f1c7d50628a648a321d2760175b168ba9e8e965387cac55a2402`
- Result SHA-256 `b199e7a9a3b0793db3b3b2f7b237cc159d34f9c6b63fcd11cee4546340c0db9d`

### PR default

- Unified commit `52d1bb91cc63c680cd0599210525450e224fd3f2`
- SDK Git tree `e40802183890d07770c64e4d576d0962686612ea`
- SDK inputs (1,751) SHA-256 `d4ee1423d72371788f88ed6aa767306bc105361293ffd28de7a583047643a7c7`
- Audit source closure SHA-256 `94a8261a56322cd26b2306ca92e9df387763ba2467ff2b34e6cb13c74d89f0a5`
- Prepared Wasm SHA-256 `26f96d6118d42911c06b7b651a92635af8ec6d68ae27bd632978e8d6ebeba8cc`
- Result SHA-256 `f17e8c7981e5da0f8b79de6d19d07d3e72e95bd2188ee82c0fa142635cb20681`

### PR direct

- Unified commit `2a816f384388d1366e9e0071d827b4947034c8a1`
- SDK Git tree `e40802183890d07770c64e4d576d0962686612ea`
- SDK inputs (1,751) SHA-256 `d4ee1423d72371788f88ed6aa767306bc105361293ffd28de7a583047643a7c7`
- Audit source closure SHA-256 `863f8a739c2ffdf5e342c7942b56d7e7dc75f55857c5ed7bc3caaca491cff0a7`
- Prepared Wasm SHA-256 `bc4d2971771ce2be27eab23a4b25119be5d24bbb31860ba60434e1abde525a09`
- Result SHA-256 `fb67c43da33a74eab2992627360a1bbb4928a11b93ef6a1ebe03138e694ddba2`
