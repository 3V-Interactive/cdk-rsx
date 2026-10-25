Publication navigation: [file manifest](collections.manifest.json), [evidence packet](collections.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `collections/notes.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# Ordinary Rust collections and charged heap regions

Source base `95dc786e`. This is a standalone experiment, with no production SDK edits or integration. The task contract explicitly permits raw non-SDK wasm64 builds. The main artifact is `63247b2270bf96180a79bd9c0e4c31118ecf66e74d50d83a14907ddb9cb6dbe0`. Exact pinned compiler: `rustc 1.101.0-nightly (7df81381d 2026-10-14)`, full commit `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3. The toolchain distribution is nightly-2026-10-15. PocketIC SHA256 is `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`.

The main run contains **21 separately populated 100000-entry canisters, 220 captured sequences and 5707 measured business update executions**, plus an ownership capability execution. Every selected repeated sequence contains 32 distinct physical calls; grouping scenarios explicitly execute 32 lookups per call. A separate bounded capacity diagnostic has its own artifact and receipt. Raw traces, receipts and shutdown records are preserved; all owned servers shut down successfully and removed their temporary directories. External viewers were not used.

## API availability: compile results, not historical assumptions

The pinned compiler successfully compiles `Allocator`, `Vec<T,A>::new_in` and `Box::new_in` without feature attributes. Its source annotates the base allocator API as stable since 1.100.0. `std::HashMap<K,V,S,A>` really does exist in this compiler: the allocator parameter and constructors require `allocator_ext`. `BTreeMap` requires `AllocatorClone`; its allocator parameter uses `allocator_ext`, and `BTreeMap::new_in` additionally uses `btreemap_alloc`. The ungated map probes fail as expected. `String<Global>` fails: `String` is still a concrete global-allocator `Vec<u8>` wrapper.

See `api-probes/results.json` for commands, successful/negative compilation logs, compiler/sysroot facts and source hashes, plus the copied relevant pinned stdlib files. Current official documentation corroborated these APIs, but it describes a later nightly and is not substituted for the pinned compilation:

- [Nightly BTreeMap](https://doc.rust-lang.org/nightly/std/collections/struct.BTreeMap.html), observed 1.101.0-nightly `19833af72`, 2026-10-20.
- [Nightly HashMap](https://doc.rust-lang.org/nightly/std/collections/struct.HashMap.html).
- [Nightly Vec](https://doc.rust-lang.org/nightly/std/vec/struct.Vec.html), observed 1.101.0-nightly `19833af72`, 2026-10-20.
- [Nightly String](https://doc.rust-lang.org/nightly/std/string/struct.String.html), observed 1.101.0-nightly `5d8fec066`, 2026-10-16.

An external hashbrown fallback was unnecessary because this pinned std HashMap has allocator support. hashbrown 0.17.1 is already in the pinned standard-library dependency graph and offline cache; we did not alter or vendor it.

## What was measured

`setup`, `populate` and `finish` run in earlier committed calls. Population uses batches of 5000. Measured values are either one inline `u64`, or a fully initialized inline `[u64;32]` (256 bytes). Reads consume the first value word; wide updates replace all 32 words. Map pairs use identical keys, insertion order, value shape and histories. Global and pool HashMaps share the exact fixed `BuildHasherDefault<DefaultHasher>`, preallocation request `100128`, capacity and load; this intentionally avoids RandomState seed noise and is not a HashDoS recommendation.

The global controls use ordinary std default dlmalloc, with no custom global allocator or global live-allocation counter. Per-container variants use a private allocator that packs objects into a contiguous 64KiB-aligned domain and reuses freed slots by exact size/alignment. This is a size-class pool with a bump frontier, not a moving compactor. BTree nodes remain ordinary std BTree nodes. Its metadata is outside payload memory. A second pool separates split-index values from keys. Sorted Vec binary-search maps and the split map change representation/algorithm; their wins are not attributed solely to an allocator.

History 0 is clean. History 1 allocates and fills a global 2048-byte scratch Vec after every eighth inserted key; it retains half the 12500 buffers and drops the other half after population (12800000 payload-capacity bytes remain). History 2 adds remove-every-third and reverse reinsertion before dropping half the scratch buffers; logical key/value contents are identical to clean before measurement. It also tests free-list reuse under structural tree changes.

Every sequence gets one untraced warm call, except the separately reported first business read. There are no warmups between the subsequent calls. A later call still starts fresh tracking. Matched `distant-32calls` and `distant-group32-onecall` read the same ordered 32-key sequence with the same state, providing an exact grouping comparison; the repeated group sequence separately qualifies 32 calls of 32 operations each. Adjacent groups, same-key calls, key-only searches, updates, inserts, removes and 96KiB allocate/fill/drop scratch interference are all retained in `full/tables.md`.

Endpoints use a **standalone raw 32-byte little-endian request**, validating request length, selected operation/pattern enums and intended workload bounds, and return raw `u64` fields. The benchmark sends bounded valid inputs and checks every returned result against a host model. This is neither Candid nor Wire and has no SDK lifecycle, retained-root, authentication, async or hostile-input qualification; arithmetic bounds were not fuzzed. Capacity diagnostics use a fixed length-only request with no semantic fields. These results establish collection placement behavior, not a drop-in production endpoint cost.

## Clean placement has a real regression

| Case | Sequence | Calls × lookups | Instructions/call | Page fees/call | Accessed regions/call | Dirty regions/call |
|---|---|---:|---:|---:|---:|---:|
| btree-global-tiny-h0 | distant-32calls | 32 × 1 | 493,584.31 | 490,000.00 | 5.125 | 1.000 |
| btree-pool-tiny-h0 | distant-32calls | 32 × 1 | 576,084.31 | 572,500.00 | 6.156 | 1.000 |
| hash-global-tiny-h0 | distant-32calls | 32 × 1 | 402,929.22 | 400,000.00 | 4.000 | 1.000 |
| hash-pool-tiny-h0 | distant-32calls | 32 × 1 | 482,947.41 | 480,000.00 | 5.000 | 1.000 |
| flat-global-tiny-h0 | distant-32calls | 32 × 1 | 605,662.00 | 602,500.00 | 6.531 | 1.000 |
| flat-pool-tiny-h0 | distant-32calls | 32 × 1 | 685,662.00 | 682,500.00 | 7.531 | 1.000 |

The custom pool does **not** automatically reduce the number of regions. The clean global heap already packs allocations well. The pool controls payload placement but changes metadata placement: for example the first pooled tiny-tree read includes `[32,33)` outside its payload domain starting at region 33, in addition to static/stack regions `[15,17)`. The clean global tree's first read lacks that extra metadata region. Source inspection shows lookup does not invoke the custom allocator, so this is a placement effect, not a claim of an allocator call on every read. Pool reservation also increases address capacity; see the capacity table below.

## Isolation pays under adverse history, especially for grouped searches

| Case | Sequence | Calls × lookups | Instructions/call | Page fees/call | Accessed regions/call | Dirty regions/call |
|---|---|---:|---:|---:|---:|---:|
| btree-global-tiny-h0 | distant-group32-32calls | 32 × 32 | 3,687,413.06 | 3,652,500.00 | 44.656 | 1.000 |
| btree-pool-tiny-h0 | distant-group32-32calls | 32 × 32 | 3,809,913.06 | 3,775,000.00 | 46.188 | 1.000 |
| btree-global-tiny-h1 | distant-group32-32calls | 32 × 32 | 6,124,913.06 | 6,090,000.00 | 75.125 | 1.000 |
| btree-pool-tiny-h1 | distant-group32-32calls | 32 × 32 | 3,809,913.06 | 3,775,000.00 | 46.188 | 1.000 |
| btree-global-tiny-h2 | distant-group32-32calls | 32 × 32 | 7,251,276.69 | 7,212,500.00 | 89.156 | 1.000 |
| btree-pool-tiny-h2 | distant-group32-32calls | 32 × 32 | 3,666,276.69 | 3,627,500.00 | 44.344 | 1.000 |
| btree-global-wide-h1 | distant-group32-32calls | 32 × 32 | 7,278,798.00 | 7,242,500.00 | 89.531 | 1.000 |
| btree-pool-wide-h1 | distant-group32-32calls | 32 × 32 | 7,133,798.00 | 7,097,500.00 | 87.719 | 1.000 |

For tiny BTree distant groups, pooling reduces complete instructions by about 37.8% after interleaved scratch history and 49.4% after churn history. A single lookup still has the metadata-region cost and sees little or no gain. The matched HashMap pair is a useful negative control: its bucket/control backing was preallocated as one block before scratch interleaving, and history 1 leaves its lookup instruction counts unchanged; the pool remains about one accessed region more expensive.

## Calls and representation are independent controls

| Case | Sequence | Calls × lookups | Instructions/call | Page fees/call | Accessed regions/call | Dirty regions/call |
|---|---|---:|---:|---:|---:|---:|
| btree-pool-tiny-h0 | distant-32calls | 32 × 1 | 576,084.31 | 572,500.00 | 6.156 | 1.000 |
| btree-pool-tiny-h0 | distant-group32-onecall | 1 × 32 | 3,954,815.00 | 3,920,000.00 | 48.000 | 1.000 |
| btree-pool-tiny-h0 | adjacent-group32-32calls | 32 × 32 | 609,335.62 | 575,000.00 | 6.188 | 1.000 |
| btree-pool-tiny-h0 | distant-group32-32calls | 32 × 32 | 3,809,913.06 | 3,775,000.00 | 46.188 | 1.000 |
| btree-pool-wide-h0 | key-only-group32-32calls | 32 × 32 | 7,041,234.00 | 7,005,000.00 | 86.562 | 1.000 |
| split-pool-wide-h0 | key-only-group32-32calls | 32 × 32 | 3,809,839.31 | 3,775,000.00 | 46.188 | 1.000 |
| split-pool-wide-h0 | distant-group32-32calls | 32 × 32 | 6,370,447.31 | 6,335,000.00 | 78.188 | 1.000 |

The first two rows perform exactly the same 32 key lookups. Fresh tracking in 32 calls costs 18434698 total instructions (18320000 page fees); the one-call grouping costs 3954815 (3920000 page fees). This is an execution-boundary effect, not a universal base-fee subtraction. Same-key repeated calls remain charged; a previous committed population or warm call does not warm later tracking.

The split-wide key-only sequence accesses zero values-pool regions, whereas full-value lookup accesses 32 values-pool regions per grouped call. A key index with separately dense values therefore gives an explicit useful placement boundary. Its value storage deliberately leaves unreachable slots after remove; reinserting a removed key appends a fresh payload slot. Its remove/reinsert memory behavior is not equivalent to reclamation in std maps. No split-pool churn population was measured. It is a diagnostic representation, not a qualified reclaiming collection. Sorted Vec provides dense storage but has binary-search stride costs and O(n) insertion/removal shifts. For example wide flat-pool removal averages 43115163.75 instructions and 190.1875 dirty regions per call, versus 845287.19 instructions and 3.0625 dirty regions for wide pooled BTree removal. There is no universal dense-vector win.

## Nested values, clones, growth, drop and safety

The actual wasm ownership capability execution checks pointer membership, not just allocator counters. A pooled BTreeMap<String> has pooled String objects but **global String buffers**, including after map clone. A pooled BTreeMap<Vec<u8,Domain>> keeps both original and cloned nested buffers in the domain. Vec growth relocates storage within its allocator domain; Vec and Box clones retain that domain. All custom live requested bytes return to zero after drops; the initial ownership phase has 11 allocations and 11 frees, and the entire capability execution finishes with 523 allocations, 523 frees and zero live bytes. Rebuilding/dropping a 1000-entry tree reuses freed classes without advancing the frontier. HashMap clones likewise remain pooled.

`capacity/results.json` preserves an actual wasm64 capacity diagnostic plus native tests: a 65536-byte pool holds 64 live 1024-byte allocations, rejects the next allocation and a 2048-byte grow, preserves the original contents after failed grow, reuses all 32 alternating freed slots with explicit address-set nonoverlap checks, and ends at zero live bytes with 96 allocations/96 frees. This is a different dedicated artifact, not silently relabeled main-run bytes.

Unsafe invariants: one stable Box owns each Pool; the private Copy/Clone Domain always names the same pool and satisfies AllocatorClone equivalence. Pool metadata uses UnsafeCell and is separate from all payload bytes. IC exports are synchronous with no await or reentrant callbacks. Allocated slots are aligned to max(request alignment,8), never overlap, fit the reservation, and support alignment through 65536. Freed slots can hold one initialized free-list pointer and are reused only for their exact layout. Failed allocation/grow preserves existing storage. Root fields drop containers before their pools; pool drop asserts zero live bytes before releasing backing allocation. No live arena is reset, and no live objects are relocated except through allocator-authorized grow/copy/deallocate. The pointer-holding Domain is deliberately private; it is not a lifetime-safe general public allocator API. Native tests additionally compare all six map implementations through insert/remove/reverse-reinsert/update behavior.

## Units, completeness and limits

Heap traces declare `wasm_page_size=65536`; their ranges are aligned 64KiB heap coordinates. They are **not 4KiB stable logical page counts**. Observed page fees are 80000 instructions per first accessed region and another 80000 per first dirty region in this selected build. There is no stable-memory workload here. The smoke result's prose initially mislabeled page coordinates as 4KiB; the raw trace was always correctly tagged 65536. The canonical full results and this report correct that prose without rewriting the smoke evidence.

The main artifact memory section is actual `initial=32 max=98304 i64`, with exported i64 stack/heap/data globals and the `memory64` target feature; `wasm-objdump.txt` is retained. We use normal application subnet instruction limits with benchmarking limits disabled. Complete instruction totals include input validation, dispatch, guest collection work, reply and cleanup and heap page charges. Trace analysis verifies every measured execution completed and committed with matching artifact, available counters and ranges, no detail/trace/runtime-cost drops or truncation, and no missing rows. A bounded one-call instruction profile reconciles exactly: 32309 static +2432 API +3920000 heap page =3954741 reported, zero unexplained/adjustment; it was taken after mutation and is not an observer-on/off comparison. No no-op subtraction or body-counter substitution is used.

Capacity is high-water linear memory, not live allocations or host RSS. Custom pool counters report exact requested bytes live within that pool, not std/global overhead, headers, fragmentation, default allocation RSS or a process-wide live estimate. Pools reserve 16MiB for tiny/index storage and 64MiB for wide/value storage; these deliberately simple reservations are not capacity optimized. Empty control pools reserve 64KiB. BTreeMap has no public capacity, represented as 0/unavailable in stats. A 100000-entry tiny pooled BTree has 3428352 requested bytes in 16666 nodes but 16777216 reserved bytes; its wasm capacity is 19202048 versus 4915200 for the clean global control. A wide pooled BTree has 48893200 live requested bytes in a 67108864 reservation. The split map reserves 16+64MiB despite only 3428352 index +25632768 value requested bytes. Pooling demonstrates placement, not a memory-footprint improvement.

## Reproduction and preserved files

From `worktrees/collections`:

```sh
python3 experiment/collections-probe/api-probes.py
bash experiment/collections-probe/build.sh
node experiment/collections-probe/run.mjs NEW_OUTPUT_DIRECTORY
python3 experiment/collections-probe/analyze.py NEW_OUTPUT_DIRECTORY
bash experiment/collections-probe/build-capacity.sh
node experiment/collections-probe/run-capacity.mjs
python3 experiment/collections-probe/report.py
```

The build scripts record compiler flags and use the physically shared read-only dependency cache and pinned toolchain with a private study target. They source-build std using `--target wasm64-unknown-unknown -Zbuild-std=std,panic_abort --offline --locked`. The main artifact is directly built under the standalone exception, not passed through SDK prepare. `artifacts/probe-source.tgz`, `artifacts/stdlib-source.tgz`, source manifests and hashes preserve exact source/compiler inputs. `full/results.json`, `full/sequences.csv`, `full/calls.jsonl.gz`, `full/tables.md` and all `full/traces/*/trace.json.gz` preserve raw ranges, attempts, dispositions, requests, replies, total instructions and charges. API negative-probe failures are expected. An initial native test compilation exposed Range<u64>/StepBy lacking ExactSizeIterator for reverse iteration; the corrected usize range passes and the original failure log is retained. An initial shell invocation selected an uninstalled global rustc before the explicit pinned compiler environment was applied; the successful build explicitly pins RUSTC/RUSTDOC and records -vV.
