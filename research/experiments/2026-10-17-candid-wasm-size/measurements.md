# Codec instruction measurements

The `measure-codecs` feature instruments the existing SDK codec helpers on an
otherwise unchanged 128-schema fixture. It produces a separate artifact with
129 methods: the 128 echo endpoints and an ordinary typed `codec_metrics` query.
Keep its size separate from the feature-off size regression. Neither a native
benchmark nor Candid's decoding quota is an IC instruction measurement.

The instrumentation is in [measurement.rs](canister/src/measurement.rs); the
PocketIC runner is [instructions.rs](runner/src/bin/instructions.rs). The runner
uses `ic0.performance_counter(0)` deltas observed inside the installed wasm64
canister. The result is the replica's metered instruction counter, not host CPU
instructions, wall-clock time, cycles, or the cost of the complete endpoint.
The counter also includes the replica's metered memory-access/write charges.
Changed stack or heap placement can affect either interval even if only decoder
source changes; the [release-specific interpretation](ic-limits.md#interpreting-the-codec-instruction-counters)
separates these charges from Wasm growth pages and host execution time.

## Intervals and controls

| Observation | Included | Excluded |
| --- | --- | --- |
| Decode | `cdk_rsx::decode_arguments(&bytes).unwrap()`, including the normal envelope check, configured decoder limits, type handling, validation and value construction | Ingress byte copy, input-buffer destruction, scratch-counter recording, root access and domain code |
| Encode | `cdk_rsx::encode_reply((value,)).unwrap()`, including value encoding, consumed-value destruction and the normal reply-size check | Scratch-counter recording and `msg_reply` |
| Adjacent-counter control | Raw difference between two adjacent `performance_counter(0)` reads immediately before decoding | Codec work |

The codec helpers retain their production configuration: a 128 KiB argument and
reply envelope, decoding quota 1,000,000, skipping quota 10,000, maximum type-table
length 128, and short error messages. The wrappers do not introduce another
decoder, change those limits, or perform a second decode.

Every recorded interval includes instrumentation overhead. Report the adjacent
counter control alongside the raw deltas; do not subtract it and imply exact
recovery of an uninstrumented execution. Instrumentation can also change compiler
inlining and code layout. Compare candidates with the same instrumentation,
compiler, flags, profile, target and PocketIC binary.

Scratch writes occur after each ending counter read. Each successful measured
update increments a sequence number. The runner then calls the ordinary query,
checks the sequence, checks input/reply lengths and verifies that the reply bytes
equal the exact request bytes. A failed update aborts the run; stale counters
after a trap are not treated as measurements of that failure. The separate
`measure-queries` feature returns observations in the same measured query reply;
its [protocol](query-measurement.md) checks fresh and committed-update state.

## Payloads and cache state

The probes target the first, middle and last **update** endpoints: 1, 65 and 127.
Each has its own wire schema in the `distinct` fixture.

| Case | Construction |
| --- | --- |
| `small` | Existing nonempty 726-byte sample, including all enum alternatives and populated/empty options |
| `repeated_records` | The same sample with 32 copies of its three-record batch, for 96 records |
| `large_vector_blob` | The same sample with a 65,536-byte trace blob and 4,096 `u64` scores in its first record |

The native descriptor records each encoded byte length. All requests and echoed
responses remain below the SDK's 128 KiB envelope. This is a fixed set of success
payloads, not a maximum-work test for the quota configuration.

For **each method/payload pair**, the runner installs a fresh canister, verifies
the installed module hash, and measures its first update followed by at least
three updates using identical request bytes. Uploaded Wasm chunks are shared
between installations; canister heap state is not. Installation and compilation
are outside the measured intervals.

Candid memoizes expected type information in a thread-local environment. In
upstream Candid 0.10.38, `IDLBuilder::new` clears that environment at the start
of every encode. Consequently each original reply rebuilds its type graph and
wire header; the following update's decode can reuse that graph. Other type/name
maps and allocator state can also persist across updates. The metrics query runs
after each update; its own temporary query changes do not commit to the canister
heap. Preserve this order when comparing candidates, and report the first
observation separately from the warmed observations. Preserve all warm samples
rather than assuming they are identical.

**Cache-policy erratum:** the original receipts incorrectly described the first
decode as warming the same call's encode. The raw counts and counter boundaries
are unchanged. Historical receipts retain their original wording; the comparison
tool explicitly recognizes the correction to that one metadata string and its
source hash. Candidate caches must be described separately from the fixed
first-update/repeated-update measurement protocol.

The fixture omits persistent business mutations, schema upgrades, rollback,
asynchronous calls, malformed requests and protocol-compatibility coverage. Its
measurements do not qualify those behaviors. Candidate decoder changes also need
the separate differential/compatibility checks described in
[candidates/README.md](candidates/README.md).

## Reproduce matched measurements

`measure_instructions.py` sources the pinned native/Wasm environments, builds
matching descriptors and wasm64, checks source receipts before/after the build,
prepares the artifact through `cdk-rsx-wasm`, and runs PocketIC. Set
`POCKET_IC_BIN` to the pinned PocketIC 16.0.0 executable. The destination must be
new; existing successful observations are not overwritten.

```sh
python3 research/experiments/2026-10-17-candid-wasm-size/measure_instructions.py \
  candidate research/experiments/2026-10-17-candid-wasm-size/artifacts-instructions-candidate \
  --queries --residency-sweeps 3
```

For a matched upstream baseline, run the same command with a different label and
directory, passing both runtime and derive source overrides as shown in
[query-measurement.md](query-measurement.md). All Cargo and metadata calls receive
those overrides; the registry source is read without editing it. Omitting
`--queries` retains the original 129-method update-only protocol. Enabling it
builds a separate 132-method artifact, while feature-off size measurements retain
128 methods. Compare only matching instrumentation configurations.

Use `compare.py` with the baseline/candidate feature-off size directories and
matched instruction directories. Use `compare_queries.py BASELINE CANDIDATE
--out REPORT.json` for actual query comparisons. Both validate artifact hashes,
compiler/profile/flags, server identity, payloads and instrumented source inputs;
the query comparison also validates the caller schedule and discarded query
scratch writes. They report raw samples and medians/ranges rather than only a
single percentage.

The current caches are described in [candidates/README.md](candidates/README.md).
The implementation-neutral harness metadata fixes call order, payloads and
committed-state policy; it does not assert that every implementation clears its
type environment. Historical update-only receipts and their explicit cache-policy
erratum are retained unchanged. The new query baseline reruns upstream Candid
with the current harness, so current comparisons need no historical source or
metadata exception.

The native compatibility tests and probes are separate from these success-path
IC measurements. Their quota snapshots are Candid work budgets, not replica
instruction costs.
