# Cooperative grants DAO

29 November 2026. A fresh package consumer completed the grants journey and a populated wasm64 KEEP on one local PocketIC canister. V1 froze each proposal's electorate at opening, entered one ballot per eligible seat in Ashroot on Nyxus, required a majority of eligible seats, and paid an approved grant once from synthetic credits. An activated member could vote on later proposals, and a deactivated seat could still vote on a proposal that had already admitted it. The paired run checked that each of 17 duplicate or refused operations left log length unchanged.

## Installed results

The V1 baseline held 10 certified records, a paid grant, a second proposal with retained quorum, and 900,000 available credits. The generated controller switch paused with zero pending SDK callbacks and resumed manually on V1. A deliberately malformed Wasm image was rejected and the V1 module hash and populated proposal remained readable. Actual KEEP installed the verified V2 image. The original client read the retained ballot and proposal, and independently verified the identical V1 block prefix and restored tip. New activity reached a newly certified tip through the restored shared Reactor scheduler.

V2 added a present, 96-byte tagged award reference at block 10, a public auxiliary note at 11, and a required reserve at 12. The reserve reducer subtracted 50,000 credits from retained treasury state after checking the caller, amount and expected prior balance. A replay with the stale balance was refused. The original generated client verified all 17 records, including a full eight-record mixed page. Its frozen transfer projection displayed awards at 6, 10 and 16 and skipped the verified note. Its budget projection stopped before block 12 with 700,000 credits. V2 decoded both absent and present award references and replayed to 500,000 credits, equal to the live balance through both generated clients.

The host checked each original body commitment and parent link with independent BLAKE3, reconstructed the CBOR witness, and verified the signed certified-data root with PocketIC's serving subnet key and clock. It rejected an altered auxiliary body, a changed tip hash, and a stale witness. The exercise used one local chain. [Rechain history evolution](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md) · [Generated dispatch switch](../../../../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)

## Release and evidence

The staged release refers to unified commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6` and SDK tree `325fc94eacb63dd97b37b53434d4c4e546ba176f`. The app lock and the app portion of both canonical metadata receipts selected 27 of the 61 staged SDK packages. Their registry source paths, versions, Cargo lock checksums, directory checksum records and file contents matched the staging receipt. The selected SDK packages were `0.1.0` except the packaged BLAKE3 crate at `1.8.7`. IC Wire and its derive were `0.34.0`. The canonical builder used the extracted package tools and the pinned `nightly-2026-10-15`, Rust `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3. The pair used the same real app, toolchain, Cargo home and target paths. Compatibility preflight returned `compiler-policy-match` and all three app memory declarations were byte-identical.

| Input or result | SHA-256 |
| --- | --- |
| SDK tools bundle | `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987` |
| SDK source receipt | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| Staging receipt | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| App Cargo lock | `2070938728ac513863211761ce210282c07cdeada44678414b5c3a5e387066fd` |
| PocketIC binary | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| V1 Wasm | `eee752fc38312d6a62cc78f0f00dac7f2cceba1cb1d8342df6af4b0af67a8e7b` |
| V2 Wasm | `f984f251dedd5d62b13416e241b5307f6d1b81310bbfffe1b63027cd39c200b6` |
| V1 artifact manifest | `b88d628f16179aa94b023feed989dbbbc6c731618b49df06693940c74b15e0f5` |
| V2 artifact manifest | `bbbed72ba439fa40c5502330be6d52602b2e6828339f81212ba252b762c70209` |
| V1 source closure archive | `e4548f5ea02a2d62b8f272892fe78b8154ae6d4b9c0a30cec3c94bdeaa8844f3` |
| V2 source closure archive | `1791ca49caf1b9750fb8acacf6f61e7f2a45127fd0af1bc9fc8a3aeaf4d8a5f2` |
| V1 generated Wire client | `1e2f48ee0c0eb4c2b791a734ea033fa2703457ae0cac50236a815a5642c5eaf6` |
| V2 generated Wire client | `ebd1df876ca459bfe77521823091b1b0abea9a8880e978a8f3cdc0ee56438cc6` |
| Frozen V1 projection | `309329d5b8f68e2c144b12f0425f0e49f604a0b11d0d5ae3a3ba796ce63327fd` |
| Paired PocketIC result | `4f7b3a086a8c7e4210ce89710428d745e681fce765c39f8ff5f4aa1a6cdef66c` |

The first completed prepared build was at 20:30:38 UTC. The first installed generated Wire queries and updates passed at 20:31:49 UTC. The populated prototype passed and was frozen as simulated production at 20:32:53 UTC. The V2 prepared build completed at 20:33:52 UTC. The package-only build used `cargo metadata --offline --locked`, the bundle's `tools/build-app.py --offline --locked`, and `qualify-compat.py preflight`. [Packaged consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

## Authoring findings and replay

The first compiler pass caught app macro wiring errors. The anchored Store failure was `native enum requires an explicit tagged representation` for a retained `Option<u64>`. The prototype used explicit funded/credit fields and a one-based payout position in its frozen memory contracts. Wire optional values stayed optional. The Ashroot authoring guide and shipped leaderboard example established the private database attachment and checked insert. The packaged Chat example and Reactor source supplied the shared certification scheduler.

The Rechain skill points to a repository-only archive fixture, so the host verifier was built from the shipped Rechain code and generated descriptors. The first host verifier failed because the generated standalone codec requires an evolving root and the V3 header hash excludes the fixed header's empty Wire extension suffix. A one-field extension tuple supplies the fixed payload codec, and the verifier removes that one suffix for header hashing. A reusable bundled verifier and an explicit description of the exact header core would cover both steps. PocketIC also rate-limited a rapid repeat `install_code`. Advancing only the private replica's clock resolved it, and the host checked signed timestamp freshness against that clock. [Ashroot authoring](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md) · [Rechain V3 commitments](../../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#v3-commitments-and-replay)

```sh
playground/xx2-wave6/replay.sh
```

The app and harness copies are in `playground/xx2-wave6/`. The original build lane is `/tmp/rsx-xx2-wave6.i2gcDR`, with source in `app/` and `frozen-v1/`, canonical artifacts under `v1-artifacts/` and `v2-artifacts/`, and the successful paired result at `evidence/replay.cXjObo/result.json`. `evidence/package-closure.json` records the exact 27-package closure and checksums. The replay checks 1,645 recorded input and output files per artifact at their original paths before fresh installation. It uses the original generated clients and matching runtime and codec files.
