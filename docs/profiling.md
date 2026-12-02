# Profiling instructions and memory charges

Use complete execution totals to locate costs, then capture a bounded instruction
profile for the relevant turn. The [benchmark guide](benchmarks.md) defines
matched comparisons; [runtime memory](runtime-memory.md) describes the allocators.
The SDK supplies canonical build origins and a source symbolizer. Capture APIs
and memory-charge geometry belong to the selected IC execution environment.

For a local run, the [RSX Profiler guide](../cdk-rsx/crates/cdk-rsx/docs/profiling.md)
covers the release binary, source build, and capture commands. Use the
[`cdk-rsx-profile` skill](../cdk-rsx/crates/cdk-rsx/skills/cdk-rsx-profile/SKILL.md)
to drive the workflow from an app.

## Execution and memory boundaries

An update, timer entry, self-call or reply/reject callback begins a new physical
execution and fresh memory tracking. A Rust call or future poll inside that
execution does not. DTS pauses and resumes the same execution and tracking
state; a restarted attempt has its own state. Preserve attempt and disposition
fields when separating charged work from diagnostics.

Keep these units separate:

| Unit | Meaning |
| --- | --- |
| 64 KiB growth page | Wasm and stable64 capacity growth |
| Logical tracking page | The execution environment's stable accessed/dirty accounting unit |
| Charged region | The execution environment's first-access and first-write charge unit |

Logical accounting pages and charged regions can have different sizes; record
the selected server's actual geometry. Cache segments and allocation sizes do
not determine page charges. First access and first write can charge separately,
and an earlier committed call does not warm a later call's tracking.

An IC stable first-read helper can copy a wholly untouched source range without
mapping the stable source. It still performs API/copy work and can access or
dirty its heap destination. Repeated or mixed ranges can use a mapped path.
Eligibility and fees must be established for the selected server rather than
inferred only from logical ranges or copied byte counts.

Trace fields such as heap `accessed_pages`, `dirty_pages` and
`page_access_instructions` describe separate observations. A server may also
export `stable_accessed_pages`, `stable_dirty_pages` and a coverage flag such as
`stable_pages_tracked`. Missing fields or false coverage mean unavailable
evidence. Coverage ranges do not themselves establish one extra fee per range.
Keep API, heap-page, stable-page and other instruction categories separate in
the complete execution ledger.

## Select and preserve a bounded capture

Choose an execution environment with the required tracing/profiling capability.
Record its binary hash, settings and API capabilities: matching version strings
do not establish equivalent tools. Build the application with the
[canonical builder](building.md), preserve its manifest and install that exact
Wasm. Select the instance, canister and operation window explicitly.

Populate state before the capture. If warming after restoration, warm once before
the measured sequence and take the cycle baseline afterward. Record whether the
window includes new ingress, only callbacks or maintenance. A prefix or one
callback cannot establish whole-application throughput or final memory.

Retain the exported raw trace, run configuration, exact operation inputs and
initial state with the artifact bundle. Capture stop may leave earlier retained
executions in an export, so record the actual sequence range and API mix. Use
matched captures with and without instruction profiling to measure observer
effects. A memory-only mode may still observe execution even when instruction
profiling is disabled.

Inspect execution, detail and profile truncation, dropped counts and pagination
before drawing conclusions. Module dictionaries and stacks can have independent
limits. Live viewer state and snapshot metadata alone are not durable evidence;
export the underlying bytes before deleting snapshots or shutting down a server.

## Inspect byte reads and memory changes

When the selected environment supports snapshots and read masks, save snapshots
immediately before and after the intended operation. Compare data changes and
read masks with the same execution filter, memory and page selection. Keep the
raw export and image configuration together, including coverage and saturation
flags.

Read masks describe logical byte-read frequency independently of page fees.
Net byte differences miss same-value writes and write-then-restore; dirty-region
tracking supplies separate write evidence. Blank masks show no recorded reads
only when coverage is complete. Read pixels carry no source-origin identity:
first-fault attribution can identify the opening access without identifying
every later user of the page.

## Rank charges and resolve source

Function and callback table indices are local to one artifact. Recompilation can
renumber them without changing behavior. Match costs across builds through
exact origin/symbol maps and logical roles. A missing index is not evidence that
a callback or its work disappeared.

Ordinary builds retain full function names in the raw host Wasm and emit the
exact raw-to-installed origin map. The installed module omits names by default,
so canister backtraces and server dictionaries may lack readable function names.
Keep the matching raw artifact and origin map, or build with `--keep-names` when
readable names inside the canister justify the additional uncompressed bytes.

For source locations, use the canonical builder's `--debug-artifacts` option.
It retains optimized DWARF, verifies that stripping changes only debug sections,
and records the raw/installed body origin map. Add `--archive-sources` when you
also need the exact source text in the report, including generated code and
dependencies. Review the source archive before sharing it. See [building](building.md).

Use the [SDK CLI](../cdk-rsx/crates/cdk-rsx-cli/README.md) to read the saved
bundle and the instruction trace for the exact installed application. Install
`llvm-symbolizer` and make it available on `PATH`, or pass its path with
`--llvm-symbolizer`. Install `llvm-readobj` and either GNU `c++filt` or
`llvm-cxxfilt` for names resolved by the exact Wasm function index. GNU
`c++filt` includes Rust crate disambiguators in those names.

[Symbolizer command](../cdk-rsx/crates/cdk-rsx/docs/profiling.md#attribute-and-optimize)

Keep the manifest, its completion marker, all listed outputs, and the trace
together. That verified bundle can be analyzed after the application sources
change or from a copied artifact directory. The CLI recomputes the body map
from the raw and installed module bytes and checks each execution against the
installed module hash. It uses the artifact as data and requires LLVM tools
outside the artifact directory. The report records the trace, module, and tool
hashes. Choose a fresh report path and review any archived source snippets
before sharing the report.

Check runtime `module.origin_map_truncated` and `stack_details_truncated`
separately from ledger, block, page and read-range completeness. Canonical SDK
origin maps resolve recorded original function/body offsets; they do not
reconstruct missing runtime PC ranges or physical stacks. State which evidence
supports each conclusion.

DWARF points locate prepaid-block boundaries, not every instruction in a block.
Do not assign a block's full charge to its first source line. Inline frames are
compiler context, not dynamic caller stacks. Unmapped and unexplained costs
remain in the execution ledger. The symbolizer processes all retained profile
rows in its input; report that scope when a trace spans several windows.

## Interpret results and placement changes

Complete generated-call instructions include decoding, business work, reply,
cleanup and memory tracking. Body Counter0 intervals isolate a narrower region;
cycle debits also include prices and fees. Subtracting page fees or a
state-dependent no-op does not isolate pure CPU work.

Report observer queries, failed or restarted attempts, scheduler work and
maintenance tails separately. Preserve exact decimal counters, raw traces,
state, server identity and artifact hashes, including failed captures and
measurement limits. Use [method entry](initpath.md) to locate SDK work around a
collection operation before attributing all cost to its algorithm.

For placement experiments, distinguish stack/static access, host copies,
allocator metadata, payload allocation and runtime wrappers. Keep the exact
layout and allocation history. Removing one load may move the first fault while
leaving the same region charge. Reconcile the complete ledger and verify
ownership, borrow and lifecycle behavior after any placement change.

The Wasm tool also exposes `profile-pages input.wasm output.wasm` for independent
fresh-install calibration modules with explicit markers. This instrumentation
is memory64-only; it does not prepare a retained root or replace its startup
guard. See the [raw instrumentation contract](../cdk-rsx/crates/cdk-rsx-wasm/PAGE_PROFILE.md).
