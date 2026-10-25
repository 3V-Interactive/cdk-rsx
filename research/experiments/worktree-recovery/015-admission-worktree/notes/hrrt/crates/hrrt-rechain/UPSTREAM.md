# Provenance

Heap adaptation of `rrt/crates/cdk-rsx-rechain` at `7bb84623`, itself a port of
Neutrinomic/rechain (MIT). Canonical encoding uses the unmodified
`cdk-rsx-candidx` crate. Block hashes, wire DTOs, replay fingerprints, reducer
prepare/commit order, bounded cleanup and adaptive certification preserve that
source. Private storage changes to ordinary Rust values and containers.

This first experiment rejects archive policies and does not port the Reader or
archive fleet. The matched Fourcans and Chat workloads do not use them. It must
not be presented as a complete production Rechain replacement.
