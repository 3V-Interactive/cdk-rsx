# KEEP across packaged SDK versions

## Controlled pair

Quickstart simulated its first production release locally. The frozen
23-package 0.1.0 set came from unified commit
`a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`. Its SDK, test and documentation
trees matched review head `6eba2e7961504d57ed7796cd7815be01f9abbb7f`.
The tools bundle and each `.crate` matched the existing release receipt.
The bundle's 1,460 committed SDK files outside Markdown, the Quickstart Rust
inputs and the original installed runner inputs matched the frozen Git tree.
The canonical builds used `nightly-2026-10-15` with identical Rust flags and
release profiles.
[Package rehearsal](packaged-quickstart.md) · [Stager](../../../../tests/tools/rehearse-packaged-sdk.py)

The disposable candidate changed the SDK workspace release from 0.1.0 to
0.1.1, updated the equal-version first-party dependency pins and lock entries,
and ran pinned `cargo package --locked --offline` for the same 23 packages.
The unpacked pair had 167 identical Rust source files. Normalized and original
manifests, lockfiles and package checksum files accounted for every changed
file. The app's own version, source, generated interface, and upstream
dependency lock entries were identical.

Both app builds used the same unpacked builder and physical app, Cargo home,
target, SDK, and Rust source paths. The app manifest and lock selected the two
archive sets sequentially through a local source replacement. The installed
runner verified 1,639 receipt inputs and outputs for each build while its
inputs were current. A disposable extension invoked the second build after
loading the first verified artifact and completing the same-version control.
It retained the original Wasm and client in memory and otherwise reused the
existing fixture's installed assertions.
[Canonical builder](../../../../cdk-rsx/tools/build-app.py) · [Quickstart runner](../../../../tests/pocketic/packaged-quickstart.mjs)

## Installed result

| Installed SDK | Proposed SDK | Outcome |
| --- | --- | --- |
| 0.1.0 | 0.1.0 | KEEP admitted with all 34 scores and fresh writes |
| 0.1.0 | 0.1.1 | `root catalog rejected`, old module and all 34 scores preserved, fresh writes passed |
| 0.1.1 | 0.1.0 | `root catalog rejected`, old module and all 34 scores preserved, fresh writes passed |

The generated TypeScript client, descriptor, runtime and codec matched across
the builds. Each refusal preserved reads and writes through the original
client. The control also exercised guard and malformed Wire refusal.

| Input or output | SHA-256 |
| --- | --- |
| Frozen 0.1.0 tools bundle | `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987` |
| 0.1.0 app lock | `fe1a33b7c72afe7db1ee349da093e15e6e22579a8b8f6a50d2fed7083d92683c` |
| 0.1.1 app lock | `b68cc7e4a7f2e332e357a37d71797184e2b1b1c2018e9206ff4dd8172b373e67` |
| 0.1.0 prepared wasm64 | `1cccbf5e0a7a8065269b699acef9df675080cd3cc4e813aa430bb0698794393f` |
| 0.1.1 prepared wasm64 | `8f5e40c6eb350eaa8b0d07ce65684ba53c39e28733c204182be30ecfbfbbb425` |
| Original generated client | `118ca8b96c1a4e1c457f3be6a045ac50462c68832f030086cd4b415c912c1358` |
| PocketIC runtime pin | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

## Qualification boundary

`qualify-compat.py preflight` reported a compiler policy mismatch with identical
remaps. The raw compiler policy includes the SDK recipes and resolved registry
versions and checksums. `plan` listed exactly two proposed aliases for the
wasm64 compiler and source-policy producer. The quarantined candidate build
refused to publish an artifact with
`actual Wasm identity differs from exact alias payload: recipe/cdk-rsx-source-policy`.
The archive branch deliberately emits its raw producer and has no eligible SDK
leaf scopes. A quarantined build with just the compiler alias compiled
successfully and emitted the baseline effective compiler identity. Its
prepared Wasm SHA-256 was
`6ace56afcc187aedace351103f96efa3d1d657039be022445e70437061eee5e3`.
The installed runner again observed root catalog rejection, all 34 scores
retained, and fresh writes in both directions. The compiler alias alone
could match the compiler class while the root still rejected the SDK change.
The archive set remained unqualified.
[Preflight and plan](../../../../cdk-rsx/tools/qualify-compat.py) · [Closure fingerprint](../../../../cdk-rsx/tools/compatibility.py) · [Source policy](../../../../cdk-rsx/crates/cdk-rsx-source-policy/src/lib.rs#L58)

`Cargo.toml.orig` still changed across the release bump in the source-policy
producer and Nyxus derive because it contains the exact internal dependency
pins. Store and Nyxus embed further raw package manifests in the catalog via
their source leaves and derive recipes.
[Store catalog](../../../../cdk-rsx/crates/cdk-rsx-store/src/catalog.rs#L16) · [Store derive](../../../../cdk-rsx/crates/cdk-rsx-store-derive/src/lib.rs#L9) · [Nyxus derive](../../../../cdk-rsx/crates/cdk-rsx-engine-nyxus-derive/src/lib.rs#L7)

Keep the installed app's locked SDK closure for app-only KEEP. To support a
package transition, the builder needs to establish ownership from Cargo's exact
resolved package roots and archives. Then expose those package-owned source
leaves and raw derive recipes through the existing scoped policy inventory.
Retain the exact archive checksums and recipes in build receipts and apply
effective aliases only after approving the exact read/write invariant and
rehearsing both directions. App declarations and measured layouts keep their
existing checks. No SDK fingerprint rules changed in this experiment.
[Qualification contract](../../../../docs/compatibility.md)
