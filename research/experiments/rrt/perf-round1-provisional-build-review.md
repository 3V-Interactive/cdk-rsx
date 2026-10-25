# Provisional build-screen: independent review

Read-only review on 2026-10-19 of SDK tooling `f98de7d6` and its guard correction
`80ffa3f2`, in the `sdk-inline` worktree. This reviewed source and archived
evidence; it ran no builds or behavior tests and changed no SDK source.

## Finding and correction

The original `FrozenInterface._verify_files` combined control and source hash
maps with `{**self.control_hashes, **self.inputs}`. If a recorded source input
resolved to a control artifact, its digest replaced the required control digest.
A changed control DID could therefore pass with its refreshed digest in
`inputs`, while the original canonical marker still matched the original
`control.hashes`. This did not produce a canonical screen completion marker,
but it broke the promised consistency check of the canonical control set.

Reported this to the SDK lane and root before integration. SDK correction
`80ffa3f2` checks both maps independently. Its focused regression changes the
control DID, refreshes only an overlapping source-input digest and requires
rejection. Source review confirms the correction closes the masking path.
The SDK lane reports all 11 research tests passing; this review did not rerun
them. The actual tiny-Wasm archive remains explicitly tied to the original
tooling revision, without claiming a new build for this guard-only correction.

## Canonical and publication boundaries

The [canonical builder](../../ver1/tools/build-app.py) CLI accepts no frozen
interface or screen flag. Its default path still builds the application's native
rlib in its original workspace, links the temporary `root::candid()` driver,
runs it, and checks the resolved native/Wasm feature lists. The moved
`native_interface` helper preserves those inputs and operations. Native TMPDIR
comes from the same environment value as before the extraction.

The [research entry](../../ver1/research/experiments/provisional-interface/build-screen.py)
requires a frozen manifest, source root and locked Cargo build. It requires all
six canonical control artifacts plus their matching canonical marker and rejects
a provisional `candid_source` receipt as a future control. Package/library,
feature options, resolved Wasm features, required Cargo manifests/lockfile and
three interface emitters are checked. Recorded hashes are checked before work,
after compilation and before publication. Output cannot be the control directory.

Both paths use the same destination lock and invalidate both `SHA256SUMS` and
`SCREEN_SHA256SUMS` before compilation. Six files move from same-filesystem
staging, then only the matching completion marker is published, last. Failed
post-build guards leave neither completion marker. A preflight rejection leaves
the prior artifact set unchanged. Consumers still need the matching marker and
receipt under the documented lock/snapshot discipline.

The screen receipt identifies its frozen DID and provisional qualification;
it cannot emit the canonical marker through this entry. It retains ordinary
Wasm compilation, contract checks, transformation, inspection and Candid/export
checking. There is no descriptor-only Rust cfg or weakened validation branch.
No additional publication or canonical-path issue was found after the correction.

## Evidence and remaining assumption

Independently verified the [proof archive](../../ver1/research/experiments/provisional-interface/proof.tar.gz)
SHA-256, exact 44-file inventory and every file hash/length against its receipt,
without extracting or rebuilding it. Archived canonical/screen Wasm, DID,
memory, inspection and toolchain bytes are equal. Their completion marker names
are distinct. The screen log contains the native Wasm-tool build and ordinary
Wasm application build, with no native application build or descriptor driver;
the rejection logs identify changed endpoint source and feature selection.

The reviewed file list is a manual completeness assumption. It must cover DTOs,
constructors, transitive local serializer/types and generated/build inputs;
the minimum required files or Cargo lockfile cannot infer that closure. Export
names/modes do not prove Candid argument/result types. The documentation makes
this limit explicit, requires fresh canonical DID equality and behavior/lifecycle
qualification for a selected candidate, and does not treat a screen as deployable
qualification. Tiny cold-canonical versus warm-screen timings remain unmatched
build timings, with no runtime performance claim.
