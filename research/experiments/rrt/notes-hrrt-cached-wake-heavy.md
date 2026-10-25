# HRRT cached base Wake: heavy8 screen

Do not adopt the heap runtime change from candidate
`0c34661c95187657d0a7dc5ff9b6a90d30f6e8f8`. Correctness and independent accounting
review passed, but the matched heavy8 screen did not show lower cost. The frozen
Wire control `230e996d91d81b43236e98e8baae92bc62cbd968` was reused by hash without a
rebuild. The separate RRT measurement and adoption decision do not apply to HRRT.

| Metric | Wire control | Cached Wake | Change |
| --- | ---: | ---: | ---: |
| Complete returning-entry instructions | 194,932,653,844 | 195,902,614,116 | +0.497587% |
| Ordinary charged cycles | 557,849,018,287 | 559,459,659,167 | +0.288723% |
| Simulated rounds | 62 | 61 | -1 |
| Physical batches | 1,268 | 1,247 | -21 |
| Completion latency p95 | 21.0 s | 20.4 s | -0.6 s |

The candidate caches only the driver's base `Rc` wake closure, capturing a
`Weak<Driver>`. Fresh operation wrappers retain their original target, key and
attempt. Queue publication, FIFO/dedup, scheduler policy, payload allocation and
workflow behavior are unchanged. Focused native checks covered pointer reuse,
reentrant waking, exact target routing and callback lifetime without a strong
cycle. The measured worktree remains clean and frozen at `0c34661c`.

Both ordinary and complete-entry observer runs used the same eight-canister heavy
mix: rate 1,000/s, 30 arrival rounds, 600 ms rounds, 500M instruction budget,
concurrency 4,096, 1,024 batch items, 1,900,000 batch bytes and 40 callback units.
The selected `codec-locality` feature, pinned PocketIC16 and original observer
instrumenter are unchanged. The existing native Wire block verifier was reused
by hash; installation and host block verification are outside measured load.

All four candidate/control runs completed 18,000 root and 1,200 child workflows,
594,000 visits, 202,800 attempts, 180,000 endpoint messages, 27,600 blocks and
360,000 frames with no reoffers, rejection, traps or remaining transport/workflow
work. Each verified 512 canonical block samples and certified prefixes. The
ordinary/observer pair has identical per-canister rows and round placement within
each version. Independent review checked 273 current/Git source inputs, all
2,619 original function bodies, four redirected callback slots, 240 raw counter
deltas across both observers, and SDK/timer callback closure.

The total includes allocator work, object destruction, executor work, IC memory
tracking and small observer overhead through successful entry return. It excludes
replica-only accounting and trapped work. Changed batching and placement also
change category totals; this does not isolate the price of a closure allocation
or establish statistical significance. The slight cost increase outweighs the
one-round decrease for this iteration's cost decision.

The compact [result record](results/hrrt-cached-wake-heavy.json) pins raw paths,
hashes, exact settings, artifacts, reviews and the external postprocessor. It
separates raw compiler Wasm, packaged Wasm, gzip install bytes and logical memory.
The ordinary run had already started using `/tmp/hrrt-cached-wake` when the root
clarified the repository-only write constraint; it was preserved, reaped, and its
owned empty parent removed. The observer used the short repository state path
`/srv/shared/code/icrustmem/rrt/tmp/pic`. No additional builds or runs were made
while completing this research record.
