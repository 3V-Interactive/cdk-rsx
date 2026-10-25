# Memory access attribution in the insertion profile

This is diagnostic instrumentation of copied sources, not a production Store
change. The phase profiler and the ordered backend trace answer different
questions. Phase intervals locate work in the call graph. Backend events show
which reads, writes and lent ranges were requested, their order, their addresses
and the instructions consumed while that invocation ran.

## Address spaces and what is actually observed

The production platform places retained data at **16 MiB + 64 bytes + the
Store-local offset**. The 64-byte anchor matters: grouping the logical offset
directly into 64-KiB regions can give the wrong boundary result. HybridMemory's
high address bit chooses the stable backing; that tag is removed before the
platform adapter receives an offset. Stable offsets are not Wasm pointers.

The trace hooks are in the copied platform adapters. They record:

| Kind | `native_address` | `other_address` | Range meaning |
| --- | --- | --- | --- |
| retained read | actual source Wasm pointer | destination Wasm pointer | exact requested copied bytes |
| retained write | actual destination Wasm pointer | source Wasm pointer | exact requested copied bytes |
| retained lend | actual source Wasm pointer | zero | lent range; callback may access only part of it |
| stable read | stable source offset | destination Wasm pointer | exact requested copied bytes |
| stable write | stable destination offset | source Wasm pointer | exact requested copied bytes |
| retained/stable grow | previous end | zero | requested logical extension, **not** a touched range |

Retained growth only clears an already-allocated physical tail and updates the
anchor; newly grown Wasm pages are already zero. Stable growth rounds to Wasm
pages. Neither growth event's requested length belongs in a touched-page union.
The trace also does not see arbitrary Rust heap/stack access, allocator internals,
or IC-injected bookkeeping. Scratch destination ranges are useful evidence,
not a complete main-memory access trace. Separate RuntimeAllocate, RuntimeFree
and RuntimeResize phase spans account for the transient Rust allocator's work.

Events are appended in invocation order, before the backend span starts, and
capture the enclosing phase. Elapsed counters include the diagnostic backend
span's overhead. A retained lending event encompasses its callback, including
decoding and any nested backend events. **Do not sum all event durations** or
treat MemoryLend as pure copying cost. The phase profiler's exclusive intervals
are the separate accounting mechanism for nested work.

## Keeping the collector out of the measured allocation path

The event collector has a fixed, 64-KiB-aligned 256-KiB buffer with 4,096 slots.
Before each measured execution, `prepare()` writes one byte in every 4-KiB
page and its final byte. This happens identically in the control and diagnostic
artifacts, in the same execution as the operation. Warming it in an earlier
message would not establish the same tracker state. The collector never grows,
allocates, formats text or calls into Store while recording.

`start()` enables recording only with the experiment's `profile-memory` feature.
`stop()` disables it. `snapshot()` then allocates the reply vector, outside the
operation/body intervals. The output includes the actual buffer address/size
and a dropped-event count. A truncated trace must not be called complete.

This controls collector first-touch costs; it does **not** make instrumentation
free or prove identical compiler layout. Compare the unprofiled, phase-profiled
and trace variants separately. Per-event counters, branches, stack effects and
changed generated code perturb the operation. The phase and trace reports are
gross diagnostic intervals, never silently substituted for baseline timings.

## IC first access is not a universal per-region tariff

The earlier [same-binary region probe](../../artifacts/2026-10-16-store-implementation/region-probe/README.md)
measured a retained read/read difference of 80,000 instructions per distinct
64-KiB region, and a write/write difference of 160,000 for an initially untouched
region, on its pinned PocketIC 16 executable. These are matched experimental
differences, not a persistence-format constant or proof of a general tariff.

Stable first reads are different. In that probe, one eight-byte stable read
cost 310 instructions; repeating it cost 80,310. The inspected IC implementation
can satisfy an initial read of previously unaccessed stable OS pages directly
from PageMap into the heap. A later access can take the mapped native-stable
path. Thus stable source **4-KiB page overlap and request order** matter as well
as 64-KiB region unions. A header read followed by payload in the same OS page
can behave differently from first reads of distinct OS pages in one region.
The [IC execution research](../../ic-execution.md) records the source references
and their revision/configuration limits.

The analysis reports stable reads whose requested OS-page range overlaps a
previous observed stable read/write. This is a property of the captured request
stream, **not an observation of which IC branch ran**. Earlier untraced work,
growth, per-execution bookkeeping and injected operations can affect that path.
Likewise the retained lent-range union is an upper bound on the callback's
possible source footprint, not proof that every page was touched.

Cold insertion versus lookup-then-insert measures combined warming of Store
proofs/caches, tree access, scratch buffers and IC tracking. It does not isolate
just one of those effects. Preparatory lookup work must remain visible in the
body total. Ordered high-cost backend events and phase counters can strengthen
an attribution, but this experiment does not subtract a modeled `80,000 ×
regions` from a measured total and call the remainder CPU instructions.
