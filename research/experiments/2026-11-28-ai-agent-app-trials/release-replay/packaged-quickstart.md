# Packaged Quickstart and authoring replay

The release rehearsal targets Quickstart's 23-package runtime and build
dependency set. Each package uses the shared 0.1.0 version and exact internal
requirements. The workspace still resolves those dependencies from its own
source. The external consumer resolves the Cargo-normalized archives through a
local source replacement and checks each selected package against the SHA-256
of its `.crate` file. The matching tools bundle is unpacked outside the original
repository and supplies the canonical build, compiler pin and compatibility
inputs. [Rehearsal driver](../../../../tests/tools/rehearse-packaged-sdk.py) ·
[Build guide](../../../../docs/building.md)

## Installed result

Cargo built and verified all 23 extracted packages. The outside-checkout
consumer resolved all 23 from the staged archive checksums and prepared its
wasm64 artifact with the unpacked tools. PocketIC verified 1,621 source and
artifact records before installing. The generated TypeScript client drove
33 records through a same-package KEEP, confirmed each saved value, and made
fresh writes. Controller authorization, malformed Wire and missing-record
cases passed.

A second canonical artifact used the same app source and checkout dependencies.
All four generated Wire files matched byte for byte. Both unqualified
checkout-to-package and package-to-checkout KEEP attempts reached the root
catalog and were refused. Each original module and all 33 scores were
preserved, and fresh writes still worked after both refusals. This tests the
boundary between the packaged and checkout baselines without approval aliases.
The tagged authoring probe separately passed all five installed lifecycle
scenarios and its four native V2 tests on the final source.
[Packaged Quickstart runner](../../../../tests/pocketic/packaged-quickstart.mjs) ·
[Tagged fixture](../../../../tests/canisters/root-authoring-probe/README.md)

| Run input | SHA-256 |
| --- | --- |
| Tools archive | `e9f476d9fa8ca4b23ba19b78fd45525c51b0b362ec5c94dbcde14d12ab52b77c` |
| SDK source manifest for the bundle's 1,608 inputs | `c877aefb6bfe40ad17415c81c50ab885fde843828c25a522859238794cdc3799` |
| External app lock | `44d64ddee4e213b712edb7f89b25a04f218bf31ae96766cb926871103c02b764` |
| Packaged prepared Wasm | `9b7d079e43354600bdfc587d3d99f4f38b9959d43a874d58e88a7ef420ad21aa` |
| Checkout prepared Wasm | `813d352a31bcea9e4853ba00203d417919382fd8b5611e6ba8bea0b9696037dc` |
| PocketIC 16.1.0 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

The tools archive records the base unified commit
`1d8ed59866a47dcd54c332e4790356524873f15a` and the file hashes of the edited SDK
candidate. The compiler was `nightly-2026-10-15`, revision `7df81381d`. The
scope is the local Quickstart closure and pinned wasm64. Registry-side
metadata checks, the optional library release sets, and cross-baseline
compatibility approval are separate release work.

The final repository harness passed nine selected actions on frozen inputs,
including native SDK tests, the builder diagnostics, source-policy authoring,
and canonical preparation of the RRT artifact. The RRT action verified the
build and preparation path. Performance measurements are outside this run.

## Changes from the rehearsal

- Package metadata preflight caught remaining unversioned dependencies in
  Executor and Timers' expanded TOML dependency tables. The first native
  archive verification then caught sibling source files in Hylix's explicit
  interpretation recipe. A full source audit found equivalent dependencies in
  Nyxus and Store.
- The build-host resolver moved to `cdk-rsx-compat`. ABI, Wire, both engines and
  Store now obtain the fingerprints or recipe bytes from the packages that own
  them. The generated root includes the facade lifecycle input, and handwritten
  CDK root catalogs include the same input explicitly. This keeps the existing
  coverage while allowing archive verification without neighboring crate
  directories. Archive and checkout compiler/source fingerprints can differ,
  so this rehearsal establishes a packaged baseline.
  [Compatibility guide](../../../../docs/compatibility.md)
- The standalone package metadata in the release workspace advertises
  Rust 1.100, the floor of its published Wire dependencies. The actual
  prepared module uses `nightly-2026-10-15` with `rust-src`. Directory-based
  source replacement needs the compiler's vendored standard-library dependencies
  as well as the SDK's locked registry dependencies.
- Offline metadata errors now retain Cargo's diagnostic and print the fetch
  command for the manifest that missed its dependencies. The retained enum
  example in the root-authoring probe uses a direct Nyxus dependency and a
  payload-carrying `Tagged` declaration with a separate public Wire projection.
  [Build diagnostics](../../../../cdk-rsx/tools/build-app.py) ·
  [Authoring probe](../../../../tests/canisters/root-authoring-probe/README.md)

## Fresh-agent replays

The copied prototypes remain in ignored `playground/xx1-release/`,
`playground/xx4-release/` and `playground/xx6-release/`. The first replay
observations and the final frozen-source verification have separate evidence.
Each final run used a newly populated V1 canister, then installed V2 on the
same SDK baseline. The actual first-wave V1 client and runtime files were
verified and loaded unchanged. The test runners compared both clients on the
same V2 response bytes with a present extension.

| App | Final installed result |
| --- | --- |
| Forum | Both clients handled the 43,557-byte full page after the record extension, and the original client retained write access. [Forum replay](xx1-forum.md) |
| Maintenance desk | Nested labels were visible to V2 and the V1 projection preserved the original data and cursor. The full pages encoded to 2,501 bytes and 2,721 bytes. [Maintenance replay](xx4-maintenance.md) |
| History archive | The original client resumed and published 262,144 exact bytes. The 196,608-byte stable image was byte-identical at KEEP. [Archive replay](xx6-archive.md) |

Two steps paid off in every lane. Refresh an app's lockfile once when the SDK
dependency graph changes, then return to locked offline builds. Treat both
release artifacts and each frozen client as one evidence set. One parallel
manifest edit invalidated otherwise usable build receipts, and fresh outputs
were required before the test runners would install those pairs. The compiled
examples and notes can serve as skill inputs. This replay measures actual
reproduction and authoring friction within the wave.
