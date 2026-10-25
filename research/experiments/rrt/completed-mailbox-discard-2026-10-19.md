# Discarding an already-read completed mailbox

The two Takt consumers previously called Reactor `result`, used its owned reply,
then ignored `take_result`'s return. `take_result` calls `result` again, so a
successful byte reply was materialized twice. Production commit
`57ffa554232248912fac3c887b8bf9f55d5bce9c` replaces the ignored second call with
existing `fence` in Engine::receive_address and Coordinator::process_one. The
general `take_result` API and Reactor implementation are unchanged. This is
independent of the separate inbox-to-Completion payload-sharing experiment.

The candidate passes focused native behavior tests and a matched native
read-and-discard mechanism screen. It has **no ordinary workflow performance or
IC qualification yet**. The initial shorter screen is preserved, including its
noisy pairs; the longer screen is the primary native timing evidence.

## Why the acknowledgment preserves behavior

Both replacements execute only after `result(address)` has returned a completed
outcome. Completion IDs use checked monotonic allocation. Public Reactor APIs
cannot turn a completed ID back into a pending one: deposit does not overwrite
an outcome, and consumers can only leave it completed or remove it. Therefore
`fence`'s pending-record behavior is unreachable here. A callback that takes or
fences the result leaves an absent record; both the old ignored take and the new
ignored fence tolerate absence. No callback holds an arena loan across removal.

The coordinator still acknowledges only a successful signal. Pending, Busy,
PayloadTooLarge, StaleKey and InvalidEvent responses retain the exact binding
and mailbox. Engine late/Unknown settlement, address clearing, authentication,
expected producer, task visit and DefinitionChanged ordering remain intact.
There is no physical-permit, schema, public API or publication-boundary change.

`fence` removes the watch before removing a completed record; the old take did
the reverse. These native removals run no application callback. A persistent
mutation failure still traps the entry and uses the existing host rollback
contract; this change adds no journal or recoverable partial transaction.

The read-only IC/source review is `94e7da49`,
`ver1/research/ic-reviews/takt-completed-mailbox-discard-review-2026-10-19.md`.
It pins the production blobs separately from the test additions and finds no
blocker. That review does not infer an instruction or workflow-throughput gain.

## Frozen source and focused checks

Base: `fbae7a5e0f2e9a273802cc7e9b8f8bcb83dfacd4`. Tests are
`bd30fff5651030677079411ec25dd1c44fd2a767`; the native probe is `bea178df`.
Tested screen HEAD is `08b725dabbe0c3a6284e0ba219853fea4be9d7db`, which also
updates the research harness lock to the already-qualified const-SHA dependency.
The selected compiler is rustc 1.101.0-nightly, commit `7df81381d`.

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/path/to/exclusive/native-target
cargo test --manifest-path rrt/Cargo.toml -p cdk-rsx-takt --release --locked --offline -j4 --lib --test reactor_addresses
cargo build --manifest-path rrt/research/experiments/native-head-engine/Cargo.toml --release --locked --offline -j4 --bin mailbox_ack
```

Seven focused tests pass, with no failures or ignored tests. They cover pending
and missing addresses, callback take/fence/leave, exact rejection retention over
reopen, stale/blocked/DefinitionChanged/late completion paths and final runtime
tails. Build plus focused execution took 49.00s; the two test groups each took
0.01s. The subsequent probe build took 41.95s. Earlier locked-build failures due
to the stale research-only const-SHA lock are retained with their update log.
No registry dependency versions changed.

## Native mechanism screen

The probe uses the real two-actor Reactor fixture. Each round creates and
delivers 16 byte replies before timing starts. Each acknowledgment then runs in
its own ordinary actor update, including finalization: `result` validates and
uses the reply, then the selected mode either ignores `take_result` or asserts
`fence`. Reply length and first/last byte are checked, and the completion table
must be empty after every round. Setup and transport are outside this timer.
This isolates the two consumer sequences; it omits ordinary workflow business
work and is not an IC cost projection.

One immutable binary contains both modes. Five rotating pairs use fresh
processes for each mode and payload size, 30 processes per screen. The longer
screen performs 256 rounds, or 4,096 completions per process. Exact replay
arguments and process status are in `native-long/runs.json`; run the frozen
binary as `mailbox_ack take|fence 16|1024|65536 256`. Both screens guard 410
source/build inputs and the binary hash before and after execution. Cargo uses
the pinned content-freshness configuration and an exclusively owned target.

| Reply bytes | Median paired fence/take time | Take median | Fence median |
| ---: | ---: | ---: | ---: |
| 16 | 0.94153 | 3.732ms | 3.513ms |
| 1,024 | 0.98531 | 16.590ms | 16.367ms |
| 65,536 | 0.79146 | 26.820ms | 21.155ms |

All 15 longer pairs improve. Paired ratios, rather than the ratio of independent
medians, are primary. The complete longer runner took 4.651s. The initial
256-completion screen took 0.454s and produced median paired ratios
0.92578/0.98612/0.77612; several individual small/medium pairs regressed and
their raw timings remain available. It is too short to replace the longer
screen.

Every pair has identical completed work and final live/retired resources,
allocated bytes and physical bytes. The 16/1,024/65,536-byte cases respectively
end with 26 live resources, 0/1/1 retired resources, 84,224/86,784/215,808
allocated bytes and 1,328,128/1,328,128/3,425,280 physical bytes. These are final
root-store counters, not allocation-traffic totals. No IC 80k tracking-region
or whole-workflow savings are inferred from the native timings.

Compact [raw evidence and source index](experiments/native-head-engine/evidence/mailbox-discard/index.json)
retain both screens, focused/compiler logs, failure logs and immutable binary
identity. The binary itself remains an ignored local artifact. The decision is
to hand off the two-call candidate for selection with this behavior proof and
component-level evidence; expensive app/IC gates require a separate decision.
