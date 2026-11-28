# Signed release registry

A controller enrolls Ed25519 public keys for a small release registry. A relay
can submit a signed release for the `milltown-kit` project. The canister hashes
the submitted artifact with BLAKE3 and checks the signature over a fixed domain,
project identifier, big-endian version and digest. A public query returns the
accepted version, key, digest and signature. Signer allowlist and release index
are separate Nyxus maps in one private Store owner. The canister keeps the
manifest and discards the transient artifact bytes. It admits one publication
per version and limits submitted artifacts to 1–1,024 bytes.

The host fixture signs with Node's OpenSSL Ed25519 and hashes the artifact with
the installed `@noble/hashes` 1.8.0 JavaScript implementation. It verifies the
query's returned signature against the recorded version and digest. Both
synthetic keys and test artifact bytes are generated from fixed inputs. The
host uses the actual generated IC Wire client for every application call.

The day-two feature changes the prototype in place. Only the controller can
revoke a key. A revoked key cannot register future releases or replay its
accepted publication. Previously published manifests remain readable and
independently verifiable. A second authorized signer can publish a new release.

## Installed results

The baseline passed five groups on a fresh local canister. A noncontroller
could not enroll keys, and a weak public key and a valid signature from an
unlisted key were refused. An enrolled signer produced a release with the
independently computed digest
`cbb898b1cdbf4b4cd6c6ab8b14e497b29d3c901c06d7cd716db61b9b26791d85`.
Changing the signed version or artifact, or shortening its signature, left the
release absent. Replaying the original request or submitting a differently
signed digest for the same version preserved the exact original manifest and
count. The 1,135-byte largest legal publish request and 143-byte largest reply
both passed. The canister returned a typed refusal for a well-formed request
with a 1,025-byte artifact and kept the release count unchanged.

The day-two image passed all five groups again on its own fresh local canister.
The added revocation group verified a refused noncontroller, idempotent
removal, rejection of old and fresh submissions from the revoked key,
unchanged historical manifests, and a fresh release signed by a separately
enrolled key.

| Stage | Canonical build | Installed oracle | Verified inputs and outputs |
| --- | ---: | ---: | ---: |
| Baseline, clean target | 257.37 s | 5.20 s | 1,618 |
| Revocation, same target | 24.06 s | 5.87 s | 1,619 |

Copying the existing dependency registry took eight seconds. Initial app
authoring and locked dependency preparation took about 76 seconds from that
point to the first canonical build launch. The native descriptor build
accounted for 186 seconds of the cold canonical build, with
`cdk-rsx-crypto-hash` compiling for most of that phase. The next iteration
reused the private target and dependency cache. The installed timings cover
local PocketIC startup and the full oracle. These timings describe one trial
and do not compare app or SDK performance.

## Authoring routes

- Early authoring started from Quickstart and the Store conventions. The
  [creation skill draft](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md)
  arrived before the first build and confirmed the locked build, Wire limits,
  and generated callback pattern used to test the app.
- [Quickstart](../../../../tests/canisters/quickstart/README.md) and the
  [Store conventions](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)
  kept the persistent records in `registry/memory/v1.rs`. The root pins the
  child version and only attaches and binds it. The owner version also contains
  the framing helper that determines the meaning of retained signatures.
- The [crypto families](../../../../cdk-rsx/crates/crypto/README.md) link to
  [Curves](../../../../cdk-rsx/crates/crypto/curves/README.md) for strict
  single-message verification and
  [Hash](../../../../cdk-rsx/crates/crypto/hash/README.md) for the SDK's pinned
  BLAKE3. Each family's manifest supplies the direct path dependency. The app
  imports `cdk_rsx_crypto_curves::ed25519::PublicKey` and
  `cdk_rsx_crypto_hash::blake3` for strict single-signature verification and the
  digest in Wasm.
- [Wire authoring](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)
  explained the byte-buffer adapter and full-frame cap. Byte caps are 1,152
  for publish requests and 160 for release replies, independent of the
  domain's artifact and fixed-width key/signature checks.

Both canonical builds and fresh installs passed at the first attempt. Useful
skill details were the explicit engine derive edge, the distinction between
the app lock and the SDK lock, and the generated client import pattern. The
first lane draft routed Ashroot and workflows directly. A similarly short
crypto-family link lets an agent reach the correct strict verification API
and Cargo manifests without guessing crate names or adding independent Wasm
crypto packages. For a generated reply enum, the runtime returns
`{tag, value}`, with `null` for a unit case. The harness asserts this shape
inside the outer `{ok}` or `{err}` result.

## Build and replay

The trial uses unified revision
`3909f1346a7d993ce1e56310e4844d0ae5dfdb84`, SDK Git tree
`693b4c89854bbdd94b365b7a4d92c468763bab36`, pinned Rust
`nightly-2026-10-15` (`7df81381d027710708209f36b98d11b1c88f8d2e`),
and PocketIC 16.1.0 SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Node v24.22.3 uses its OpenSSL 3.6.5 implementation for the signing oracle.

| Canonical output | Baseline SHA-256 | Revocation SHA-256 |
| --- | --- | --- |
| Prepared Wasm | `63e92aea9872728d01f63f315190210f86d87df29da3e46fcede0d62e0ba5ef1` | `9dd0284c70236aafa607109a25f2e8e7b1a96efcd0b9aee4b31abcef006b1941` |
| Wire descriptor | `0ce74a2c33501c4e48feabeefc098895c8d741e35417a13f1d26a699c07ca159` | `c9fb6541d0c304ab4721199cdfad9d032a2dabd6b91ba99068c4d110e42aac75` |
| Generated client | `aba1e82a954857deacb9baba0eb151ca0031491c07f26ce4e481e40a20df5a8b` | `c7f529e32c3ca2ba707a0b6f8b394b422860409dd9accead37d7a3672c035158` |

The 1,589-file SDK source closure hashes to
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`.
The nine-file baseline app closure hashes to
`a342ba378290e69ab57e390010081d8433cfc3a063fca4980b7723741309b969`.
The ten-file revocation app closure, including the retained runner, hashes to
`376279c6342ab099c2e187856236c88e84afea0882c1b313fdd9ce354f96c5dd`.
Hashes are over `<sha256> <bytes> <root-relative path>\n` records sorted by
path. The verified generated runtime and codec are byte-identical between
artifacts.

The canister is in the ignored `playground/xx8/` directory. It uses the
wave's common frozen SDK checkout and a private cache copied from the existing
`tmp/round3-handling/wire/cargo-home/registry` seed. From the repository root
with the pinned inputs available:

```bash
wave="$PWD/tmp/ai-app-trials-wave-2"
lane="$wave/xx8"
app="$PWD/playground/xx8"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target"
export TMPDIR="$lane/temp" CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0
source "$wave/source/tools/env.sh"
cargo fetch --manifest-path "$app/Cargo.toml" --locked --offline
cargo fetch --manifest-path "$wave/source/cdk-rsx/Cargo.toml" --locked --offline
artifacts="$(mktemp -d "$lane/registry-replay.XXXXXX")"
python3 "$wave/source/cdk-rsx/tools/build-app.py" --manifest-path "$app/Cargo.toml" \
  --out-dir "$artifacts" --name registry --offline --locked
RRT_PIC_STATE_DIR="$lane/pic-state" \
  env -u RRT_PIC_SERVER_URL -u LD_LIBRARY_PATH -u LD_PRELOAD node "$app/run-registry.mjs" \
  --repo="$PWD" --stem="$artifacts/registry" \
  --pocket-ic="$PWD/tmp/pr-benchmark-server-download/pocket-ic" \
  --result="$artifacts/result.json" --revocation
```

Each prepared install uses a new local canister. The scenario checks
prototype iteration and uses no production compatibility promise.
