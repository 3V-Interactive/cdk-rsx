# Provenance

Heap adaptation of `rrt/crates/cdk-rsx-rechain` at `7bb84623`, itself a port of
Neutrinomic/rechain (MIT). Canonical actions now use typed headerless
`ic-wire = 0.4.4` through the shared `cdk-rsx-wire` crate, per the user’s explicit
internal-format redesign. Old Candid block readers are removed. Block hash
framing, selected replay identity bytes, reducer prepare/commit order, bounded
cleanup and adaptive certification preserve the source semantics. Public block
queries still use Candid. Private storage changes to ordinary Rust values and containers.

This first experiment rejects archive policies and does not port the Reader or
archive fleet. The matched Fourcans and Chat workloads do not use them. It must
not be presented as a complete production Rechain replacement.
