# Candid phase measurement on the archived wasm32 apps

The report `bench-2026-10-18-143100-app-targets.md` records complete endpoint
instructions, cycles and business oracles. It has no serialization phase counters;
neither Candid instructions nor their percentage can be recovered from those totals.
The original four Wasms remain under
`tmp/2026-10-18-app-targets/worktrees/apps/research/experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/inputs/`.
Their hashes are recorded in the tracked archive's `artifacts.json`.

## Source boundaries

The relevant wrapper/runtime source is unchanged from frozen source `2f1a09e`.
`ver1/crates/cdk-rsx-macros/src/export.rs` generates this synchronous order:

1. Enter executor context; run any guard. These app methods have no guards.
2. `argument<T>()`: check envelope, allocate/copy arguments, decode, free input buffer.
3. Run the typed endpoint and its Store/business work.
4. `encode_reply<T>()`: encode a Candid tuple and check the reply envelope.
5. `api::msg_reply(Vec)`: append reply bytes, reply, then release the output buffer.
6. Exit the closure and execute remaining executor polling/context cleanup.

`argument` in `cdk-rsx/src/wasm.rs` combines transport and decoding, so its whole
duration must not be called pure Candid decode. `decode_arguments` in
`cdk-rsx/src/memory.rs` covers its envelope/configuration checks and
`candid::utils::decode_args_with_config`: IDL deserializer construction, argument
decoding, trailing/skipped-value checks, and deserializer destruction. The input
buffer allocation/copy/destruction is outside that serializer function.

`encode_reply` covers `candid::encode_args` and the reply-length check. That
includes serializer/type-table construction, value encoding, output allocation
and internal serializer cleanup. The subsequent reply syscalls and final output
buffer destruction are outside it. Candid is version 0.10.38 in the frozen lock.

## Actual binary shape

The archival-metrics agent inspected all four original name sections:

- RSX checkout/preview retain a shared `argument<(u64, Vec<u64>, u64)>` function;
  transfer decoding is inlined in its generated export.
- RSX transfer/checkout retain `encode_reply<(Decision,)>`; Preview encoding is
  inlined from `IDLBuilder::new` through serialization and builder destruction.
- Upstream checkout/preview retain `decode_args_with_config`; transfer decoding
  is inlined. Decision has `encode_args`; Preview encoding is inlined.

Thus names are useful to identify code, but wrapping named functions alone cannot
isolate the same phases across all twelve operation/backend combinations.

## Feasible follow-up without rebuilding the SDK

Use a benchmark-only binary transform on those exact original artifacts. Add
neutral-stack performance-counter probes at verified existing instruction/call
boundaries, plus existing whole-wrapper observation. Select the outer serializer
interval once per endpoint, including internal allocation and teardown, excluding
input copy, business operations, reply transmission and executor cleanup. Audit
inlined boundaries individually; if teardown cannot be separated, label that
interval's included work explicitly instead of claiming pure serialization.

Keep original data, memory geometry, function indices and control flow. Added
locals/globals avoid a new linear-memory profiling buffer. Existing observer code
only wraps whole exports and verifies original bodies byte-for-byte; it does not
already implement these interior probes. This requires a separate, qualified
instrumentation path, not a silent extension of its current preservation claim.

Replay the same populated 100k state, explicit no-op and 32 distributed inputs
per operation. Check outcomes/state against the original artifacts and retain
whole-call measurements. Report decode, encode and their sum, with percentage
`sum(phase instructions) / sum(whole instructions)` for the same measured trace.
Repeated identical trials establish repeatability rather than additional inputs.

These are metered phase costs: serializer allocations and first-touch/dirty-region
charges incurred during the phase count toward it. They are not a layout-independent
price of Candid, nor an estimate of only CPU work. Counter calls and altered metering
block boundaries add small probe overhead/precharging effects; report them rather
than subtracting an assumed constant. No phase experiment was run in this review.


## Selected probe coordinates

`phase-plan-probes.json` pins every artifact hash, caller function index/name,
zero-based original operator ordinal and expected full call symbol. The
instrumenter resolves each ordinal to its original Wasm byte offset and rejects
any mismatch. `phase-plan-functions.json` and the per-control WAT excerpts retain
the reviewed source; per-control `-calls.json` files list interval callees.

| Control | Decode transfer | Decode checkout/preview | Encode transfer/checkout | Encode preview |
|---|---|---|---|---|
| RSX retained | f337: 241–371 | f126: 40–207 | f129: 14–434 | f333: 982–1358 |
| RSX stable | f341: 241–371 | f148: 40–207 | f151: 14–434 | f337: 966–1342 |
| RSX heap | f271: 248–378 | f113: 40–207 | f116: 14–434 | f267: 950–1326 |
| Upstream stable | f183: 183–389 | f68: 11–232 | f62: 14–434 | f179: 496–871 |

Each interval starts immediately before the constructor call and stops immediately
after the successful internal destructor call. Thus the selected metric is core
Candid construction/serialization/deserialization/cleanup. Caller-side config,
operand preparation, envelope checks and final result packaging outside those
calls remain outside it. The scope is consistent across controls; do not label it
all surrounding SDK serialization overhead.

Successful RSX shared argument decoding reaches the second decoder destructor;
its first destructor belongs to an error branch. Upstream shared decoding reaches
the first destructor; its second is an error branch. All four inlined transfer
decoders reach the second destructor on success. All four Decision and Preview
encoders reach the first builder destructor on success. Error paths are not a
second interval, and failed/trapped executions do not commit phase counters.
The success path is then checked dynamically for exactly one completed decode
and encode phase per business call.

Input helper probes cover allocation and copying (plus the RSX envelope check),
not later input-buffer destruction. Reply probes cover append through reply,
not output-buffer destruction. Those destruction costs, executor overhead and
other work stay in the whole-call residual. The exact interval callees contain
Candid/type/allocator/error helpers, with no Store admission, market operation,
input copy or reply syscall in the core serializer spans.

## Instrumentation review

The benchmark-only instrumenter resolves all 74 selected boundaries against the
four pinned originals. It inserts no-argument, no-result helper calls, which keep
live original operands/results on the stack. Helpers use appended globals rather
than linear memory; active-export gating excludes population/query calls through
shared helpers. Every successful measured wrapper requires each phase to make
exactly one `0 → 1 → 2` transition. Trap paths remain rolled back by the IC.

Read-only review found no blocker. An independent byte-level check reconstructed
every original function body from the output by removing only the planned calls:
1,194 retained, 1,221 stable, 1,122 heap and 987 upstream bodies. All sections other
than the deliberately augmented types/functions/globals/exports/code are identical.
All four input/output hashes match their receipts. Runtime one-count and
original-outcome/state gates remain necessary; this structural review does not
claim those runs have completed.

## Runtime and result review

The subsequent run completed all 12 operation/control rows at 100k population,
with 32 distinct requests in each row. Each of the five measured groups reports
exactly 32 completed intervals. Independently recomputed sums, means and Candid
percentages match the report. All 1,152 outcomes across plain, outer-only and
phase-instrumented modes match, together with action traces, affected state and
memory metrics. Added whole-call probe overhead is exactly 1,914 instructions
per call in every row.

The heap fixture spends 84.77%, 74.65% and 79.95% of phase-observed whole
instructions inside the reviewed core Candid intervals for transfer, checkout
and preview; retained spends 5.22%, 4.56% and 5.34%. This locates metered cost
within the serialization intervals. It does not separate allocator work from
memory-tracking charges or establish a universal codec CPU cost. The evidence is
in `research/experiments/2026-10-18-candid-cost/`; its report preserves the measured
input/reply costs and leaves the remaining whole-call cost unclassified.
