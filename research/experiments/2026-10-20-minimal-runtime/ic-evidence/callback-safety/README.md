# Scoped native callback recovery

The new scoped runtime passes **11 actual-IC gates**, repeated against the same
canonical wasm64 artifact. A read-only IC log collector additionally proves that
the intended real acknowledgement/native/handler callback trap branches executed.
These are SDK `call_on_cleanup` paths, not manually invoked ingress mappers.

The fixture is `prototype/bench/callback-probe`; the existing `build.py` selects
it with `--app callback-probe`. Its root composes the observer, Reactor transport
and runtime, and typed Takt workflow/runtime through accounted child slots. It
uses the ordinary production `srrt_reactor::ic::start` and
`srrt_takt::driver::attach`. Fault controls and observations are isolated fixture
endpoints; the benchmark endpoints, limits, byte contracts and application code
are unchanged. No runtime fix or workaround was required.

The [actual result](actual-ic.json), [trap log assertions](callback-trap-logs.json)
and [receipt](receipt.json) preserve the exact tested boundaries:

| Gate | Observation |
| --- | --- |
| Real rejected Reactor exchange | Original saved packet retried byte for byte, including sequence/origin; receiver dispatched once. |
| Trap on a real Reactor acknowledgement | Sentinel write rolled back; `ExchangeGuard::drop(None)` cleanup opened a fresh frame, committed one recovery observation and released both physical callback units. |
| Pending transport KEEP | Rejected without changing the complete saved fixture snapshot; later original retry drained without duplicate routing. |
| Held native response KEEP | Rejected while the real native callback was live; exact Calling key, request, attempt and wake/deadline stayed unchanged. |
| Native reply mapper trap | IC log contains the exact injected mapper trap once. Sentinel stayed zero; original visit became uncertain `Blocked(Unknown)` with unchanged request/key/attempt; logical and physical counts returned to zero. |
| Capacity one after native cleanup | A separate real native operation acquired and released the sole physical slot while the original uncertain request stayed unchanged and was never resent. |
| Explicit reconciliation and KEEP | Resolved the original operation, drained, then preserved the complete state across KEEP. No deletion, refreshed identity or replacement effect was used. |
| Handler future trap | Real awaited handler callback trapped; the owned future's recovery Drop committed one observation in a fresh frame; finalization reported Unknown and released physical lifetime. |
| Early handler sink | Logical work finished with `Succeeded(104)` while physical count stayed one. Pending KEEP rejected. Later callback trap preserved that result and released only physical lifetime. |
| Normal handler return without sink | Finalizer reported Unknown and released physical count, without a trap-recovery observation. |
| Final drained KEEP | Preserved state after both cleanup paths and accepted a fresh real native operation after service rebind. |

Fault disarming happens in a later committed control update. It is never hidden
inside a callback that will roll back. Reactor retries occur through later normal
timer/turn scheduling; cleanup itself makes no new outgoing call.

Source `1b56b72657e81644183f1004b619eabbbd4fbd6e` was frozen during the
56.10-second canonical serial native-interface/wasm64/typed-root-transform build.
The build rechecked **659 source pins**, complete locked offline metadata, pinned
compiler/std build and generated Wire. Final Wasm SHA-256:
`668f69dd2beba250e1a23bf4a202d7d0da0ef8fe4b6104cde3cbb51c0ed98638`.
Compressed source pins, manifest and build log are alongside this report. The
exact source archive and immutable artifacts remain outside the worktree at the
paths recorded in the receipt (source archive is 1.42 MB).

The fixture branches from `2295d359`. Comparing that source to the integrated
`eb8ca683` shows byte-identical production Store, Arena, ABI, CDK, Executor,
Timers, Reactor and Takt runtime files. The sole library delta is one generated
Reactor receiver signature in `srrt-takt-generator/src/emit.rs`; this hand-defined
fixture does not use the generator. This supports the callback machinery in that
integration; its root composition and complete workload have separate gates.

Both runs used owned instances (44 and 45) on the already pinned server at
`http://127.0.0.1:42653`, binary SHA-256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Only those instances were deleted. The second run used the unchanged artifact
and unchanged source-pinned original runner, with
`callback-safety-logs.mjs` adding only read-only IC management log queries. The
collected logs assert **one Reactor trap, one native mapper trap and two handler
traps**, closing the ambiguity between an injected mapper trap and an ordinary
transport rejection. Native slot recovery is established by those logs plus
the retained snapshots and capacity-one reuse, not by a new native counter.

Independent read-only review passed: all 670 referenced input/output records
verify, all 659 source pins match the frozen Git blobs, runner/collector hashes
match their receipts, and IC backtraces identify each real awaited trap branch.

This is a same-catalog, fully drained KEEP recovery gate. Changed-layout/nested
conversion, arbitrary callback combinations, cancellation/timeouts, cross-subnet
failure timing and complete application/performance qualification remain separate.

Reproduce with an exclusively leased target, then run an owned instance:

```sh
source ver1/tools/env.sh
python3 research/experiments/2026-10-20-minimal-runtime/build.py \
  --app callback-probe --jobs 16 \
  --native-target /leased/target --wasm-target /leased/target \
  --output /srv/shared/code/icrustmem/rrt/tmp/perf-round12/minimal-upgrades/callback-build1 \
  --pocket-ic /pinned/pocket-ic
node research/experiments/2026-10-20-minimal-runtime/callback-safety-logs.mjs \
  /artifact/directory /fresh/output/directory /srv/shared/code/icrustmem
```
