# Portable RRT HotRoot and rejected payload-placement evidence

Run the standalone verifier with Python's standard library:

```sh
python3 research/experiments/2026-10-22-rrt-hotroot/evidence/verify-evidence.py
```

This packet retains exact original manifests and all execution costs for the
original control, scheduler control, combined branch and final Main Heavy16. The two
control ledgers are byte-for-byte copies of the already published
[scheduler evidence](../../2026-10-22-rrt-exact-drivers/evidence/README.md).
Each ledger preserves every original execution row, raw/compressed source-shard
hash, phase and per-shard totals. The verifier checks file hashes, every row's
80k heap access/write charges, unique sequence numbers, replication/query
classification, phase/function totals, source hashes and exact-work receipts.

| Files | Scope |
| --- | --- |
| `original-*`, `scheduler-*`, `combined-*`, `main-*` | Exact canonical manifests, complete Heavy16 audits and execution cost ledgers; separate combined/Main lifecycle results and Main build provenance |
| [Source boundary](source-boundary.json), [HotRoot patch](hotroot-only.patch) | Selected product hashes and isolated application patch |
| [Rejected storage patch](rejected-minima-storage.patch), [refinement](rejected-minima-hotroot-refinement.patch) | Complete abandoned placement/fixture and bounded refinement |
| [Small comparison](all-small-comparisons.json.gz), other `*-manifest.json.gz` | Four exact 60-root diagnostic cases, work, latency, growth, fee/query totals, and build provenance |
| `ingress-*.json`, [runner](ingress.mjs.gz) | All 32 fresh ingress sample values per artifact and saved drain receipts |
| `native*.log.gz`, `*-lifecycle.json` | Saved native and actual wasm64 lifecycle results, including storage rollback/KEEP |
| [Process receipt](heavy-process-receipt.json), [aborted setup](hotroot-heavy-aborted-setup.json) | Successful unchanged-source branch run and abandoned pure-control run without a complete result |
| [Rehost receipt](baseline-rehost.json), `independent-*.json` | Original-control locator repair and read-only review evidence |
| [SHA256SUMS](SHA256SUMS) | Portable integrity, including the verifier |

These derived execution ledgers omit runtime dictionaries, instruction profiles,
raw shard fields outside execution rows and the executable/source archives.
They independently reconcile costs, but cannot alone repeat the original
binary/source-capsule, business-block or certificate checks. Full immutable
artifacts and raw traces remain in the ignored paths named in the
[report](../README.md). Small screens are diagnostic; Minima and pure HotRoot
have no completed Heavy16. Branch `976803d2` and final Main `27c8881e` have
separate complete actual qualification and equal measured totals.
