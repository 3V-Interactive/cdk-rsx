# Experimental leanXMSS verification

This crate checks public signatures for the fixed parameter set in
[leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_xmss).
It provides no signing, leaf reservation, replay protection or key storage.
The scheme is experimental and incompatible with standardized XMSS.
The verifier has had no independent cryptographic audit.

## Exact byte inputs

| Argument | Bytes | Encoding |
| --- | ---: | --- |
| Public key | 36 | Merkle root then public parameter P, 18 bytes each |
| Message | 36 | Raw fixed-length bytes |
| Signature | 1,894 | Little-endian u32 leaf index, 18-byte randomizer, 72 chain values and 32 siblings from leaf to root, each value or sibling 18 bytes |

All entry points reject missing and trailing bytes. Each hashes the supplied
randomizer, P, root, framed context, message and **big-endian** leaf index
with Keccak-256. The first 18 digest bytes contain 72 two-bit digits, high
bits first. Their sum must be 147. Verification reconstructs every WOTS+C
endpoint and folds the path to the claimed root. It accepts all u32 indices.
A verifier cannot tell from the wire encoding which keys were pruned or
whether a signer has reused a leaf.

## Verification paths

- `verify_bytes(pk, message, sig)` uses scalar fixed-size hashes.
- `verify_bytes_paired(pk, message, sig)` pairs independent chain steps in
  a single signature. The digit sum leaves 69 steps. Each chain ID occurs
  at most three times in a row, so pairing slots 34 apart always advances
  two different chains. The last step runs alone.
- `verify_bytes_x2(pks, messages, signatures)` takes three arrays of two
  slices and returns two independent booleans. Each lane uses its own key,
  message, chain positions, leaf and siblings. For two admissible codewords
  the two lanes pair every permutation. If one input has the wrong length
  or digit sum, the other still receives a complete check.

All three operate on borrowed bytes with stack storage and variable time on
public inputs. A chain buffer holds the 1,336-byte leaf hash input and 72
positions. Paired paths also use a 69-byte schedule per active record. Hash
states, blocks and compiler temporaries are additional. Enable the
`wasm-simd` feature and target `+simd128` for WebAssembly SIMD128. Other builds
emulate the two lanes in scalar arithmetic. The verifier caches no state or verdicts.

## Provenance and tests

The pinned algorithm and test vectors come from leanEthereum under its
[MIT license](LICENSE-leanVM). This implementation uses the SDK hash crate,
borrowed fixed-size parsing and local scheduling based on the SDK leanSPHINCS
verifier. The upstream known answer uses a synthetic cached tree level.
It tests the encoding and verification equation without constructing all
2³² one-time keys. The two off-sum vectors recover the correct root if the
digit-sum check is omitted.

With a clean pinned checkout at `$LEANVM`, run from the repository root

```sh
source tools/env.sh
python3 cdk-rsx/crates/crypto/lean-xmss/tests/vectors/extract.py "$LEANVM"
cargo test --manifest-path cdk-rsx/Cargo.toml -p cdk-rsx-crypto-lean-xmss --locked --offline
```

Two additional tests read disposable inputs from the benchmark generator.
`LEAN_XMSS_VALID` and `LEAN_XMSS_INVALID` select matching public records,
and `LEAN_XMSS_TRACE` selects intermediate results from leanVM. Run with
`-- --include-ignored` to check all three files. The [Wasm probe](tests/run-wasm.sh)
accepts the valid and invalid files as arguments and executes the public API
tests on wasm32 and wasm64 in Node.
