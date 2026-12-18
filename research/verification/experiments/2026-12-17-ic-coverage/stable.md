# A failed grow can still commit earlier writes

An update records an attempt, then asks for another stable page. A
capacity refusal returns `-1`. Returning normally at that point can
commit the attempt. Publishing a pointer to the missing page would
corrupt the example's index. A later trap in that same update discards
the attempt, growth and provisional bytes together.

[StableDesk](../../../../verification/targets/ic/examples/StableDesk.tla)
writes across a 64 KiB boundary. It reads two bytes back into a
different heap location before publishing their presence. A later
invalid access tests rollback even after publication. A second turn
that traps cannot roll back a previous committed publication. A query
can observe staged writes within its execution but cannot persist them.

## Two details to include in application models

1. **Growth has three outcomes.** The
   [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#system-api-stable-memory)
   documents the previous page count on success and `-1` on failure.
   The reviewed replica also traps on an insufficient cycle balance
   or exceeded cycle reservation limit during allocation. Model this
   independently of ordinary capacity refusal. Exact costs and resource
   admission decisions remain inputs.
2. **Check both ranges, even for zero length.** Starting exactly at the
   end with length zero is legal. The specification tests the ends of
   both ranges, including when a start alone is beyond the end.
   The reviewed replica returns immediately on zero length before
   either check. [ICStable](../../../../verification/targets/ic/ICStable.tla)
   models both interpretations. It uses the System API argument order
   and stated copy direction. The last assignment of the pinned
   [abstract read rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L6119-L6124)
   uses an undeclared source name and places the result at the stable
   offset. Both the prose and the implementation put it at the heap
   destination.

The SDK's [stable adapter](../../../../cdk-rsx/crates/cdk-rsx-platform/src/wasm.rs)
lines 381–387 and 411–466 checks the stable range even for an empty
slice. A capacity refusal propagates through the
[exclusive capacity cache](../../../../cdk-rsx/crates/cdk-rsx-platform/src/stable_capacity.rs)
without updating its length. The raw System API model does not prove
either adapter or the Hylix persistence protocol.

## Source and controls

The review began at harness `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. In the linked
spec revision see `canister-interface.md` lines 106, 124 and 743–807
and `abstract-behavior.md` lines 1414–1497, 1505–1519 and 6101–6124.
The local tree at `/srv/shared/ic` was based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` with instrumentation.
Relevant paths under `rs/` are as follows.

- `embedders/src/wasm_utils/system_api_replacements.rs` lines 191–241
  grow and check native growth. Lines 493–589 and 731–754 cover reads.
  Lines 972–1067 and 1167–1176 cover writes. Both operations check
  nonzero stable ranges for wraparound.
- Under `embedders/src/wasmtime_embedder/`, `linker.rs` lines 1314–1356
  forward the maximum and map the grow result. `system_api.rs` lines
  3538–3587 distinguish allocation refusal and cycle-related traps.
- Under `execution_environment/src/execution/`, `call_or_task.rs`
  lines 680–741 separate replicated queries from updates.
  `common.rs` lines 1070–1129 apply the accepted memory changes.

A separate local Wasm probe started with one heap page and no stable
pages. Both `stable64_read(65537, 1, 0)` and
`stable64_write(1, 65537, 0)` returned normally. Reading one byte at
stable offset 1 trapped. Growing by one page and then requesting
`u64::MAX` pages returned 0 and −1, leaving one committed page. The next
update grew a second page, wrote a marker and trapped on a one-byte
write from heap offset 65536. A query observed one page and marker 0.
The binary under test was PocketIC SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
This was an independent spot check. It did not trigger a funding trap.

TLC 1.7.4 explored 180 states, reached ten required paths and caught
eleven deliberate faults. The example uses one heap page, at most
two stable pages and sparse byte maps. It models stable64 on small
nonnegative ranges that fit TLC's integers. It excludes the deprecated
32-bit stable API, arbitrary machine-width arithmetic, unmodeled growth
constraints, instruction costs and exact cycle balances.
