# Controlled native-root memory profiles

Production canisters use one checked target profile with one memory and 481 initial
64-KiB pages. The [memory profiles](../../../../docs/runtime-memory.md#target-memory-profiles)
define the wasm64 default and explicit wasm32 limits. Stack/statics occupy [0, 16 MiB), shared page
metadata begins at 16 MiB, and the protected bootstrap is at 30 MiB. Nyxus and
transient allocation claim free pages on demand; neither has a fixed payload quota.

Install the pinned local toolchain with setup.sh, source the normal tools/env.sh,
and use [the canonical application builder](../../../../docs/building.md). build-apps.sh
builds the current three examples. Removed build.sh/smoke.sh and memory-demo
instructions belong to historical evidence, not the current workflow.

The final transformer infers the module's width and validates its IC signatures, memory geometry, data
segments and public/raw Wire inventory. It requires defined init/pre/post hooks
and the internal allocation-free catalog-admission hook. There is no unguarded
or identical-artifact startup alternative.

On KEEP, fixed bootstrap/provider checks and clean-marker verification/consumption
precede every Rust call and static reset. New passive statics are replayed; the
compiled source catalog is admitted before retained pointers are opened. The
root converts explicitly, binds services and publishes the target after success.
The IC supplies rollback; current upgrades require full business/transport drain
and registered old-code transient teardown. KEEP preserves bytes, not arbitrary
Rust futures, globals or vtables.

Raw page instrumentation remains an independent calibration tool. Use PocketIC
server tracing for production artifacts. See [runtime memory](../../../../docs/runtime-memory.md),
[the whitepaper](../../crates/cdk-rsx-store/docs/architecture.md) and [verification](../../../../docs/sdk-testing.md).
