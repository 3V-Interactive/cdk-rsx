# Source provenance

This Apache-2.0 source fork keeps the candid_derive 0.10.38 license and upstream README.
[UPSTREAM.json](UPSTREAM.json) pins the published archive, upstream commit,
selected optimization and every reference Rust source hash. The dated research
copy remains immutable. The active SDK uses this package directly, without a
consumer patch or a second canister Candid runtime.

The runtime and derive logic comes from qualified experiment
`ee0667f9c45e900da62ad4934123e78959b7a6ed`. Production packaging uses the
repository's edition 2024 and compiler pin; the derive's local `gen` identifier
is renamed `generated` because `gen` is reserved in that edition; four redundant
`ref` pattern modifiers are removed under the new match ergonomics. No codec
algorithm changes accompany this move. Native and Wasm qualification of the
production copy is separate from the historical measured artifact.

Typed tuple encoding assumes each compiled Candid schema is independent of
mutable runtime state. A custom runtime-dependent type uses a fresh
`IDLBuilder::new` or its own uncached argument encoder. Incoming header reuse
requires an exact prefix and current bounds; message values are never cached.
Its 4 KiB/256-entry eligibility thresholds are metadata admission bounds,
not a bound on all cached type metadata or heap memory.
