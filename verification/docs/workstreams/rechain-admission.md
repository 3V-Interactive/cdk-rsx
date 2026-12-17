# Rechain admission, commit and replay

A business action and its retained record may have different bytes. The
[admission harness](../../proofs/rechain-admission/cases.rs) dispatches a
transfer whose public record contains the complemented amount and an
authorization byte. It reads the retained payload back, reverses that
transformation and runs the same reducer on an independent starting row.
The dispatch can also run with recording disabled.

## What runs

The [runner](../../tools/rechain_admission.py) stages the complete
[production dispatch, count and record methods](../../../cdk-rsx/crates/cdk-rsx-rechain/src/lib.rs).
It uses [block framing validation](../../../cdk-rsx/crates/cdk-rsx-rechain/src/block.rs),
[retained block save, load and size calculations](../../../cdk-rsx/crates/cdk-rsx-rechain/src/memory/mod.rs)
and the [parent hash carrier](../../../cdk-rsx/crates/cdk-rsx-rechain/src/memory/v1.rs).
The dispatcher issues the commit token after admission. The
[recorded adapter](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer.rs)
then commits the Store plan. The transfer decision, apply function and
ordinary Store bindings come from the [pure reducer fixture](../../proofs/rechain-pure/fixture.rs).

| Harness | Checked outcomes |
| --- | --- |
| `two_dispatches` | Start with 255 units and a symbolic untouched field. Transfer 1–127 units, then request 1–128. The second may fail application authorization, the record hook, the count cap or the byte cap. Verify refusal precedence, release of the loan, listener observation, sequence and local bytes, exact retained records, tip and replay. A refusal leaves the first action committed. |
| `boundary` | A payload one byte too large takes precedence over insufficient local bytes. A record fits at exact capacity. A one-byte shortfall refuses it. Compare the owner, payload, sequence, charge and listener. |
| `disabled` | For every initial `u64` sequence, a valid transfer consumes one number without retaining a record. Sequence exhaustion returns an outer overflow error before writing. |

The controls omit the append, swap the transformed bytes, undercount the
opening by one byte or retain the old sequence. Each must fail only the
joint admission assertion in `boundary` and reach all three of its covers.
The three positive harnesses require ten covers in total. The
[manifest](../../tools/rechain_admission.toml) binds the SDK inputs,
fixtures and mandatory assertions. Kani runs on native64 with unwind 6,
a separate `memcmp` bound of 36 and unwinding checks enabled.

## Limits

The [test context](../../proofs/rechain-admission/context.rs) supplies
ordinary `RefCell` owners, a two-slot retained queue, a one-chain lookup,
a deterministic parent link and an eight-byte header projection. The
42-byte admission boundary is specific to this projection. Real Wire
encoding, hashing, certification, blinding, direct stable recording and
persistent allocation need separate evidence. Blinded and direct storage
calls panic if reached. A listener reads the committed row and sequence.
The proof covers normal returns, including business refusals. It does
not establish rollback on an IC trap, installed Wasm behavior or replay
under arbitrary record policies, redaction, archival or application code.

## Run locally

Use a clean checkout and the [pinned Kani tools](kani-provenance.md).
The first two commands check tooling and source admission. The last
runs the three positive harnesses and all four controls.

```sh
python3 -B tests/verification/run.py test_rechain_admission
python3 -B verification/tools/checks.py audit rechain-admission
python3 -B tools/test.py run --task proof:rechain-admission
```
