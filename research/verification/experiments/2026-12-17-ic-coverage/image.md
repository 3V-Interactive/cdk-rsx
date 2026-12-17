# A valid module can load with a missing receipt

A stopped payment desk has paid once. Its heap and stable memory each
contain a marker at offset 16. The operator uploads snapshot metadata,
the complete Wasm module and the heap marker, then skips the stable
marker. The [installed probe](../../../../tests/pocketic/ic-image/README.md)
successfully loaded the image. Its stable marker was zero. Setting the
timer in the metadata replaced the live deadline. Omitting it left the
live deadline unchanged.

[ImageDesk](../../../../verification/proofs/app-kit/ImageDesk.tla)
treats the stable marker as the desk's only local receipt. Restarting
based on the heap marker alone lets the same request pay again.
An independent ledger knows that there was one payment. In the example
the operator keeps the destination stopped, takes a fresh ordinary
snapshot of the loaded state and checks its receipt against that record.
`NeverStale` exercises a controller overwriting the uploaded receipt
between a read and a load. An earlier read can miss the change.

## Recovery rule

Keep a separate good backup. Successful metadata replacement removes
the old snapshot before any module or memory slices arrive. Check an
authenticated manifest covering the correct source, destination,
operation history, code, globals, heap, stable bytes, chunks, certified
data and scheduling policy. Verify the staged image before loading and
keep the target drained under exclusive control through readback and
restart. If current independent history disagrees or cannot be obtained,
block new effects until reconciliation. A matching module hash alone
cannot establish that the restored state is current or complete.

## Specification and implementation

The [management methods](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L955-L1057)
and [abstract transitions](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L3615-L3960)
cover reads, metadata allocation, slice writes and load. The [source inventory](../../../../verification/tools/ic_services.toml)
pins the following paths under `rs/`.

- `execution_environment/src/execution/common.rs` lines 376–390
  and 617–664 distinguish snapshot viewers from controllers. A viewer
  can read both metadata and private memory. A viewer grant alone
  cannot change an image.
- `replicated_state/src/canister_state/canister_snapshots.rs`
  lines 349–403 and 479–577 cover zero initialization, slice bounds,
  page alignment and metadata limits. `execution_environment/src/canister_manager.rs`
  lines 2699–2958 and 3248–3262 show the canister version recorded
  at metadata creation, the 2,000,000-byte slice read limit and
  replacement timing. Returned metadata has no completeness indicator.
- In the same manager, lines 2484–2620 check module compatibility,
  restore supplied scheduling fields on uploaded images and reject
  inconsistent low-memory hook state. In
  `execution_environment/src/execution_environment.rs` lines 2604–2610
  a successful response also refreshes the hook against the new heap.
  The example grows from one page to two with a two-page limit and
  one-page threshold. Even when the hook field is absent, it can
  become ready.
- The abstract upload rule tests the snapshot source. The replica also
  marks a successfully loaded snapshot at its owner in
  `execution_environment/src/execution_environment.rs` lines 2297–2303.
  The manager rejects later writes at lines 2984–2992. The installed
  probe observed this refusal. The model tests both profiles. Applications
  should avoid relying on a portable write lock.

## Checked scope

[ICImageTransfer](../../../../verification/proofs/app-kit/ICImageTransfer.tla)
uses the [ordinary catalog](../../../../verification/proofs/app-kit/ICSnapshot.tla),
[stable pages](../../../../verification/proofs/app-kit/ICStable.tla) and
[chunk store](../../../../verification/proofs/app-kit/ICChunks.tla).
Use its own `Take` and `Load` to preserve provenance in a mixed catalog.
Read and write authority is evaluated on each operation.

TLC explored 46 states, reached 11 required scenarios and detected 13
deliberate faults. The three installed comparisons cover partial,
complete and omitted-timer loads on one stopped target. They do not
exercise the modeled payment or recovery procedure. The model uses a
single symbol for a compatible module, an exact symbolic digest for
one chunk, page-aligned memory, one external payment and trusted
readback. It assumes resource checks and Wasm validation as inputs.
It excludes timestamp encoding, privileged subnets, live callbacks in
the example, arbitrary migrations and cryptographic verification.
