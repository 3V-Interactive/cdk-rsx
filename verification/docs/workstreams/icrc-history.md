# Verify an ICRC-3 history as a downstream reader

The [reader](../../proofs/icrc-history/HistoryReader.tla)
and [helper](../../proofs/icrc-history/ICRCHistory.tla) ship in the
optional ICRC family. The application supplies the block schema, hash
and certificate checks appropriate for its provider.

## Rehearse a three-block read

The [configuration](../../proofs/icrc-history/HistoryReader.cfg) accompanies
the example. Set `jar` to the [pinned JAR](async-delivery.md#run-the-checks)
and choose fresh directories.

```sh
cdk-rsx model export --target ic kit --standard icrc
cdk-rsx model check --target ic --standard icrc --tlc-jar "$jar" \
  --model kit/verification/standards/icrc/examples/HistoryReader.tla \
  --witness NeverArchivedRead --witness NeverFork --witness NeverExtended \
  --out-dir history-check
```

Open `NeverArchivedRead.log`. The ledger accepts amounts 42, 17 and
42. Block 0 moves to an archive. The reader pins block 2, reads 2 and
1 locally, then checks 0 against the parent link in block 1. Only a
verified batch can advance the saved checkpoint. In `NeverFork.log`,
even an authenticated extension of the right height fails to join the
saved chain. `NeverExtended.log` shows the normal extension succeeding.

Try removing `Valid(block)` from the acceptance guard in a private copy
of `ICRCHistory.tla`. Replace `--standard icrc` with
`--module path/to/ICRCHistory.tla` and use a fresh output. TLC reports `Checked` when
the amount has the wrong type but still produces the expected digest.
Restore the guard and replace the sample schema with yours.

## Provider contract and application policy

The [ICRC-3 standard](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/README.md)
specifies block maps, parent links, archive discovery and queries. The
ledger certifies `last_block_index` (zero-based unsigned LEB128) and
`last_block_hash`. Clients can verify blocks backwards from this pair.
A block ID travels beside its value. Validate both. Preserve all fields
including unknown extensions when hashing the value.

The example uses these additional choices.

- `H!Add(log, payload, Hash)` links a block to its predecessor. Empty
  history has a local sentinel and no usable certified tip. `H!Archive`
  moves any confirmed prefix into a single logical archive. Physical
  copies in flight, funding and discovery of further archive nodes are
  outside the model. `H!Route` abstracts a one-ID query and callback.
- `H!Pin(reader, ledger, cert)` assumes a verifier has already checked
  the IC certificate, delegation, certified data, witness tree and ledger
  identity. Supply the verified identity and authentication result.
  The application's clock policy sets `fresh`. A recent authenticated tip
  can describe an older prefix. It cannot establish that no later payment
  exists. Reject expired, replayed and lower tips. Keep a single pin
  through a read, even across a concurrent append or archive move.
- `H!Present(reader, id, block, Hash, Valid)` checks the next ID, schema,
  digest and final join to the previous checkpoint. A missing result
  leaves the cursor unchanged. The application may retry or discard the
  partial read. `H!Finish` returns the complete suffix in ascending order
  together with its checkpoint. Persist both in one update. The model
  makes no availability or eventual delivery claim.
- The example fixes the transfer schema except for the amount. The
  symbolic hash appends an amount to the predecessor sequence. It assumes
  distinct input byte sequences are distinguishable within this domain.
  `Nat(42)` and `Blob(0x2a)` have the same input bytes, so it deliberately
  equates their hashes. A verifier must check the transaction type and
  fields before crediting an account. No certificate implementation,
  canister binary, monetary balance or settlement path is proved here.

To compose with a transfer model, append the ICRC-3 block in the same
modeled transition as a successful ledger operation. Check that the
returned index equals the old chain length. Keep history unchanged on a
refusal or duplicate. Provide an encoder for the operation, source and
destination, amount, fee, timestamp and all other fields. For example,
the [ICRC-1 and ICRC-2 block schemas](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/README.md#icrc-1-and-icrc-2-block-schema)
distinguish the caller-supplied fee inside the transaction from the
ledger's effective fee at block level. An RSX Rechain header uses a
[different hash contract](../../../docs/orchestration.md#hash-contracts).

## Check a provider before relying on it

These source references describe the local IC checkout at
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Check the exact deployment
you use. The affected source files matched this commit at inspection.

- In `rs/ledger_suite/common/ledger_canister_core/src/`,
  `blockchain.rs` checks the parent in `add_block`. After the archive
  call, `ledger.rs` retires only the sent prefix in
  `remove_archived_blocks`, including on a partial failure.
- Under `rs/ledger_suite/icrc1/`, `ledger/src/lib.rs` implements
  `construct_hash_tree` and `icrc3_get_blocks`. The latter batches
  archive callbacks by destination. In `archive/src/main.rs`,
  `icrc3_get_tip_certificate` returns no certificate and
  `icrc3_get_blocks` reports its local length. Never replace the pinned
  ledger tip with an archive's length or a page boundary.
- In `packages/icrc-ledger-types/src/icrc/generic_value.rs`,
  `ICRC3Value::hash` delegates to `Value::hash`. Its nonnegative
  `Int` branch uses unsigned LEB128. For `Int(64)` this gives `40`,
  whereas [ICRC-3 hashing](https://github.com/dfinity/ICRC-1/blob/main/standards/ICRC-3/HASHINGVALUES.md)
  calls for signed LEB128, `c0 00`. Standard amounts use `Nat`.
  The ledger's `Block::block_hash` follows a separate CBOR path in
  `src/hash.rs`. This helper discrepancy alone says nothing about a
  deployed ledger's actual blocks.

## Repository regression

With the same JAR, run the [application regression](../../tools/icrc_history.py)
from the repository root in a fresh directory.

```sh
python3 -B verification/tools/icrc_history.py --jar "$jar" --output tmp/icrc-history-run
python3 -B tests/verification/run.py test_icrc_history
```

The runner pins both modules, configuration and TLC. It checks 744
distinct states, nine required schedules and twelve faulty variants.
Each mutation must break its named invariant on the expected action.
The separate Python reference checks all six published hash vectors and
the positive signed-integer boundary. The [unit tests](../../../tests/verification/test_icrc_history.py)
also exercise a three-value transfer chain. These are fixture checks
and do not establish correspondence to Rust or the symbolic model.
