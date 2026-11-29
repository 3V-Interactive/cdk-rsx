# Signed release registry

The fresh-install prototype passed on the pinned local PocketIC. A controller authorized two synthetic signer identities, then published 35 releases. A reader paged through them as 16, 16 and 3 rows, fetched their signer identities, and independently checked every signature and artifact digest. Publishing a 36th release changed the last page to four rows. The reader fetched and verified the new release individually.

## Application and installed checks

The typed root attaches two private Store owners. One Nyxus map binds Ed25519 keys to names. The other maps a case-sensitive project and version pair to the signer key, BLAKE3 digest and signature. The registry checks the signature over a domain, public key, length-prefixed ASCII identity fields and digest. It hashes the submitted artifact and checks the digest before insertion. Readers can verify the returned manifest and compare the digest with an independently obtained artifact.

The acceptance runner used Node 24.22.3 with OpenSSL 3.6.5 for Ed25519 and the bundled npm lock's `@noble/hashes` 1.8.0 for independent BLAKE3. It exercised the approved and refused paths through the prepared image's generated IC Wire client.

| Check | Installed result |
| --- | --- |
| Authorize signers | Two keys and their original names read back. Reader updates, a weak public key and duplicate authorization were refused. |
| Publish a manifest | An independently signed release was accepted. An unauthorized signer and a digest changed after signing were refused. A valid signature over an incorrect digest and a change to the artifact bytes were also refused. |
| Prevent republishing | Both an exact duplicate and an independently signed replacement at the same identity were refused. The original release read back byte for byte. |
| Bound requests and pages | Accepted artifact bodies reached 16,384 bytes, with 16,617 Wire bytes for the largest legal publication. Full 16-row replies used 3,766 bytes. Invalid identifiers and page sizes were refused. |
| Enforce the Wire frame cap | A well-formed 409,600-byte frame reached the business artifact-size refusal. The generated client and installed canister both refused the 409,601-byte frame. |

## Consumer package resolution

The SDK package identity came from unified commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`, SDK tree `325fc94eacb63dd97b37b53434d4c4e546ba176f`. The app started outside Git and loaded the app creation skill from the extracted tools bundle through the documented manual installation. The canonical builder used the extracted bundle for the host Wasm tool and the staged registry for the app's Rust dependencies.

The locked offline Cargo graph selected **29 of 61 staged SDK packages**. The lane's package checker walked the resolve graph from the app, checked the actual vendor manifest path and compared the lock and vendor package checksum against the staging receipt for each SDK package. It also checked IC Wire 0.34.0 against the lock and vendor checksum. The dependency graph excluded the upstream package names for BLAKE3 and the three Dalek libraries.

| Resolved package | Version |
| --- | --- |
| `cdk-rsx`, `cdk-rsx-store`, `cdk-rsx-collections`, `cdk-rsx-engine-nyxus`, `cdk-rsx-memory-abi`, `cdk-rsx-wire` | 0.1.0 |
| `cdk-rsx-crypto-curves`, `cdk-rsx-crypto-hash` | 0.1.0 |
| `cdk-rsx-crypto-blake3` | 1.8.7 |
| `cdk-rsx-crypto-curve25519-dalek` | 4.1.3 |
| `cdk-rsx-crypto-ed25519-dalek` | 2.2.0 |
| `cdk-rsx-crypto-x25519-dalek` | 2.0.1 |
| `ic-wire` | 0.34.0 |

Wasm64 build-script output selected the serial 32-bit Curve25519 backend and emitted `blake3_wasm32_simd`. The BLAKE3 build enabled `pure`, `zeroize` and `wasm32_simd`. The registry uses the strict single-signature Ed25519 path.

## Authoring and recovery

The first canonical build began at 20:24:07 UTC on November 29. The first actionable compiler diagnostic was `error[E0061]: this function takes 0 arguments but 1 argument was supplied`. The same build caught a call to consuming `into_transient()` on a borrowed Nyxus string. Following the Hylix Quickstart's unit constructor, the app accepted the generated `()` argument. Signer readback copies the borrowed `str` into an ordinary owned string. The Store guide's named-key example informed the retained signer key declaration from the start.

The corrected prepared build completed at 20:28:55 UTC. The first real Wire reply came at 20:29:09.678 UTC. That run stopped because the host assertion expected different text for an oversized raw request. The runner was corrected to assert the observed `raw request exceeds endpoint byte allowance` trap and to send valid frames on both sides of the exact limit. The same prepared artifact passed the next run, with the first successful publication at 20:29:44.038 UTC and acceptance complete at 20:29:45.310 UTC.

The first two errors were app compile errors. The oversized-frame failure was a runner assertion error. Linking the existing Hylix unit-constructor example from the creation skill's build step would surface the Rust argument and the generated `[null]` encoding together. Linking the raw trap text from the Wire guide's byte-limit section would make exact installed diagnostics easier to assert. [Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) · [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) · [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md)

## Evidence and replay

Canonical toolchain `nightly-2026-10-15`, rustc `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, target `wasm64-unknown-unknown`. The receipt records 1,622 build source files. The runner checked 1,642 input and output hashes before installation and compared the installed module hash to the prepared Wasm.

| Evidence | SHA-256 |
| --- | --- |
| Tools bundle | `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987` |
| Bundle SDK source closure | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| Staged registry receipt | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| App Cargo lock | `6915d6f5b0e485d0e116984480681c1df719a890af7652acb5eed4d04cababb3` |
| App source receipt | `3e5e05d6445cd49136b0b589f387a4330318d7f67e85507f6499508f91f1d84d` |
| Prepared Wasm, 357,141 bytes | `1ec8a04f521764fd352faddd727b94ae6b692c2ce1b98540cf12cc05c1517987` |
| Artifact manifest | `db796d873a61db8800f1d0140815cdee978f52ce925115c15e231c08a61c8590` |
| Wire descriptor | `fefb0de50b6a9c563676e4200e310261a5f4758cd4aa727b035725e2ac1c4f62` |
| Generated TypeScript client | `a51340fae18c82463d4616ada1486d97f816927e5f46565fef62646fde18516e` |
| Wire runtime and codec | `70b11be131233cd8f6e805d8429975c704fedc2d26cec9539e904178413774ab` and `a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a` |
| PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Installed acceptance runner | `880a65c716bf74895f28c9010de9074351384706e6d339632997e49c9fdcac6a` |
| Passing result | `f99dd4a397c2b9c3f7c8700b4e345bfb167e8a177be2336e1d44be726479d611` |

Reproducible app source, a build recipe and the runner are in the ignored `playground/xx8-wave6/`. Original source remains at `/tmp/rsx-xx8-wave6.9C4Y2n/app` for the absolute-path receipt. The build commands were `cargo generate-lockfile --offline`, `cargo metadata --offline --locked --format-version 1`, and `python3 "$sdk/tools/build-app.py" --manifest-path "$PWD/Cargo.toml" --out-dir "$private/artifacts-2" --name registry --offline --locked` after sourcing the bundle environment with a private Cargo home and target. The first failure is in `private/build-1.log`, the passing build in `private/build-2.log`, the selected package evidence in `private/package-check.json`, and the passing installed result in `private/results/acceptance-2.json` beside the original app.

The saved-source runner replayed the original receipts on a second fresh local canister and passed at 20:30:50.636 UTC. Run the same command from the repository root.

```sh
node playground/xx8-wave6/accept.mjs \
  --artifact /tmp/rsx-xx8-wave6.9C4Y2n/private/artifacts-2/registry \
  --host-tools /tmp/rsx-xx8-wave6.9C4Y2n/private/sdk-host/tools/pocketic-quickstart \
  --pocket-ic playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic \
  --result "$(mktemp -d /tmp/rsx-xx8-replay.XXXXXX)/acceptance.json"
```
