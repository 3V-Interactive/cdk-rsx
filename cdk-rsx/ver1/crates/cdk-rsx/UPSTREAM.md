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

Added: bounded Wire transport, the controlled wasm64 build profile, checked
typed-root lifecycle hooks, callback/task upgrade gates, and explicit teardown of
SDK registrations and application transient roots. The SDK owns the default
transient allocator; persistent native containers use an explicit retained
allocator. Store's module scopes own access and attachment finalization. The IC
supplies rollback; the SDK has no local journal or alternate persistence host.
Modern call construction, executor scheduling and callback cleanup retain their
upstream behavior. Timer cleanup and cancellation during invocation have focused
regression tests. Fixed external management protocols use their separate codec.
System imports, startup operands and retained geometry use the selected
[controlled target profile](../../../../docs/runtime-memory.md#target-memory-profiles);
stable64 offsets remain 64-bit. Saved
compiler, allocator, physical layout and semantic catalogs reject incompatible
retained images before typed pointers are interpreted. Old code must drain and
tear down its transient service graph before a KEEP upgrade. Undeclared owning
statics, retained code pointers and arbitrary retained interior mutability are
outside the admitted application contract. Hylix now supplies stable records and
collections alongside Nyxus; see [engines](../../../../docs/engines.md) for current
support and [status](../../../../docs/status.md) for remaining gaps. The default
business-drain policy has a narrow native RRT opt-in documented in
[upgrades](../cdk-rsx-store/docs/upgrades.md).

The source API is intentionally not drop-in compatible. Current tests and scope
are in [verification](../../../../docs/sdk-testing.md). License provenance does not imply
endorsement by the original authors or complete runtime qualification.
