# Diagnostic stable controller-turn cost partition

This isolated `stable-round3/profile` experiment starts at `56e23fba`, frozen at
`8aba4de675d889e7a5f12afd230486716d430af0`; it does not include or modify the
frozen Queue candidate. It instruments the existing
`instruction-profile` / `stable-profile` build only. The diagnostic is not an
ordinary performance candidate and is not selected on Heavy16 instructions.

## Measurement contract

A fixed set of categories partitions each captured controller turn. RAII region
entry charges time since the last transition to the previous category, switches
category and samples its start; exit charges the current category and restores
its predecessor. Each transition uses one Counter0 sample. No provider/visitor
code runs while the counter TLS is borrowed. This handles a read-with visitor
that performs another provider read: its nested provider and raw work leave the
Visitor category temporarily, rather than being charged twice.

Categories distinguish logical Read, ReadWith, Write, Allocate, Free, Resize and
Length; read-with Visitor; raw Read, Write and Grow; and code outside providers.
Additional gated regions cover execution/node load/save, the common encoded
snapshot helper, per-field changed-ownership comparisons and Runtime::record.
They use the same category transitions. The exclusive category sum is asserted
equal to the captured turn interval on the canister and again in the host.
The same timestamps produce per-method inclusive count/bytes/cost/maximum
observations. Those overlap nested spans and are not additive. Existing Reactor
operation/phase timing remains another set of overlapping observations.

Raw spans include the platform wrapper, the stable API/copy debit and source or
destination memory tracking. They are not pure system API costs. Nonempty raw
counts and byte totals separately derive the pinned read/write `20+n` debit;
that debit must not be added to or subtracted twice from the measured raw cost.
Provider categories also include header checks, buffer zeroing/copying and
instrumentation bookkeeping. Visitor includes codec/comparison work that runs
inside the actual borrowed callback; encode, allocation and materialization
outside that callback remain in their surrounding category. A remaining
OutsideProvider category is not equivalent to pure application workflow code.

The interval starts inside `profile::begin` before Counts initialization and
ends after taking the active counts. Final fixed-record publication and compact
debug logging follow the final clock. It includes the Store frame and its guard
finalization, as the existing screen does. This is a controller-turn interval,
not the complete canister call or workload. Clock calls and TLS bookkeeping
perturb instructions and heap tracking; no assumed per-call correction is
subtracted. The host reports exact profiler clock-call count and comparison
with the prior equally scoped count-only screen, rather than transferring its
counts into an uninstrumented cost claim.

## Bounded capture and screen

Only the first sixteen turns per canister are captured, with fixed scalar
records and explicit seen/captured/dropped counts. The existing diagnostic
`instruction_profile` query returns those transient records; compact logs are
secondary. Detailed logs alone would risk the IC's bounded canister log buffer.
The screen requires zero dropped turns, contiguous IDs, captured count equal to
the scheduler's turn count and every exclusive sum to match. No application
data, decoded stable objects or validated allocation capability is cached.

`rrt/tools/profile-stable-turns.mjs` reuses the existing typed Session, group,
load, heavyKinds, drained and independent expectedWork helpers. It runs sixty
roots and four children on four canisters under the unchanged 500M turn budget,
1,024-item batches, 4,096 concurrency and forty callbacks. Expected accounting
is compared with the previous `readwith-profile.json` screen. It records fresh
profile query data, compact logs and final state; verifies all manifests before
and after the run; and holds its host sources fixed. No full Heavy16 or heavy
trace is part of this diagnostic.

Three focused tests verify exact nested partition arithmetic, distinct inclusive
overlap, restoration after callback errors/caught unwind, explicit capture
truncation and real Arena/Memory forwarding with nested read-with reentry.
All pass. Common passes four tests; feature-enabled Reactor/Takt pass 98 tests
and two compile-fail doctests. An initial native run exposed the canister-only
debug_print call; logging is now Wasm-gated.

## Actual IC result and observer cost

Canonical Wasm
`bfafbf49e729478f86b9e8b74a5f1c6c0be78a9e73e955c387f7e73f2b2ef15e`
passes the typed screen in thirteen rounds. All 52 controller turns are
captured, with zero dropped records. All sixty roots/four children complete;
each canister records sixteen successful workflows and 495 completed visits,
with exact domain counts and retry bytes matching the earlier screen. All
fifteen traffic/allocation/size counters match that count-only screen exactly:
185,548 logical reads / 227,886,886 bytes; 85,186 writes / 35,297,211 bytes;
331,574 raw reads / 245,649,174 bytes; 129,835 raw writes / 35,796,755 bytes;
9,061 allocations / 2,041,642 bytes, 8,733 frees, 14,164 length calls and
twenty-five grown pages. No resize occurs.

The instrumented turn sum is **3,234,312,229 instructions**, versus the earlier
count-only **2,590,803,255**: **643,508,974 / 24.8382% more**. This is material
observer/source perturbation, not an ordinary workload regression or speedup.
There are 1,955,060 new region-transition clock calls, plus the 104 turn boundary
calls present in both designs. The pinned API's 200-instruction Counter0 charge
is consistent with the existing empty entry/exit boundary samples. It explains
391,012,000 instructions, 60.76% of the difference, as observer accounting.
The other 252,496,974 instructions are not isolated: they include extra TLS,
counter/record work, changed memory tracking and the intervening source changes.
No assumed timing correction is subtracted from any category.

An independent IC audit reproduces capture completeness, every exclusive sum,
the expected work vector and all fifteen control traffic counters. All 586
archived source contents equal their hashes and current source; all 604 manifest
pins (586 sources and eighteen outputs) verify. Both artifact and host guards
pass before any report-only edit. There is no whole-call/full Heavy16 trace.

## Where the instrumented turn runs

These exclusive categories sum exactly to the measured turn total. Percentages
describe this instrumented execution; they are not uninstrumented cost shares.

| Exclusive category | Instructions | Share |
| --- | ---: | ---: |
| OutsideProvider, untagged residual | 987,202,877 | 30.52% |
| Logical provider work | 806,738,084 | 24.94% |
| Codec/comparison Visitor self | 385,864,231 | 11.93% |
| Raw Memory read/write/grow | 504,876,990 | 15.61% |
| Execution/Node load/save self | 291,510,253 | 9.01% |
| Encoded snapshot self | 181,561,416 | 5.61% |
| Changed-ownership comparison self | 61,087,242 | 1.89% |
| Runtime::record self | 15,471,136 | 0.48% |

The provider method table is **inclusive and overlapping**, with its self cost
shown separately. In particular, ReadWith includes the Visitor and raw reads.

| Logical operation | Calls | Bytes | Inclusive instructions | Exclusive instructions |
| --- | ---: | ---: | ---: | ---: |
| ReadWith | 142,976 | 179,439,699 | 1,125,640,573 | 437,105,443 |
| Read | 42,572 | 48,447,187 | 290,781,076 | 201,277,411 |
| Write | 85,186 | 35,297,211 | 230,619,605 | 111,167,730 |
| Allocate | 9,061 | 2,041,642 | 60,106,882 | 27,436,491 |
| Free | 8,733 | — | 34,663,281 | 18,278,169 |
| Length | 14,164 | — | 17,673,520 | 11,472,840 |

Read/ReadWith self total **638,382,854** instructions, 19.74% of the observed
turn. This jointly separates provider validation/workspace/copy work from the
385,864,231 Visitor self instructions and 504,876,990 raw instructions. It does
**not** distinguish validation from workspace initialization/copy individually.
Source hypotheses within that self cost are Arena's address/generation/header
and extent checks, its full `[0; 256/1024/4096]` workspace initialization,
Read's additional output copy and large-read-with Vec allocation/zeroing. No
single micro-loop is assigned a measured share by this diagnostic.

Raw read/write self is 504,864,715 instructions; raw Grow adds 12,275. The exact
nonempty `20+n` debit is **290,674,109**, already included. The remainder contains
wrapper/observer work and memory tracking after upstream buffers may already
have been dirtied. It is not a pure page-charge estimate.

Higher-level self costs distinguish NodeSave 141,479,513, ExecutionSave
67,430,806, NodeLoad 60,382,678 and ExecutionLoad 22,217,256 instructions. There
is no separate NativeNodeTempMoves probe. The untagged residual still includes
collection algorithms, context/guard work, encoding, heap allocation, payload
materialization and actual workflow code; it cannot be called pure workflow
compute. Existing Reactor operation counters span other messages too, and are
not all subsets of the captured controller intervals. Its ControllerTurn phase
sum is 3,234,167,929, 144,300 below this outer interval; overlapping phase/body
totals must not be added to the partition.

The next measured question is whether initializing only the actual bounded
Arena read prefix reduces provider work while preserving initialized-slice,
generation, extent and lifetime guarantees. These data motivate that experiment;
they do not prove a Heavy16 gain or authorize relaxing validation. Frame record
batching may move work to final scope flush; a later diagnostic must keep that
flush inside the complete turn interval, as this one does.

## Reproduction and output

Outputs stay in `rrt/tmp/stable-round3/profile/`, outside the worktree. The
exclusive target is `rrt/tmp/perf-round12/const-sha`. Export it and TMPDIR before
sourcing `ver1/tools/env.sh`; that environment enables content/checksum
freshness. Native logs are `native.log` (preserved failure),
`native-final.log` and `native-features.log`. The canonical builder uses
`--features instruction-profile` and deliberately omits the ordinary Wire
reference because this diagnostic query has an additional profile DTO.

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round12/const-sha
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round3/profile/tmp
source ver1/tools/env.sh
cargo test --manifest-path rrts/Cargo.toml --locked --offline -p cdk-rsx-rrts-common --features stable-profile
cargo test --manifest-path rrts/Cargo.toml --locked --offline -p cdk-rsx-rrts-reactor -p cdk-rsx-rrts-takt --features instruction-profile
```

The exact screen command is:

```sh
RRT_PIC_SERVER_URL=http://127.0.0.1:42653 bun rrt/tools/profile-stable-turns.mjs \
  /srv/shared/code/icrustmem/rrt/tmp/stable-round3/worktrees/profile \
  /srv/shared/code/icrustmem/rrt/tmp/stable-round3/profile/build \
  /srv/shared/code/icrustmem/rrt/tmp/stable-round3/profile/screen.json \
  /srv/shared/code/icrustmem/rrt/tmp/store-round2/performance/readwith-profile.json
```

`screen.json` keeps detailed bounded records, final state and compact logs;
`receipt.json` pins commands, identities, source verification and output hashes.
`source-verification.json` records the exact archive/manifest audit. Canonical
build time is 120.9 seconds, excluding its separate verifier-publication stage;
it is not benchmark time. Ordinary builds compile the probes and wrappers out;
their rooted source qualification still changes with diagnostic source edits.
No ordinary-artifact equivalence is claimed, and this diagnostic code is not a
selected application feature.
