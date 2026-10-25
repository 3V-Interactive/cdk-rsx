Publication navigation: [file manifest](rsx.manifest.json), [evidence packet](rsx.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `rsx/notes.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# Isolated RSX page-floor controls — 2026-10-21

Base: `95dc786efb730dc840a4419c5ee408dbe7b82cee`. Worktree: `/srv/shared/code/icrustmem/playground/rust-page-control-20261021/worktrees/rsx`. Evidence lives outside the worktree in this directory. No main checkout, neighbor repository, external viewer, Heavy16 workload, or full forum workload was changed or run. Nothing was committed or merged. These are candidates for review, not production qualification.

The canonical SDK root remains present throughout. The selected no-store no-op costs **161,250 update instructions, one accessed and one dirty 64-KiB region**. Its query costs **81,233 instructions, one accessed region**; ordinary query dirty tracking is disabled. A tiny typed u64 echo costs **163,536 update / 83,519 query instructions**, also one region, including after scratch fragmentation. Root startup/admission, private Nyxus memory, query fences, executor pending-work handling, and lifecycle gates remain installed.

## Matched results

Every table cell is a complete physical execution, including argument admission, decoding where applicable, handler, response, cleanup and observed heap charges. No no-op subtraction was used.
| Variant | No-op update instr / regions R,W | No-op query instr / regions R | Echo update empty / scratch | Echo query empty / scratch |
| --- | ---: | ---: | ---: | ---: |
| baseline | 483,273 / 3,3 | 243,242 / 3 | 486,136 / 965,938 | 246,105 / 485,907 |
| lazy-context | 322,447 / 2,2 | 162,430 / 2 | 485,310 / 805,112 | 245,293 / 405,095 |
| lazy-stack | 162,447 / 1,1 | 82,430 / 1 | 325,310 / 645,112 | 165,293 / 325,095 |
| lazy-stack-inline | 161,250 / 1,1 | 81,233 / 1 | 163,536 / 163,536 | 83,519 / 83,519 |

The 100,000-row Nyxus history matches the empty-history cells for these endpoints. Four variants × three independent histories × nine endpoints × 32 separate calls = **3,456 repeated physical executions**, plus 108 separately captured first calls and 108 untraced warmups. Every repeated phase has 32 identical instruction/range signatures; `results.json` retains each first call, complete totals, range counts and ranges. Per-run JSON retains the full trace summaries.

Scope and private-state controls show the semantic cost that a no-store endpoint omits:

| Endpoint | Baseline empty instr / regions | Selected empty instr / regions | Baseline scratch instr / regions | Selected scratch instr / regions |
| --- | ---: | ---: | ---: | ---: |
| read scope, update, no data access | 483,495 / 3R,3W | 321,472 / 2R,2W | 483,495 / 3R,3W | 321,472 / 2R,2W |
| read scope, query, no data access | 243,464 / 3R | 161,455 / 2R | 243,464 / 3R | 161,455 / 2R |
| write scope, update, no data access | 483,639 / 3R,3W | 321,618 / 2R,2W | 483,639 / 3R,3W | 321,618 / 2R,2W |
| private scalar get, query | 325,488 / 4R | 242,876 / 3R | 485,290 / 6R | 242,876 / 3R |
| private scalar increment, update | 645,677 / 4R,4W | 483,053 / 3R,3W | 965,479 / 6R,6W | 483,053 / 3R,3W |

`root::read/with` without data still borrows an unconditional `Rc<RefCell<Option<HylixProvider>>>` whose value is None in a Nyxus-only app. That explains the extra runtime region 34 in this artifact. An optional provider representation was not adopted: changing one clone from None to Some must remain visible to existing Store clones, and moving it to TLS would need explicit teardown ownership. Skipping that borrow without such a representation proof would hide a semantic change. Private state also requires its retained cell (region 33 here), loan/binding checks and frame completion.

## Why the forum no-op costs 483,273

The exact existing forum Wasm was reused, not rebuilt: installed SHA-256 `9f19d5e4d8a9970cf892680bfe7a589f3e7ee941394471203947aa4c7950fa38`. Its earlier populated 64-call trace is copied as `forum-populated-reference-trace.json.gz`. A new fresh-install, no-population run (`runs/forum-noop`) has 32 separate calls plus one bounded profile and reproduces the same total and ranges. The body is literally `fn noop() {}` and never enters Store.

| Actual forum charged region | Byte interval | Evidence / origin |
| --- | --- | --- |
| 15 | [983040,1048576) | Rust stack. Exact linked WAT subtracts a 96-byte frame from the initial 1048576 stack pointer. |
| 17 | [1114112,1179648) | Executor static/TLS controls, including Method SlotMap metadata at 1151344..1151380 and context/borrow state. WAT retains the direct load/store addresses. |
| 33 | [2162688,2228224) | Existing runtime payload for executor SlotMap entries and task-table backing. The wrapper inserts/clears the 72-byte MethodContext slot, refcounts its guard, polls and cancels. |

The warm unit endpoint performs no allocator call: empty argument/reply Vec values have no backing allocation. `profile-baseline-source.json` lists all executed function charges; none is an allocation routine. Thus region 33 is **access to retained transient backing**, not a claim that the allocator runs on every no-op. Generic codec work and executor bookkeeping remain even when no output bytes are emitted.

The independent canonical small-root baseline reproduces the exact same 483,273 total but places statics in region 16 rather than forum region 17. Its allocation-free complete profile ledger is **1,273 prepaid/static + 2,000 API + 480,000 heap tracking = 483,273**, zero unexplained instructions, no dynamic/stable charges. All 99 recorded prepaid blocks are symbolized; 191/198 queried boundary points have archived source lines. Its DWARF pins METHODS at `0x107630`, CURRENT_METHOD at `0x1077e4`, QUERY_EXECUTION at `0x1077f4`, and the adjacent RuntimeHeap at `0x107828`. The latter's location alone does not prove that no-op reads it.

Neither control region 32 (shared Store/provider metadata at 2 MiB) nor bootstrap region 256 (16 MiB) appears in these warm no-op ranges. Startup/upgrade admission checks still use them; they were not removed to achieve the hot-path result. A bounded function profile explains CPU work; page fees without instruction-site origins remain separately attributed by observed ranges and exact linked code, not assigned to a convenient source line.

## Candidate changes and their contracts

1. `patches/lazy-context.patch`: ordinary entries start with a lazy Update/Query context in TLS. Protected spawn or an external callback lifetime materializes a MethodId. No-work entries do not initialize METHODS/TASKS or change their backing. Updates still poll dormant migratory work; queries defer it. Query fences remain active before materialization and through callback polling/cancellation. Existing callbacks keep real handles. A lazy root's materialized context starts at handles=0, equivalent to the old root handle after its final drop; callback handles still count normally. End-of-method cancellation/removal remains conditional on zero outstanding handles. `is_idle()` includes a live lazy context, so shutdown cannot mistake it for a drained boundary.
2. `patches/stack-layout.patch`: stack size becomes 1064960 bytes (1 MiB + 16 KiB) in both canonical linker flags and platform geometry. The small probe's active stack and approximately 32 KiB of linked statics fit in region 16. The control page, bootstrap address, initial memory and 6-GiB ceiling remain fixed; normal prepare/inspect/startup checks enforce the new stack fact. The selected CURRENT_METHOD is at `0x10b934`, QUERY_EXECUTION `0x10b948`, SETUP `0x10b949`. This is an artifact-specific placement result: larger/differently linked statics can separate hot controls again. It is not a universal one-region promise for all applications.
3. `patches/inline-codec.patch`: exact unit Wire request/reply handling is emitted by the endpoint macro. Request specialization applies **only to zero function arguments**, whose generated argument tuple is exact Rust `()`. Reply specialization applies **only to omitted return type or an explicit syntactic empty tuple `()`**. No `size_of`, arbitrary zero-sized type, alias inference, or custom serializer is used to prove unit encoding. Both branches force const `assert_limits`; positive nodes/depth and allocation>=bytes cover the built-in unit's one visit and zero encoded bytes. The exact unit payload is empty; any byte is rejected by the host length check. Other types keep normal serialization and validation.

For ordinary small arguments, a safe 256-byte local array supplies the existing `DeserializeOwned` decoder; large arguments retain the owned-Vec path. Replies use one bounded serialization pass into a 256-byte local output and spill to fallible byte-capped owned storage when needed. There is no trial serialization/retry and no reset of live objects. A reply value is dropped before the IC reply callback, preserving previous destructor order. The callback borrows bytes synchronously; they cannot escape its type signature. Saved call/request encoding remains owned and unchanged. Both arrays initialize **all 256 bytes**, and this work is included in measured totals.

The selected complete no-op ledger is **250 prepaid/static + 1,000 API + 160,000 heap tracking = 161,250**, zero unexplained instructions. It still calls argument-length admission and reply, enters/exits executor context, checks the query fence and polls eligible work. The separately measured raw 506-instruction/zero-region empty-reply lower bound belongs to the root/raw study. That control does not validate arguments and does not establish these SDK semantics. Removing the checked root itself is unnecessary for a no-store SDK body, but bypassing its runtime guards is not the selected candidate.

## Procedure, validation and limits

The standalone probe has its own `[workspace]`, declarative root, private child memory, normal Nyxus Map and services. Population happens in 20 earlier untraced 5,000-row updates. Scratch history is a separate fresh canister: 16,384 varied std Vec allocations, alternate entries freed, 16,775,200 payload bytes retained in an explicitly registered transient cache. It does not populate Nyxus. The empty and Nyxus canisters have 16,842,752 bytes Wasm capacity; scratch has 44,433,408 bytes. These are capacities, not live object size or RSS.

Pinned PocketIC SHA-256 is `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`; every session copies/verifies it, uses a new auto-port server and fresh application subnet with benchmarking instruction limits disabled, and closes in finally. Shutdown receipts exist for every owned session. No 8090/8091 viewer is used. Unique query callers prevent query-cache reuse; every traced phase asserts exactly the expected physical rows, complete counters, no drops/truncation and available range details. Query disposition.state is `not_applicable` (non-replicated state is never committed), and dirty tracking is disabled. The shared trace helper's generic wording about Candid wrappers does not describe these canister payloads: the endpoints use bounded Wire directly, with Candid only at management/public IC envelope boundaries.

For each variant, bounded noop and private-get profiles match the unprofiled complete guest instructions and accessed ranges exactly (8 comparisons in aggregate JSON). Source/ledger profiles retain API, dynamic and page distinctions. No repeated-call result subtracts a no-op or treats earlier state as a later execution's page warmup.

Native focused checks passed: executor unit/doctests, including lazy allocation, protected pending cancellation, a saved query callback identity, and dormant migratory work; SDK, Wire and macro checks include inline/spill byte equality and rejection under byte/allocation/traversal limits. Serial execution was used for executor tests because the crate installs a process-wide canister panic hook. Development failure logs are retained; the initial `is_idle()` behavior that exposed an active lazy context was corrected, and final tests passed. `git diff --check` passed.

Actual IC checks passed for all four variant × three history combinations: fresh checked install, malformed unit request rejection, retained update-trap rollback, exact-artifact KEEP, preserved 100k rows/counters and fresh restored calls. The selected async fixture (`runs/async-selected/results.json`) additionally verifies an actual awaited cross-canister request and callback (2 physical executions), an async protected query, actual query write rejection, rollback, and another awaited call after drained KEEP. Byte echoes at lengths 0/1/253/254/255/256/257/1024/16384 cover encoded inline/spill and request-buffer boundaries. Malformed/trailing scalar and nonempty unit requests reject.

This does not qualify undrained remote upgrades, all callback trap/cancellation combinations, a production layout profile, full Heavy16, or full forum behavior. The default drain policy remains. No historical adapters, memory conversions or migrations were introduced.

## Reproduction and retained evidence

Use `reproduce.sh` from an appropriate isolated source state. Reconstruct baseline at the recorded commit, copy `probe-source.tar.gz`, then apply candidates cumulatively: lazy-context; stack-layout; inline-codec. Build the async fixture after applying qualification-fixture. Canonical manifests pin the actual source set at each build; the selected page artifact precedes the separate async-fixture edit, whose own manifest pins its complete state. Do not borrow debug information between artifacts.

`artifact-receipts.json`, `final-source-hashes.json`, `patches/`, canonical manifests/build facts, `probe-source.tar.gz`, raw compressed traces/receipts and `results.json` are the compact evidence. Optimized DWARF, archived sources and origin maps remain with each exact artifact for source verification. `forum-current.wat`, DWARF location files, and symbolized profiles provide address evidence. Build logs retain commands/compiler errors and successful retries. The private target can be removed only after preserving these unique sources and artifacts; no shared cache, lock or live instance should be deleted.
