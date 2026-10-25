# HRRT ordinary-heap IC build boundary

Read-only build review for `rrt/tmp/hrrt/worktree/hrrt`. The experiment explicitly
uses ordinary heap state and no persistence; its local `AGENTS.md` is the scope.
No build or runtime qualification was performed by this review.

Use the pinned compiler and both Cargo content-freshness controls from
`ver1/tools/env.sh`. Do not invoke `tools/wasm-retain/env.sh` or inherit the
retained target flags: those reserve approximately 1 GiB before application data.
Select an explicit plain wasm64 profile, retaining the intended stack, SIMD,
abort behavior and IC memory maximum without the reserved Store/runtime arenas.

The existing `build-app.py` always calls `cdk-rsx-wasm prepare`. That transformer
rewrites startup/data initialization and installs the retained/EOP profile; it is
the wrong finalizer for this experiment. Compile an ordinary raw cdylib and keep
its normal compiler data and start behavior. Derive a fresh Candid service from
that same application's native endpoint descriptors and exact feature set, then
append only one `icp:public candid:service` custom section. Native
`interface::export::<Args>` is independent of Store; a plain `candid()` helper
can replace the old builder's hardcoded `root::candid()` driver call.

`cdk-rsx-wasm check-candid` can validate this ordinary artifact independently of
the retained transformer: it checks the module and exact metadata plus public
method names/modes. It skips the reserved timer executor's signature because
`prepare` normally checks that. The plain build must validate IC entrypoint
signatures/uniqueness, including this helper, or record that separate obligation
in an actual IC installation gate. No EOP marker, memory-profile section,
bootstrap writes, retained allocator or upgrade hooks should enter this build.

The endpoint macros emit `::cdk_rsx`, so the heap SDK dependency must retain the
crate alias `cdk-rsx` even if its package is `hrrt-sdk`. Reuse one instance of the
existing sys/executor/timers packages, their callback/cleanup paths, ordinary
Candid and query/update executor contexts. The heap SDK removes Store exports and
its borrow lease; the sole Store-specific call setup assertion is
`wasm::assert_store_released`. Codec allocation scopes become ordinary closures;
the ordinary Rust allocator owns all heap allocations and Drops.

There is no exported init macro in the current macros package. A plain
`canister_init` decodes its declared arguments, composes the canister-local
services once, and starts their ordinary scheduler/timer driver. It does not
initialize Store or acquire root memory. Query handlers must remain read-only
with respect to replicated application behavior, and no `RefCell` borrow may
span a call/await or callback reentry. IC trap rollback still restores heap and
allocator changes within a returning update/callback. Reinstall or upgrade loses
this experiment's state intentionally; no KEEP or persisted recovery claim is
made.

The existing whole-entry observer can remain applicable when callback/timer
exports and Counter0 import are unchanged. Verify its usual original-body and
data/table/memory preservation proof on the new artifact; include all normal
allocation, deep clone, serialization and Drop costs. This labels a heap-only
comparison, not a qualified replacement for persistent RSX.
