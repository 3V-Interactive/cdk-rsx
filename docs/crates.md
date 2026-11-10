# Crate map

The [SDK workspace](../cdk-rsx/ver1/Cargo.toml) owns product packages. Each
package keeps its implementation, README, detailed guides and crate-local tests
together. Applications depend on the crates they need; optional libraries do not
become implicit facade dependencies.

Use [the documentation entry point](README.md) for shared architecture and
development guidance. The package links below are the canonical local API guides.

## Runtime and protocol

| Package | Package guide |
| --- | --- |
| [`cdk-rsx`](../cdk-rsx/ver1/crates/cdk-rsx/README.md) | cdk-rsx |
| [`cdk-rsx-macros`](../cdk-rsx/ver1/crates/cdk-rsx-macros/README.md) | cdk-rsx-macros |
| [`cdk-rsx-executor`](../cdk-rsx/ver1/crates/cdk-rsx-executor/README.md) | cdk-rsx-executor |
| [`cdk-rsx-sys`](../cdk-rsx/ver1/crates/cdk-rsx-sys/README.md) | cdk-rsx-sys |
| [`cdk-rsx-timers`](../cdk-rsx/ver1/crates/cdk-rsx-timers/README.md) | cdk-rsx-timers |
| [`cdk-rsx-management`](../cdk-rsx/ver1/crates/cdk-rsx-management/README.md) | cdk-rsx-management |
| [`cdk-rsx-management-types`](../cdk-rsx/ver1/crates/cdk-rsx-management-types/README.md) | cdk-rsx-management-types |
| [`cdk-rsx-candid`](../cdk-rsx/ver1/crates/cdk-rsx-candid/README.md) | Candid |
| [`cdk-rsx-candid-derive`](../cdk-rsx/ver1/crates/cdk-rsx-candid-derive/README.md) | Candid Derive |
| [`cdk-rsx-wire`](../cdk-rsx/ver1/crates/cdk-rsx-wire/README.md) | Shared bounded Wire contracts |
| [`cdk-rsx-tripwire`](../cdk-rsx/ver1/crates/cdk-rsx-tripwire/README.md) | cdk-rsx-tripwire |
| [`cdk-rsx-tripwire-derive`](../cdk-rsx/ver1/crates/cdk-rsx-tripwire-derive/README.md) | cdk-rsx-tripwire-derive |

## Memory and data

| Package | Package guide |
| --- | --- |
| [`cdk-rsx-store`](../cdk-rsx/ver1/crates/cdk-rsx-store/README.md) | Opaque module memories |
| [`cdk-rsx-store-derive`](../cdk-rsx/ver1/crates/cdk-rsx-store-derive/README.md) | Store memory declarations |
| [`cdk-rsx-platform`](../cdk-rsx/ver1/crates/cdk-rsx-platform/README.md) | IC target memory adapters |
| [`cdk-rsx-memory-abi`](../cdk-rsx/ver1/crates/cdk-rsx-memory-abi/README.md) | Native representation certificates |
| [`cdk-rsx-memory-abi-derive`](../cdk-rsx/ver1/crates/cdk-rsx-memory-abi-derive/README.md) | Memory ABI tagged derives |
| [`cdk-rsx-engine-nyxus`](../cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus/README.md) | Nyxus persistent heap engine |
| [`cdk-rsx-engine-nyxus-derive`](../cdk-rsx/ver1/crates/cdk-rsx-engine-nyxus-derive/README.md) | Nyxus data derives |
| [`cdk-rsx-engine-hylix`](../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix/README.md) | Hylix stable engine |
| [`cdk-rsx-engine-hylix-derive`](../cdk-rsx/ver1/crates/cdk-rsx-engine-hylix-derive/README.md) | Hylix codec derives |
| [`cdk-rsx-engine-minima`](../cdk-rsx/ver1/crates/cdk-rsx-engine-minima/README.md) | Minima storage foundation |
| [`cdk-rsx-collections`](../cdk-rsx/ver1/crates/cdk-rsx-collections/README.md) | Collections for Nyxus and Hylix |
| [`cdk-rsx-collections-derive`](../cdk-rsx/ver1/crates/cdk-rsx-collections-derive/README.md) | Collections authoring derives |
| [`cdk-rsx-collections-minima`](../cdk-rsx/ver1/crates/cdk-rsx-collections-minima/README.md) | Minima fixed-width collections |
| [`cdk-rsx-graph`](../cdk-rsx/ver1/crates/cdk-rsx-graph/README.md) | Logical graph reads |
| [`cdk-rsx-graph-nyxus`](../cdk-rsx/ver1/crates/cdk-rsx-graph-nyxus/README.md) | Native Nyxus graph |
| [`cdk-rsx-ashroot`](../cdk-rsx/ver1/crates/cdk-rsx-ashroot/README.md) | Ashroot |

## Orchestration

| Package | Package guide |
| --- | --- |
| [`cdk-rsx-reactor`](../cdk-rsx/ver1/crates/cdk-rsx-reactor/README.md) | cdk-rsx-reactor |
| [`cdk-rsx-rechain`](../cdk-rsx/ver1/crates/cdk-rsx-rechain/README.md) | cdk-rsx-rechain |
| [`cdk-rsx-takt`](../cdk-rsx/ver1/crates/cdk-rsx-takt/README.md) | cdk-rsx-takt |
| [`cdk-rsx-takt-derive`](../cdk-rsx/ver1/crates/cdk-rsx-takt-derive/README.md) | Takt progress metadata |
| [`cdk-rsx-takt-generator`](../cdk-rsx/ver1/crates/cdk-rsx-takt-generator/README.md) | cdk-rsx-takt-generator |
| [`cdk-rsx-dcid`](../cdk-rsx/ver1/crates/cdk-rsx-dcid/README.md) | DCID for cdk-rsx |

## Build and diagnostics

| Package | Package guide |
| --- | --- |
| [`cdk-rsx-source-policy`](../cdk-rsx/ver1/crates/cdk-rsx-source-policy/README.md) | Production source policies |
| [`cdk-rsx-const-sha256`](../cdk-rsx/ver1/crates/cdk-rsx-const-sha256/README.md) | Compile-time SHA-256 |
| [`cdk-rsx-wasm`](../cdk-rsx/ver1/crates/cdk-rsx-wasm/README.md) | Canonical Wasm artifact tools |
| [`cdk-rsx-page-profile`](../cdk-rsx/ver1/crates/cdk-rsx-page-profile/README.md) | Page profiling source markers |

## Crypto

These packages stay grouped under [`crates/crypto`](../cdk-rsx/ver1/crates/crypto/README.md).

| Package | Package guide |
| --- | --- |
| [`cdk-rsx-crypto-aes`](../cdk-rsx/ver1/crates/crypto/aes/README.md) | Portable AES-128 primitive |
| [`cdk-rsx-crypto-batch`](../cdk-rsx/ver1/crates/crypto/batch/README.md) | Public-input weighted batch prototype |
| [`cdk-rsx-crypto-curves`](../cdk-rsx/ver1/crates/crypto/curves/README.md) | Curve building blocks |
| [`cdk-rsx-crypto-ethereum`](../cdk-rsx/ver1/crates/crypto/ethereum/README.md) | Ethereum authorization primitives |
| [`cdk-rsx-crypto-fourq`](../cdk-rsx/ver1/crates/crypto/fourq/README.md) | FourQ ECDH research port |
| [`cdk-rsx-crypto-garbled-circuit`](../cdk-rsx/ver1/crates/crypto/garbled-circuit/README.md) | Garbled-circuit functions |
| [`cdk-rsx-crypto-hash`](../cdk-rsx/ver1/crates/crypto/hash/README.md) | Hash, MAC and KDF building blocks |
| [`cdk-rsx-crypto-hpke`](../cdk-rsx/ver1/crates/crypto/hpke/README.md) | Fixed-suite Base HPKE |
| [`cdk-rsx-crypto-mlkem`](../cdk-rsx/ver1/crates/crypto/mlkem/README.md) | ML-KEM-512 and ML-KEM-768 |
| [`cdk-rsx-crypto-prg`](../cdk-rsx/ver1/crates/crypto/prg/README.md) | Experimental session PRGs |
| [`cdk-rsx-crypto-private-los`](../cdk-rsx/ver1/crates/crypto/private-los/README.md) | Static private geometry circuit functions |
| [`cdk-rsx-crypto-rsa`](../cdk-rsx/ver1/crates/crypto/rsa/README.md) | Fixed-profile RSA-PSS public verification |
| [`cdk-rsx-crypto-saber`](../cdk-rsx/ver1/crates/crypto/saber/README.md) | Round-3 LightSABER and SABER |
| [`cdk-rsx-crypto-secp256k1`](../cdk-rsx/ver1/crates/crypto/secp256k1/README.md) | secp256k1 |
| [`cdk-rsx-crypto-symmetric`](../cdk-rsx/ver1/crates/crypto/symmetric/README.md) | Symmetric building blocks |

## Compression

These packages stay grouped under [`crates/compression`](../cdk-rsx/ver1/crates/compression/README.md).

| Package | Package guide |
| --- | --- |
| [`cdk-rsx-compression-lz4`](../cdk-rsx/ver1/crates/compression/lz4/README.md) | LZ4 blocks |
