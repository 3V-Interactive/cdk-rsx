# Takt synchronous interpreter candidate, 2026-10-18

Base: `59e3bfa1`, branch `perf/rrt-round1-takt`.

This candidate removes work established as redundant by inspecting the private
engine mutation paths. It does not assign an instruction share from the outer
`reactor_turn` container; matched actual-canister measurements remain required.

## Changes

Interpreter, launch, wake, reply and event transitions retain the execution and
node Cell identities returned by their initial index lookup. They publish a
changed node through that existing Cell instead of searching the map again.
Parallel completion likewise retains the resolved parent Cell.

Normal running execution heads can change only their next branch-node number,
history sequence, or terminal status/outcome/expiry. A transient
`ExecutionProgress` records the first two fields. Publication occurs if either
changes or the execution leaves `Running`. Thus a tracing-disabled transition
that changes only a node does not lower the execution head, compare its outgoing
references, or publish an unchanged Cell. Explicit tracing changes and startup
recovery keep their unconditional publication paths.

Single-field module access uses the generated field getter instead of decoding
the complete memory envelope. Ready tasks reuse one owned payload snapshot for
`safe_until`, the typed operation, and prepared-request size admission. Newly
prepared requests choose their launch queue from the request's known transport
before saving it, avoiding an immediate lift of the immutable saved request.
Retries still inspect the original saved request.

## Semantic boundaries

There are no persisted-schema, public-trait, workflow-generator, transport,
retry, scheduling, deadline, admission-limit or upgrade-plan changes. The public
Data/Error bounds are unchanged. Every changed record still uses normal tracked
Cell publication; this does not bypass owning-reference accounting or cache
handles beyond a synchronous scoped item. Trace metrics remain unconditional
even when no history ring or execution-head publication is needed.

The known recovery/event discrepancies in `behavior-review/takt-and-apps.md`
are outside this optimization. This candidate does not establish full source
equivalence or complete the missing trace/archive features.

## Verification

The new multi-round parallel regression reopens Store and rebinds the actor
after every single interpreter item, with tracing disabled and a four-event
ring. It checks distinct branch IDs across rounds, declared result order,
terminal payload and node detachment, saved absolute expiry, and the exact
26-event sequence through history wrap. The large-payload native regression
also requires one input lift during initial remote preparation, shared across
safe-until evaluation, operation preparation and admission.

The focused command is:

```sh
source ver1/tools/env.sh
CARGO_TARGET_DIR="$PWD/rrt/tmp/target-perf-takt" CARGO_BUILD_JOBS=4 \
  cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt --no-fail-fast
```

Final native result: **48 tests passed** (41 engine, three coordination, one
migration preflight, two native payload-sharing and one large payload test),
with no warnings. The exact final run is logged at
`rrt/tmp/perf-takt-native-final.log` in the candidate worktree. Formatting and
`git diff --check` passed.

Actual-canister qualification: **all 13 lifecycle checks passed** on four freshly
built Wasm64 variants from the unchanged 320-file source graph. The build ran
normal Wasm and Candid validation for each variant. The result covers typed
u64-to-u128 migration and KEEP, absolute deadlines, namespace and history,
unresolved-address pinning, root-contract rejection preserving the prior program,
same-version graph blocking and original-graph recovery, early handler replies,
independent callback-trap cleanup, and no-reply uncertainty.

The [result](perf-round1/takt-ic.json),
[build receipt](perf-round1/takt-ic-build-receipt.json) and
[exact source snapshot](perf-round1/takt-ic-source.json.gz) pin the new artifacts.
The cached runner was reused unchanged, with its binary and source hashes
recorded. These results qualify this Takt candidate with its recorded SDK and
Reactor source; they do not qualify later integrated changes.

Matched throughput measurements remain separate. No throughput claim is made
from removed operations or lifecycle tests alone.
