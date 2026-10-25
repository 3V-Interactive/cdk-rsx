This isolated candidate matches the qualified Motoko scheduler's deadline and
immediate timer coalescing policy. The source is the archived Reactor
`Scheduler.mo` lines 275–280, SHA-256
`d9647246c513e7c333df9afb372df9e04eba56eb18de30b50a6e82d5cd7d000c`,
from commit `5532e0cc2c8a794789a73527ef618e3446c6b2f5`.

After a deadline fires, Rust clears its expired registration and preserves the
active serial-continuation guard. If an immediate callback already owns the next
pump, the deadline callback refreshes due readiness in a read-only actor frame
and arms the resulting plan. Otherwise it pumps normally. Refresh also publishes
pending changes and computes the next future deadline; the callback does not
simply skip work. The immediate-token borrow ends before refresh, rearm or await.
Serial continuations, ControllerReset trap cleanup and shutdown are unchanged.

The native scheduler test checks that refresh reconciles a newly due driver with
already-ready work, leaves execution to the existing immediate owner, and retains
the next future wake. Actual timer ordering, callback recovery, KEEP and matched
Heavy16 are separate artifact gates. All 47 Reactor/Fourcans native behavior and
negative documentation checks pass with 650 source inputs unchanged during the
run. Raw logs and the compact receipt are in
`rrt/tmp/perf-round12/store-access/timer-coalescing/`, outside this worktree.
No improvement is assumed from source alone.
