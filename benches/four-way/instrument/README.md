# Whole-wrapper instruction observer

This benchmark-only tool wraps the existing `canister_update measure` and
`canister_update benchmark_warmup` exports. It calls each original export target
unchanged, samples `ic0.performance_counter(0)` after that function returns, and
records sum/count/last in six appended mutable i64 globals. No observer reads or
writes linear memory during those updates. Original decoding, application work,
reply encoding, reply system calls and generated executor cleanup all execute
before the sample. This measures a complete **synchronous** endpoint execution;
callbacks after an await are separate executions and are not accumulated here.
There is no SDK change or alternative endpoint implementation.

```
four-way-instrument INPUT.wasm OUTPUT.wasm wire
# External reference canisters use: ... reference-candid
```

The tool writes the instrumented module and `OUTPUT.instructions.json`, with
input/output hashes, sizes, original function indices and preservation checks.
Wire mode also writes `OUTPUT.observer.wire.json`, generated from the shared
Rust `ObserverTotals` type. Native clients use `decode_totals`; JS clients load
the generated interface with the normal schema-driven Wire client.
It supports wasm32 and wasm64, for RSX wasm64 and the independent wasm32 upstream control, checking the
required system-call signatures for each memory width. Existing imports and
function indices do not move. Original function bodies and untouched sections
(including data, memory, tables and custom metadata) must remain byte-identical.
Both input and output are validated with pinned wasmparser 0.262.0. Running the
tool twice is rejected.

The added query `benchmark_instruction_totals` returns six u64 counters:

1. measure sum
2. measure count
3. measure last
4. no-op sum
5. no-op count
6. no-op last

The query grows one temporary page for its reply. Explicit `wire` mode emits
the six unsigned varints used by the native unframed Wire tuple/array contract
(6–60 bytes). `reference-candid` preserves the external control’s fixed
60-byte Candid reply. Protocol choice never follows pointer width.
It checks growth success and uses the module's actual address width. It never
calls an application method. Query memory changes are discarded by the IC;
there is no guessed Rust stack pointer or write into existing canister memory.
The globals are explicitly exported with unique `__benchmark_...` names. They
participate in normal IC mutable-global persistence and rollback between calls.
They are benchmark counters, not persistent application storage or upgrade state.

Take statistics before the no-op/measurement sequence and after it. Subtract
sums and verify exact count deltas; do not issue observer queries between the
32 consecutive measured updates. Original replies must still match the ordinary
benchmark oracle. Failed/trapped updates do not contribute a committed count.

Report **metered generated-wrapper instructions including observer overhead**.
This is an instruction-limit metric, not cycle pricing or a conversion of cycles
to instructions. The outer call and performance-counter call add a small cost;
the IC also prepays metered basic blocks, so the sampled counter can include
part of the observer's bookkeeping tail. Do not claim mathematical equality to
an uninstrumented invocation, subtract an assumed constant, or erase the normal
public wrapper by reporting the application's inner timer as the whole call.
Actual cycle debit remains a separate metric if retained in the raw receipts.

Original application interface metadata is preserved byte-for-byte. The added observer query
is deliberately absent from that application interface; the runner uses its
explicit typed tuple signature. These instrumented artifacts are measurement
probes, not replacements for the published application Wasms.
