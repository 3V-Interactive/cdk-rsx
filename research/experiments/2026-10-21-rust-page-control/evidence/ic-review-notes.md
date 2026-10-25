Publication navigation: [file manifest](ic-review.manifest.json), [evidence packet](ic-review.tar.xz), [offline verifier](../verify.py). The exact original note is packet member `ic-review/research.md`. This presentation copy remaps local Markdown links to the manifest; its commands and paths retain original provenance. See [publication errata](publication-errata.md) for qualifications.

# IC and Rust source review, 21 October 2026

This is a read-only source review and an independent audit of existing raw-probe traces. This reviewer built no IC or guest binaries, started no servers or canisters, and did not open or hash `game_of_compute_and_memory.md`. Only this result directory was written. Other implementation agents own their experiments and compiler capability probes.

## Identity and evidence strength

| Item | Exact identity or check |
| --- | --- |
| Measured PocketIC executable | SHA256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, version `pocket-ic-server 16.1.0` |
| Executable's embedded catalog identity | `fe81295e61db1db3cdc25acaba5b6006a248ad7e053d3ae0ae65d320462e6a5f` |
| Exact `explain --compact` stdout | [compiled-catalog.json](ic-review.manifest.json), SHA256 `e09dd4cc3c8f6899db1e6ab43f250280f20e6904f1fe745b79fa5e8d344f046b` |
| Read-only neighboring IC checkout | HEAD `ee8086a9773725fd1058832a9400297cf0990112`, with 102 modified/untracked status entries when captured |
| Pinned compiler | `rustc 1.101.0-nightly (7df81381d 2026-10-14)`, full commit `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM `23.1.3` |

All 31 unique source-file hashes embedded in the executable's catalog match the current IC working files. That is a useful check of those files, not complete source-to-binary build provenance. Noncatalog files, dependencies and build flags are not established. The checkout HEAD alone is not the binary's build revision. The complete status, tracked-diff hash, reviewed working-file and HEAD hashes, compiler identity and reference inputs are in [source-receipt.json](ic-review.manifest.json). The receipt distinguishes the catalog's embedded identity from the SHA256 of its serialized stdout.

The older [heap recheck](ic-review.manifest.json), [stable recheck](ic-review.manifest.json) and [host-buffer review](ic-review.manifest.json) remain the existing proof for their original pins. Their measured releases and old custom server are not silently relabeled as this executable.

## What is charged

Keep three units separate: Wasm growth uses 65,536-byte pages; stable logical access bookkeeping uses 4,096-byte pages on this checked target; the native tracker charges aligned 65,536-byte regions of each tracked memory. A byte access at offset `x` belongs to region `floor(x / 65536)`. Allocator blocks and cache segments do not redefine that boundary.

The catalog's source-default arithmetic is 16 OS pages × 5,000 instructions = 80,000 instructions per first access; the first dirty transition adds another 80,000. The local implementation is [deterministic.rs](ic-review.manifest.json), with conversions in [conversions.rs](ic-review.manifest.json), price in [subnet_config.rs](ic-review.manifest.json), and the checked OS constant in [ic_sys](ic-review.manifest.json). These numeric prices describe this Linux target/configuration, not generic Wasm semantics or every host build.

| Real access in an otherwise cold region, with dirty tracking enabled | Additional native page instructions |
| --- | ---: |
| First read | 80,000 |
| Further read in the same region | 0 |
| First write after a read | 80,000 |
| First write before any read | 160,000 |
| Further actual write | 0 |
| Access crossing into a second cold region | That second region's corresponding transition(s) |
| Growth without reading/writing grown bytes | 0 native page-transition charge |

A first write therefore also implies access. Dirty means actual write-touched, not a comparison of final committed contents. A store of the old value can still incur dirtying. Conversely an optimized identical-address copy can avoid a physical write: the older self-copy calibration is a counterexample to treating every logical write range as an exact dirty-fault oracle. Ordinary instructions and API/bulk charges remain after transition fees are avoided.

## Imported calls also touch linear memory

Guest load/store disassembly alone is incomplete. [linker.rs](ic-review.manifest.json) debits API/base/byte work, then invokes implementations which operate on the same protected heap:

| Import | Relevant heap effect on normal nonempty success |
| --- | --- |
| `msg_arg_data_size` | No guest heap buffer |
| `msg_arg_data_copy(dst, offset, size)` | Writes destination via deterministic host copy; update first write can pay access + dirty |
| `msg_reply_data_append(src, size)` | Reads source through host `extend_from_slice`; static bytes can pay access without a guest load |
| `msg_reply()` | Moves the host response buffer; no guest heap pointer/read in this implementation |
| `stable64_read` | Writes the heap destination; stable source follows the separate helper/native rules |

See [argument copy](ic-review.manifest.json), [reply](ic-review.manifest.json) and [reply append](ic-review.manifest.json). Empty ranges and failing/conditional APIs must be evaluated by their actual path; requested byte counts are not proof that bytes were accessed.

Page ownership attribution needs separate evidence from the charge. The current profiler exports `native_fault_pc`, `exact_host_operation`, unavailable and unmapped evidence classes; [its selector](ic-review.manifest.json) accepts an original-operation mapping before assigning an origin. A range overlapping stack, TLS or allocator bytes establishes an address overlap, not which object or operation caused every debit. Preserve unknown origins; never map them to the nearest source function.

## Stack, globals, TLS, growth and execution epochs

The tracker registers linear-memory ranges, not every memory allocation made by the host. Wasm locals/globals and the VM's native call/operand stack do not themselves belong to those ranges. Rust's LLVM-generated linear stack, static data, emulated TLS and heap payload do. Changing `__stack_pointer` as a Wasm global is distinct from accessing bytes below it. Only the emitted artifact establishes whether a Rust local stays in Wasm locals or becomes a linear-stack allocation. `no_std`, shallow source code and a literal expression are insufficient proofs.

Fresh tracker construction is explicit in [process](ic-review.manifest.json) and [tracker creation](ic-review.manifest.json). A later update/callback/timer execution pays again for touched retained regions. A warm-up can populate a cache or alter allocator placement, but cannot preserve its accessed bitmap into a later physical execution. DTS pauses wait on the same suspended execution in [dts.rs](ic-review.manifest.json); they do not reconstruct the tracker. A restarted attempt is a new epoch. Trace attempt/slice/disposition metadata must establish which case was observed.

Ordinary `ReplicatedQuery`, `NonReplicatedQuery` and `InspectMessage` select `ModificationTracking::Ignore`; their first write pays access but no separate dirty-transition fee. `CompositeQuery` and composite callbacks/cleanup select `Track` in [system_api.rs](ic-review.manifest.json). Query-state discard is a separate rule: the [nonreplicated-query implementation](ic-review.manifest.json) preserves intermediate state only inside a stateful query graph, never as replicated canister state. Do not infer mode from endpoint name or final discard alone. Avoid query-cache hits being mistaken for fresh zero-cost executions.

Native [grow_to](ic-review.manifest.json) changes the valid length, and [the signal handler](ic-review.manifest.json) expands tracking on a subsequent fault. Untouched capacity is different from initialized bytes. Rust `alloc_zeroed`, explicit clearing or materializing a zero array can create writes even where logical contents are already zero. A read of valid zero bytes is still an access. Capacity reports are neither live allocations nor RSS.

Stable memory requires its own state: a read whose entire overlapping 4-KiB logical range is untouched can copy directly from saved PageMap bytes into heap; a mixed/repeated range uses native stable memory. The first path avoids stable native mapping, not API/copy work or heap destination fees. Its logical bytemap and the heap/stable native trackers are separate.

## Rust placement and allocator controls

The pinned `wasm-ld --help` supports global-data base, initial memory/heap, stack-first/no-stack-first and data-segment merging controls; stack-first is its reported default. These steer candidate addresses. They do not make accessed bytes free or guarantee that arbitrary future builds preserve offsets. The [official lld guide](https://lld.llvm.org/WebAssembly.html) describes the controls; exact pinned flags and emitted memory/data/global sections remain the artifact authority.

Rust alignment can force a static wrapper's minimum alignment, while field layout needs an appropriate representation contract. It does not assign a universal fixed address. Section selection is target/linker dependent; `#[used]` retains a static in object output but does not itself force the final linker to keep it. See [Rust type layout](https://doc.rust-lang.org/reference/type-layout.html), [ABI attributes](https://doc.rust-lang.org/reference/abi.html) and [static items](https://doc.rust-lang.org/reference/items/static-items.html). These are general mechanisms, not a per-object placement guarantee.

`GlobalAlloc` receives size/alignment, not semantic application ownership. A custom policy can route allocations by geometry or a scoped preference, but escaped buffers must remain valid and deallocation/reallocation must honor their original blocks. Successful realloc can move an object; failure must preserve it. Optimizations can eliminate allocations entirely, and allocator code must not unwind or recursively allocate. Those constraints come from the [official GlobalAlloc contract](https://doc.rust-lang.org/nightly/std/alloc/trait.GlobalAlloc.html). Per-container allocators also need stable backing and the required clone/equivalence/lifetime semantics; see [Allocator](https://doc.rust-lang.org/nightly/std/alloc/trait.Allocator.html).

The collection owner's [compiled capability probes](ic-review.manifest.json), with this exact compiler/sysroot, are the canonical API evidence: custom `Vec` and `Box` work without feature gates; custom `BTreeMap::new_in` needs the tested `allocator_ext` + `btreemap_alloc`; custom std `HashMap` works with `allocator_ext`; `String<Global>` is rejected. Therefore neither “all allocator APIs are nightly-only” nor “std HashMap cannot use an allocator” is correct for this pin. A container's allocator does not automatically redirect nested ordinary `String` payloads or unrelated library/TLS caches.

## Independent check of initial experiments

[audit-traces.py](ic-review.manifest.json) independently checked 18 finalized baseline/access scenarios, comprising 594 actual committed physical update executions: one first call and 32 separate subsequent calls each. [trace-review.json](ic-review.manifest.json) records exact trace hashes, installed module hashes, no dropped/truncated rows/details, distinct execution identities, summary agreement, dirty⊆access and `80000*(A64+D64)`. It is not an independent guest build.

| Minimal artifact endpoint | Complete instructions, all 32 later calls | Heap page instructions |
| --- | ---: | ---: |
| Raw `msg_reply` only | 506 | 0 |
| Check zero raw request bytes, then reply | 1,016 | 0 |
| Static valid six-byte empty Candid reply, request unvalidated | 81,313 | 80,000 |
| Validate exact six canonical Candid bytes, reply from static | 242,363 | 240,000 |
| Eight-byte source local literal reply | 161,431 | 160,000 |
| Eight-byte static reply | 81,413 | 80,000 |

The [emitted WAT](ic-review.manifest.json) has memory64, two initial growth pages and `__stack_pointer = 65536`. Its literal endpoint emits an `i64.store` to the linear stack; its static-reply endpoint has only constants and imported calls. This is a concrete compiler counterexample to predicting page use from “literal” versus “simple” Rust source. The validated Candid endpoint writes stack region 0 and reads static region 1. The raw floors do not supply ordinary codecs, authorization, executor, Store ownership or upgrade lifecycle.

The initial whitepaper draft is consistent with these checked facts. Before final publication, add explicit host-import effects and exact API capability qualification. Define dirty as charged write tracking rather than committed changed bytes; keep pure-query versus composite-query mode explicit. No initial raw result reviewed here supports a whole-heap scan or a sole codec/allocator explanation for the populated forum no-op.

Bounded additions to prioritize in the independent gap round are allocation-history counterexamples, nested payload ownership, surviving values freed/reallocated outside their allocation scope, sparse stack reservation versus full zeroing, repeated fresh queries versus cache hits, and exact host-origin evidence for selected no-op profiles. The implementation owners have received these checks. Existing proof supplies source semantics for DTS/stable behavior; do not claim a new DTS/stable measurement from this review. Production integration and universal page-count guarantees remain unqualified.
