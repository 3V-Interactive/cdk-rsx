# SDK integrity review, 2026-12-01

The public `main` and the commit behind `v0.1.0` were
`7b3bfc28bee6e5ced52ba797cce7c189a5517f8a`. The five commits between PR 7's
merge at `97d9fc2fc` and the tag changed package metadata, release tooling,
and guides. SDK Rust implementation files match the PR 7 merge. The pending
Rust CLI and portability work was reviewed separately at
`bc769c80bacbf0f024f56980546462047526626b`. That snapshot included the
working tree's documentation changes.

## Contracts checked

- Store owns one typed tree of private memories. Nyxus retains native
  allocator-backed values. Hylix keeps encoded stable records behind
  retained descriptors. Minima gives collections explicit stable blocks and
  shares the stable memory authority when composed with Hylix. Ashroot
  integrates the row, index, relationship, and engine contracts through
  owner-local conversions. [Engine guide](../../../../docs/engines.md) ·
  [Store upgrades](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
- The prepared Wasm validates the bootstrap and the saved catalog before
  opening pointers. KEEP also checks old-image shutdown and physical callback
  quiescence. Reactor can retain exact accepted replies for their waiting
  Takt executions under the joint checkpoint. Rechain keeps its history
  commitment, reader contracts and archive routing separate from transport
  and workflow state. [Installed admission](../../../../docs/evolution.md#what-the-installed-upgrade-checks) ·
  [Workflow evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md) ·
  [History evolution](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md)
- The native descriptor and the prepared Wasm agree on bounded public
  IC Wire. Tripwire is an explicit experimental transport with its own
  exact peer contracts. The release builder and its receipts also pin the
  compiler, tool recipe and relevant source inputs. A package, build-host
  compiler, or recipe change can conservatively change KEEP admission even
  if a canister's Rust behavior is unchanged. [Method entry](../../../../docs/initpath.md) ·
  [Qualification](../../../../docs/compatibility.md)

## Regressions fixed

- Debug source snapshots now include registry dependency files under
  `CARGO_HOME`. Directory-vendor tests hid the omission. Relative
  `CARGO_TARGET_DIR` is resolved from the CLI invocation directory before
  Cargo changes to the app directory. [Build snapshots](../../../../cdk-rsx/crates/cdk-rsx-cli/src/build.rs) ·
  [Cargo environment](../../../../cdk-rsx/crates/cdk-rsx-cli/src/cargo.rs)
- Takt's host tool selects the generator using Cargo's host-filtered graph.
  A test app with different Unix and Windows generator versions reproduced
  the old ambiguous selection and selected the Unix version after the
  fix. Ordinary build provenance still uses the full Cargo graph.
  [Takt commands](../../../../cdk-rsx/crates/cdk-rsx-cli/src/takt.rs)
- Local PocketIC sessions forward an explicit `POCKET_IC_LIBRARY_PATH`.
  The RRT benchmark wrapper uses the pinned loader configuration. The
  dispatch runner now records the selected binary's SHA-256. Before this
  fix, it completed its five lifecycle checks and failed when writing the
  result using an obsolete variable. [Session helper](../../../../tests/pocketic/session.mjs) ·
  [Dispatch rehearsal](../../../../tests/pocketic/dispatch/pause-lifecycle.mjs)
- The Rust Wasm tool now generates JavaScript for both the CLI and the
  checkout Python builder. The v0.1.0 Python output matched all nine generic
  and app-specific Wire files, as well as the verified Node identities.
  Historical benchmark comparisons use the selected revision's exporter.
  [Wire emitter](../../../../cdk-rsx/crates/cdk-rsx-wasm/src/wire_runtime.rs)

The current checkout's CLI package rehearsal uses staged archives with
working versions. The tagged Wasm and Wire packages at 0.1.0 lack APIs used by
the current CLI. A coordinated release needs fresh versions for the changed
packages and a registry-backed install check. Retain the exact CLI used for
an app's supported baseline if KEEP admission must stay reproducible.

## Installed controls

The tagged release passed the installed SDK examples and Chat lifecycle.
The benchmark-pin dispatch run refused the stock PocketIC executable at
its input check, then passed all five checks with the required binary.
The corrected host script at `1e18a38b7c4770de67cb172af347143e99d78cf2`
passed all five checks with both the benchmark and stock consumer binaries.
Each report records the selected SHA-256.

A CARGO_HOME registry-backed debug build included
`ic-wire-0.34.0/src/lib.rs` in its verified source archive. The same build
resolved a relative target directory beside the CLI caller, even with the
app manifest in a different directory. The prepared artifact SHA-256 was
`486c17be9d27793b14529ce3c4047ea02bdd8706caab42d24f2200eb839f07bc`.

The initial pending-tree run selected 187 static, tooling, host, native,
authoring, and integration tasks. It passed 185, including the RRT workload
correctness suite. Dispatch required the reference binary and the corrected
report writer above. Timer recovery uses profiler trace endpoints absent
from stock PocketIC. The stock run was stopped and all ten timer-recovery
tests passed on the profiling-enabled reference. The reference executable
SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The final sources passed all 72 proof-admission audits. These check sources
and premises. Solver proofs were outside this run. An explicit Wasm32 CLI
build of Quickstart retained two records through same-image KEEP and
accepted a new write. The prepared Wasm32 SHA-256 was
`1b02d4e4eb13f03ede5b186c67788424beac6fb63870c3be21e8e1ee552c5da7`.

The final snapshot at `1e18a38b7c4770de67cb172af347143e99d78cf2` passed
all 33 selected static, tooling, native tool, host, and lifecycle tasks.
Installed scenarios included dispatch, Takt side-by-side, Rechain
evolution, and Chat with queued replies, deadline and rollback controls.
The same snapshot passed the Linux x86-64 Cargo rehearsal with 36 verified
archives, covering Quickstart and the packaged Ashroot, Takt, and Rechain
apps. Its release input receipt SHA-256 was
`824b091ae7870c2d4a8f44778c9eaaf11de01b6daa872be16419ae937b069edd`.

## CLI reuse follow-up

The Linux replay at `4b7925a5312fcd02dee2f6b2dbdc230dc5d72273`
passed Quickstart, Takt, Rechain, and both Ashroot scenarios using
36 staged archives. The release input receipt SHA-256 was
`c4b2865f0cc04246725a7364a6a08e445401e55bb50e62ca226e33efe23db188`.
Quickstart retained 143 and accepted a write to 145 through the shared
runner. Rust preflight refused an altered policy sidecar and accepted the
restored publication. A separate cold-cache test fetched the requested
optional package before skill selection and preserved the original lockfile.
