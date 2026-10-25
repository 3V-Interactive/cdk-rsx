# Source provenance and intentional changes

cdk-rsx is a source fork of [dfinity/cdk-rs](https://github.com/dfinity/cdk-rs),
under Apache-2.0. Each copied crate retains its LICENSE. Exact published versions,
archive SHA-256 hashes and source commits are recorded in [UPSTREAM.json](UPSTREAM.json).
The fork does not depend on the original runtime crates.

| Original package | Version | Local package |
| --- | --- | --- |
| ic-cdk | 0.20.3 | cdk-rsx |
| ic-cdk-macros | 0.20.3 | cdk-rsx-macros |
| ic-cdk-executor | 2.0.0 | cdk-rsx-executor |
| ic0 | 1.2.0 | cdk-rsx-sys |
| ic-cdk-timers | 1.0.0 | cdk-rsx-timers |
| ic-cdk-management-canister | 0.3.0 | cdk-rsx-management |

Retained: modern call construction, rejection/cycle handling, executor context
and trap cleanup semantics, typed endpoints, timers and management helpers.

Removed: old stable/save/restore APIs and public raw stable
bindings, the legacy executor adapter, independent init/pre/post hook attributes,
macro crate-name compatibility override and Candid runtime extraction methods.

Added: Store host and root marker, bounded Candid transport, controlled wasm64
build profile, callback/task upgrade gate, synchronous Store access closures, timer
runtime reconstruction, retained-memory management upgrade mode, and regression
fixes for timer cleanup/context release and cancellation during invocation.
Startup-bound service graphs and typed read/write views replace the per-access
root wrapper. Query classification covers guards and task/waker destruction,
without changing executor scheduling or callback ownership. Shared write scopes
finalize persistent attachments; rollback is supplied solely by the IC.
SDK Candid paths select compact runtime allocation with general-heap fallback;
pointer-origin release preserves ordinary lifetimes across calls and suspension.
The Candid wire format and decoder limits are unchanged. This allocation policy
is separate from the isolated research header-cache implementation.
The standalone icrustmem-canister host was removed rather than retained as an alias.
Canister builds support only wasm64. System imports, startup operands and retained
geometry use one controlled profile; stable64 offsets remain 64-bit. The temporary
wasm32 experiment and its target-selection machinery have been removed. Saved
ABI and geometry checks still reject incompatible retained images.

The source API is intentionally not drop-in compatible. Current tests and scope
are in [verification](../../docs/verification.md); research and decisions are in
[the fork report](../../../research/cdk-rsx-fork.md). License provenance does not
imply endorsement by the original authors or complete runtime qualification.
