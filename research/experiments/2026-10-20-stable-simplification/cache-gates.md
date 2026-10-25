# Frame-buffering actual IC qualification

**PASS.** Twelve canonical wasm64 artifacts from probe source
`2515d2392422581f5dc12d1292c25a6a40b3f924` use the exact shared SDK at
`c5750e15`. No SDK or ordinary application source changed in this lane. The
qualification additions remain in the stable probe's owner-local modules.
The earlier records experiment worktree was preserved.

The [compact verification receipt](../../../rrt/tmp/stable-round3/cache-gates/verification.json)
records all artifact/runner/result hashes. All **3,864 source/output references,
476 unique files** rehash without a mismatch: 3,696 source references cover 308
unique source pins, and there are 168 artifact outputs. All twelve build source
guards pass, with checksum freshness/content fingerprints and fresh native Wire
descriptors. The shared SDK has no diff from `c5750e15`.

## Gates and scope

| Actual IC cohort | Result |
| --- | --- |
| Ordinary SDK: quickstart, shop, async | 3 groups pass |
| Generated root admission, conversion and rollback | 4 groups pass |
| Stable ownership and 10,000-row conversion | 7 groups pass |
| Million-row sliced conversion and subsequent KEEP | 1 group passes |
| Fresh small rerun with explicit restoration digests | 5 repeated groups pass |

The ordinary SDK gates cover typed business operations, nested child removal,
native callback completion, update-trap rollback, exact-artifact KEEP and fresh
calls afterward. These use the retained Store path that shares Context code.
The generated-root gates cover early policy/source admission rejection,
rollback after converted App save, target publication, downgrade rejection and
fresh writes after target KEEP.

The stable gate additionally checks 1,000 projected scalar writes interleaved
with whole-record reads in one frame. A forgotten projected module writer
traps, and forgotten Cell/Map writers restore the complete stable image and
permit fresh projected work. A temporary dirty module replaces its shared
watch owner before retirement; two surviving actual sharing edges must each
have count one afterward. Reloading stale record bytes would retire the old
owner twice and leak the replacement, which this test detects.

The probe counter converter edits its V1 source through a projected guard,
then asserts `into_value` consumes that current unpublished value. It restores
the intended counter result in V2. The late bulk conversion trap restores old
code, source carriers and the complete stable image, and the counter/leaf state
remains `17 / 0 / 17`. Successful V2 conversion yields `17 / 34 / 17`, and fresh
work after V2 KEEP yields `22 / 44 / 22`.

The [fresh digest rerun](../../../rrt/tmp/stable-round3/cache-gates/rollback-digests/result.json)
records eight matching before/after stable-image SHA-256 pairs: read-only
queries; forgotten module, Cell, Map and temporary owners; late retirement
trap; V1 KEEP; V2 KEEP. Each also checks retained attachment/counter state.
These are freshly captured results using the same artifacts, rather than
postprocessed hashes of the earlier run. Full stable-image equality and
retained attachment/catalog/counter checks are the scope; no full retained-heap
digest or heap-discarding root is claimed.

## Conversion measurements

| Rows | Bracketed instructions | Complete post-upgrade instructions | Install rounds | Allocation frontier before / after |
| --- | ---: | ---: | ---: | ---: |
| 10,000 | 33,093,078 | 54,006,690 | 1 | 3,696,832 B / unchanged |
| 1,000,000 | 3,198,604,082 | 3,219,517,694 | 2 | 331,643,072 B / unchanged |

The million-row conversion exceeds the ordinary 2B install slice with DTS
enabled, a 300B total install limit and benchmarking limits disabled. Physical
stable capacity is 331,677,696 bytes. Sixteen ordinary fixed-clock cooldown
rounds refill install-code rate limiting before exact KEEP, which preserves
the complete stable image and does not repeat conversion. The million-row case
samples keys/counts and preserves queue/carrier identity; small ownership and
rollback cases run separately at 10,000 rows. This does not prove constant space
for arbitrary value growth, filtering or ordering changes.

The [10k receipt](../../../rrt/tmp/stable-round3/cache-gates/stable10k/result.json)
and [million receipt](../../../rrt/tmp/stable-round3/cache-gates/million/result.json)
pin compressed/raw migration traces. Their raw trace is authoritative for exact
nanosecond timestamps; the runner's JSON Number time field can round them.
Instruction totals and other post-upgrade fields match independent review.
These are conversion measurements, not a Heavy16 speedup attribution.

## Exact artifacts and execution

| Stable artifact | Wasm SHA-256 |
| --- | --- |
| V1 | `b1444351b442aa7fb1fe41c065a5be44b490b45136960233de6aaa92921f0454` |
| V2 | `0913e896951740acfff7fe4df054d23c6925d302158ddb35295be02e879aedc0` |
| Bulk | `5161d9d9f403e85b7f17d5e11cf0316786594586a3aaef0d4bebad6cda51306a` |
| Bulk trap | `9aed846e056d1c321cf1391fc9d8edc99dd8df8a926ffe38bad0ad9c7e8e3238` |

The receipt includes the other eight quickstart/shop/async/root artifacts.
Build commands and timing are in
[`build-results.json`](../../../rrt/tmp/stable-round3/cache-gates/build-results.json);
twelve builds total 76.66 seconds on the warm target, not a workload comparison.
Commands export `CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target` and
the lane TMPDIR before sourcing `ver1/tools/env.sh`, then call
`ver1/tools/build-app.py --manifest-path ver1/Cargo.toml --package ... --name ...
--out-dir .../cache-gates/artifacts --locked --offline` with the listed feature.
Native probe checks pass both tests under V1 and V2 features before freezing.

The typed runners are `sdk-lifecycle.mjs`, `root-authoring-lifecycle.mjs` and
`stable-ownership.mjs`, with explicit source root/artifact stems and output
directories. Stable runs use `--rows=10000`, or
`--rows=1000000 --skip-small --skip-rollback --require-sliced`; the digest rerun
uses `--small-only`. All use `RRT_PIC_SERVER_URL=http://127.0.0.1:42653`, pinned
PocketIC 16.1.0 binary
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`,
`@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0. Each runner deletes only its own
instance. Raw outputs stay in `rrt/tmp/stable-round3/cache-gates/` outside the
sparse worktree. The target lease was released after the twelve builds.

The first stable run intentionally remains as
[`stable10k-first-failure`](../../../rrt/tmp/stable-round3/cache-gates/stable10k-first-failure/failure.json).
Its harness expected the old late stable-context diagnostic. Actual buffered
finalization rejects earlier: module loans classify as `Borrowed`, collection
loans as `Stable`, at `Context::finish`. Runner-only commit `66b1187a` requires
that exact class, frame-finalization location, endpoint and IC trap, with no
fallback. The 10k/million runs execute its archived runner hash `6cd31b5b…`;
the later fresh digest rerun executes `59af44af`, hash `88b0b8d7…`. Exact executed
runner copies and the original failing runner are retained beside the logs.
No artifact rebuild or kernel change was needed for that diagnostic correction.

Independent IC provenance, trace, restoration-digest and native-state review
passes with no remaining blocker. This qualifies the tested shared SDK/source
and probe contracts. The root lane separately owns combined Heavy16 and final
retained regression measurements. No old-policy artifact upgrade or broader
pending-work support is inferred from these gates.
