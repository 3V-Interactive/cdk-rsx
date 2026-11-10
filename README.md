# cdk-rsx-harness

This repository contains the cdk-rsx SDK, its crate-local and integration tests,
benchmarks, formal verification source and research. Start with the
[SDK documentation](docs/README.md) to build an application, understand the
architecture or find a package guide.

| Path | Ownership |
| --- | --- |
| [cdk-rsx/ver1](cdk-rsx/ver1/README.md) | SDK Cargo workspace, product tools and pinned compiler |
| [cdk-rsx/ver1/crates](docs/crates.md) | Product crates, package documentation and crate-local tests |
| [crypto crates](cdk-rsx/ver1/crates/crypto/README.md) | Grouped reusable cryptographic libraries |
| [compression crates](cdk-rsx/ver1/crates/compression/README.md) | Grouped compression libraries |
| [docs](docs/README.md) | SDK entry point, architecture and development guidance |
| [tests](tests/README.md) | Integration and installed-canister tests spanning crates |
| [benches](benches/README.md) | SDK benchmark fixtures, controls and report tools |
| [research](research/README.md) | Authored investigations, reviews and historical findings |
| [verification](verification/README.md) | Formal specifications, proof harnesses and verification runners |
| `playground/` | Ignored, disposable experiments |

## Clone and develop

One ordinary clone contains the SDK and harness source:

```sh
git clone git@github.com:Neutrinomic/cdk-rsx-harness.git
cd cdk-rsx-harness
```

Read [building](docs/building.md) for compiler setup and application artifacts,
and [testing](docs/testing.md) for selective or complete checks and PR reports.
Edit product code in its crate and commit related integration changes together.
SDK source is ordinary tracked content, with no submodules.

Use one owner per Cargo target/cache and fresh artifact/result directories.
Source `tools/env.sh` for the pinned compiler and content freshness. Native,
installed lifecycle and performance checks have separate scopes; a source move
requires fresh metadata/import/build checks and does not establish equal
performance or compatibility with earlier binaries.

The SDK was imported from `ae5d3791361ff00a609ae9adf80e064ca08b14a4` with its
original history preserved. Former SDK branch tips remain under
`sdk-archive/<branch>` tags. Historical research retains original repository,
revision and artifact identities rather than presenting them as fresh results.
