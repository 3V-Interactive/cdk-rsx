# Frozen public verification fixtures

`bip340.csv` is the main family's unchanged copy of all 19 official BIP340
vectors. Source and the selected CC0-1.0 code/vector license option are recorded
in [licensing](../../LICENSING.md).

`independent-ecdsa.csv` contains all 306 saved public independent Python
integer-inversion/affine-group oracle rows, including malformed encodings, both
S signs, infinity cancellation and four valid x(R)>=n cases. Original bytes and
expected verdicts are unchanged. The producer converts only valid rows with
`experimental::ExplicitRSignature::from_standard`; that conversion includes
individual verification and runs outside aggregate operations.

Both files were copied from [the main family's vector directory](../../../secp256k1/tests/vectors/README.md).
Local/source hashes and the original independent JSON identity are recorded in
[provenance](../../PROVENANCE.json) and [the source family](../../../secp256k1/PROVENANCE.json).
Fixtures are synthetic public test data. No signing key may provision a live
account, and no signing operation is added to this batch crate.
