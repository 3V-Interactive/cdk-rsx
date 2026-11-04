# Stable capacity proof manifest

The implementation is the SDK's complete `cdk-rsx-platform/src/stable_capacity.rs`.
The runner retains its bytes and compiles the proof as a child module. The adapter
suite also retains complete `StableMemory` and implementation items from
`wasm.rs`, with an explicit scalar page-count primitive and a trait signature
shell. Neither suite assumes the capacity algorithm as a trusted specification.
See [scope and findings](../../docs/workstreams/stable.md) for the native target,
source checkpoint, exclusive-authority premise and physical rollback limits.

| Suite | Required harness | Input scope and mandatory witnesses |
| --- | --- | --- |
| `direct` | `actual_constructor_full_domain` | Any `u64` page count; maximum valid cache and maximum `u64` rejected |
| `direct` | `actual_growth_full_domain` | Any reachable cache, `u64` request and `Option<u64>` response; no-op, maximum delta, overflow, exhaustion, full-width mismatched response |
| `adapter` | `actual_adapter_exclusive_growth` | Any valid physical page count, `u64` request and resource-failure bit; maximum delta, capacity error, overflow before primitive call |
| `adapter` | `actual_adapter_stale_lease_physical_growth_witness` | Concrete 0 → external 1 → actual 3 physical pages; unchanged zero cache and lease-corruption error |
| `direct-negative` | `negative_failed_growth_has_requested_capacity` | Reject only `NEGATIVE_CONTROL_STABLE_FAILED_GROWTH` |
| `adapter-negative` | `negative_lease_failure_rolls_back_physical_growth` | Reject only `NEGATIVE_CONTROL_STABLE_PHYSICAL_ROLLBACK` |

Qualified results: four positive harnesses pass, all eleven mandatory covers are
satisfied, and both named negative controls produce precisely their intended
counterexamples. These are loop-free finite-bitvector proofs over full admitted
domains, not sampled tests or restricted small page counts. The only growth
precondition is a cache state obtainable from the real constructor. The scalar
System API model is an explicit assumption about count effects, not a VM proof.

The optional `contracts-experimental` inventory is exactly
`constructor_contract`, `growth_contract` and
`cache_client_uses_checked_contracts`. It admits the maximum constructor value,
first constructor overflow, full `u64` overflow, no-op, maximum delta, growth
failure and stale lease. It remains **unqualified** because of verifier-internal
contract-depth warnings. `bad-producer` targets the exact `wrong_growth`
transition postcondition; `bad-consumer` rejects a client claiming capacity after
a failed growth. Positive or negative experiments do not erase that tool gap.

The runner checks the exact expected harness set, completed status, per-property
results, all mandatory covers, tool versions, native target and source hashes
before/after each run. Its unit tests reject a missing constructor or growth
producer even when report totals are adjusted to match, unfinished or vacuous
reports, and wrong-producer errors at another expression/function/source clause.
Run outputs, solver logs, staged source and manifests are ignored under
`verification/tmp/runs/`; only this authored manifest, harnesses and runners are
committed. No verification annotation enters production code.
