# Qualifying persistence-compatible builds

A persistence contract describes representation and meaning, not the executable's
source identity. A new compiler, macro or SDK optimization can preserve that
contract. The qualification tool approves an exact implementation fingerprint
under an existing contract after review and tests of the actual artifacts.
It does not translate bytes or make incompatible layouts compatible.
For choosing when an app starts preserving releases and which contracts
a release changes, see [application evolution](evolution.md).

The current approved index is empty. Flattening the SDK changed its source-policy
scope from `sdk/ver1/crates` to `sdk/crates`; earlier approvals do not qualify
the relocated implementation. The [previous records](../research/experiments/2026-11-10-sdk-flatten/previous-compatibility/approved.json)
retain their original bytes and identities. Qualify rebuilt artifacts with fresh
native and actual IC evidence before approving aliases for the new scope.

Keep the installed app's locked SDK package set for app-only KEEP releases.
Changing SDK package versions changes the recorded compiler and recipe
identities, even when the Rust sources are identical. Establish the installed
baseline using the packaged closure and the canonical builder. Preserve that
build's artifacts, archive checksums and resolved sources.

The builder verifies selected crates.io SDK archives against the app's
`Cargo.lock` and checks the exact extracted inputs against those archives.
It looks in Cargo's registry cache by default. For a directory source
replacement such as a staged release, add
`--compatibility-package-archives /path/to/crate-archives` to both the
baseline and successor builds, including the candidate command in the
qualification suite. Use physical copies of the selected package directories
in the replacement tree. Keep these inputs available at their recorded paths
for evidence checks. Without verified archives, the packaged implementation's
recipes retain raw identities. An older baseline that lacks those scopes
cannot use a proposed alias for them.

The [earlier packaged version rehearsal](../research/experiments/2026-11-28-ai-agent-app-trials/release-replay/sdk-version-keep.md)
records the refusal observed before archive scope verification. The
[verified archive replay](../research/experiments/2026-11-28-ai-agent-app-trials/wave-7/packaged-keep.md)
exercises a metadata-only SDK bump with provisional aliases.

## What stays checked

The compiled root still includes complete target layouts, allocator/kernel
records, owner declarations, codecs, ordering, ownership and child contracts.
Admission compares that contract before opening saved pointers. There is no
runtime registry, alternative root digest, object census or additional work on
normal calls. See [upgrade admission](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#contract-admission).

Only explicitly scoped SDK implementation and producer/compiler fingerprints
are eligible for build-time qualification. Application declarations, owner
sources, concrete encoded widths and measured physical facts cannot be aliased.
An unknown fingerprint retains its own identity and therefore cannot silently
open an older image. Exact source, compiler, dependency and artifact identities
remain in build receipts even when their effective persistence identity matches.
The source producer and each explicit source leaf contribute separate
fingerprints. Qualifying the producer leaves source and declaration bytes
checked. A changed eligible leaf needs its own exact alias.

Qualification means the implementations share one read/write invariant. A
one-way reader extension is insufficient: every implementation using that
identity must understand states written by every other supported member.
Tests support this claim; they do not prove arbitrary semantic equivalence.

## Check compiler policy before KEEP

Compare the normal build receipts for the installed baseline and proposed
upgrade. Keep each artifact directory at its original path with its completion
marker and all listed outputs. The emitted policy inventories supply the
compiler records even after app sources change. Use the Cargo-installed CLI.

```sh
cdk-rsx upgrade preflight \
  --baseline /build/old/app.manifest.json \
  --candidate /build/new/app.manifest.json
```

The report gives the effective and raw compiler identities, the Wasm hashes,
and the recorded path remaps when they differ. Exit `0` means the compiler
policy matches. If the root contract changed, check that the candidate declares
the installed root as a predecessor. Rehearse KEEP with populated state to
exercise actual admission and data retention.

Exit `1` means the target or effective compiler policy differs. The compiler
identity includes the Rust flags, which contain absolute path remaps. For a
path-only change, rebuild the candidate with the baseline's app and SDK
paths, Cargo home and target directories, and Rust source path. Publish the
candidate artifacts to a separate output directory.
Exit `2` means an artifact receipt or one of its outputs failed validation.

## Compare, test, approve

The [packaged qualification example](../tests/canisters/engine-composition-probe/README.md#rehearse-a-packaged-sdk-upgrade)
shows how to retain both locked source trees, build the controls, and run the
native and installed gates from two extracted release bundles. The example
stops after verifying provisional evidence.

Build the frozen baseline and unqualified candidate with the
[canonical builder](building.md), retaining separate output directories and
source trees. Both artifacts must contain the compiler-emitted policy inventory;
do not invent inventories for older Wasm or rebuild the baseline through the
candidate SDK. For the tools-bundle qualification harness, set `sdk` to the
candidate bundle and run its [qualifier](../cdk-rsx/tools/qualify-compat.py).

```sh
python3 "$sdk/tools/qualify-compat.py" plan \
  --baseline /build/old/app.manifest.json \
  --candidate /build/new/app.manifest.json --output /build/plan

python3 "$sdk/tools/qualify-compat.py" run \
  --plan /build/plan/plan.json --suite /build/suite.json --output /build/run

python3 "$sdk/tools/qualify-compat.py" approve \
  --qualification /build/run/qualification.json --review /build/review.json \
  --registry "$sdk/compatibility/approved.json"
```

`plan` verifies completed artifact receipts and proposes exact scoped aliases.
The generated review template identifies the claims a maintainer must review.
`run` builds with those aliases in quarantine, then runs the suite's explicit
native and actual IC lifecycle commands. A successful run is not approval.
`approve` rechecks the evidence and explicit review, writes immutable records,
and publishes the approved index last. The qualification identifies the exact
tested pair. Ordinary builds may reuse those qualified SDK component identities
while application business code changes; that does not claim the rebuilt
application itself passed the recorded lifecycle suite. Changed implementation
fingerprints or qualification contexts need new evidence.

For a Rust CLI candidate, set the suite's candidate command to the absolute
path of the installed `cdk-rsx` executable followed by `build`. Use the same
executable for the initial candidate and pass its path to
`run --canonical-cli /absolute/path/to/cdk-rsx`. The qualifier binds that
executable to the suite and checks the archived tool bytes in both artifacts.

The suite names its scripts, helpers, dependency locks and IC binary as inputs.
It tests earlier populated state, old-to-new KEEP, fresh writes, new-to-old KEEP,
trapped updates/restoration, and rejected physical, meaning and unqualified
implementation changes. Supply application runners with the exact typed result
format documented by the tool; exit zero alone does not establish IC behavior.
Keep native layout evidence distinct from actual target admission.

The registry is local release evidence, not a remote attestation or protection
against a malicious compiler or edited test. Review its changes alongside the
implementation and preserve the referenced evidence. Separate SDK builds and
applications do not become qualified merely because their test commands have
similar names.

The installed Rust CLI can use a reviewed detached index without changing the
app's memory declarations. Use the same CLI and crate archives tested by the
qualification.

```sh
cdk-rsx build --locked --upgrade-from /build/old/app.manifest.json \
  --compatibility-registry /build/reviewed/approved.json --out-dir /build/keep
```

The CLI validates the portable approval and matches the predecessor's
effective SDK policies and memory profile before publishing the build. It
records the predecessor manifest hash. The detached index is explicit local
trust. It grants no alias to an unknown context, app declaration, physical
layout, or changed stored meaning. Test actual admission with a populated
KEEP rehearsal before deployment. [SDK release gate](release-keep.md)

## Build and upgrade boundaries

The builder extracts the emitted policy inventory from both raw and prepared
Wasm and checks their agreement. Compiler-only retention keeps the inventory in
custom sections without initializing a duplicate in linear memory. ThinLTO can
fold a constant into consumers and omit its separate record. Actual-target
KEEP still checks the complete compiled catalog. An omitted changed recipe
needs a scoped record before the planner can propose its alias. The
planner may see additional records in a successor. It leaves them raw
and never derives an alias for a scope absent from the predecessor. A
successor that omits a predecessor scope still cannot qualify. The
qualification fixture tests admission of the same contract without a
predecessor conversion. The builder records the selected context, aliases and
provenance. Selection is a tracked input, so a warm Cargo cache must pick up
changes. Registry and approval data stay outside the raw source fingerprints
they qualify.

An explicit `--compatibility-candidate` build contains proposed identities and
is labelled as a candidate. Its proposed identities must not be released
without the detached approval bound to the tested bytes. Ordinary builds
consume only the approved index; their `approved` compatibility status describes
identity selection, not whole-application correctness or deployment approval.

The first inventory-enabled contract frame is a new prototype baseline. The
tool does not supply an adapter for earlier prototype images. A changed
physical layout or persisted meaning needs a new contract and the appropriate
explicit conversion; kernel/allocator migration remains separate work.
A failed test means **not qualified**. Fix a regression when possible instead
of assuming it requires migration.
