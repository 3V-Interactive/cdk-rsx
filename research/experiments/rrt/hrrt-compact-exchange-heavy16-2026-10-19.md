# HRRT compact in-flight exchange — negative heavy16 result

Keep selected HRRT. Candidate `2fc279aae781caec3d7193005688e4c3e9c7bb8e`
increases complete instructions **0.27815%** and does not shorten completion.
It remains isolated and unselected; no shared Wire decoder or scheduler change
is present, and the negative artifacts/raws are preserved.

The selected base is `12ccc5f8` (HRRT source identical to `e32d5e29`). The candidate
captures three offered sequence bounds and releases the temporary shared-frame
snapshot after the existing packet encode/call construction, before the same
await. It retains the exact queue, retry bytes, ACK bounds/order, permit and guard.
Snapshot construction/cloning remains: its drop traversal happens earlier,
rather than eliminating all clone/drop operations. The callback now performs
final frame disposal in its original queue-removal traversal. This was a test of
ownership lifetime/locality, not a demonstrated reduction in mandatory disposal.

| Full sixteen-canister heavy workload | Selected HRRT | Compact exchange |
|---|---:|---:|
| Complete observer instructions | 185,574,923,298 | 186,091,093,363 |
| Ordinary cycles | 554,473,040,958 | 555,531,266,742 |
| Primary + normal maintenance rounds | 54 + 0 | 54 + 0 |
| Completion time | 32.4 s | 32.4 s |
| Admission-to-completion p50 / p95 / max | 6 / 16.2 / 24 s | 6 / 15.6 / 24 s |
| Batches | 2,291 | 2,296 |

Ordinary cycles rise 0.19085%. One-round p95 improvement is retained as a measured
tradeoff, but there is no whole-cost or completion-time win. Callback instructions
fall 337,552,692 and timer executor instructions fall 85,147,640; start rises
565,630,330 and receive rises 374,228,979. Entry shifts are not additive evidence
of an allocator-only or memory-tracking-only cause. Earlier destruction still
requires accessing and freeing the final owner; the initial diagnostic's 23.056 B
removal/drop interval was not removable work.

Both candidate runs complete 18,000 roots + 1,200 children, 594,000 steps,
202,800 attempts, 180,000 endpoints, 27,600 blocks and all 360,000 frames. All
1,024 canonical samples pass; all sixteen final certified tips are 1724 and the
normal publication/maintenance tail is zero. The independent ordinary/observer
round series and final per-canister state are identical. There are no traps,
reject callbacks, cleanup callbacks, retry reoffers or instruction yields.

Focused native qualification passed 28 Reactor tests and two compile-fail docs,
including exact encoded packet retry/Rc identity, all three lane bounds, partial
and out-of-offer acknowledgements, post-preparation traffic, permit lifetime and
final Weak ownership disposal. The changed Chat native test consumer compiled;
no Chat workload was run. Fresh canonical native DID + plain heap Wasm took
48.04 s; DID is byte-identical to selected. All 274 build source records and run
guards remained unchanged. Build flags, codec-locality, allocator, public Candid,
internal Wire, batching and instruction settings match the qualified control.

Independent accounting **PASS**:
`rrt/tmp/perf-round8/hrrt-compact-exchange-driver/independent-heavy16-review.json`,
SHA-256 `873605c98ca31e20cffb9f037681a82c38f1c47daee086f5bb5cd641d2951d6d`.
It checks Git/current/build identity, original-body observer proof, complete
Counter0, callback closure, full work and certification. All Cargo/PIC processes
were reaped and targets released.

[Compact exact pins and entry deltas](qualification/hrrt-compact-exchange-heavy16-2026-10-19/comparison.json)
point to preserved artifacts under `rrt/tmp/hrrt/fourcans-compact-exchange*` and
raws under `rrt/tmp/perf-round8/hrrt-compact-exchange-tail-full-*-16`.
