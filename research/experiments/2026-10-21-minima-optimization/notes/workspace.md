# Minima workspace placement experiments — 2026-10-21

Source base: detached `9ede538d`, isolated worktree `playground/minima-opt-20261021/worktrees/workspace`. All numbers below referring to stack frames are offline facts about the exact baseline artifact, not measured costs for a candidate. Root owns canonical Wasm builds and IC measurements.

## Baseline and reason for the changes

`NodeBuffer` is an inline, fully zero-initialized 4096-byte array with `repr(C, align(4096))`. The current global allocator treats alignment >32 as a whole-run request even for small objects. An ordinary `Box<NodeBuffer>` therefore consumes a whole 64KiB allocation run before these changes. The storage API accepts a plain byte slice. The storage owner and IC source reviewer independently confirmed that only the stable source needs 4KiB node alignment: PageMap first-read selection has no heap destination-alignment condition.

The fully initialized `&[u8; 4096]` / `&mut [u8; 4096]` API requires all bytes to have initialized values, even when a caller immediately slices a prefix. An uninitialized buffer cast into this API is not a valid optimization. The candidates preserve full initialization.

IC reviewer attribution for existing scalar calls is 720k page instructions across existing SDK/Store regions; the baseline node buffer did not add a distinct charged region in those exact traces. Lower alignment/boxing does not, by itself, predict a page-fee saving.

## Candidate commits

- `c316be1f`: remove destination over-alignment. `NodeBuffer` is now `repr(transparent)` over exactly4096 bytes at byte alignment. Existing constructors and loans remain unchanged; existing foundation test still checks exact stable read offsets and reuse.
- `bb09c3d9`: add `NodeBuffer::boxed()`, ordinary transient `Box`, initialized directly in its allocation via `Box::new_zeroed().assume_init()`. The unsafe proof is confined to the transparent byte array's all-zero validity. Two tests check full initialization, address reuse, and simultaneously live disjoint buffers.
- `681495e4`: fixture-only experiment changing all14 buffer construction sites from `new` to `boxed`, including the second buffer for joint SetSketch. No globals or caches. Setup history and every fixture method use the same allocation policy in this variant.
- `9f9be403`: reusable `NodeBuffer::with` synchronous loan, explicitly `inline(never)` so its buffer belongs to a separate stack frame. It returns owned closure results. A compile-fail doctest rejects returning an async continuation that borrows the workspace; a nested-loan test verifies the inner allocation is disjoint and leaves the outer bytes intact.
- `fa942b9b`: fixture-only isolation of each measure match arm using one monomorphized `NodeBuffer::with` loan. Exactly one arm runs and shares its one buffer throughout its count/batch. The second joint buffer remains separately owned. This is an application placement experiment; root decides whether to adopt this fixture structure.
- `80e5cc18`: restore `NodeBuffer::new()` at all13 remaining fixture sites, outside the selected arm loan. This is the clean isolated-stack tip: setup/all other methods again use stack scratch, preserving baseline setup allocation policy; only measure arm factoring changes construction boundaries. Joint uses a separate stack buffer.

## Exact baseline Wasm stack evidence

Artifact: `/srv/shared/code/icrustmem/playground/minima-papers-20261021/results/artifacts/good-v1/minima-papers.stripped.raw.wasm` (baseline installed normal artifact begins `223a7922...`). Decoded with installed `wasm2wat --enable-memory64`, not a handwritten Wasm parser. Text retained as `results/workspace/baseline.raw.wat`.

- `canister_update_measure`: unconditionally subtracts432 stack bytes.
- Store `with` closure containing inlined lab `measure`: unconditionally computes `(SP - 20480) & -4096`, reserving20,480–24,575 bytes before selecting a collection.
- Common scratch is zeroed once with `memory.fill(frame+4096, 0, 4096)`.
- Graph CutScratch uses `memory.fill(frame+12288, 0, 2048)` only on its arm.
- Joint SetSketch's second buffer uses `memory.fill(frame+12288, 0, 4096)` only on its arm. Compiler already reuses the disjoint-arm address, but scalar calls still inherit the common reservation.
- PHOBIC `index`:64-byte frame.
- Collection `read_node`:48-byte frame.
- Graph `sample_cut`:48-byte frame.
- SetSketch `joint`:48-byte frame.

Thus the large common host frame is real, but reservation is not itself a memory access, and those exact current scalar traces already touch only one stack region. Candidate artifact prologues and full endpoint page traces must determine whether factoring changes any charged footprint.

## Native checks

Pinned environment from worktree `ver1/tools/env.sh`, shared target protected for the entire Cargo invocation by `flock playground/minima-opt-20261021/native.lock`, target `playground/minima-collections-20261021/targets/main-native`, `--locked --offline -j8`.

Engine+collections run after compact alignment and boxed constructor:247 tests passed,1 intentionally ignored native traffic screen,15 doctests passed. This covers existing traffic/oracle/drop/reopen/ownership checks; it is not IC or KEEP qualification. Fixture checking and the new loan's focused tests follow before handing off its fixture commit.

## Small measurement protocol

Keep exact generated request/reply protocol and qualified server. Build fresh artifacts at selected commits; compare complete `measure` endpoints through decode, Store, calculation, reply, cleanup and allocator deallocation. Counter0 is additional attribution only. Populate/freeze in prior committed calls, do one warm call, then consecutive distinct scalar and batch calls without interleaved warmups. Start a fresh canister per variant so setup allocator history matches that artifact. Keep stable I/O counts/checksums equal and retain measured heap region sets, page instructions, full totals, capacity, first/restored calls and exact artifact receipts.

Minimum matrix: baseline; `c316be1f` (compact stack); A+B+C (compact per-call heap); F tip `80e5cc18` (per-arm isolated stack scratch in measure, baseline stack policy outside measure). Do not subtract a universal no-op or compare these rooted results with the raw10-tree adjusted lookup figure. Include joint SetSketch and graph calls as controls for multi-buffer and non-node scratch. Include Aeris as a dynamic scratch/allocator control.

## Safety/lifetime proof

Buffers remain ordinary Rust values, never Nyxus data or stable records. Stack or Box ownership lasts for the complete synchronous operation and all views are bounded by exclusive mutable Rust loans; writes to one buffer cannot alias a simultaneously live second buffer. `NodeBuffer::with` prevents a borrowed workspace appearing in its returned type. Every buffer is fully initialized and API byte lengths stay4096. The source alignment, stable extent, ownership, generation, root checks and transport rules are unchanged. Per-call boxes drop normally before returning; there is no retained pool, global scratch owner, live reset, or new KEEP teardown path. No transient backing is intentionally preserved across KEEP.

The first factored-fixture native check rejected three uses of `?` because the fresh arm closures returned unit. This was fixed before the committed fixture experiment by returning `Result<(), Error>` from each loan and propagating at the arm boundary; existing NotInstalled behavior is preserved. A fresh locked/offline fixture check is queued/running after the authority suite.

The corrected factored fixture at `fa942b9b` passed pinned locked/offline native `cargo check`; it emitted only the expected native dead-code warnings for Wasm-only endpoints. F is a constructor-only restoration of tested stack placement at the remaining13 sites; a final check is queued as well.

Final checks at clean tip `80e5cc18` passed: engine10 native tests and2 doctests, including the async-borrow compile-fail; final paper-fixture native check passed in2.70s with only the expected Wasm-only native dead-code warnings. Exact focused output is retained in `native-engine-tests.txt` and `native-fixture-check.txt`. Formatting with the pinned rustfmt and `git diff --check` pass. No candidate IC instruction/page result is claimed here; root selects and measures artifacts.

## Alignment-v1 actual IC trial

The root-prepared frozen driver ran unchanged with the full32-case matrix,32 warmed physical updates per case,32 noops and4 bounded profiles. Output `results/trials/alignment-v1/result.json` is PASS and its owned server shutdown receipt is clean (exit0; temporary directory removed). Log: `results/trial-alignment-v1.log`.

Canonical installed Wasm SHA256: `9402c757c94bbf2743f1858e594c9cb7ead7567605a2b8da5063a27a9d98c12b`; artifact receipt validates8309 exact manifest records,8291 from its frozen source archive. The archive-backed loader is intentional and unchanged; it did not trust today's edited baseline READMEs.

Against baseline-v4, all non-counter reply fields and first replies are identical. Mean heap fees, accessed and dirty region counts are identical in every one of33 rows (32 cases plus noop). Full mean instruction changes range from-69 to0: PHOBIC738136.59375→738131.59375 (-5); Ribbon740169→740162 (-7); Ribbon32 falls69; QSketch estimate and Aeris point each fall5; noop is unchanged483273. No page reduction is measured. Detailed exact means and input result hashes are in `alignment-comparison.json`.

Offline alignment artifact WAT confirms the common measure frame shrinks from baseline `(SP-20480)&-4096` to a plain `SP-9264`; endpoint wrapper remains432 bytes. This is a substantial frame reduction with negligible cost improvement in this particular rooted fixture, since its hot stack was already in one charged region.

All4 instruction ledgers reconcile with zero adjustment and zero unexplained instructions. Profile/block and page details are not truncated. Aeris and QSketch physical stack attribution reaches its explicit bound; no complete caller-tree claim is made for those profiles. Final Wasm capacity16842752 and stable capacity1835008 bytes remain the existing fixture capacities, not live heap sizes.

## Heap-v1 actual IC trial

The same unchanged frozen driver completed the32-case matrix,32 warmed updates per case,32 noops and4 profiles with PASS. Installed Wasm SHA256 `9469dd65ab83080681c3007a45c4e5aba063db86f186ce878c5539acbfe89a38`. The owned server shut down cleanly and removed its temporary directory. Logs/results: `results/trial-heap-v1.log` and `results/trials/heap-v1/`.

Independent Python recomputation checked69 raw traces and1092 committed physical updates for each of baseline-v4, alignment-v1 and heap-v1:207 traces/3276 updates/12 profiles total. It checks exact module/binary hashes, unchanged subnet limits, completed committed attempts, no dropped/truncated general or page details, round slice sums, every exported instruction/page total, sorted page ranges and80k×(accessed+dirty) heap fees. Every profile ledger reconciles with zero adjustment and zero unexplained cost; Aeris/QSketch physical stack attribution remains explicitly bounded. All semantic/traffic reply fields, first replies and final public state match; teardown receipts and absent server processes/temp directories confirm cleanup. Evidence, exact comparison means and all trace hashes: `heap-comparison-and-audit.json`.

Heap placement is a regression in this fixture. PHOBIC mean738136.59375→739703.59375 (+1567 vs baseline; +1572 vs alignment); Ribbon740169→741734 (+1565); SetSketch joint1616777.5625→1619333.5625 (+2556). Their heap page fees/counts do not improve. Both Aeris point and Aeris range32 add one accessed plus one dirty region,160000 additional page instructions; Aeris point4270510.28125→4431715.28125 (+161205). Noop remains483273. Final Wasm/stable capacities remain16842752/1835008 bytes. Root confirmed this heap loser will not merge; its evidence remains preserved.

## Loan-v1 actual IC trial

The unchanged frozen driver completed the full matrix and4 profiles with PASS. Installed Wasm SHA256 `885a645380fff7e60dfdfab78783c893cf5e6a898ec188900e5839198e85b872`. Logs/results: `results/trial-loan-v1.log` and `results/trials/loan-v1/`. The owned server exited0 and removed its temporary directory; final Wasm/stable capacities remain16842752/1835008 bytes.

The independent loan audit recomputes69 traces/1092 committed physical updates and4 profile ledgers. It also rehashes all207 previously audited baseline/alignment/heap control traces, proving those controls remain unchanged. All four drivers have the same SHA256 and all subnet limits/server binary identities match. Semantic/traffic replies, first replies and final state match every control. Complete instruction/page totals and raw ledger component sums reconcile; dirty page sets are subsets of accessed sets. General/page data is untruncated, with only the declared Aeris/QSketch physical stack-attribution bound. Evidence and raw trace hashes: `loan-comparison-and-audit.json`.

Frame isolation works structurally: exact loan WAT has a272-byte common measure frame and13 separate loan monomorph frames of4144–8256 bytes. But all33 row page metrics equal baseline/alignment, and every measured collection row costs more complete instructions. PHOBIC738136.59375→738309.59375 (+173 vs baseline; +178 vs alignment), Ribbon740169→740410 (+241), Aeris point4270510.28125→4270692.28125 (+182), QSketch estimate1900092.5625→1902281.5625 (+2189), SetSketch joint+115. The largest row regression is ExaLogLog estimate1416443.5625→1427164.5625 (+10721). Noop stays483273. The reusable helper is sound, but this helper plus host-placement variant has no measured performance win in the selected fixture; the parent chooses integration.

The three placement results consistently reject equating frame size with cost: compact alignment substantially shrinks the common frame yet saves only5–69 ordinary instructions with no page change; per-call heap adds allocator work and sometimes a region; explicit loan boundaries shrink frames further while adding instructions and leaving pages unchanged. These are exact artifact/workload findings, not universal placement rules.

## Cached per-actor scratch: Global versus Nyxus

Fresh branch point: compact alignment `c316be1f`, with the original baseline fixture restored. The earlier per-call Box and isolated-loan source is absent from these candidates; it remains preserved on branch `scratch-placement-prior-experiments` at `80e5cc18`.

- `61be9462`: one actor-owned `ScratchPool`, using ordinary `std::alloc::Global`.
- `5a3e87db`: the same candidate using `cdk_rsx_engine_nyxus::Nyxus`. Exactly two source lines differ: selected allocator alias and the root's declarative constructor argument.

The pool owns one Box of exactly two fully initialized NodeBuffers (8,192 bytes). It initializes once when the transient Lab is bound, using safe `Box::new_in`; there is no new unsafe code, allocator implementation, compiler feature flag, static cache or reset. Every existing buffer site borrows the same private RefCell pool and uses its first slot. SetSketch joint obtains the two disjoint slots from one guard. A nested loan explicitly panics before changing the live buffers; no fallback allocator or dynamic growth is introduced. Contents remain initialized scratch, confer no authority and are overwritten by each algorithm's normal reads/encoding. All current callers are synchronous methods returning owned DTOs, so their guards and workspace loans finish before actor-frame return and cannot enter an async continuation.

The root source changes only its Lab constructor DI argument. Persisted Data, memory versions, stable layout and business methods are untouched. There is no wrapper/facade or root lifecycle behavior change. The service macro constructs the Lab's private binding and its new owned field normally.

### Ownership and KEEP reasoning

The existing root macro stores App in its registered Reclaimable transient root. At a quiescent pre-upgrade boundary, root teardown takes and drops App; this drops Lab, its ScratchPool Box and its Provider Rc. No pool alias escapes Lab, no cycle exists and no extra static owner or CleanupProvider registration is needed. Arena's final Shared owner drops ProviderLease, clearing the retained Root's provider-live flag. Scratch is never placed in persisted Data or reopened after KEEP. Root restoration binds a fresh Lab and allocates fresh initialized scratch.

For Global, the ordinary Box is counted by the real Wasm SDK transient allocator and must be gone before its final live-block gate. Nyxus is the already initialized retained allocator authority; its transient Box still has normal ownership and drops before KEEP, returning its allocation through the original allocator. It is not admitted as a persistent object. The source-qualified native Nyxus backend uses its independent System-backed heap; native tests establish ownership and allocator-domain behavior, not Wasm page fees or the final SDK gate. Actual candidate KEEP/rollback remains required before integration.

### Native evidence and limits

Both candidates pass the pinned locked/offline paper-fixture `cargo test`: four tests each. This includes the full existing endpoint/progress scenario plus three focused tests: both initialized slots retain distinct values and the same address across loans; physical membership matches the selected allocator; nested borrowing rejects without replacing the live workspace; and dropping Lab releases its sole provider Rc/lease, after which the same retained Root opens on a cloned native byte image. Outputs: `native-cached-global-tests.txt` and `native-cached-nyxus-tests.txt`.

The first Global prototype check rejected `Box::new_zeroed_in` because this compiler gates that particular method behind `allocator_ext`. The final implementation uses the already available safe `Box::new_in` and initializes once at binding; no feature was enabled and no uninitialized-memory assumption remains. The rejected check is preserved in `native-cached-global-attempt1.txt`.

The cache intentionally retains 8,192 payload bytes plus its ordinary Box/RefCell metadata per actor until teardown. Its initialization, allocation and restoration cost belongs to startup/rebind, and its drop cost belongs to teardown; those must be reported separately from steady-state endpoints. This is a real lifetime change, not a Counter0 adjustment. The matched trial must start each variant fresh, execute the same population/build/progress calls, keep baseline inputs and limits, and measure complete generated endpoints. Retaining the pool can change allocator placement/history; do not assume equal page sets or attribute any gain solely to avoided zeroing. No Wasm build or IC run of these cached candidates was performed by this agent.

## Transient provider control placement

Source-only candidate `34d501a2ef50fc252f53a71bdbde2768418858c9` starts at compact-alignment `c316be1f` with the original fixture. All earlier cached/query source remains frozen on `cached-scratch-query-probe-experiments` at `ed4fed8e`; this candidate does not incorporate those experiments. Root requested no further source variants after this one.

The candidate changes the two transient Minima control allocations to explicit Nyxus placement: Arena and HylixMemory share `Rc<Shared<M>, Nyxus>` created by `Rc::new_in` in both format and open; the paper fixture's outer Provider becomes `Rc<RefCell<Arena<Physical>>, Nyxus>` and uses the same constructor in install and restore. Persistent Data, retained Root, stable bytes, collection metadata, provider/image lease checks and Rc clone/try_unwrap behavior are unchanged. There is no new unsafe code, allocator implementation, runtime/Cargo option or cache. The fixture needs the pinned compiler's existing `#![feature(allocator_ext)]` attribute for allocator-parameterized Rc; engine-minima already enables that API. The first fixture compile rejection before adding this attribute is preserved in `native-provider-nyxus-fixture-attempt1.txt`.

Native checks use the same leased shared target and locked/offline pinned environment as above. `native-provider-nyxus-engine.txt` passes the new unit test plus all seven foundation tests. The unit test verifies the Shared payload belongs to Nyxus in both format and reopen, `Arena::into_memory` rejects while the Hylix wrapper owns the other strong reference, duplicate physical binding remains rejected after that consumed Arena drops, and the final Hylix drop releases both retained Root clones and clears provider_live. `native-provider-nyxus-fixture.txt` passes the full existing endpoint/progress scenario and the new service test. The service test verifies the outer control's Nyxus page membership, unchanged RefCell exclusion, the expected two strong owners before Lab drop and one afterward, continued duplicate-bind rejection while a final outer alias lives, final weak expiration, and successful reopen after the alias drops. No Weak or control handle survives the test. Formatting and `git diff --check` pass.

The registered App root is taken and dropped by generated root shutdown before SDK shutdown and finish_shutdown. App's private Lab owns the fixture Provider; its final Rc drops Arena. The backing Shared is shared only with any HylixMemory wrapper, and its final Rc drops the physical Memory, Root clone and ProviderLease; ProviderLease clears the retained root's live-provider bit. Both Shared and Arena remain transient types without a NyxusData contract. Explicit Nyxus placement does not admit them as persistent Data or register an extra cleanup root. These claims establish the normal finite ownership graph and final-alias exclusion; native System-backed Nyxus is not actual Wasm reset/KEEP qualification. An unregistered retained-allocator alias is not counted by the Global live-allocation gate, so the exact application must still drop all aliases and prove actual KEEP/rebind. Root owns that final measurement/qualification decision.

Integration with the selected cached fixture needs its existing scratch test's Provider constructor changed to `Rc::new_in(..., Nyxus)` and this new service test's Lab::bind supplied the existing Global ScratchPool argument. No new helper or production API is required. The engine's new unit-test module is named `transient_control_tests` to coexist with authority's existing `tests` module. No Wasm build or IC measurement was performed for this candidate by this agent.
