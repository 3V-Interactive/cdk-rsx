# Working on crypto

Read [README](README.md), [TODO](TODO.md) and [measurement](../../../../benches/crypto/README.md).
The parent harness and SDK instructions apply. Neighboring projects are
read-only source references. Do not change SDK runtime or allocator behavior
without measured benefit and matched RRT Heavy16 qualification.

Keep reusable primitives in `<family>/`, operation fixtures in repository-root `benches/crypto/cases`
and IC lifecycle/timing/trace code in repository-root `benches/crypto/canister` and the host runner.
Algorithms acquire no ambient randomness and import no IC API. Use typed fixed
keys/nonces, borrowed buffers, explicit secret wiping and standard checked
decoding. Secret operations retain constant-time established arithmetic;
variable-time verification operates only on public data.

Copy upstream code only with license, source identity and local-change records.
Preserve exact validation/format contracts. Nonstandard inverse signatures,
explicit-R batches, independent HPKE record protocols and FourQ are explicitly
experimental. A benchmark-only deterministic RNG is not a production RNG.
Known-answer and differential tests precede cost comparisons.

Stage inputs in separate calls. Preserve raw body counters and authoritative
whole-message instructions separately. Report preparation, loop controls,
page admissions, scratch layout and verification coverage honestly. A skipped,
failed or extrapolated operation is not a measured successful operation.
Keep bounded traces and profiling completeness flags; use the exact prepared
artifact and its matching source/DWARF receipts for attribution.

Root orchestrator owns workspace resolution, lockfile, registry and shared
compilation. Family agents edit only their assigned crates/case modules.
Use at most five active agents and one build owner per target/cache.
