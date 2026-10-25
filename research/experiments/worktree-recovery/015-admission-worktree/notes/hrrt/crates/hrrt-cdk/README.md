# HRRT heap transport SDK

Experiment-only fork of `ver1/crates/cdk-rsx` at `7bb84623`. Retains the
ordinary Candid wire, endpoint macros, calls, callbacks, guards and executor.
Uses Rust's ordinary heap allocator. Removes Store, its platform dependency,
lease, retained startup, root macro and upgrade machinery. `heap_canister!`
constructs an ordinary TLS application on install and exports the same native
endpoint descriptors for generated Candid metadata. State intentionally does
not survive replacement of the Wasm.

No change to the production SDK. Reuses the original executor, sys, timers and
endpoint macros as path dependencies; there is one async executor and timer
instance. See `UPSTREAM.md` and `LICENSE` for the copied SDK's provenance.
