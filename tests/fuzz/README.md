# Native fuzz tests

Fast, stateful tests of the actual SDK implementations, without PocketIC.
Each input starts with fresh storage. Stateful targets run up to 128 operations
against an independent ownership or byte model; migration targets also exercise
fixed compiled version transitions. The same target code runs in deterministic
smoke tests and coverage-guided libFuzzer campaigns.

From the repository root:

```sh
# Once: fetch locked dependencies into tests/fuzz/tmp/.
python3 tests/fuzz/run.py prepare

# Quick check: authored seeds plus 64 mutation/random cases per target.
python3 tests/fuzz/run.py smoke

# More deterministic cases, with a reproducible seed.
python3 tests/fuzz/run.py smoke all --cases 1024 --seed 42

# Once: also install the pinned cargo-fuzz tool privately.
python3 tests/fuzz/run.py prepare --coverage

# AddressSanitizer, coverage feedback, debug assertions and overflow checks.
# The time budget applies separately to each target, after compilation.
# A failing target does not stop the rest; a summary follows and the exit is nonzero.
python3 tests/fuzz/run.py fuzz all --seconds 30
python3 tests/fuzz/run.py fuzz heap --seconds 300 --seed 42
# Parallel workers per target, continuing past crashes and saving each input.
python3 tests/fuzz/run.py fuzz wire_types --seconds 300 --jobs 8

# Replay an authored hex seed or a raw generated input.
python3 tests/fuzz/run.py replay heap tests/fuzz/seeds/heap/mixed_classes_resize.hex
python3 tests/fuzz/run.py replay heap tests/fuzz/tmp/artifacts/run-ID/heap/crash-HASH --coverage
```

The existing SDK compiler must already be installed as described in the
[SDK compiler setup](../../docs/building.md). These runners currently
target Linux x86-64. They source the SDK environment and use its pinned compiler;
they do not install or modify it. Python 3.11+, a C++ toolchain and the usual
native Rust linker dependencies are required. `prepare` permits dependency
downloads; subsequent builds and runs are offline. The lockfile pins Rust
dependencies, including libfuzzer-sys 0.4.12; the private cargo-fuzz version is
0.13.2. One runner owns the build caches at a time.

## Targets

The table covers the targets registered in [src/lib.rs](src/lib.rs).
The source files describe their inputs and bounds. The smoke runner also
requires named Wire budget and request seeds, graph transitions, Hylix reuse,
Reader schedules, nested reducer refusals and Takt histories. It checks the
branch or state each reaches so a format change cannot silently turn a
regression into a no-op.

| Target | Real implementation exercised | Independent checks |
| --- | --- | --- |
| `page_pool` | Shared page Pool over bounded backing that moves on growth | Linear first-fit run ledger; exact owner/run queries, alignment, protected ranges, live bytes, Store zeroing, growth refusal, quiescent Runtime recovery |
| `heap` | Ordinary Heap and HintedHeap over a pinned PageSource | Exact provider run/base/count ledger; live allocation alignment and disjointness, initialized bytes, resize prefix and refusal preservation, complete final release |
| `vec_memory` | Plain and sparse retained VecMemory | Byte/extent model; growth, direct and region loans, pair isolation, bounds, ordinary callback errors, reopen and genuine Runtime holes |
| `hylix` | Arena over VecMemory with small cache configurations | Live block/byte model; cache pressure, resize, overlapping copies, stale generations, nested reads, root identity and commit/reopen |
| `hylix_api` | Hylix Queue, Vec, Map and Blob APIs the ownership targets do not call directly | std models and exact-block ledger; ring wrap, prefix visits and retirement, comparison lookups, all range bound kinds, field reads, transient round trips |
| `hylix_tokens` | Arena Block admission, read-only frames and Plain records | Mutated live and stale tokens refused by every validating call; survivors unchanged; read-only frames never reach the provider; reopen with different cache settings |
| `hylix_codec` | Stable codecs over arbitrary bytes | No panic; wrong lengths refused; accepted values reach an encoding fixed point |
| `hylix_handles` | Hylix scoped owners, shared snapshots, cells and read-only frames | Exact-block ledger proves every displaced or discarded owner retires once; snapshots, identities and counts against a model |
| `hylix_faults` | Arena/cache reads over a fault-injecting provider | Recoverable full/partial read failures, retry, nested reads and reopen; writes never inject a consuming failure |
| `hylix_map` | Owned-key Map and scalar Set | Exact displaced rows and ownership, funded membership and reopen after root collapse on a miss or full debit. [Required seed](seeds/hylix_map/miss_deplete.hex) |
| `hylix_owners` | Vec/Queue movement and SharedCell with nested shared Blob | Edge/count ledger, conflicting loans, aliases, replacement, carrier reopen and final release |
| `hylix_transform` | Synchronous consuming collection transforms | Filtering and collision model, live interval separation, displaced owners, and a mapper that reuses a retired offset with a fresh generation while later rows remain unread |
| `nyxus` | Public Nyxus allocator, Vec and Box | Exact live layouts, alignment, initialized bytes, resize preservation, impossible growth and final release |
| `minima` | Collection/detached block ownership | Physical allocation ledger, growth/truncation, stale/foreign owner refusal, reopen and reuse |
| `minima_hylix` | Minima collections and Hylix sharing one physical provider | Separate logical/physical ownership models, virtual mapping, byte checks, read-only frames and joint reopen |
| `store_tree` | Native Store ChildMap/ChildSlot ownership | Independent live tree and destructor ledger, moves, retirement, stale bindings and ancestor-cycle refusal |
| `store_frames` | Buffered Hylix module records in Store frames | Independent rows/owners, repeated writes/reads, projected fields, aliases, dirty orphan retirement and read-only behavior |
| `store_migration` | Fixed V1/V2/V3 owner-local Store conversion | Independent nested state, retained identities, opaque attachment transfer, ownership/filtering and admission checks |
| `ashroot_mutations` | Matched Nyxus/Hylix/Minima table mutations | Complete primary/index BTreeMap oracle, bounded-prefix batches, read-only insert checks and allocation ledgers |
| `ashroot_relations` | Cascade, Restrict and SetNull with nullable uniqueness | Independent closure and index recomputation, grouped validation, ordered insert checks and [exact and one-short deletion limits](seeds/ashroot_relations/tight_delete.hex). [Two-table test](../../cdk-rsx/crates/cdk-rsx-ashroot/tests/relations.rs) checks temporary edit charges in both root orders. |
| `ashroot_migration` | Actual V1→V2→V3 table conversions | Independent row/index/edge oracle, moved native and stable owners, removed-table retirement and source refusals |
| `wire` | Bounded Wire frames | Independent sparse-root encoder, evolving V1/V2 fields, malformed frames, separate decoding and re-encoding node budgets |
| `wire_types` | Wire decoding of endpoint-shaped types, including Nyxus containers and `DEFAULT_LIMITS` argument tuples | A valid Shape request with an independent method ID, wrong direction and identity, round trips, integer forms and byte limits |
| `tripwire` | Lazy requests, nested lists and source windows | Independent eager parser; boundary sweep of every directory word; ranged and chunked reads; byte limits; failing or lying Sources |
| `minima_collections` | FixedVec, SlotArena, BitmapSet, FrozenPrefixSums, FrozenSortedMap, FrozenHashMap | Exact free-list reuse and generations, complete paged bitmap comparison across blocks and no provider mutation on out-of-bounds inserts. [Required seed](seeds/minima_collections/bitmap_bounds.hex) |
| `minima_filters` | Bloom, Counting Bloom, Cuckoo, Binary Fuse, Ribbon, FrozenHashSet | No present key is ever denied; Ribbon returns each stored value; hash set is exact; duplicates refused |
| `minima_sketches` | Count-Min, HLL, ExaLogLog, SetSketch, QSketch, DDSketch, OmniSketch, Memento, Aeris, Breadcrumb, ZOR, PHOBIC, Rateless IBLT, external graph sketch | Both directions of a cardinality sketch merge report zero further register changes against a scalar union. Batch and scratch paths agree with scalars. Other checks cover undercounts, false negatives, quantile accuracy, refinement, injectivity, exact differences and crossing edges |
| `minima_graph` | Packed, paged, delta and frozen graphs, BFS, intersection, compaction | Ordered maps in both directions up to 1,024 vertices, shortest paths and exact weighted intersection suffixes after native reopen. [Required seed](seeds/minima_graph/interrupted.hex) checks compaction, no-op writes and stale rejection on edits, growth and owner replacement. |
| `graph_nyxus` | NyxusGraph | Both directions, bulk batch semantics, refusal without changes, 1,000-edge leaf splits, merges and demotion |
| `nyxus_shared` | SharedSlice, SharedBytes, SharedText, append builder, String, Rc, Vec, Map, Set, Queue, Box | Byte and owner models; exact strong counts; range and UTF-8 refusals; destructor ledger through split, replacement and copy-on-write |
| `executor` | Protected and migratory tasks, method handles, recovery, shutdown | Poll order, one-shot and duplicate self-wakes, cancellation inside a poll, stale wake after reuse, and each destructor’s count and method context |
| `rechain_reader` | Store-backed Reader and a finite source with one archive interval | Contiguous delivery, exact acknowledged cursor and parent hash, reversed responses, archive failure, supersession, partial or zero acknowledgement, reopen and fair drain |
| `rechain_dispatch` | The same nested owner tree under Store dispatch and recorded Rechain dispatch | A signed balance model checks conservation and nonce use. Refusals at each owner and a full log preserve state. Listeners see committed balances. Decoded actions rebuild every accepted prefix in a fresh Store without recording again |
| `takt_calls` | Two workflow namespaces and a shared Reactor | Idempotent retry bytes and operation keys, Reconcile blocking after unknown replies and timeouts, denied automatic and manual retries, explicit resolution, late callbacks, physical accounting, duplicate addresses and replies, queued-reply admission, Store reopen and watch reconstruction |
| `scratch` | Public Platform scratch loans | Independent zeroed byte model, islands and bridging writes, empty and misaligned ranges, 127–129 byte lengths, page crossings and reentry |

The two Ashroot mutation and relationship targets also use consecutive query
or audit records to propose up to three inserts. Each step compares the
bounded group with sequential inserts into a copy of the model, then checks
all stored rows and indexes against the unchanged live model. Replay
[cross-engine conflicts](seeds/ashroot_mutations/check_inserts.hex) and
[ordered parent references](seeds/ashroot_relations/check_inserts.hex) with
the corresponding target.

The Reader checks progress only during the final responsive polls with full
acknowledgements. Its history has at most 12 rows and 24 input-directed polls.
Takt uses a synchronous peer and tests the native pause and restore path.
[Rechain’s crate tests](../../cdk-rsx/crates/cdk-rsx-rechain/src/tests/direct.rs)
also compare direct stable and retained histories. The
[HLL tests](../../cdk-rsx/crates/cdk-rsx-collections-minima/src/hll_tests.rs)
compare the full register images across generated histories.

Heap inputs use 8–16 provider pages, PagePool uses 16–32 pages, and VecMemory
uses at most 16 pages. Hylix has at most 16 live blocks with payloads up to 8,193
bytes. Full survivor checks run between operations and during cleanup, except in
`page_pool`, `vec_memory`, `hylix_map` and `hylix_transform`: those run them every
`FULL_CHECK_INTERVAL` operations and throughout cleanup, keeping each operation's
own assertions. A fault fails the same input, only some operations later.
`hylix_transform` also samples its per-callback sweeps and cleanup, inspecting each
row immediately before it is converted or removed, so no row is consumed unseen. PagePool
recovery and reattachment are bounded separately because full format validation
scans the platform's entire metadata capacity.
The PagePool model deliberately checks the current first-fit placement policy;
a future valid placement-policy change must update that expectation.

Unsafe calls receive only exact live allocations with their current layouts or
exact live page runs. Invalid inputs go to safe validating APIs. Newly allocated
payload and resize growth are initialized by the harness before reading them;
zero fills in the Heap target do not test a zeroed-allocation facade. No loan or
payload pointer survives backing relocation. Callback `Err` preserves writes;
the harness does not simulate IC rollback by catching a panic and continuing.

## Layout and failures

```text
tests/fuzz/
  src/targets/     # state machines, models and bytecode documentation
  src/bin/        # deterministic seed replay and mutation runner
  fuzz_targets/   # thin libFuzzer entry points into the same targets
  seeds/<target>/ # authored, commented .hex programs; reduced regressions go here
  scripts/        # private build environment
  run.py          # prepare, smoke, fuzz and replay
  tmp/            # ignored tools, dependencies, builds, corpus and crash artifacts
```

Generated corpus lives in `tmp/corpus/<target>/` and is reusable across runs.
Each coverage campaign prints its fresh `tmp/artifacts/run-ID/<target>/`
directory. A nonzero child exit or a new crash, timeout, leak or out-of-memory
input fails the campaign, even if a later worker succeeds. A prior run's files
cannot fail a new run. The [weekly workflow](../../.github/workflows/fuzz.yml)
keeps the log and artifacts for 14 days.
Smoke target panics save the input as `tmp/artifacts/<target>/smoke-failure`
before propagating the panic. The root harness sets `NEWSTACK_FUZZ_ARTIFACTS`
to keep this file with the run. The failed state is discarded. Process aborts
and external kills cannot use that panic handler.
Keep generated inputs and build output out of Git. Preserve a confirmed failure
as a small commented hex regression seed once its driver assumptions have been
checked. The operation encodings are documented at the top of each target.

These tests complement the [formal verification](../../verification/README.md).
They check concrete native histories; they do not prove arbitrary histories,
Wasm's shared linear-memory implementation, installed upgrades or IC rollback.
AddressSanitizer observes the provider's backing allocation rather than every
internal slab lifetime, so the independent ownership and byte checks remain
essential. Timers have no target: their system calls exist only inside a canister,
so the public API needs a test seam. Wasm-only paths such as `argument_with_limits`
and 32-bit layouts stay out of reach of these native runs.

Only API callers are untrusted. Their bytes reach Wire and Tripwire, and the SDK's
compile-fail tests keep stable identities out of both. Developer code decoding a
`Codec` from stored bytes is trusted, so `hylix_tokens` does not model tokens aimed
at payload crafted as a descriptor and header.
