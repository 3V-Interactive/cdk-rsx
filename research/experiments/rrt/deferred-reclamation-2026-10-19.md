# Deferred physical reclamation: implementation and qualification

Both actual IC gates pass at source `9f6adc153666df385874a695ed11f7589d4a6856`
(base `acb1971c`, implementation `6423f5a9`, fixture syntax `a88058e2`, pinned-server
tooling `9f6adc15`). The kernel format remains 14; no compatibility path or
persisted scheduler was added. This packet qualifies reclamation and controller
recovery, not PageLog or complete Heavy16 performance.

`Actor::update` and `Module::update` no longer run `reclaim_step(8)` before business
work. [Store](../../ver1/crates/cdk-rsx-store/src/storage.rs) maintains one transient
actor-debt bit at `Write::change_retired_head`, including finalization, and seeds
it on open. Logical detach still finishes synchronously. The generated
[root hooks](../../ver1/crates/cdk-rsx-macros/src/root.rs) notify only after releasing
the actor borrow and Store loan. Unchanged no-debt updates perform no queue IO,
timer allocation or IC scheduling.

[Default maintenance](../../ver1/crates/cdk-rsx/src/maintenance.rs) runs one bounded
128-unit scope per timer callback, then stops idle or coalesces a continuation.
Descendants queued at finalization can require another scope even with unused
budget. A captured guard exists before first poll; terminal task failure retries
at 1–60 seconds. Existing timer-service reject codes 2/6 requeue the original
task directly. Cancelling removes the task and invalidates its guard; one stale
shared global-timer entry may still fire without running it. Installation,
opening and conversion continue to drain their root queue synchronously.

Fourcans registers a Maintenance driver before `set_reclaim_waker`; readiness
uses cached `root::reclaim_pending()`. Its shared Reactor turns may run multiple
fresh scopes. [Controller recovery](../crates/cdk-rsx-reactor/src/ic.rs) captures
generation ownership before polling and clears only its own restored wake or
continuation; retry is 10 ms–1 s. Destruction does not poll arbitrary readiness.

| Gate | Result |
|---|---|
| SDK/Store/Collections/macros/timers native | 983 tests, 135 target results, zero failures |
| Full normal RRT native workspace | 221 tests, 67 target results, including five wake-generation cases |
| Recursive fixture V1/V2 native and host compile | 27 tests, six target results; host runner check passes |
| Default actor, no intervening business/reclaim updates | Initial detach drains in two idle ticks; 40-document subtree in three |
| Late detach trap | Saved stable graph and cached pending flag restore; child remains reachable |
| Deliberately held debt | Pending after 20 idle rounds; changed-binary KEEP drains saved queue and preserves shared document alias |
| Actual Reactor first-poll trap/reject callback | Two fault-log records; original 19-byte outbox survives, delivers once, controller returns idle using only time/ticks/queries |
| Existing Reactor lifecycle gate | Parallel callback isolation, exact retry bytes, shared delivery, large-frame rejection, consumption/rollback and KEEP cases pass |

The default timer's failure/backoff path has native rollback/terminal-drop tests;
it was not separately fault-injected on the IC. The actual first-poll failure
gate exercises the shared Reactor producer and timer terminal callback. Queue
completion in the ordinary fixture is observed through cached readiness;
native tests verify exact resource and allocation counts. Full Heavy16 must
include empty Store debt and callback completion in its measured tail.

Authoritative [IC receipt](../../research/experiments/2026-10-19-deferred-reclamation/ic-receipt.json)
SHA-256 is `f00eb2da3590a55394aa8aa430a0e3c09e303149aa31c0e9390873aa3b1a1f80`.
It records clean source before/after, commands, all result hashes and reaping of
the owned server. Server SHA-256 is
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`
(`pocket-ic-server 16.1.0`). [Native receipt](../../research/experiments/2026-10-19-deferred-reclamation/native-receipt.json)
contains exact commands/log hashes. [Recursive results](../../research/experiments/2026-10-19-deferred-reclamation/recursive-results.json)
SHA-256: `8203b6042e9875c2de0cf876176265b456179c47f22bef3e22e2c56169882c27`.
[Reactor results](../../research/experiments/2026-10-19-deferred-reclamation/reactor-results.json)
SHA-256: `25b7c6df13fa26d6764b3c8e9d3b6b0737fb45275d7ec33c38f42b2ec4a6bf28`.

Reproduction uses the pinned compiler/content cache and an exclusive target
lease. Canonical guests were built with `run-standalone.sh --build-only
--recursive-only <output>/recursive` and `rrt/tests/reactor-ic/build.py --output
<output>/reactor`. The [owned-server runner](../../research/experiments/2026-10-19-deferred-reclamation/run-gates.py)
executes both frozen pairs. Build receipts pin each artifact and source manifest;
all outputs live outside the sparse source worktree. The initial fixture runtime
expression and stale 16.0-version preflight failures remain in this output
directory; both final pairs were refreshed after those fixes.
