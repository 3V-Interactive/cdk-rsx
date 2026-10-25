# Workspace placement candidates, round 3

Base: `93b6d77850525397e86e87f163867580cfe948a9` (qualified compiled source remains the `6ad75439` baseline recorded by the round context).

Only `bench/minima-papers/src/lab/mod.rs` and its root constructor wiring change. `NodeBuffer`, `Workspace`, engine storage, persistent memory contracts and all other fixtures are unchanged. No runtime allocator changes, cache, root, unsafe byte loan, compatibility layer or child agent was added. The initial native stage ran no Wasm/PocketIC builds; the subsequent authorized IC stage is recorded below.

## Independent choices

| Candidate | Commit and branch | Change |
| --- | --- | --- |
| Inline | `acad67167203c9bce23c886869a8816883d83036`, `minima-access-r3-workspace-inline-20261022` | Store initialized `[NodeBuffer; 2]` directly in the existing service's `RefCell`; remove the separate Global Box and pointer mapping. Initialization remains once at binding. |
| Stack | `c677d9d16fda0d6aeee43ebf808d0ca6c1cf24c5`, `minima-access-r3-workspace-stack-20261022` | Remove the service scratch field and its construction. Each operation owns an initialized local NodeBuffer. Only SetSketch joint constructs a second buffer. |

These commits both descend directly from the same base; select one, not both. The sparse worktree `worktrees/workspace` is frozen on Inline. Source did not change during any native build/test. Main was not modified.

## Why page costs may change

The generated service macro stores `Lab` directly by value inside `App`. The generated root uses an existing static/TLS `Reclaimable<Option<App>>` and lends the app by reference during normal calls. Therefore Inline removes an independent heap allocation and co-locates scratch with existing transient app storage; it does not allocate a larger service Rc or copy 8 KiB every call. Binding and teardown can move the larger service.

Stack removes the heap scratch allocation and RefCell loan handling, but initializes at least 4 KiB on every operation. Its second buffer is scoped only to the operation that needs both simultaneously. LLVM is responsible for concrete frame reuse and dead initialization elimination.

In the pinned measurement configuration, an additional accessed and dirty 64 KiB main-memory region can add 80k access plus 80k dirty instructions per physical execution. Reusing a buffer across native calls does not avoid those fees on fresh IC executions. The baseline pool may already share a region touched by provider/control or allocator state. Inline may cross a static-region boundary, and Stack may cross a stack-region boundary or add initializer-source accesses. Neither candidate guarantees a region saving; the exact Wasm placement and complete endpoints must decide. Stable read source spans and first-read eligibility are unchanged by source.

A new narrow allocator is not justified here: ordinary heap already has slab/buddy allocation. Core/sketch/write fixtures already use local initialized buffers. Moving them to a service heap pool could reduce repeated clearing but also add a fresh charged region, so this was ranked below the two paper candidates.

## Native screen

One batched screen owns the canonical native target under `flock` on `playground/minima-opt-20261021/native.lock`. Full locked offline metadata with dependencies was resolved before edits for the complete ver1 workspace and paper fixture, and again for each exact candidate. The script `native-screen.sh` records exact commands, branch selection, environment and target. It uses the pinned `ver1/tools/env.sh`, `CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true`, `CARGO_BUILD_FINGERPRINT=content`, `CARGO_INCREMENTAL=0` and jobs 12.

| Check | Stack | Inline |
| --- | --- | --- |
| Paper native default tests | 3 passed | 5 passed |
| Paper native `io-counts` tests | 3 passed | 5 passed |
| Formatting | passed | passed |
| Host self-test | 32 rows, PASS | 32 rows, PASS |
| Host model/evidence tests | 7 passed | 7 passed |
| Tracked diff after checks | clean | clean |

The native integration oracle seeds/builds all thirteen paper families, exercises interrupted Rateless work across calls, checks authoritative membership/count state and expected build rejection, and checks provider release. The grouped oracle checks scalar DDSketch equivalence and original order over normal and wrapping starts, plus ExaLogLog duplicate semantics. Inline additionally poisons workspace before quantile reads so results must come from stable bytes, retains nested-loan rejection, and checks initialized reuse inside the new owning pool. Stack removes pool-specific tests because it has no shared pool.

`io-counts` builds verify semantics with traffic instrumentation enabled; this screen does not claim a measured native page charge or exact before/after traffic equivalence. The parent's complete matched IC lanes and profile/byte ledger are still required. Native elapsed times are build/test durations, not an IC performance claim. Qualified unchanged controls were reused by hash rather than rebuilt.

Completion receipts: Stack `2026-10-22T08:55:19Z`; Inline `2026-10-22T08:56:06Z`. Exact source hashes and all native/host outputs are adjacent to this note.


## Actual IC selection

Retain the baseline Global pool. Both placement candidates are rejected. The short sparse checkout `playground/ma3w` was frozen throughout each artifact build and use: Inline `5a094713fe4a85cfc6c0fa4caedc15edb30e9e5e` has exactly the `acad6716` source tree; Stack `dbc487d1b6e4a478f6353d0a5f65b6358090999f` has exactly the `c677d9d1` tree. Main source was unchanged by this placement screening. The parent later separately authorized a guide-only edit.

The existing canonical `playground/minima-writes-20261022/tools/build.py` built each candidate's normal, I/O and rejection images under the shared target lease. Each original unmodified `bench/minima-papers/run.mjs` ran all 32 lanes, 32 fresh calls per lane, 13 bounded profiles, 32 separate I/O diagnostics and nine lifecycle checks. The qualified saved steady baseline was reused by hash. Both hosts report PASS. All 1,024 business replies and models, all diagnostic business/traffic values, all nine lifecycle records, owner-block layout and initial/final snapshots exactly equal that baseline.

| Fixed 1,024-call mix | Baseline | Inline | Stack |
| --- | ---: | ---: | ---: |
| Complete instructions | 1,156,762,030 | 1,156,762,030 | 1,161,179,630 |
| Difference | — | 0 | +4,417,600 (+0.381894%) |
| Winning / losing / tied lanes | — | 0 / 0 / 32 | 0 / 32 / 0 |
| Heap access/dirty fee instructions | 737,280,000 | 737,280,000 | 737,280,000 |

All 1,024 corresponding accessed **and** dirty heap-region ranges are exactly equal for both variants, not merely equal counts. All 13 bounded API ledgers and direct stable-read event counts equal the baseline. All profiles have reconciled complete ledgers with no unexplained instructions; bounded partial stack attribution retains its explicit scope. No stable-data cache or first-read eligibility changed.

The Stack Ribbon profile adds 4,096 dynamic bulk-length instructions and 87 static instructions, explaining its 4,183 complete-instruction regression with unchanged heap/stable/API charges. Most steady lanes add about that amount; the two-buffer SetSketch joint call adds 8,386. Thus reinitialization is charged work without a page-union saving in this layout. Inline changes neither steady instructions nor region sets.

Separate fresh empty-canister lifecycle diagnostics reused the exact saved baseline artifact before Main changes, without rebuilding it or repeating steady controls. Each diagnostic records one committed initialization hook and two committed KEEP hooks. Runtime compilation charges and cycles are retained separately from guest hooks:

| Empty lifecycle instructions | Baseline | Inline | Stack |
| --- | ---: | ---: | ---: |
| Initialization guest hook | 5,089,538 | 5,121,503 (+31,965) | 5,080,042 (-9,496) |
| Pre-upgrade guest hook | 1,046,170 | 1,053,687 (+7,517) | 1,045,487 (-683) |
| Post-upgrade guest hook | 16,244,931 | 16,276,896 (+31,965) | 16,235,435 (-9,496) |
| Install including recorded compilation | 1,561,221,538 | 1,561,007,503 (-214,035) | 1,559,406,042 (-1,815,496) |
| KEEP including recorded compilation | 52,652,421 | 52,689,443 (+37,022) | 52,624,182 (-28,239) |

Initialization heap fees remain 1,120,000; KEEP hook heap fees remain 2,160,000. Install cycle debit is 2,939,917,538 / 2,939,865,503 / 2,936,944,042; KEEP cycle debit is 1,431,356,421 / 1,431,555,443 / 1,430,170,182 (baseline / Inline / Stack). Lower compilation charges can offset a guest-hook regression, so they are not presented as cheaper workspace borrowing. Stack's small cold-lifecycle gains do not offset its measured steady regression. Captured static-build/setup totals are 34,205,481 / 34,204,678 / 34,208,861. These are complete build/graph/probe operations, not isolated allocation costs.

Linear capacity remains 16,842,752 bytes and final stable capacity 1,900,544 bytes for all three. These are capacities, not live allocator-byte or RSS measurements. Primary installed hashes: baseline `b1f6e3613ab54090f4dbf9565e711ee1523b1dcc9715c2b9568d87f6f9fd46ea`; Inline `b03f60acfe4f32d95f13f6f5545d9de3a2bce5e612a9b78ec04b4a1ae239016b`; Stack `e3b8a28220a6058ec8028d459c0c1e62a9ba787c53e6e028f10e79419fa49fc7`. Full receipts retain all companion hashes and source/build inputs.

`comparison.json` contains per-function deltas, all audits, profile ledgers and separate lifecycle comparisons. `placement-rows.csv` is the compact 64-row comparison. `screen-{inline,stack}.sh`, `lifecycle.mjs` and `compare.py` are the exact bounded commands/analysis. The first baseline diagnostic stopped before async server launch because the new short checkout lacked its temporary parent; that setup failure is preserved in `baseline-lifecycle-prelaunch-failure`, the directory was created, and the fresh retry passed. Five owned server runs ended with exit 0, temporary-state removal and no active owned executable. Each copied server binary was hash-verified and atomically hardlinked to the pinned shared binary only after shutdown/process-absence proof. All receipts and failed setup evidence remain. No shared targets or live sessions were removed.
