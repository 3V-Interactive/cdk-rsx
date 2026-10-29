# RRT reuse optimization source review

Reviewed `/srv/shared/code/newstack/playground/tripwire-heavy16-20261029/worktree` commit `51d416d7f708d9ca1c04369263519795458b2998` against `e5a830308f73e76b6d74def7a20195bb839047f9`. The SDK gitlink changes from `fe0bd48d72c939c81a5babd545b6d72027561d87` to `58fe22f45e3189ea374ddfc012c5b5a9fd701965`.

No correctness blocker or necessary simplification was found in the reviewed changes. This is a read-only source review, not a performance or complete-workload qualification. I ran no Cargo command, build or server and changed no SDK or RRT source.

## Validation and exact bytes

- `rrt/bench/fourcans/src/protocol.rs` and `workflows/fanout/operations.rs`: Observe admission preserves arbitrary-width Nat acceptance. Zero remains an empty magnitude; every nonempty canonical magnitude must end in a nonzero byte. Reading only that final byte preserves the complete Nat domain without narrowing ignored request values. The u64 stack producer uses the same compiled schema and minimal little-endian bytes as the original owned Nat producer. The optimized reply consumer checks the Nat domain, caller and optional-metrics flag before applying the existing u64-domain panic. Fixed metrics fields are all-bit-valid u64 values, so skipping their unused materialization drops no validation.
- `rrt/bench/fourcans/src/protocol.rs` and `ledger/mod.rs`: prepared Action encoding reuses the Command suffix of an immutable identity produced by `encode_command_option`. Envelope fields are private; its sole construction path forms that identity from the same action immediately before dispatch. The one variable field begins after the compiled OptionalCommand header. The independent Action encoder remains available, and the resulting permanent payload framing and complete `MAX_MESSAGE` check are equivalent. Replay identity construction itself is unchanged.

The relevant new tests are in `rrt/bench/fourcans/src/protocol/tests.rs`: `observe_stack_producer_keeps_exact_owned_contract_bytes`, `observe_admission_preserves_nat_validation_without_narrowing_values`, `observe_admission_reads_only_header_and_magnitude_end_bytes`, `observe_reply_stack_conversion_preserves_validation_and_values`, and `prepared_action_reuses_command_bytes_without_changing_permanent_payload`. They include zero, u64 boundaries, larger magnitudes, malformed canonicality, malformed caller/metrics, exact output bytes and the existing overflow-domain panic. I inspected these tests; their execution is owned by the root.

## Transport ownership and admission

`rrt/crates/cdk-rsx-reactor/src/transport.rs`, `transport/tripwire/mod.rs` and `transport/memory/v1.rs` move admitted payloads directly into the existing SharedSlice carrier and validate/adopt route bytes through SharedString. UTF-8 remains checked before a route becomes a valid SharedString. The previously reviewed SDK constructor checks the exact initialized pointer and length before publishing its owner, and its Building guard releases an unpublished allocation on native unwind. The relevant SDK APIs and proof are recorded separately in `sdk-api-review.md`.

The receive authentication, version, batch-size, sequence, duplicate, instruction-budget and accepted-prefix logic is unchanged. Descriptor materialization still leaves payload data lazy. Retained payload/route construction remains inside `frame.into()` after the per-frame admission gates; duplicates and an unaccepted suffix do not eagerly retain payloads. The `descriptor_materialization_keeps_body_lazy_then_retains_exact_final_allocation` test in `transport/tripwire/mod.rs` now also checks that the source wrote into the final retained allocation.

The outbound preallocation pass in `transport/tripwire/mod.rs` uses checked additions for operation, route and body byte lengths, followed by fallible exact reservation. It emits fields in the original order with unchanged framing. Existing validated settings and selected-batch limits bound the row/count arithmetic; the preallocation does not introduce an unchecked payload-length sum or bypass the complete output bound.

## Included SDK schema writer

I also inspected the included SDK changes in `ver1/crates/cdk-rsx-tripwire/src/builder/mod.rs` and `ver1/crates/cdk-rsx-tripwire-derive/src/lib.rs`. Generated schema halves are the original 16 hash bytes interpreted as two little-endian u64 literals. The static writer uses safe eight-byte array stores, the same const header bounds and the same output checks; it adds no unsafe code. Its three builder tests cover byte equivalence in unaligned storage, refusal before writes for a short buffer, and maximum-header/spare-storage behavior. Source correctness does not establish the resulting target instructions or heap-page savings; those require the root's exact compiled artifacts and measurements.

The root reported 45 native application tests, 24 native Reactor tests and doctests passing before the canonical build. Those are reported validation results, not independently rerun checks by this reviewer. The matched full Heavy16 benchmark remains the decision evidence for instructions, page fees, latency, completion and memory.
