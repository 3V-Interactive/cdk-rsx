# Ordinary build paths and iteration cost

Read-only investigation on 2026-10-29, followed by isolated source prototypes.
No Cargo or compiler invocation was made for this investigation. A/B sources,
artifacts and frozen controls were not edited.

## Artifact facts

WABT `wasm-objdump` 1.0.36 and LLVM `llvm-readobj` 19.1.7 both decoded the actual
prepared Data sections. Full outputs, commands and hashes are preserved in
`tool-receipts.json` and the adjacent text files. The derived path inventories
parse the official WABT text, not Wasm binary structures. Every decoded segment
length was checked against the official segment header.

| Ordinary artifact | Baseline | A |
|---|---:|---:|
| Wasm SHA-256 prefix | `6807abf0` | `30570fac` |
| Canonical source commit | `51d416d7` | `ce541501` |
| `debug_artifacts` | false | false |
| `.rodata` bytes | 726,104 | 726,264 |
| Absolute `.rs` paths in `.rodata` | 50 | 50 |
| Bytes occupied by those paths | 6,766 | 6,814 |

Full hashes and all segment/path offsets are in `path-summary.json` and the
per-artifact `*.paths.json`. Each contains 23 SDK-checkout, 16 pinned Rust-source,
7 generated-target, 3 registry and 1 vendored BLAKE3 absolute source paths.
The vendored path is outside the selected SDK checkout.

For example, the first path begins at `.rodata` segment offset 1329 in both:

```text
/srv/shared/code/newstack/playground/tripwire-heavy16-20261029/worktree/cdk-rsx/ver1/crates/cdk-rsx-executor/src/method_registry.rs
/srv/shared/code/newstack/playground/tripwire-round2-20261029/integration/cdk-rsx/ver1/crates/cdk-rsx-executor/src/method_registry.rs
```

Generated workflow filenames also contain the target directory and Cargo output
identity, e.g. `.../rrt-fourcans-canister/ee1b000b8e8722fb/out/relay.rs` versus
`.../rrt-fourcans-canister/ad7f192781cdbaef/out/relay.rs`. Prepared segments are
passive, so their offsets here are segment offsets, not a claim about the linear
memory region charged during execution. More compact or stable paths could move
other constants, but no heap-page reduction is established by this evidence.
Source differences also exist between A and baseline; the 160-byte `.rodata`
difference is not attributed solely to paths.

## Builder and Cargo boundaries

At SDK `58fe22f`, `ver1/tools/build-app.py:431-438` constructs mappings for the
selected SDK, Cargo cache, target and pinned Rust source, but adds them only in
the `debug_artifacts` branch. Both selected ordinary receipts contain no remap
flags. Those existing mappings also omit the separate factory/application and
vendored-source roots. `native_env` clears Rust flags at line 406 and never
receives these mappings, even for a debug-artifact build.

The saved Cargo metadata confirms path-based local package identities change
across worktrees, including `cdk-rsx`, `cdk-rsx-reactor`, `cdk-rsx-wasm` and the
application. This identity resolution runs before Wasm profile/remapping
construction. Rust source-path remapping should not be equated with Cargo
package-ID or cache-key normalization. The compiler documents source remapping
as an output-path transformation, not a promise of cache equivalence.
[Rustc source remapping](https://doc.rust-lang.org/rustc/command-line-arguments.html#--remap-path-prefix-remap-source-paths-in-output).

A's log reports 3m39s for native application compilation, 1m13s for Wasm and
1m09s for the later native verifier build. These are sequential log intervals,
not isolated experiments proving which share of time came from path changes,
LTO, code changes, environment differences or cache misses. Its canonical
builder receipt's 308.15 seconds ends before the outer verifier packaging tail.

Two small source opportunities were isolated:

1. `native_interface` consumes only `.rmeta` and `.rlib`, yet its Cargo build
   currently honors the application's `cdylib` + `rlib` manifest. Release uses
   thin LTO and one codegen unit. An rlib-only native selection can avoid an
   unneeded native shared-library output. Cargo documents a `rustc --crate-type`
   option that overrides the manifest; passing a second rustc flag after `--`
   is not the equivalent API. The pinned CLI still needs a real leased run.
   [Cargo rustc crate-type selection](https://doc.rust-lang.org/cargo/commands/cargo-rustc.html#compilation-options).
2. The canonical builder sets native `CDK_RSX_COMPAT_TOOLING` from its computed
   tooling fingerprint at line 476. `rrt/tools/build.py:93-101` creates a later
   verifier environment without copying that recorded value.
   `cdk-rsx-memory-abi/build.rs:54-60` declares it a rerun trigger and lines 88-97
   hash the supplied value, or `unqualified` when absent, into the compiler
   class. Propagating the exact receipt value keeps the two native builds on
   the same declared tooling input. No measured build-time saving is claimed.

## Isolated prototypes and checks

The source prototypes are outside A/B:

- SDK `28a3e1ab5a56fc9f26d35cb70120cc838159bdc3`, based on combined B SDK
  `cb0505c6a77a00314cfbec804114c20c9fa2fe36`, at `sdk-build`. It adds a defaulted
  `subcommand` argument to the existing JSON-artifact helper; only
  `native_interface` selects `rustc` and `--crate-type rlib`. Features, host,
  profiles, lock/offline choices, descriptor linking and Wasm commands remain
  the existing ones. No remapping change is included.
- Clean independent factory commit
  `3bc2ecd8ea3fcc233de78f5615d08193d4d4e546` contains only the one-line verifier
  tooling-environment propagation. Its patch is `factory-verifier-env.patch`.
- Factory prototype `2d3bb61e` plus `2a32964e` at `build-integration` also
  adapts mocked tests to the SDK rlib-only path. Those test changes require
  SDK `28a3e1a`; they must not accompany a factory-only application to B.

All worktree roots were asserted before edits. `build-integration` uses proper
sparse paths and a proper nested SDK worktree at `28a3e1a`. Python compilation
and `git diff --check` passed. The existing 56 mocked/process-boundary builder
tests passed in 25.385 seconds, with no real compiler. After adding an argv
contract test, all 5 `CargoTests` passed in 0.025 seconds. Logs are preserved.
An initial focused selector named a nonexistent class; that invocation failure
is preserved in `builder-artifact-tests.log`, and the corrected CargoTests run
passed. These checks do not establish pinned Cargo CLI support, actual native
descriptor equality or actual build speed.

## Qualification and follow-up

Keep SDK `28a3e1a` out of runtime B. Although its operational change is native
build selection, `compatibility.py:357-360` explicitly hashes `tools/build-app.py`
into TOOLING, which then enters the compiler class. Therefore an otherwise
identical old/new-builder Wasm is not expected to be byte-identical without an
explicit reviewed qualification of that producer change. Do not waive unknown
identities or reinterpret existing controls. The clean factory-only change does
not edit this SDK tooling closure.

For a future qualified builder experiment, retain matched original workspace,
features, profiles, compiler, ABI/source receipts and a single target owner.
Verify the selected native rlib and descriptor behavior, complete generated Wire
JSON bytes, schema/header exports, canonical preparation and policy inventories.
Compare real cold/warm native times and total build time; record necessary
fingerprint differences separately from operational output. Preserve exact
installed Wasm hashes and run any resulting changed runtime artifact as its own
cohort.

For cheap worktree reuse without changing compiler flags, a dedicated leased
build worktree can retain one physical source path across frozen revisions.
Keep source-content freshness, complete dependency metadata and before/after
snapshot checks. Never swap its sources during a build or reuse a different
revision's descriptor. This is a workflow proposal, not a measured speed claim.

If production remapping is explored later, add complete logical source-root
coverage and deterministic precedence, and record mappings for ordinary builds
as well as diagnostics. Audit `file!` uses in saved/business identities and
remember that `env!(CARGO_MANIFEST_DIR)` values are a separate source of paths.
Adding effective remap flags changes the captured compiler configuration;
qualification, matching-target lifecycle tests and new performance artifacts
are required. No such change is part of round 2.
