# Controlling Rust page-access costs on the Internet Computer

## Abstract

A Rust canister does not inherently pay for accessing its heap on every call. A measured wasm64 update that only replies costs 506 complete instructions and accesses zero linear-memory regions. Checking that its raw input is empty raises that to 1,016 instructions and still accesses none. The large empty-call costs observed in populated applications come from the code actually executed: linear-stack writes, static and thread-local state, executor bookkeeping, allocator metadata and buffers.

We investigate these mechanisms in independent worktrees, using standard Rust, custom allocation policies and the RSX runtime. Small changes can remove entire charged regions: placing an input buffer and static reply in one region saves 80,000 instructions; keeping temporary allocations together avoids fragmentation-dependent allocator traffic; lazy executor context and compact stack/static placement reduce a typed RSX empty update from 483,273 to 161,250 instructions in the tested artifacts. Collection pools help some fragmented workloads and hurt clean ones. The useful outcome is conditional control over physical accesses, with explicit semantics and reproducible traces, rather than a universal allocator or a fixed cost assigned to Rust.

These are experiments against base `95dc786e`. Candidate SDK changes remain in their worktree; they are not integrated or qualified on complete RRT workloads.

## 1. The cost model

The selected Linux runtime has three distinct geometries:

| Meaning | Unit |
| --- | ---: |
| Wasm and stable-memory capacity growth | 64 KiB |
| Stable logical access bookkeeping and first-read helper eligibility | 4 KiB |
| Native heap or mapped-stable region charged for first access/write | Aligned 64 KiB |

An address belongs to charged region `floor(address / 65536)`. Allocation size, cache segment size and collection ownership do not change that boundary. Let A be the distinct accessed regions and D the distinct regions whose first write is charged in one physical execution:

`complete instructions = ordinary metered work + API/dynamic charges + 80,000 × |A| + 80,000 × |D|`.

This is a decomposition for the pinned configuration, not a universal Wasm price. First write implies access: a cold update store costs 160,000 page instructions. Further real reads or writes in that region add no transition fee during the same execution. Ordinary query dirty tracking is disabled on this runtime, while composite-query contexts differ. Query discard and dirty tracking are separate properties. A trap can discard state after its pages were accessed and dirtied.

Each later call, callback or timer starts fresh tracking. DTS suspension resumes the same execution; a restarted attempt does not. A prior call may change allocator placement or cache contents, but it cannot carry its accessed bitmap into the next call. The independently reviewed IC source and its exact identity are recorded with the evidence; matching catalog source hashes does not establish complete source-to-binary build provenance.

## 2. What counts as memory access

Rust source variables do not map one-to-one to charged memory. Wasm locals and globals do not themselves access the tracked linear memory. A Rust local that stays in a Wasm local can be free of page charges; a spilled array, serializer buffer, static or emulated TLS field is not. Function code bytes are not heap data pages. Reserving a linear-stack frame is also distinct from touching its contents.

Host imports matter as much as emitted loads and stores. `msg_arg_data_size` needs no guest buffer. `msg_arg_data_copy` writes the destination. `msg_reply_data_append` reads its source even when the Wasm body contains no load. `msg_reply` itself takes no guest-memory pointer. Disassembly alone therefore cannot account for all accesses; combine it with imported-operation semantics and observed ranges.

For composed code, the charged footprint is the union of its actual region sets, not the sum of isolated feature costs. A stack buffer, allocator header and reply can share a region. Conversely a small operation can reach several distant metadata regions. Subtracting a no-op cannot recover pure collection or CPU cost.

## 3. Minimal endpoints and physical placement

Every successful raw scenario includes a first actual call, one untimed warm-up and 32 separate measured calls. Complete instructions include system APIs and page charges. These endpoints deliberately provide different services:

| Endpoint | Complete instructions | Page instructions | Accessed / dirty regions |
| --- | ---: | ---: | ---: |
| Raw reply only; input ignored | 506 | 0 | 0 / 0 |
| Check zero raw request bytes, then reply | 1,016 | 0 | 0 / 0 |
| Static canonical Candid empty reply; input ignored | 81,313 | 80,000 | 1 / 0 |
| Check exactly six canonical Candid bytes; static reply | 242,363 | 240,000 | 2 / 1 |
| Same canonical check, packed stack/static layout | 162,363 | 160,000 | 1 / 1 |
| Eight-byte local literal reply | 161,431 | 160,000 | 1 / 1 |
| Eight-byte static reply | 81,413 | 80,000 | 1 / 0 |

The strict canonical check is narrower than a general Candid decoder. A zero-byte raw request/reply is not Candid. None of these raw endpoints supplies the SDK root, authorization, async executor or upgrade lifecycle. Invalid lengths and bytes were tested separately; rejected calls never enter successful means.

The placement result is exact. With a 65,536-byte stack, the input buffer lies just below byte 65,536 and the static reply begins at that address, so two regions are touched. With a 65,520-byte stack, the input occupies `[65512,65518)` and the static reply `[65520,65526)`: disjoint live byte ranges inside region zero. The operation retains its checks but saves one read-only region. Larger stack and shifted-data controls move the region indices without changing prices when the access pattern is unchanged. These inspected bounded frames do not establish a safe stack size for arbitrary recursion or larger applications.

`std`-linked direct exports reproduce the no_std results exactly. Actually allocating an eight-byte Vec adds allocator traffic: the raw std artifact touches three accessed-and-dirtied regions. Merely linking std is not the cause. Four bounded instruction profiles match their unprofiled totals and reconcile all categories; the raw-empty profile is six static instructions plus the 500-instruction reply import.

## 4. Capacity, initialization and call boundaries

Raw no-op stays at 506 instructions with zero accessed regions at 0.5 MiB capacity, after growth to 64.5 MiB and after dense initialization of those 64 MiB in an earlier call. A fixed arena read also stays unchanged. Reading one byte in each of 1,024 grown regions instead pays 81,920,000 page instructions, regardless of whether the stored bytes are zero or populated. It is access, not aggregate capacity, that drives this charge.

Two volatile reads within one region pay 80,000 page instructions; crossing its boundary pays 160,000. Update writes pay 160,000 and 320,000 respectively. Repeating the accesses 32 times in one call shares those fees; 32 separate calls pay them separately.

A sparse 64 KiB stack frame touches one region in the tested artifact; a sparse 128 KiB frame touches two. Dense zeroing and returning those frames retains the corresponding page charges but costs about 3.50M and 7.01M complete instructions because initialization and reply copying also run. Avoiding new regions does not eliminate byte-work costs.

Ignored arguments from zero bytes to one MiB do not change the raw reply-only instruction total: the endpoint never copies or decodes them. That is not a claim that large real requests are free. Ordinary query samples use distinct ignored nonce bytes or distinct callers to avoid cache reuse, and require the expected number of physical execution rows. Missing/query-cache responses are rejected, not reported as cheap calls.

## 5. Controlling ordinary allocation

A global allocator receives a Layout, not the application meaning of an allocation. It can choose size classes, pools and pages; a scoped policy can additionally select a temporary domain. Existing objects must remain valid after the policy scope exits. Deallocation must recognize their original storage, successful realloc may move them, and failed realloc must preserve the old allocation and bytes. Resetting live scratch objects at scope exit would make a cheap but invalid experiment.

The allocator study uses identical strict-empty input and identical eight-byte replies. Four policies run against fresh heaps, untouched growth, actual 64/256 MiB Vecs, 100k/1M BTreeMaps and adverse allocation churn:

| Tiny allocating reply, separate updates | Complete instructions | Page instructions | Accessed / dirty regions |
| --- | ---: | ---: | ---: |
| Standard allocator, clean history | 322,225 | 320,000 | 2 / 2 |
| Standard allocator, adverse churn | 482,246 | 480,000 | 3 / 3 |
| Compact shared allocator, including tested churn | 322,044 | 320,000 | 2 / 2 |
| Standard allocator plus compact scoped scratch | 162,087 | 160,000 | 1 / 1 |
| Compact allocator plus scoped scratch | 162,122 | 160,000 | 1 / 1 |

The one-region result places scratch, its controls and the active stack inside region zero. It does not make arbitrary payloads fit there. Overflow, alignment, nested scopes, surviving values, cross-scope free/realloc and failed realloc require separate checks. Large allocations spill; domain policy is synchronous and must not stay installed across an arbitrary await. Memory reservation, live bytes, high-water and steady-state reuse are separate metrics. A retained scratch response buffer reaches 161,971 instructions with the same one-region footprint; reuse saves 116 ordinary instructions over the matching allocate/free case, rather than eliminating page charges. The compact business allocator uses about 22.6% more capacity for the million-entry map and does not coalesce or return empty pages across classes. The best general direction from this matrix is bounded scratch placement alongside the ordinary business allocator, not wholesale adoption of that prototype business allocator.

The allocator study links its controls and stack differently from the raw std artifact, so its clean default Vec starts at two regions rather than three. Those are artifact-specific footprints; compare matched policies within their study instead of treating either as a universal standard-allocator floor. A bounded profile attributes the adverse default-allocator case’s extra region to a dlmalloc free-list update, rather than a scan of the business data.

Untouched or populated heap size alone leaves the tested raw no-op unchanged. Fragmentation changes where allocator operations go. A useful allocator policy must therefore be tested after realistic churn, not only immediately after installation.

## 6. Standard collections and their limits

For the pinned `rustc 1.101.0-nightly` compiler, actual capability builds establish:

| Type | Tested allocator control |
| --- | --- |
| Vec and Box | Custom allocator compiles without feature gates |
| BTreeMap | Custom allocator parameter and `new_in`; tested `allocator_ext` and `btreemap_alloc` gates |
| std HashMap | Custom allocator parameter; tested `allocator_ext` gate |
| String | No allocator parameter; `String<Global>` is rejected |

These are compiler-specific results, not a claim about every supported stable Rust release. An outer container allocator governs that container’s storage. Ordinary nested Strings still allocate globally; explicitly allocator-aware nested Vecs and their tested clones use the chosen pool. A collection does not automatically control unrelated codecs or TLS caches. The [GlobalAlloc](https://doc.rust-lang.org/nightly/std/alloc/trait.GlobalAlloc.html), [Allocator](https://doc.rust-lang.org/nightly/std/alloc/trait.Allocator.html), [Rust layout](https://doc.rust-lang.org/reference/type-layout.html) and [lld Wasm](https://lld.llvm.org/WebAssembly.html) contracts describe the general mechanisms; retained compiler probes establish this pin’s concrete API capabilities.

Matched global/pool BTreeMaps use the same keys, values, insertion order and tree shape; matched HashMaps use the same fixed DefaultHasher and capacity. This controls the comparison; it does not qualify the security or seeding behavior of ordinary RandomState. The study labels sorted-vector and split-value controls as representation changes. The following numbers are rounded mean complete instructions across 32 calls; rows labelled 32 lookups perform 32 operations inside each call.

| 100k-key BTreeMap scenario | Standard allocation | Pool allocation | Interpretation |
| --- | ---: | ---: | --- |
| Clean, distant lookup, one per call | 493,584 | 576,084 | Pool loses: an additional accessed region |
| Fragmented, one distant lookup per call | 561,084 | 576,084 | Pool still loses |
| Churned, one distant lookup per call | 663,691 | 673,691 | Pool still loses |
| Fragmented, 32 distant lookups in one call | 6,124,913 | 3,809,913 | Pool saves about 38% |
| Churned, 32 distant lookups in one call | 7,251,277 | 3,666,277 | Pool saves about 49% |

The benefit appears in grouped lookups, not the measured single-lookup calls. Lookups do not call the node allocator; these are placement/metadata effects. The pool reserves 16 MiB against about 3.4 MiB live node allocation in the tiny-map case, and raises grown capacity from about 4.9 to 19.2 MiB. Dense placement has a cost. A preallocated HashMap already owns a dense backing allocation and did not benefit from the pool; the added region hurt instead.

A same-artifact follow-up measures 1/2/4/8/16/32 distant lookups per call. Positive percentages below mean the pool is more expensive than standard allocation:

| Allocation history | 1 lookup | 2 | 4 | 8 | 16 | 32 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Clean | +16.71% | +13.50% | +9.79% | +7.06% | +5.13% | +3.32% |
| Interleaved allocations | +2.67% | −6.23% | −14.95% | −21.29% | −27.21% | −37.80% |
| Churned | +1.51% | −6.95% | −16.45% | −24.29% | −35.21% | −49.44% |

Each point averages 32 physical calls. The 2/4/8/16 points are fresh; 1/32 explicitly reuse frozen read-only controls, after exact population-stat and capacity checks. The first cheaper measured point is two lookups only in these adverse histories. Clean allocation never benefits in this range, and the pool’s extra 13.4–13.6 MiB capacity remains. This is a conditional curve, not a universal batching threshold.

Separating keys from wide payloads can reduce navigation traffic, but it is a representation decision. The split-value prototype retains removed payloads, so its churn memory/reclamation behavior is not equivalent to the ordinary map. It is a lookup experiment, not a production reclamation implementation.

## 7. Applying the controls to RSX

The original typed empty update costs 483,273 complete instructions: 480,000 in page charges and 3,273 elsewhere. Its three accessed-and-dirtied regions contain active stack, static/TLS metadata and executor table entries. The application body never enters the Store.

| Canonical SDK probe variant | Empty update | Ordinary query | Update page footprint |
| --- | ---: | ---: | ---: |
| Current baseline | 483,273 | 243,242 | 3 accessed / 3 dirty |
| Materialize executor context only when needed | 322,447 | 162,430 | 2 / 2 |
| Lazy context plus compact stack/static placement | 162,447 | 82,430 | 1 / 1 |
| Plus unit/inline codec paths | 161,250 | 81,233 | 1 / 1 |

Wire unit values already encode to zero bytes. Eager executor bookkeeping, rather than a payload allocation, causes one baseline region. A small stack-placement adjustment co-locates this probe’s hot stack and statics. Inline argument/reply paths then avoid general allocation for tested small values. The unit specialization recognizes zero arguments or syntactic unit results, rather than assuming every zero-sized Rust type has empty encoding. Nonempty unit requests still reject, and aliases/custom serializers use the normal path. The safe 256-byte inline buffers are fully initialized; those instructions are included. The resulting u64 echo costs 163,536 update or 83,519 query instructions and remains unchanged after the tested scratch fragmentation; baseline echo rose from 486,136 to 965,938 after that history.

Actual Store reads and writes have additional ownership/frame/data accesses. A no-op floor does not make those accesses disappear. Larger payloads spill, larger linked programs can separate the hot addresses again, and private Nyxus-only scopes currently create some stable-provider bookkeeping. Each needs its own evidence. Stack/startup contracts must agree; blindly changing linker flags on an existing persistent image is not a safe upgrade technique.

Candidate changes retain exact canonical build and patch evidence. Native tests and actual IC checks passed awaited callbacks, query fencing, trapped mutation rollback, buffer boundaries, drained same-code KEEP and a fresh await after replacement. This qualifies those cases on the selected artifact, not every old-to-new layout upgrade, arbitrary pending work, complete Heavy16 or production integration.

## 8. Failed work, rollback and missing-case review

Fresh reviewers selected rollback and buffer-copy boundaries after inspecting the original experiments. The rollback probe checks a committed byte after a volatile write followed by a trap. The failed update costs 160,522 instructions, including 160,000 page instructions; the following independent read costs 81,571, including a fresh 80,000 access charge, and returns the original byte. Writing the same value successfully still pays the write transition.

A trap row is a completed execution with discarded state; it is not a DTS-aborted attempt. Ordinary nonreplicated queries instead report disposition `not_applicable` in these traces, although their writes do not become replicated state. Treating either as zero work would be incorrect.

The checked grow-and-write path also confirms 34 successful growth attempts are rolled back: the new region is written, yet committed capacity remains 131,072 bytes. Another grow-and-trap path drops the grow result; it proves the opcode executes without payload access, but cannot independently establish successful growth. Its failures are retained with that qualification.

The second fresh reviewer added 24 copy/initialization cases with first-call and 32-call sequences. Aligned 4,095/4,096/4,097-byte transfers keep the same charged regions. Crossing 65,536 to 65,537 bytes adds a new destination region; a kernel that also reads a separate heap source adds its new source region too:

| Aligned kernel | Bytes | Complete instructions | Included page instructions |
| --- | ---: | ---: | ---: |
| Host argument copy to destination, then reply | 4,096 | 531,349 | 320,000 |
| Host argument copy to destination, then reply | 65,536 | 3,664,789 | 320,000 |
| Host argument copy to destination, then reply | 65,537 | 3,824,840 | 480,000 |
| Rust copy from previously populated heap source, then reply | 65,536 | 3,744,389 | 400,000 |
| Rust copy from previously populated heap source, then reply | 65,537 | 3,984,440 | 640,000 |

These complete calls include a common diagnostic region costing 160,000 page instructions and two counter APIs costing 400 instructions. They are not empty-endpoint floors. The Rust source is genuinely accessed and charged. It is not an equivalent substitute for input acquisition: a nonzero request returns different bytes in the two kernels, an explicit negative comparison.

Profiles establish on this pin that argument copy charges `500 + length`, bulk memory.copy charges its length, and reply append charges `500 + 50 × length`. Replies can therefore dominate complete instructions even when page counts stay small. Counter0 intervals are metering-debit intervals with prepaid-block boundary effects, not pure CPU or exact source-operator counts.

Clearing all 128 KiB of reserved scratch before returning one byte costs 613,170 instructions versus 322,104 for initializing the returned prefix. At a 65,537-byte reply, both choices already touch the same regions, yet full-capacity clearing still adds 65,530 instructions. Only bytes that are initialized may be exposed; this finding recommends avoiding unnecessary initialization, not reading uninitialized storage.

## 9. Design consequences

Use separate controls for separate problems:

- Keep hot control data, temporary buffers and allocator metadata in as few physical regions as practical. Inspect generated addresses; source modules do not define physical boundaries.
- Prefer no allocation for empty and small protocol values; copy or initialize only bytes actually needed. A reusable buffer can save allocator traffic but its live lifetime and capacity need accounting.
- Use per-container allocation to express node or workload locality where measured reuse justifies reserved space. Do not assume a pool improves a clean tree or an already dense hash table.
- Give nested allocation and value representation explicit ownership. An outer allocator is not recursively contagious.
- Measure histories and complete calls. A fixed tiny endpoint, a loop, a query, an async callback and a Store scope are different cases.

Page locality and upgrade safety are independent contracts. A custom allocator does not make arbitrary std objects safely persistent across changed compiler layouts. Nyxus ownership and representation admission remain necessary when those objects are intended to survive upgrade.

## Evidence and independent review

The [evidence manifest](evidence/manifest.json) indexes compact packets, exact source/build identities, selected results, full retained trace bytes, rejected captures and reproducible offline checks. Run `python3 research/experiments/2026-10-21-rust-page-control/verify.py`. The [trace auditor](audit-traces.py) also checks the pinned runtime’s range and fee arithmetic on extracted raw exports. No builds or canister calls occur in publication verification.

Read the complete methods and matrices in [raw endpoints](evidence/raw-notes.md), [allocators](evidence/allocator-notes.md), [collections](evidence/collections-notes.md), [RSX](evidence/rsx-notes.md), [IC source review](evidence/ic-review-notes.md), [rollback review](evidence/gaps-notes.md), [copy review](evidence/copy-review-notes.md) and [independent paper review](evidence/paper-review-notes.md). [Publication errata](evidence/publication-errata.md) preserve corrections to frozen author notes without silently changing original evidence.

Initial authors were followed by fresh independent reviewers, who checked physical execution counts, query cache avoidance, generated code, source/import effects, allocator lifetimes and comparison semantics, then added missing rollback and copy probes. A separate packager validates retained evidence. Histories, key distributions, payloads, compiler, platform and small-module placements bound the conclusions. Concurrency, arbitrary recursion, SIMD alternatives, production data distributions and complete RRT performance are not established.

The separate [crossover follow-up](evidence/collections-crossover-notes.md) examines 1/2/4/8/16/32 distant lookups per call instead of inferring ordinary application gains from a 32-operation loop. Pooling and scratch policy should follow measured workloads. Current production behavior remains documented in the [runtime guide](../../../docs/runtime-memory.md), [profiling guide](../../../docs/profiling.md) and [kernel](../../../docs/kernel.md). No candidate runtime change has been merged by this study.
