# Motoko timer and Reactor continuation check

Read-only source review, 2026-10-20. The current Motoko Reactor starts work with
Timer0 and continues budget-exhausted runnable work through serial self-calls.
It does not replace each full turn with a new Timer0 registration.

Reactor is clean at `5532e0cc2c8a794789a73527ef618e3446c6b2f5`.
In `/srv/shared/code/reactor/src/Scheduler.mo`:

- `armImmediate`, lines 241–250, coalesces wakes into one Timer0 job. The job
  clears its registration and uses `await* pump()` for local composition.
- `arm`, lines 252–281, suppresses immediate timers while `continuing` is true.
  It separately maintains the earliest future deadline timer.
- `runTurn`, lines 327–330, returns `full` when runnable work remains and the
  current execution counter has reached the configured budget.
- `pump`, lines 332–350, runs the first turn locally. While full, it evaluates
  `full := await async { ... await* runTurn() }`, then awaits the response before
  starting another continuation. On completion/rejection it clears `continuing`
  and rearms according to readiness.

The ordinary `async` block is a real IC self-call even though there is no
handwritten public actor endpoint in this code. Compiler checkout
`/srv/shared/code/motoko_experiments/motoko_sha`, HEAD
`9f6ebeedc547e389a0529b4c91442e46b88fcbe0`, establishes the lowering:

- `src/ir_passes/async.ml:292–313`: ordinary `async`/Fut creates `SelfCallE`.
- `src/ir_passes/async.ml:286–289,315–326`: `await*`/`async*` apply local
  continuation functions instead.
- `src/codegen/compile.ml:13551–13575,10435–10445,10373–10397`: self-call
  lowering targets the generated async endpoint through `call_new` and
  `call_perform`, with reply/reject handling.

The default timer implementation itself also uses ordinary-async boundaries:
Core `Timer.mo:46–47` forwards to the primitive; compiler
`src/lowering/desugar.ml:948–954` invokes the ordinary-async timer helper in
`src/prelude/internals.mo:520`, which invokes ordinary-async timer jobs at
lines 606–609. Replacing Reactor continuations with Timer0 would therefore not
remove all internal self-calls. These are source-inferred boundaries, not newly
measured callback counts or a claim of identical Rust/Motoko costs.

The continuation is not new to the October 20 ingress optimization: the same
`await async` pump appears in the initial Reactor scheduler commit
`35b7c456535627ad5898c8054eacf3fc17744af4` (October 10). Also, `immediateArms`
increments for both actual immediate timer registrations and self-call
continuations; it must not be interpreted as a timer-registration count.

RSX main's `ControllerReset::pump` in `rrt/crates/cdk-rsx-reactor/src/ic.rs`
follows the same overall pattern using an explicit guarded `reactor_turn`
endpoint. Its timer implementation and future polling have separate costs and
message ordering; see [the earlier runtime review](behavior-review/async-runtime.md).
Ending each turn and rearming Timer0 is a distinct experiment, not the currently
checked Motoko implementation. No scheduler code or runtime settings changed.

Compiler checkout has unrelated working-tree RTS/plugin edits; the inspected
codegen diff does not change async/timer/self-call lowering, and the other named
compiler files are unchanged. Core Timer's checkout is clean at
`d2e7b51eba78e54be784a1ee8a5d5e47fe6848f2`. Muck was attempted, but its installed
binary names an unavailable Nix loader and cannot execute. This conclusion uses
direct source/history inspection and an independent compiler review, not a
successful Muck analysis. No builds, new benchmarks or neighboring writes.
