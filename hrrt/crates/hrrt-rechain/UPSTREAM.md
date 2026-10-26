# Provenance

Heap adaptation of `rrt/crates/cdk-rsx-rechain` at `7bb84623`, itself a port of
Neutrinomic/rechain (MIT). Canonical actions now use typed headerless
`ic-wire = 0.4.4` through the shared `cdk-rsx-wire` crate, per the user’s explicit
internal-format redesign. Old Candid block readers are removed. Block hash
framing, selected replay identity bytes, reducer prepare/commit order, bounded
cleanup and adaptive certification preserve the source semantics. Public block
queries use bounded Wire. Private storage changes to ordinary Rust values and containers.

This first experiment rejects archive policies and does not port the Reader or
archive fleet. The matched Fourcans and Chat workloads do not use them. It must
not be presented as a complete production Rechain replacement.

Blocks use BLAKE3 with the `blake3-parent-payload-v2` identifier and the
unchanged `rc` / optional-parent / exact-payload frame. Replay keys use BLAKE3
with the `rechain:idempotency:blake3:v1` domain and unchanged field framing.
IC certification retains the mandated SHA-256 tree contract through Newstack
crypto's optimized backend. No old hash format or conversion is supported.
