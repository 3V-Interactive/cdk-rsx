# Source provenance and heap adaptation

HRRT's transport is adapted from this repository's `ver1/crates/cdk-rsx`,
originally at `7bb84623`, itself a source fork of
[dfinity/cdk-rs](https://github.com/dfinity/cdk-rs) under Apache-2.0. The copied
[LICENSE](LICENSE) is retained. Exact upstream package versions, archive hashes
and source commits are in the shared SDK's
[UPSTREAM.json](https://github.com/Neutrinomic/cdk-rsx/blob/2b4884840bb97e8851d8d8a4b4a3203848e83606/ver1/crates/cdk-rsx/UPSTREAM.json).

Retained transport behavior includes modern call construction, cycle/rejection
handling, executor context, trap cleanup, typed endpoints and shared timers.
HRRT removes Store access, retained roots/leases/collections, retained-memory
startup geometry and upgrade restoration. It uses ordinary Rust allocation and
ordinary Wasm initialization. `heap_canister!` installs heap application services;
upgrades are unsupported and discard state, while reinstall starts fresh.

Current controlled internal traffic uses the shared `ic-wire = 0.4.4` facade and
raw endpoint support. Public actor/external participant interfaces retain Candid.
The optional 32 KiB codec locality pool is backed by System, supports ordinary
free/realloc and escaping ownership, and falls back when full. It has no Store,
fixed retained reservation or scope reset. This is separate from historical
Candid header-cache research. Current evidence and unsupported behavior are
recorded in [notes-icwire.md](../../../research/experiments/hrrt/notes-icwire.md); upstream provenance does not
imply endorsement or full production/lifecycle qualification.
