# Ashroot profiling round qualification

**PASS.** Every selected supported cell passed the independent state/work oracle and raw instruction audit; all capability exclusions are explicit.

Selected measured source is factory `ce2ee0acab7b3004ba952c01d64ab4a9546d1ce4`, SDK `8e855f9e9f9ee8bd70acb127c812d4dc54ca63b8`. The fresh matched baseline is factory `937494c6f0b7b687f0b003d56833ebc73626e3b8`, SDK `51f050bae1ea43114c95bd21010355bf67163220`. Both use the pinned compiler and canonical optimized debug artifacts. Debug retention changes code generation; these figures do not borrow the preceding nondebug baseline.

The integrated source is factory `02dde3ad1167c21e88684050bd05e78ec019a25e`, SDK `8038c58b8426f900cae7c27445c6279da0faaacd`. Those successors change documentation/current pins only. Every Ashroot/fixture Rust file matches the measured candidate, and the SDK differs only in its owner-cleanup source guide. Fresh integrated locked metadata and the native all-feature build/test pass; no old absolute-path receipt is called a new main-checkout performance build.

## Selected changes

- Const metadata removes grouped nullification work for tables with no declared `SetNull` target.
- A private index commit helper stays inline, preserving caller knowledge of old/new keys. This fixes a Minima write regression found by the complete matrix.
- Hylix key ranges retain checked full-node reads and copy only headers, keys and child links into transient cursors; values are not decoded.
- Minima checked discard removal avoids a second row decode and reads/writes only its slot header after Ashroot preflight.
- Hylix temporary-owner cleanup omits the thread panic-state read only in aborting Wasm. Native/unwinding quarantine and loan/generation/retirement checks remain.

There are no new saved fields, API configuration options, ownership escapes, rollback journals or migration continuations. Existing value-validating map ranges and slot removal retain their behavior. Ashroot remains optional, and Nyxus, Hylix and Minima remain usable.

## Matched instructions and complete work

The maintained report covers all 35 public methods and 231 case definitions, with 2,388 supported measurements plus 33 explicit capability N/A cells per complete source profile. It retains same-image prepared primary-plus-four-index controls and both integrity-preserving handwritten layouts. Both direct layouts use the new lower primitives. Structural floors describe required operations; the fastest observed reference is not asserted to be globally optimal. Isolated primitive instruction numbers are never summed into a composed cost.

The selected full source and the discarded first combination are separate raw profiles: `tuned` is selected; the historical raw label `final` denotes factory `62aaf0af`, which still contained a Minima regression. Frozen rows are not renamed or edited. Every matched row checks request bytes, complete before/after primary/index state, logical work and trap/rollback outcome. Raw charges, cycle debits, coverage, memory capacity and management/compilation debits stay separate.

| Case | Engine | Initial rows | Before | Selected | Change |
| --- | --- | ---: | ---: | ---: | ---: |
| `insert-table-2` | hylix | 1024 | 2,448,111 | 2,367,998 | -80,113 (-3.2724%) |
| `scan-keys-all` | hylix | 1024 | 710,076 | 686,543 | -23,533 (-3.3142%) |
| `remove-existing` | minima | 1024 | 1,234,493 | 1,233,361 | -1,132 (-0.0917%) |
| `relationship-null-grouped` | nyxus | 32 | 547,993 | 540,000 | -7,993 (-1.4586%) |
| `relationship-null-grouped` | hylix | 32 | 1,048,448 | 1,040,483 | -7,965 (-0.7597%) |
| `relationship-null-grouped` | minima | 32 | 876,729 | 867,589 | -9,140 (-1.0425%) |
| `insert-batch-100` | nyxus | 32 | 3,222,981 | 3,223,181 | +200 (+0.0062%) |
| `insert-batch-100` | hylix | 32 | 9,562,521 | 9,561,210 | -1,311 (-0.0137%) |
| `insert-batch-100` | minima | 32 | 3,044,732 | 3,044,732 | +0 (+0.0000%) |

The first combination slowed Minima insert/upsert batches of 100 by 12,623 instructions (0.4146%) and replacement by 7,423. Full profiles explain the insert difference exactly: +25,423 static minus 12,800 dynamic instructions in six index/controller functions; storage, codec, allocator and page costs were identical. The two-line inlining change restores the baseline's whole ledger and every executed-function total for that insert. It retains the nullification/code-size improvements. A separate insertion-branch experiment was rejected for larger successful-write regressions; its exact source and profiles are preserved.

Regressions remain explicit per operation, without weighting unlike cases into an aggregate. In the focused selected screen, Nyxus batches of 100 cost 200 additional instructions (about 0.006–0.007%). The largest successful-case increase is that Nyxus batch (+200, at most 0.0071%); Hylix successful reads increase by at most two instructions, and Minima has no successful-case increase. Explicit trap/rollback cases increase by up to 438/396/432 instructions for Nyxus/Hylix/Minima, with exact rolled-back state. The largest migration increase is 500 instructions on a Hylix mapper refusal. All per-case deltas remain in the raw report.

## Artifact size

All six selected Ashroot images are smaller in prepared bytes and executable Code. These are this complete benchmark schema's figures, not a promised application-wide percentage. Prepared bytes, WABT Code bytes, local gzip and replica module accounting are distinct measures.

| Engine/image | Prepared Wasm before → after | Change | Code before → after | Change |
| --- | ---: | ---: | ---: | ---: |
| nyxus v1 | 2,779,290 → 2,389,577 | -14.02% | 1,968,615 → 1,597,219 | -18.87% |
| nyxus v2 | 3,242,207 → 2,944,262 | -9.19% | 2,066,043 → 1,789,084 | -13.41% |
| hylix v1 | 2,925,422 → 2,576,364 | -11.93% | 2,200,511 → 1,868,014 | -15.11% |
| hylix v2 | 3,622,405 → 3,122,041 | -13.81% | 2,578,724 → 2,094,431 | -18.78% |
| minima v1 | 2,703,745 → 2,520,505 | -6.78% | 1,854,721 → 1,683,262 | -9.24% |
| minima v2 | 3,330,314 → 3,016,542 | -9.42% | 2,173,465 → 1,880,246 | -13.49% |

Ordinary nondebug Heavy16 artifacts are checked separately. RRT/RRts Code lengths are unchanged; prepared/module bytes differ despite equal Code lengths; metadata/data effects are reported separately. No durable RRT state was replaced by heap-only state.

## Qualification and limits

- All 112 Ashroot all-feature tests pass on the candidate and integrated source. All nine native engine/role configurations pass 2,211 corpus points, 27 fixture tests and 270 counter observations. The selected hint changes no structural counter; Hylix key scans decode zero values, and ordinary successful Minima row removal decodes the old row once.
- Fresh matched Heavy16 controls and candidates pass for RRT and RRts. RRT complete execution/cycles are identical. RRts complete execution saves 320,000 instructions, matching four fewer heap access charges; subtraction of the heap field is otherwise equal. Its 640,724 lower cycle debit reconciles to an additional 640,000 execution refund and 724 lower storage debit. Work, delivery/fairness, rounds/calls, simulated latency distributions and grown capacities match. Host wall time is diagnostic under background build load; no mainnet latency claim is made.
- SDK publication separately passes raw rejection, layout/meaning refusal, populated forward/reverse KEEP, fresh writes and exact failed-upgrade stable rollback. The ordinary approved-registry artifact passes those checks again. The three aliases cover one exact recorded wasm64 fixture context (no optional app features, including its resolved dependencies) and SDK source pair; they do not alias external Ashroot policies, arbitrary apps, other features/targets or a new compiler. Application upgrade admission remains enforced.
- No runtime heap/stable capacity improvement or live/peak/RSS claim is inferred from smaller code. Capacity and actual replica module-accounting changes are reported per case.

The pinned measured PocketIC executable is SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. `explain` is the compiled charge catalog; dynamic captures provide execution hotspots. Heap-only `page_access_instructions` is never mislabeled as all page fees, and stable coverage ranges are not multiplied into invented fees. Physical-stack truncation in some captures stays explicit. See [profiled trials](profiled-trials.md) and the [preserved evidence](evidence/README.md).

## Preserved failures and reproducibility

An independent-target Minima V2 was correctly rejected at root catalog admission: debug remap origins are included in the compiler contract. Rebuilding frozen source V2 in V1's exact context made all emitted raw/effective compiler identities and flags match. No source/guard/alias changed. The corrected V2 then passed all 16 migration measurements and four late budget cases. The final Minima dataset combines the original 244 accepted ordinary measurements with those 20 actual tail executions. The original V1 image/manifest, executed host hashes and per-case state/work/request checks match; one identical static N/A is deduplicated. No successful measurement comes from the rejected upgrade, and no cost is synthesized.

The default builder already keeps upgrade pairs in one target. The benchmark guide now states that separate invocations must preserve the same target/environment. Rejected artifacts, failed logs, original receipts, both source cohorts, exact source bundles, raw profiles and independently verified prior archives remain preserved. The [evidence guide](evidence/README.md) explains byte verification and extraction. Documentation checks pass for changed files/current navigation; the global check retains 16 pre-existing missing crypto-result links. Historical crypto evidence was not rewritten.

After full part/object/extraction byte verification, 24 factory and 25 SDK experiment worktrees were removed. Their source commits remain in the verified bundles and archive refs. The main repositories and unrelated Tripwire checkouts remain. See the [cleanup receipt](evidence/cleanup.json) and [archive handoff](evidence/handoff.json).

