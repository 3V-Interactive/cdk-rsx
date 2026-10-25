# Repository licensing

3V Interactive LTD releases the following first-party SDK packages under
[ICP3V 1.0](LICENSE-ICP3V.md).

| Area | Packages |
| --- | --- |
| Memory | `cdk-rsx-store`, `cdk-rsx-store-derive`, `cdk-rsx-memory-abi`, `cdk-rsx-memory-abi-derive` |
| Allocators and engines | `cdk-rsx-platform`, `cdk-rsx-engine-nyxus`, `cdk-rsx-engine-nyxus-derive`, `cdk-rsx-engine-hylix`, `cdk-rsx-engine-hylix-derive`, `cdk-rsx-engine-minima` |
| Tables and indexes | `cdk-rsx-ashroot` |
| Orchestration | `cdk-rsx-reactor`, `cdk-rsx-rechain`, `cdk-rsx-takt`, `cdk-rsx-takt-derive`, `cdk-rsx-takt-generator` |

ICP3V also covers 3V's earlier implementations of those components, including
the source port in the Basic Rechain example, and copies of that code. Earlier package names include standalone Ashroot and the HRRT and RRTS orchestration packages. Historical
research records document their original source identities.

The other crates use the licenses declared in their manifests and accompanying
notices. The CDK's IC Wire adapter and Nyxus graph crate use Apache-2.0. Candid,
upstream IC Wire, and other third-party material retain their own terms and
notices. The default for 3V-authored harness code, tools, documentation, tests,
and independent examples is [Apache 2.0](LICENSE-APACHE). The bundle
also includes the [MIT text](LICENSE-MIT) for packages that declare it.

The standard canister facade incorporates the ICP3V-covered platform allocator
into Wasm builds. ICP3V governs that code in the resulting module. Its
independent-application provision allows your own application source to stay
private and applies the source-sharing obligation to qualifying changes to the
covered SDK code. See [ICP3V §§3–5](LICENSE-ICP3V.md#3-where-the-software-may-run).
