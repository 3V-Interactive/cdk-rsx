# Crypto release probe

Build a standalone canister from staged SDK crate archives and install its
canonical wasm64 image on pinned PocketIC. The generated IC Wire client checks
prepared and four-lane SIMD Ed25519 against an RFC 8032 signature, a changed
message, a weak key, a noncanonical scalar and a short signature. It checks
selected and portable BLAKE3 against official vectors and checks that the
selected wasm64 backend reports SIMD degree four. The root keeps no crypto
inputs or state. These are installed correctness and package selection checks.

Run from the repository root with the pinned PocketIC executable in
`POCKET_IC_BIN`.

```sh
rsx_probe="$(mktemp -d /tmp/rsx-crypto-release.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py --output "$rsx_probe/stage" \
  --stage-consumers tests/canisters/crypto-release-probe

sdk="$rsx_probe/stage/cdk-rsx-0.1.0"
app="$rsx_probe/stage/consumers/crypto-release-probe-canister"
export CARGO_HOME="$rsx_probe/cargo-home"
export CARGO_TARGET_DIR="$rsx_probe/target"
export TMPDIR="$rsx_probe/build-tmp"
mkdir -p "$CARGO_HOME"
cp "$rsx_probe/stage/consumer-home/config.toml" "$CARGO_HOME/config.toml"
source "$sdk/tools/env.sh"
python3 "$sdk/tools/build-app.py" --manifest-path "$app/Cargo.toml" \
  --out-dir "$rsx_probe/artifacts" --name crypto-release --offline --locked

npm ci --ignore-scripts --prefix tests/pocketic
node tests/pocketic/crypto-release/run.mjs \
  --artifact="$rsx_probe/artifacts/crypto-release" \
  --pocket-ic="$POCKET_IC_BIN" --result="$rsx_probe/result.json"
```

The staging receipt records the selected Cargo archive checksums and app lock.
The runner verifies the prepared build receipt and PocketIC digest, then
records the result and artifact identities. Keep their original paths for
verification. [Release rehearsal](../../../docs/building.md#rehearse-the-quickstart-release) ·
[Curve vectors](../../../cdk-rsx/crates/crypto/curves/tests/independent_vectors.rs) ·
[BLAKE3 vectors](../../../cdk-rsx/crates/crypto/hash/tests/vectors/blake3-official.txt)
