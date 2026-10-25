# PocketIC explain and profile semantics — 21 October 2026

Read-only IC implementation review; this agent ran no benchmark or build.
The user's untracked `game_of_compute_and_memory.md` was read and left unchanged.

## Verified identities and available functionality

`/home/devbox/.local/bin/pocket-ic explain --compact` reports version `16.1.0`,
binary SHA-256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`,
catalog SHA-256 `fe81295e61db1db3cdc25acaba5b6006a248ad7e053d3ae0ae65d320462e6a5f`,
and 185 charge rules. `explain` exits after printing compiled rule/default JSON;
it does not run a workload. `--rule <exact-id>` filters the catalog and `--compact`
uses one line. These are compiled defaults, not captured instance configuration.

The source checkout `/srv/shared/ic` has HEAD
`ee8086a9773725fd1058832a9400297cf0990112` **and extensive uncommitted profiler changes**.
Do not call this HEAD the executable's build revision. The executable's embedded
`instrumentation.rs` hash is `dc13a9bbcec499fd43c4510e1092bf243402c1491877f80775b0d66952248291`,
which matches that current source file; this establishes one file, not whole-build identity.
All 31 unique runtime source files carrying hashes in the compiled catalog were
also compared with the current checkout and matched. Files absent from that
catalog, dependencies, flags and build provenance remain outside this check.
The old measured control `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`
is a different executable and needs its own matched comparison.

The binary's own `rust_usage.origin_and_inline_resolution.status` explicitly says
Rust source-line and DWARF inline symbolization belong to separate artifact/analyzer
integration. This profiler supplies original Wasm block/operator origins, bounded
physical Wasm stacks, available page-debit origins and exact charge categories.
It does not itself recover/render guest Rust source. Runtime source excerpts in
`charge_rules` explain **IC rules**, not guest Rust callsites.

Authoritative local API guide:
`/srv/shared/ic/rs/pocket_ic_server/memory_access_viewer/agent_guide.md:80`.
Implementation: `rs/embedders/src/wasmtime_embedder/profiling.rs`,
`rs/pocket_ic_server/src/memory_access_tracing.rs`,
`rs/pocket_ic_server/src/memory_access_viewer.rs` under that checkout.

## Capture a useful bounded Heavy16 window

1. Use the normal installed release Wasm, ordinary typed endpoints, complete
   16-canister configuration, inputs and existing **500M Reactor turn limit**.
   Profile after installation/configuration, so initialization does not consume
   the selected window. Preserve existing required snapshot/no-op warmup policy;
   do not insert warmups between consecutive measured calls.
2. Select a few active canisters and initially 2–4 physical attempts each. POST
   to the **PocketIC server** (not viewer)
   `/instances/<id>/update/start_instruction_profiling` with JSON
   `{"canister_id":"<base64 principal bytes>","max_executions":4}`.
   Accepted windows are 1–10000; omitted default is 20. The Rust client method is
   `start_instruction_profiling(canister_id, max_executions)`. Older JS clients
   can use the endpoint rather than requiring a dependency rebuild.
3. Advance the unchanged ordinary workload through the desired phase. This selects
   physical attempts, including callbacks/timers, rather than high-level transfers
   or workflow nodes. DTS slices of one attempt retain one collector and memory epoch.
   A later callback/message starts a new physical execution and first-touch epoch.
4. Explicitly `stop_memory_access_tracing`; profile-window exhaustion leaves
   ordinary tracing active. Stop does not cancel in-flight execution. Export the
   complete raw trace using `get_memory_access_trace` before restart or clear.
5. Start with viewer `/api/instances/<id>/canisters/<text-id>/profiles?top=20`
   and `/summary?top=20`. `profiles` ranks internal installed functions/blocks;
   `summary.functions` ranks entrypoint/callback labels. `charge_attribution.functions`
   adds exclusive mapped API/bulk/page costs, exposing its unmapped remainder.

The recorder's conservative **64 MiB retained-host-memory budget is shared by all
canisters in one instance**. Each distinct large module also costs dictionary space.
It stops detail visibly, preserves earlier records and can ultimately omit executions.
Start narrowly, then export/clear before widening. The limit is not a bound on peak
transient host memory: collectors/dictionaries and full physical-stack capture can
consume additional transient memory. Per selected execution: 65536 distinct blocks,
8192 dynamic keys, 2048 stacks, 20 exported frames, 16384 stack observations,
8192 stack-charge keys, and 8192 detailed page debits. After caps, category aggregates
continue but rankings/origins can be incomplete. Host CPU time with profiling is diagnostic.

## Exact ledger, estimates and overlapping views

For available, reconciled attempts:

```
raw = static + dynamic_bulk + API + stable_API + heap_page + stable_page + other_known
reported = raw + identified_signed_adjustment + unexplained
```

- Static block hits/weights are observed at the existing debit, before its existing
  budget check. They represent **prepaid charges**, not executed-opcode counts or
  source coverage. `entry_weight` is already in `weight`.
- Dynamic lengths, API fees, stable replacements, and native access/dirty callbacks
  observe actual debits. Page fees are state-dependent, not per-API constants.
  Native/helper PCs or missing source ranges can remain unmapped without making
  the debit itself an estimate.
- `instructions`/`ledger.reported_instructions` are final runtime execution charges.
  Budget failures can clamp them below raw prepaid/page debits; retain the signed
  adjustment and its identified cause. `unexplained_instructions != 0` is a profiler
  failure, never an additional compute category.
- Source allocation of a prepaid block is attribution, not proof every mapped line
  executed. Physical caller/stack projections overlap descendants. Rules, blocks,
  page detail, stacks and function allocations project the same ledger; never add
  these views as independent bills.
- `recorded_bytes` estimates retained host memory. Source defaults and viewer means/
  ratios are configuration/derived views. Wall time is actual host observation but
  profiler overhead changes it. Execution, round/query-graph instructions, cycles,
  balances/prepayments and response refunds are separate scoreboards.
- Check `attempt.instructions_available`, `attempt.memory_details_available`,
  ledger reconciliation, profile/stack/page/origin-map truncation, outer `truncated`,
  `dropped_executions`, and `dropped_instructions_incomplete`. Missing does not mean zero.
  Exact canister-wide `dropped_instructions` can restore an **unfiltered** total
  when complete; it cannot repair a filtered hotspot ranking.
- Use explicit runtime `disposition.state` for committed/discarded state; a reply,
  rejection or trap alone does not establish commitment. Attempt IDs and server
  generation avoid mistaken joins on reused instance/call-context IDs.

## Profile-off/on parity and artifact mapping

PocketIC's state-machine tracer enables diagnostic instrumentation at compilation
(`rs/state_machine_tests/src/lib.rs:2137`). Even with collection off, the new binary's
compiled canisters contain dormant observer gates. Profiling on selects host counters,
page evidence and physical stack capture; observer instructions are excluded from IC
execution metering. The instrumenter also subtracts added diagnostic operators from
compilation instruction accounting (`instrumentation.rs:2156`). Tests cover debit/state/
page-set parity, Wasm64, stable replacements, budget boundaries and rollback; this
review did not rerun them and they do not establish Heavy16 cross-binary parity.

First compare identical installed bytes/configuration/input with collection off/on
in the new binary: complete work and ordering, reported instructions, replies/outcomes,
heap/stable state, accessed/dirty sets and scheduler/slice boundaries. Separately
compare unchanged canisters on old and new executable controls before attributing
an old/new total difference to application changes. Keep host capture/compile time
separate. Extra imported observers change JIT/code layout/native stack use; measured
IC parity does not imply equal host throughput.

Required coordinate chain:

```
instrumented module-file PC -> instrumented_ranges -> original installed origin
 -> SDK raw/final function-body map -> raw optimized Wasm Code-relative PC -> DWARF
```

`body_offset` starts at `FunctionBody.range().start`, including local declarations.
Installed file offset is `body_start + body_offset`; subtract the installed
`code_section_offset` to obtain its Code-relative offset. That base includes the
function-count LEB. SDK prepare copies old function bodies but appends startup
functions, so absolute and Code-relative coordinates can move. Use per-body starts
and hashes; never assume a fixed global delta. IC's added imports also shift final
function indices; resolve through origin IDs rather than guessing an index shift.

Build optimized raw Wasm with `-C debuginfo=2 -C strip=none`, archive it, strip only
debug sections, then run canonical SDK prepare. Preserve release settings/features,
debug/source/dependency/generated-source hashes and build identity. Exact installed
uncompressed module SHA-256 is the join key. A debug rebuild's matching CODE alone
does not prove equal imports/data/memory/metadata; prefer final installed-byte equality.
Never attach approximate symbols to the qualified ac3f/df1 artifacts.

## Cost-directed opportunities to evaluate from the first real profiles

Compiled rules confirm 80000 instructions per first native access to an aligned
64 KiB region and another 80000 on first dirtying at the default 5000/4-KiB overhead.
DTS resumes preserve that epoch. Stable nonempty read/write replacements cost
`20 + length`; ordinary message output/data append costs `50 * length`, besides
base and Wasm work. These are not interchangeable costs.

For stable RRts, first rank **all four heap/stable access/dirty totals**, then static
compute and bulk/stable transfer fees against native RRT for matching message phases.
The current working set pools 4-KiB segments into 64-KiB heap backing and retains clean
segments; a cache hit can save stable calls but still incurs the message's heap
first-touch tax. Segment eviction/refill or oversized crossing buffers can pay both
memories' fees. A wholly untouched stable 4-KiB range can use the direct PageMap read;
any overlap selects native copying for that entire read. Thus fewer or larger calls
need complete-ledger measurement, not an assumed per-call 80000 saving.

Concrete code to resolve if charged: `ver1/crates/cdk-rsx-stable/src/working_set.rs`
`load` (cache lookup/eviction/full segment read), `visit` (crossing fallback allocation),
`edit` (crossing read+copy), and `finish` (dirty-span flush), plus
`ver1/crates/cdk-rsx-stable/src/arena.rs` header validation/combined `read_with`.
Removing an extra admitted **written** heap or stable region can save up to 160000
per affected execution under these defaults, but this is an arithmetic opportunity,
not a measured saving. Select implementation work from the reconciled real ranking.

The exact selected-artifact report
`rrt/tmp/stable-round5/selected-shared-cell/report.md` records a useful prior on
the **old** binary: stable total 621395602261 vs native 105264785076, and heap
page fees 71525280000 vs 61367040000. Extra heap fees explain only 10158240000
(about 1.97%) of the total 516130817185-instruction gap; 505972577185 remains
outside exported heap fees. That remainder is not pure compute. This argues for
checking the new stable-page/API/static ledger before selecting another heap-only
optimization. These are complete Heavy16 measurements, not the new prefix capture.

## First observed busy turn on the new binary

Read-only inspection of the capture agent's viewer export on API 42654/viewer 8091,
server generation `a518b258-1c43-4226-bafc-f4c37e5233f2`, instance 0, canister
`xp3jw-ot777-77777-aaaaa-cai`, sequence 56 / attempt 112:
`canister_update <cdk-rsx internal> timer_executor` reports **507434313** instructions.
It completed in one slice and the authoritative disposition is `committed`.
Module hash is the unchanged selected `ac3f0441…` artifact above.

| Observed category | Instructions | Share |
| --- | ---: | ---: |
| Static prepaid Wasm, including entry | 349767752 | 68.93% |
| Original bulk-operation lengths | 130878501 | 25.79% |
| Heap access/dirty | 6640000 | 1.31% |
| Stable native access/dirty | 8480000 | 1.67% |
| Stable replacement transfer fees | 5833431 | 1.15% |
| Linked system API | 5834629 | 1.15% |
| **Reported = raw** | **507434313** | **100%** |

Adjustment and unexplained remainder are both zero; `ledger.reconciled=true` and
attempt instruction/memory counters are available. All 11255 observed blocks and
189 page debits remain retained. Stack detail is truncated at its bound; the large
module dictionary was omitted because it alone exceeds the 64-MiB recorder budget.
Consequently `modules={}` and `profile.truncated=true`, but these category totals
are still authoritative: the collector updates ledger counters before detail-cap
branches and the recorder omits dictionaries after finalizing the ledger.

This **one prefix turn** points toward guest code and bulk copy/fill/init, totaling
94.72%, rather than stable API prices as the primary opportunity. It does not
qualify whole-workload speed or host throughput. Bulk fees cover runtime lengths;
they are not necessarily all copies. Its largest bulk origins are installed
`(function_index, body_offset)` `(2894,33)` = 26871525 over 16139 events,
`(2843,364)` = 23165298 over 81885, `(3145,909)` = 8336736 over 12625, and
`(2849,845)` = 7613833 over 46965. Resolve their exact names/source before editing.

The capture agent subsequently matched function indices to the exact installed
Wasm's `llvm-readobj --symbols` `ElementIndex` and Rust-demangled names, archived in
`rrt/tmp/explain-20261021/stable-on-turn/summary.json`. This establishes function
identity without claiming line or inline recovery. Its leading exclusive
static-plus-known-bulk allocations include:

| Installed function | Instructions | Established name |
| --- | ---: | --- |
| 2843 | 46045398 | `WorkingSet::read` |
| 2850 | 31239906 | `WorkingSet::load` |
| 2894 | 28953456 | `__rust_alloc_zeroed` (26871525 length is zero-fill) |
| 2849 | 20745057 | `Arena::persist` |
| 2645 | 19142872 | `Map<u64, Completion>::decode_node` |
| 3116 | 17610718 | transient `Heap::release` |
| 3120 | 17436175 | transient `Heap::allocate` |
| 2873 | 16000623 | `Arena` storage `read_with` |
| 3145 | 13379988 | `RuntimeAllocator::realloc` |

`read_encoded` and `write_node` in stable `map.rs` create zeroed full-node Vecs;
`decode_node` begins with empty entries/children Vecs despite knowing the validated
encoded count. These are source-supported hypotheses for the measured zero-fill,
copy and allocation totals, not yet caller-attributed shares. Reserving known decode
capacities is a possible bounded probe. Do not replace initialized codec slices
with references to uninitialized bytes. The cache-control-reuse probe independently
removes per-eviction Rc allocation/free; pin checks, dirty flush ordering and failed
refill cleanup were reviewed without finding a semantic blocker. Its performance
has not been established by this review.

Even without the omitted module dictionary, retained blocks have original installed
function indices/body offsets. Retained page/stack `origin_id` values can also be
joined to an offline reconstruction of the original operator sequence from the
**exact installed bytes**: matching `original_function_origins` in IC instrumentation
assigns IDs from zero in function/body operator order, including `End`. This can
recover the original side without changing the IC recorder; final-instrumented PCs
without proven origins remain unmapped. Do not guess source coverage from this.

## Full-run recorder limit and artifact review follow-up

The unchanged canonical full workload on the new server, instance 2, actually
exhausted retention during arrival work: all 16 traces became
`truncated=true, tracing=false, runtime_costs_recording=true` around sequence
2452–2636. Its process log was at round 10 / 6000 submitted roots. This was
observed through GET requests only. The harness used in that run did not stream or clear
between exports. The recorder's per-execution estimate has at least 4096 bytes
of fixed reserve before serialized data, so approximately 47000 retained records
cannot fit 64 MiB in any case. Host events make it fill sooner. The truncated run
cannot establish complete execution instructions from its retained traces; later
host cost aggregates do not restore the missing execution/page/source ledger.

The new outer trace format also encodes counters/page indices as strings. The
then-current `summarizeTrace` assumed numeric `Number.isSafeInteger` inputs.
Commit `2ac70c63` subsequently added exact format handling and bounded archive
shards with guarded clears; [capture.md](capture.md) records its tests and bounded
screen. The selected runtime changes use new bounded profiling for attribution
and the old pinned server for matched complete-workload qualification against
the already qualified same-server control. See the [selected report](README.md).
These are separate measurement scopes.

Independent read-only review of the symbols agent's new `stable-debug` bundle:

- Installed `fac30ed5114ff05b2f4428b8f0d285b7bdda19ecd502d454f77788142d33b31e`;
  raw DWARF `75df8923796ba1ebbbab87b24a130980d257cc509bcca14c9126a80fb968f53d`.
  This differs from `ac3f0441…`; its source symbols must not be attached to ac3f.
- All 21 output lengths and SHA-256 values match the manifest. All 3266 original
  function bodies match raw/installed bytes and map hashes; three functions are
  explicitly SDK-generated. Body starts and Code-relative arithmetic match.
- The source archive has 12548 logical files. All 14 source references in the five
  recorded smoke lookups have matching archived content hashes; the bundle's
  installed hash joins the manifest and origin map.
- Raw Code PC 525 = new installed function 35 body offset 33 maps to Store
  `scope.rs:60` → `lib.rs:165` → `stable.rs:203`. A second point in **new** function
  2843 resolves eight coherent core/std/Storage inline frames, with archived sources.
  These establish real DWARF/inline recovery for the new bundle, not source-line
  allocation of an entire charged block or complete profile coverage.
- Review caught a real LLVM 19.1.7 function-name issue at the other three points:
  default `llvm-symbolizer --functions=linkage` selected nearby wrong names and
  StartAddress values despite correct source files/lines. Exact `llvm-readobj`
  `ElementIndex` and independent `llvm-dwarfdump --lookup` show the queried DWARF
  ranges belong to `assert_upgrade_ready`, `Arena::word` and `Codec::encode`.
  The symbols owner verified `--functions=short` resolves the correct DWARF names
  and starts for the same PCs/files/lines, and is applying that explicit flag.
  Evidence is `stable-debug/lookup-{2894,2850,3116}.txt`. Keep tool version/options
  and physical symbol identity separate from source/inline labels.

The corrected `stable-debug/symbolizer-smoke-short.json` now preserves the explicit
short-mode argv, LLVM 19.1.7 executable hash, all five corrected results and exact
qualified physical names. The analyzer fix is symbols-worktree commit `165efb6a`:
it forces `--functions=short` and independently gets each `physical_name` from
the raw Wasm's `llvm-readobj --symbols` `ElementIndex` plus Rust demangling. The
original incorrect default-mode smoke remains preserved. Actual DWARF positions
also resolve all six generated workflow Rust files in `generated-source-smoke.json`.
These demonstrate matching-source resolution; JSON workflow-node source-map
composition and per-operator source-charge allocation remain separate work.

The actual new-artifact report `debug-on-turn/source-profile.json` was independently
checked against its raw trace: gzip SHA/module hashes match, both ledgers reconcile
without adjustment, and retained static blocks sum exactly to ledger static totals.
All 600 selected point translations match the origin map arithmetic. Exactly 566
have matching archived source lines and 34 remain unmapped; this is **point coverage**,
not a percentage of instruction charges. The busy execution is 507448704 instructions.
Exact dynamic bulk sites recover:

- 27010524 zero-fill instructions at `ptr::write_bytes` → `GlobalAlloc::alloc_zeroed`
  → SDK `transient.rs:38`, installed function 2898 body offset 33.
- 23281672 copy-length instructions at stable `working_set.rs:382`, function 2846
  offset 364: copying segment bytes into the caller's output slice.
- 8402336 copy-length instructions at platform `transient.rs:216`, function 3149
  offset 909: reallocating into a new block then copying the previous byte prefix.

These support eliminating unnecessary initialized scratch buffers and Vec growth.
They do not attribute every allocation to a caller or establish whole-workload savings.
