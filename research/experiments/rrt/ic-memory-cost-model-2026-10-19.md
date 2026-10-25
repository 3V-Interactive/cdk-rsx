# IC memory cost model for the current HRRT investigation

The current profile identifies expensive entry spans, not their instruction,
allocator and page-tracking components. ACK prefix removal plus exchange
destruction costs **23,055,989,827 instructions / 360,000 frames = 64,044.4 per
frame**. The ACK itself averages **15.94 bytes**. Neither number establishes a
page count. The source facts below explain useful mechanisms to test; they do
not assign those 23.056 billion instructions to a cause.

Source pins are Motoko compiler/runtime
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0`, IC
`fc21803c3c3a8dd452b3b58b959751c41fecb89c`, and HRRT diagnostic
`12ce3a98466a14a4e63c289574a9ea219aa2391f`. The measured PocketIC16 executable
has SHA256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
The IC source revision is the package's recorded source identity, separately
from that executable hash. File hashes and raw evidence are in the
[source receipt](ic-memory-cost-model-2026-10-19.json).

| Mechanism and actual source | Access/write/allocation pattern | IC consequence and strength of evidence |
| --- | --- | --- |
| IC deterministic tracker, `rs/memory_tracker/src/deterministic.rs:333` and `:416`; subnet `page_overhead=5000` | First access of a 64 KiB region records its sixteen 4 KiB OS pages; first dirty transition charges separately. Write-first takes both paths. | **Metering fact:** 80,000 instructions for access and another 80,000 for dirty. Repeated accesses in the same execution do not repay either. An earlier call does not warm a later call's metered tracking state. This is distinct from Wasm growth and dirty-copy scheduling overhead. |
| Motoko `partitioned_heap.rs:877`, especially `allocate_normal_object:886` | Normal allocation bumps one partition's dynamic end, growing memory only as necessary. Objects are packed sequentially; exceptional partition/large-object paths are separate. | **Source fact:** no ordinary per-object free-list search or reference-count update on the fast allocation path. **Inference:** dense objects can share fewer metered regions than scattered object/allocator headers. Actual touched addresses and resulting charges have not been measured here. The documented partition-size rationale is runtime/memory efficiency, not a claimed 64 KiB tracking optimization. |
| Motoko `memory.rs:53`, compiler `Tagged.obj` near `compile.ml:2122` | Blob/array allocation initializes the header and length; generated records initialize their fields. The normal allocator does not unconditionally clear a maximum-size record capacity. | **Source fact:** initialization follows the concrete object extent. IC meters emitted bulk fill/copy at **100 + bytes**, and wasm64 scalar loads/stores at **2 each**, plus surrounding instructions and tracking. Native byte counts alone do not determine savings; inspect emitted Wasm. GC bitmaps, reuse and exceptional paths still perform their own work. |
| Motoko `types.rs:169–230`, `compile.ml:2076` | A tagged `Value` is one machine word. Generated field access uses an offset and forwarding support, without reopening a Store descriptor or materializing a whole owned record. | **Source fact:** compact pointer/value operations replace repeated dynamic service admission and whole-head reconstruction. The source explicitly discusses emitted-Wasm cost in this representation. **Inference:** fewer dependent loads and metadata writes can also shrink the touched set; no isolated saving is asserted. |
| Motoko `compile.ml:2108–2120`, incremental `barriers.rs:25–83` and `incremental.rs:353` | A Wasm global skips the runtime barrier call while GC is paused. During GC, the SATB pre-write barrier marks the overwritten pointer; allocation has phase-specific handling. | **Documented correctness/performance mechanism:** phase guard avoids runtime calls in the common paused state; marking and incremental collection replace inbound-count/edge-tree reconciliation on every assignment. GC remains real work included when it runs; its logical work budget is not a hard IC instruction bound. Its lifetime model is not a proof that RSX weak-handle semantics can be silently changed. |
| Motoko tagged Blob references versus HRRT `transport.rs:39–163,1280–1425` | Motoko immutable values can share a pointer without Rust `Rc` strong-count operations. HRRT snapshots clone `Rc<SharedFrame>` forests; ACK queue removal and later exchange destruction both traverse those owners. | **Source fact:** dropping a Motoko reference does not recursively run Rust `Rc`/`Vec` destructors at that point; tracing handles unreachable objects later. **Inference:** fewer scattered header writes and fewer ownership traversals may help IC cost. Eventual GC, allocation and high-water memory must remain charged; this is not free reclamation or an identified 64k-per-frame cause. |
| Motoko `compile.ml:5430`, `:10048–10110`; HRRT entry-profile wrappers | Motoko copies raw arguments, performs typed decoding, executes the body, replies and performs message cleanup/GC. HRRT public admission similarly copies/decodes before business logic and tears down after it. | **Boundary fact:** whole-entry counters include first access/dirty costs wherever they arise. A body timer cannot classify prologue costs as constant overhead. Current Wire decoding additionally reserializes for a canonical comparison; removing that extra pass is a separate source-selected experiment, not a measured result in these raws. |

The start six-phase prefix averages **480,911 instructions** across 18,000
calls, numerically close to six 80,000-unit charges plus 911. That proximity is
not a measurement of six pages. In the same diagnostic, `EngineRecord` averages
about 319k per start versus 1.7k per timer-origin child admission, and
`InitialPublication` about 440k versus 9k. Entry-specific working sets and the
location of the first write can move tracking charges between these spans
without changing the underlying routine. Algorithm counts alone cannot explain
or exclude the difference. The diagnostic adds **0.66557%** complete instructions
versus selected HRRT; its scheduling/packing and instrumented layout are part of
the evidence, not a neutral observation of every address.

## Why this collector, rather than an inferred hot/cold policy

The authors' [2023 paper](https://internetcomputer.org/whitepapers/Collecting%20Garbage%20on%20the%20Blockchain.pdf),
sections 3, 4.4 and 5.1.2, prioritizes bounded transaction pauses and avoiding
fragmentation. It attributes reduced copying work to selectively evacuating
high-garbage partitions instead of moving the whole live heap; its evaluation
also reports barrier costs and memory tradeoffs. This is documented rationale,
not proof of tracking-page savings in today's workload. The
[EOP documentation](https://docs.internetcomputer.org/languages/motoko/fundamentals/actors/orthogonal-persistence/enhanced/)
confirms incremental collection on a partitioned heap. In pinned `9f6`,
`partitioned_heap.rs:722–764` ranks partitions by garbage amount and limits copy
space. This is neither access-frequency sorting nor a generational collector;
object age alone does not establish hotness. No heat instrumentation or hot/cold
relocation policy was found in this path.

## Available telemetry

Pinned IC already records four internal histograms in
`sandboxed_execution_controller.rs:329–355`:
`sandboxed_execution_accessed_pages`, `accessed_wasm_pages`, `dirty_pages`, and
`dirty_wasm_pages` (each with the `sandboxed_execution_` prefix). They observe
finished execution `InstanceStats` at `:417–429`, labeled only by `api_type` and
`memory_type`, without canister, method or subspan. The embedder distinguishes
4 KiB OS-page counts and 64 KiB Wasm-page counts and labels these counts
non-deterministic; they are diagnostic counters, not a complete instruction bill.

Stock pinned PocketIC16's route table does not expose its state machine
`MetricsRegistry` or a Prometheus scrape. `get_subnet_metrics` returns the
certified subnet summary, not these histograms. `trace_execution` logs total
instructions/time only. Exposing existing histogram deltas would need a server
API change, although not a new memory tracker; it would still cover whole reply
entries and could not split ACK removal from exchange destruction. No such
server change or telemetry run is performed for this note.

For the next source changes, remove a demonstrated extra ownership/codec
traversal or narrow an actual metadata access first. Keep first-poll work,
queue/ACK semantics and all drops in the complete measured workload. Matched
ordinary and whole-entry observer sixteen-canister runs, including the normal
publication/maintenance tail, decide the outcome. Object packing, one admitted
loan and a shallower index are source-backed ways to reduce operations; their
IC tracking benefit remains a hypothesis until measured.
