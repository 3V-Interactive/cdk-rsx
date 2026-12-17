# Crate map

The [SDK workspace](../cdk-rsx/Cargo.toml) owns product packages. Each
package keeps its implementation, README, detailed guides and crate-local tests
together. Applications depend on the crates they need; optional libraries do not
become implicit facade dependencies.

Use [the documentation entry point](README.md) for shared architecture and
development guidance. The package links below are the canonical local API guides.
See the [repository license map](../LICENSE.md) for the ICP3V packages and the
terms for the remaining workspace.

## Runtime and protocol

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx`](../cdk-rsx/crates/cdk-rsx/README.md) | Canister facade: bounded endpoints, async calls, allocation and root lifecycle |
| [`cdk-rsx-macros`](../cdk-rsx/crates/cdk-rsx-macros/README.md) | Typed entrypoint, root-lifecycle and scoped-service macros |
| [`cdk-rsx-executor`](../cdk-rsx/crates/cdk-rsx-executor/README.md) | Transient async task, method and callback contexts |
| [`cdk-rsx-sys`](../cdk-rsx/crates/cdk-rsx-sys/README.md) | Raw IC system imports and typed memory32/memory64 wrappers |
| [`cdk-rsx-timers`](../cdk-rsx/crates/cdk-rsx-timers/README.md) | Transient one-shot, periodic and serial async timers |
| [`cdk-rsx-management`](../cdk-rsx/crates/cdk-rsx-management/README.md) | Typed async Candid wrappers for fixed IC management protocols |
| [`cdk-rsx-management-types`](../cdk-rsx/crates/cdk-rsx-management-types/README.md) | Copied management protocol schemas and their source provenance |
| [`cdk-rsx-candid`](../cdk-rsx/crates/cdk-rsx-candid/README.md) | Candid codec fork for required external protocols, with quiescent cache teardown |
| [`cdk-rsx-candid-derive`](../cdk-rsx/crates/cdk-rsx-candid-derive/README.md) | Candid type derivation used by the codec fork |
| [`cdk-rsx-wire`](../cdk-rsx/crates/cdk-rsx-wire/README.md) | Bounded Serde/Postcard messages and native client-schema tooling |
| [`cdk-rsx-tripwire`](../cdk-rsx/crates/cdk-rsx-tripwire/README.md) | Fixed-layout messages with bounded, lazy borrowed field reads |
| [`cdk-rsx-tripwire-derive`](../cdk-rsx/crates/cdk-rsx-tripwire-derive/README.md) | Compile-time Tripwire layouts, accessors and borrowed builders |

## Memory and data

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx-store`](../cdk-rsx/crates/cdk-rsx-store/README.md) | Private module ownership, scoped access, nested reducers, local dispatch and checked root lifecycle |
| [`cdk-rsx-store-derive`](../cdk-rsx/crates/cdk-rsx-store-derive/README.md) | Owner-private memory declarations and compiled catalog contracts |
| [`cdk-rsx-platform`](../cdk-rsx/crates/cdk-rsx-platform/README.md) | IC target memory, retained allocation and stable-memory adapters |
| [`cdk-rsx-memory-abi`](../cdk-rsx/crates/cdk-rsx-memory-abi/README.md) | Compiler-derived physical representation and interpretation contracts |
| [`cdk-rsx-memory-abi-derive`](../cdk-rsx/crates/cdk-rsx-memory-abi-derive/README.md) | Closed unsigned-byte Tagged enum validation and contracts |
| [`cdk-rsx-engine-nyxus`](../cdk-rsx/crates/cdk-rsx-engine-nyxus/README.md) | Retained native heap values and explicit allocator ownership |
| [`cdk-rsx-engine-nyxus-derive`](../cdk-rsx/crates/cdk-rsx-engine-nyxus-derive/README.md) | Native data representation and ownership derives |
| [`cdk-rsx-engine-hylix`](../cdk-rsx/crates/cdk-rsx-engine-hylix/README.md) | Checked fixed stable records, provider scopes and ownership |
| [`cdk-rsx-engine-hylix-derive`](../cdk-rsx/crates/cdk-rsx-engine-hylix-derive/README.md) | Fixed codecs and scoped stable-owner recipes |
| [`cdk-rsx-engine-minima`](../cdk-rsx/crates/cdk-rsx-engine-minima/README.md) | Exclusive stable blocks, fixed encodings and borrowed node workspace |
| [`cdk-rsx-collections`](../cdk-rsx/crates/cdk-rsx-collections/README.md) | Nyxus and Hylix maps, sequences, shared values and owners |
| [`cdk-rsx-collections-derive`](../cdk-rsx/crates/cdk-rsx-collections-derive/README.md) | Hylix owning-field transfer recipes for Collections |
| [`cdk-rsx-collections-minima`](../cdk-rsx/crates/cdk-rsx-collections-minima/README.md) | Fixed-width stable collections, filters, sketches and graph structures |
| [`cdk-rsx-graph`](../cdk-rsx/crates/cdk-rsx-graph/README.md) | Logical adjacency traits and bounded sorted-neighbor intersection |
| [`cdk-rsx-graph-nyxus`](../cdk-rsx/crates/cdk-rsx-graph-nyxus/README.md) | Exact mutable native Nyxus graph and grouped operations |
| [`cdk-rsx-ashroot`](../cdk-rsx/crates/cdk-rsx-ashroot/README.md) | Private tables, maintained indexes, foreign keys and checked migrations |

## Orchestration

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx-reactor`](../cdk-rsx/crates/cdk-rsx-reactor/README.md) | Durable ordered delivery, response addresses and fair scheduling |
| [`cdk-rsx-rechain`](../cdk-rsx/crates/cdk-rsx-rechain/README.md) | Sequenced dispatch, action records, replay and archive primitives |
| [`cdk-rsx-takt`](../cdk-rsx/crates/cdk-rsx-takt/README.md) | Typed durable workflows, saved requests and uncertainty accounting |
| [`cdk-rsx-takt-derive`](../cdk-rsx/crates/cdk-rsx-takt-derive/README.md) | Compile-time progress carrier payload metadata |
| [`cdk-rsx-takt-generator`](../cdk-rsx/crates/cdk-rsx-takt-generator/README.md) | JSON workflow validation, typed Rust generation and source diagnostics |
| [`cdk-rsx-dcid`](../cdk-rsx/crates/cdk-rsx-dcid/README.md) | Canonical principal and object identifiers |

## Build and diagnostics

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx-compat`](../cdk-rsx/crates/cdk-rsx-compat/README.md) | Build-host resolver for exact compatibility qualifications |
| [`cdk-rsx-source-policy`](../cdk-rsx/crates/cdk-rsx-source-policy/README.md) | Build-host fingerprints for explicit source interpretation recipes |
| [`cdk-rsx-const-sha256`](../cdk-rsx/crates/cdk-rsx-const-sha256/README.md) | Compile-time SHA-256 for contract material |
| [`cdk-rsx-wasm`](../cdk-rsx/crates/cdk-rsx-wasm/README.md) | Canonical Wasm preparation, validation and Wire client artifacts |
| [`cdk-rsx-cli`](../cdk-rsx/crates/cdk-rsx-cli/README.md) | Cargo-installed app scaffolding, builds, package guides, skills, and upgrade preflight |
| [`cdk-rsx-page-profile`](../cdk-rsx/crates/cdk-rsx-page-profile/README.md) | Opt-in source scopes for instrumented final-Wasm page diagnostics |

## Crypto

These packages stay grouped under [`crates/crypto`](../cdk-rsx/crates/crypto/README.md).
The [optimized dependency sources](../cdk-rsx/crates/crypto/README.md#registry-packages)
have their own package names so these libraries select the measured
implementations through ordinary Cargo resolution.

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx-crypto-aes`](../cdk-rsx/crates/crypto/aes/README.md) | Portable AES-128 primitive |
| [`cdk-rsx-crypto-batch`](../cdk-rsx/crates/crypto/batch/README.md) | Public-input weighted batch prototype |
| [`cdk-rsx-crypto-curves`](../cdk-rsx/crates/crypto/curves/README.md) | Curve building blocks |
| [`cdk-rsx-crypto-ethereum`](../cdk-rsx/crates/crypto/ethereum/README.md) | Ethereum authorization primitives |
| [`cdk-rsx-crypto-fourq`](../cdk-rsx/crates/crypto/fourq/README.md) | FourQ ECDH research port |
| [`cdk-rsx-crypto-garbled-circuit`](../cdk-rsx/crates/crypto/garbled-circuit/README.md) | Garbled-circuit functions |
| [`cdk-rsx-crypto-hash`](../cdk-rsx/crates/crypto/hash/README.md) | Hash, MAC and KDF building blocks |
| [`cdk-rsx-crypto-hpke`](../cdk-rsx/crates/crypto/hpke/README.md) | Fixed-suite Base HPKE |
| [`cdk-rsx-crypto-lean-sphincs`](../cdk-rsx/crates/crypto/lean-sphincs/README.md) | Experimental fixed-parameter leanSPHINCS signatures |
| [`cdk-rsx-crypto-lean-xmss`](../cdk-rsx/crates/crypto/lean-xmss/README.md) | Experimental leanXMSS verification |
| [`cdk-rsx-crypto-mldsa`](../cdk-rsx/crates/crypto/mldsa/README.md) | Pure ML-DSA-44 signatures |
| [`cdk-rsx-crypto-mlkem`](../cdk-rsx/crates/crypto/mlkem/README.md) | ML-KEM-512 and ML-KEM-768 |
| [`cdk-rsx-crypto-prg`](../cdk-rsx/crates/crypto/prg/README.md) | Experimental session PRGs |
| [`cdk-rsx-crypto-private-los`](../cdk-rsx/crates/crypto/private-los/README.md) | Static private geometry circuit functions |
| [`cdk-rsx-crypto-rsa`](../cdk-rsx/crates/crypto/rsa/README.md) | Fixed-profile RSA-PSS public verification |
| [`cdk-rsx-crypto-saber`](../cdk-rsx/crates/crypto/saber/README.md) | Round-3 LightSABER and SABER |
| [`cdk-rsx-crypto-secp256k1`](../cdk-rsx/crates/crypto/secp256k1/README.md) | Strict ECDSA/BIP340 plus explicitly named arithmetic experiments |
| [`cdk-rsx-crypto-slhdsa`](../cdk-rsx/crates/crypto/slhdsa/README.md) | Pure SLH-DSA-SHAKE-128s with optional signing |
| [`cdk-rsx-crypto-xwing`](../cdk-rsx/crates/crypto/xwing/README.md) | Experimental X-Wing hybrid key establishment |
| [`cdk-rsx-crypto-symmetric`](../cdk-rsx/crates/crypto/symmetric/README.md) | Symmetric building blocks |

## Compression

These packages stay grouped under [`crates/compression`](../cdk-rsx/crates/compression/README.md).

| Package guide | Responsibility |
| --- | --- |
| [`cdk-rsx-compression-lz4`](../cdk-rsx/crates/compression/lz4/README.md) | LZ4 blocks |
