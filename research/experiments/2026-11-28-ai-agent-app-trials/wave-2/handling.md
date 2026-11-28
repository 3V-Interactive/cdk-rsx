# Wave 2 issue triage

The local checks isolate a PocketIC startup failure and a native Rust code
generation failure. The installed app tests in the wave overview retain their
original results. [Wave 2 results](overview.md)

## PocketIC state path

With the pinned PocketIC 16.1.0 executable, a fresh 68-byte private temporary
directory admitted a single application subnet and removed the instance after
the test. A second launch used a 129-byte private directory under a nested
result path. It published its HTTP port, but instance creation timed out
within the 7.5-second control and `GET /instances` still returned `[]`.
The stderr capture showed a Unix-socket bind panic at
`rs/http_endpoints/async_utils/src/unix.rs:23:52` with
`path must be shorter than SUN_LEN`. Both controls exercised instance
startup only.
The same binary, with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`,
was also tested independently through the shared Node session helper. Its
short state root succeeded and its deep state root reproduced the panic.
Both controls cleaned up their private processes and state.

The shared helper assigns the instance directory to the child's `TMPDIR`,
`TMP`, and `TEMP`. Its startup deadline covers the port file. Instance
creation is a later request. The local IC source at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` shows the named Unix listener in
the same source file. The executable's captured stderr establishes the
failure for the tested binary.
[Shared session](../../../../tests/pocketic/session.mjs) ·
[Explorer reproduction](xx12-component-dependency-explorer.md) ·
[Short state path setting](../../../../benches/rrt/README.md)

Use the shared short state root for local runs and keep detailed result
directories separate. Preserve `RRT_PIC_STATE_DIR` for explicit overrides.
The packaged Quickstart runner supplies an output-derived state directory.
It can use the shared default. In the owned-server failure path, report
the failed phase, temporary directory, bounded stderr, and original cause.
Extend the existing session test to check cleanup and the diagnostic.
The six existing session and strict-tick tests passed unchanged.
[Quickstart host runner](../../../../tests/pocketic/packaged-quickstart.mjs) ·
[Session tests](../../../../tests/pocketic/session.test.mjs)

## Minima tuple code generation

Reconstructed the civic directory's tuple-valued
`FrozenSortedMap<(u16, u16, u32), (u8, [u8; 48], u32)>` in a private copy
with a direct descriptor. It used SDK tree
`693b4c89854bbdd94b365b7a4d92c468763bab36` from unified commit
`3909f1346a7d993ce1e56310e4844d0ae5dfdb84` and pinned
`nightly-2026-10-15` (`7df81381d027710708209f36b98d11b1c88f8d2e`).
Native `cargo check --release --lib` passed. Native
`cargo build --release --lib --target x86_64-unknown-linux-gnu --locked --offline` failed
with the same duplicate `core::ptr::drop_glue` symbol during code generation.
The same build failed with `CARGO_PROFILE_RELEASE_LTO=off`. These commands
ran independently of the canonical builder's Wire descriptor driver.

A 47-byte tuple still failed, as did a tuple containing `FixedBytes<48>`.
The named `fixed_record!` value passed even with a raw `[u8; 48]` field.
A standalone Minima map without the app's Store root also compiled with the
original tuple and exercised build, replace, retire and drop. Use a named
record in the directory. Reduce from the failing app's Store context and
compare pinned and candidate compilers before changing the SDK or classifying
the issue as an upstream compiler bug.
[Directory report](xx11-civic-services-directory.md) ·
[Fixed records](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/docs/guide.md#fixed-records-and-physical-ownership)

## Wire and graph diagnostics

Keep the app's Wire byte ceiling and qualify allocation, visited-node and
depth limits with actual maximum legal frames. The procurement prototype
has native controls for the in-cap allocation and node failures. The request
path currently discards the codec error. Surface just the bounded limit
category through a cold error path and retain generic malformed-frame
diagnostics. Use the root-authoring probe for installed byte-cap, visitor-limit,
and malformed-frame checks. Leave constructor tuple and endpoint option
spelling in the creation examples and compile diagnostics.
[Procurement findings](xx7-sealed-procurement.md#authoring-and-skill-feedback) ·
[Wasm request handling](../../../../cdk-rsx/crates/cdk-rsx/src/wasm.rs) ·
[Root-authoring probe](../../../../tests/canisters/root-authoring-probe/README.md)

Both persisted Minima cursors use the same stale check before opening the
provider. Give the graph cursor API a typed stale result when the caller needs
to distinguish an expected revision change from a provider fault. Keep the
typed error at the cursor boundary. The application can return a Wire refusal
for stale and let a provider fault trap for rollback. Update the existing
cursor tests and qualify the changed source policy on supported KEEP paths.
The prototype can use a fresh local install.
[Graph cursor implementation](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/graph/algorithms.rs) ·
[Cursor tests](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/tests/graph_algorithms.rs)
