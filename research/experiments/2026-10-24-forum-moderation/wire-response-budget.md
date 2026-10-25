# Moderation Wire response allowance: allocation, not text-byte nodes

Source-only review, 2026-10-24. No SDK/app edits, builds, tests, Cargo or PocketIC calls. Evidence is the local saved `playground/forum-moderation-20261024/results/forum-native-03.log` and the current unchanged SDK visitor implementation. Root owns the app limit/test changes and qualification.

## Finding and bounded app fix

The twenty-body review fixture is guaranteed to exceed the old **allocation accounting** ceiling. Raising `RESPONSE.nodes` from 65,536 to 131,072 alone cannot fix it. Native string/byte visitors charge their byte length against allocation, not one node per text byte.

Recommend app-local `RESPONSE.allocation = 1024 * 1024`, retaining the existing 192 KiB encoded-byte cap and depth 32. The original 65,536-node cap is already ample for the ordinary fixed twenty-record shape; 131,072 remains finite if root elects to keep it, but is not the causal fix. Do not change SDK visitors or production business-count/text limits.

The relevant exact arithmetic is:

| Quantity | Bytes |
|---|---:|
| Old allocation allowance | 768 KiB =786,432 |
| Reserved byte allowance (`limits.bytes`, not actual payload length) | 192 KiB =196,608 |
| Remaining decode accounting budget | 576 KiB =589,824 |
| Twenty maximum body byte lengths | 20×4,096 =81,920 |
| Conservative body debit alone | 8×81,920 =655,360 |
| Shortfall before any record/seed/field debit | 65,536 |
| Lower bound on total allocation allowance, bodies alone | 196,608+655,360 =851,968 =832 KiB |

There is additional accounting for `size_of` visitor values, sequence seeds, options, vectors, records and scalar fields. Therefore832 KiB is a lower bound, not an exact sufficient limit. A 1 MiB cap leaves 196,608 bytes above this body-only lower bound for those ordinary metadata debits. The exact existing round-trip fixture must establish sufficiency; this review did not run it.

## SDK predicate chain

- [`cdk-rsx/src/wire.rs:12,27`](../../../ver1/crates/cdk-rsx/src/wire.rs) forwards encoding/decoding to `cdk_rsx_wire`, which reexports `ic_wire::native` at [`cdk-rsx-wire/src/lib.rs:8`](../../../ver1/crates/cdk-rsx-wire/src/lib.rs).
- [`native/mod.rs:20–27`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/mod.rs) initializes `nodes = limits.nodes` and **`heap = limits.allocation.saturating_sub(limits.bytes)`**. The full configured byte cap is reserved, even for a shorter encoded value.
- [`native/mod.rs:34–48`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/mod.rs) has `enter_many`: subtract node count, check depth and `bytes(size)`, then publish the reduced node allowance. Ordinary `enter` uses count1.
- [`native/mod.rs:51–62`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/mod.rs) has **`bytes.checked_mul(8)`** and checked subtraction from the remaining heap budget. Refusal sets the same generic `Error::Limit` flag as a node/depth refusal; the error enum alone does not identify the exhausted dimension.
- [`native/decode/mod.rs:99–138`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/decode/mod.rs) admits each string/byte value with `budget.enter(depth, size_of::<V::Value>())` before calling its checked visitor. [`Seed::deserialize:34–45`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/decode/mod.rs) additionally charges the typed element seed.
- **All six text/byte visitor paths**, [`native/decode/mod.rs:333–369`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/decode/mod.rs), call **`budget.bytes(value.len())`**, then forward to the underlying visitor. They do not call `enter_many(..., value.len())` and do not debit text length from `nodes`. The length is UTF-8 bytes, not Unicode scalar count. The same conservative length debit also applies to borrowed text/bytes.
- [`native/mod.rs:311–330`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/mod.rs) rejects oversized input bytes before decoding, creates this budget, and maps an admission refusal to `Error::Limit`.

The existing source regression [`borrowing_keeps_input_admission_and_uses_the_borrowed_value_geometry`](../../../ver1/crates/cdk-rsx-wire/tests/bounded_decode.rs:307) is especially direct evidence: a three-byte borrowed string succeeds with **nodes 1** and allocation exactly `input_len + (size_of::<&str>() + 3) * 8`, while one less allocation byte fails. It is an existing test inspected here, not a newly run result.

## Why encode passed and the other fixtures passed

`forum-native-03.log:4171–4172` reports the review fixture's `Limit` at `moderation/routes.rs:383:69`, the decode unwrap; line 381's encode already succeeded. That is consistent with the implementation, not evidence that the bytes are malformed. Encoding uses already-live values: [`native/encode/mod.rs:13–27`](../../../ver1/crates/cdk-rsx-ic-wire/src/native/encode/mod.rs) charges traversal via `enter_many(depth, 0, 4)` rather than the decoder's typed/length allocation debits. `serialize_str`/`serialize_bytes` at lines78–83 simply forward the live text/bytes. Output byte/allocation bounds still apply, but encode acceptance does not prove decode acceptance under the same allowance.

The full CaseAction request's 4096-byte note passing under 64 KiB allocation and 8 KiB bytes is also expected: its remaining 56 KiB exceeds the note's 32 KiB conservative length debit, leaving room for the bounded request's fields. Its 4096-node allowance is not a per-character ceiling.

The twenty-message response test passed in the same native03 log. Its endpoint uses **1 MiB allocation and 128 KiB bytes**, leaving 896 KiB of decode budget, enough for the identical 640 KiB body-length debit plus its ordinary record overhead. This independent app example agrees with the allocation diagnosis.

## Useful app regression and documentation wording

Root should retain the actual maximal response encode-and-decode test with maximum-width metadata and twenty 4096-byte strings. A useful negative control is that the old768 KiB allocation still refuses this response even with nodes 131,072; a positive control uses1 MiB allocation. Neither requires SDK changes. Request and response shapes need their own finite visitor budgets.

Suggested documentation text: “Wire byte, node, depth and allocation allowances constrain different work. Native string/byte decoding conservatively debits eight times the byte length plus typed visitor/seed geometry from `allocation - bytes`; encoded length fitting the byte cap does not prove decode admission. An allocation allowance is an accounting ceiling, not a buffer allocated at entry. Size each bounded DTO with a maximal round trip rather than inferring node count from text bytes.” This refines the existing guidance in [`docs/wire.md:56–67`](../../../docs/wire.md); no living SDK documentation was edited here.


## Integrated result

The app adopted the 1 MiB allocation ceiling and retained the original encoded,
node and depth caps. The maximum twenty-body encode/decode test passes in both
native configurations at `d9fa3d6d`; the SDK implementation is unchanged.
