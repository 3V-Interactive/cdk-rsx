# Secp256k1 candidate investigations

These notes describe investigated verification pipelines, public Q-window
choices and SIMD128 field candidates. Their source and measurement claims
retain the original recorded scope. They are not fresh qualification of the
relocated crate.

- [Checked inverse-hint pipeline candidates](pipeline.md).
- [Fresh Q-window candidates](q-window.md).
- [Public generator-window investigation](generator-wide.md).
- [Four-lane SIMD128 public-field investigation](simd128.md).

Use the [current package guide](../../../../cdk-rsx/ver1/crates/crypto/secp256k1/README.md)
for supported APIs and caller obligations.
