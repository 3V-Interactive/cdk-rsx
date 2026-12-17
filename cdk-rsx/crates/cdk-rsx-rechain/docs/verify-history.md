# Verify a certified Rechain history

The road closure starter checks the notices it wrote and the index reported
by `certified_tip`. The [worked verifier](verify-history.mjs) also authenticates
the published tip and checks every original record leading to it. It uses
the starter's generated IC Wire client and the local PocketIC instance
created by `cdk-rsx upgrade rehearse`.

## Run the example

Use Node.js 24 and set `POCKET_IC_BIN` to the absolute path of PocketIC
16.1.0. The starter pins `@dfinity/pic` 0.16.1 and `@icp-sdk/core` 6.1.0.
Add BLAKE3 to the host test dependencies and copy the module from the
resolved Rechain package.

```sh
cdk-rsx new road-closures --example rechain
cd road-closures
cdk-rsx build --out-dir ../road-closures-v1
npm install --prefix test --ignore-scripts --save-exact @noble/hashes@1.8.0
cp "$(cdk-rsx docs cdk-rsx-rechain docs/verify-history.mjs)" test/
```

In `test/rehearse.mjs`, replace the `assertTip` function with the following
code. After checking the real reply, it flips one bit in a copy of the
reported hash and checks that the verifier rejects it.

```js
import { verifyHistory } from './verify-history.mjs';

async function assertTip(ctx, image, blocks) {
  const { callAs, pic } = ctx;
  await pic.advanceTime(1001);
  for (let round = 0; round < 6; round++) await pic.tick();
  const proof = (await callAs(visitor, image, 'certified_tip')).ok?.some;
  await verifyHistory(ctx, image, blocks, proof);

  const changed = structuredClone(proof);
  changed.tips[0].tip.value.hash[0] ^= 1;
  await assert.rejects(verifyHistory(ctx, image, blocks, changed), /reported hash mismatch/);
}
```

Pass the complete `blocks` array from `readHistory` in both calls. Use
`await assertTip(ctx, baseline, blocks)` in `seed` and
`await assertTip(ctx, current, blocks)` in `verify`. Run the same-image KEEP
with a fresh report path.

```sh
manifest=../road-closures-v1/road-closures.manifest.json
mkdir -p ../road-closures-checks
cdk-rsx upgrade rehearse --baseline "$manifest" --candidate "$manifest" \
  --scenario test/rehearse.mjs --output ../road-closures-checks/verified-history.json
```

The scenario verifies nine notices before KEEP and 64 after the remaining
writes. Advancing the local clock and ticking lets Reactor publish deferred
tips. A fresh certificate can cover a tip that still lags a recent write.
If the expected index has not appeared, wait for publication and retry.
Keep the index check.

## What the verifier checks

1. **Verify the certificate** against the CLI's single local subnet using
   its public key and simulated time.
   `Certificate.create` checks the signature, delegation if present and time
   for the expected canister. The time offset keeps the agent's five-minute
   freshness window active. On ICP use the trusted network root key, the
   expected canister ID and a reliable client clock. Never take the key or
   clock from the response being verified.
   [IC certified variables](https://docs.internetcomputer.org/guides/backends/certified-variables/)
2. **Authenticate the witness** by decoding the CBOR `hash_tree` and
   reconstructing its SHA-256 root. Require equality with the certificate's
   `canister/<raw canister ID>/certified_data` leaf. The witness may include
   a pruned sibling when the canister also certifies an application subtree.
3. **Rebuild the V3 chain** using the deployment's expected source, genesis,
   chain and record contract. Check consecutive indices from zero and
   each parent hash. Recompute the [BLAKE3 commitments](../README.md#v3-commitments-and-replay)
   using the exact payload and opening. Take the header schema from the
   trusted `history_page` descriptor. Encode `[header]` as a sparse tuple
   and remove the final empty extension byte only from that frame.
4. **Compare the authenticated leaves** under `rechain/chains/<chain byte>`.
   The starter uses the single byte `00` for chain zero. Require a `state` byte
   of `02` for a populated tip. Match `last_block_index` to the unsigned
   LEB128 encoding of the final zero-based index and `last_block_hash` to
   the final 32-byte digest. Check the separate `proof.tips` summary against
   the same values. Missing or pruned required leaves fail verification.

This example accepts one nonempty public chain of `Original` records.
Empty and unrecorded chains have state bytes `00` and `01` respectively
and lack both tip leaves.

The proof authenticates the bytes up to that published tip. It gives no
guarantee that a road actually closed or that a separate `last_notice`
query is correct. Replay verified records to check a projection. A redacted
body cannot stand in for the original, even when its header and original
commitment link to the tip.

## Compare the recorded actions with the owner

Add this after the positive `verifyHistory` call inside `assertTip`.
The helper `codecs` is part of the starter's `test/rehearse.mjs`.
Decode the custom record envelope before interpreting its nested action.
The transient plan never appears in the payload.

```js
const { envelope, notice } = codecs(image);
let last = 0n;
for (const { disclosure } of blocks) {
  const [{ kind, payload }] = envelope.decode(disclosure.value.payload);
  assert.equal(kind, 1);
  const { number } = notice.decode(payload);
  assert.ok(number > last);
  last = number;
}
assert.equal(await callAs(visitor, image, 'last_notice'), last);
```

In this quiescent rehearsal the query must agree with the verified prefix.
Keep the starter's separate checks of the road, reason and encoded bytes.
An index counts accepted actions from zero. A notice number can skip
values. For an app with concurrent updates, first establish a common
position for the projection and tip before comparing them.

## Pin your own record contract

The starter uses a custom record hook with ID `[0x62; 32]`. An app using
`RecordContract::IDENTITY` gets `schema_id = [1; 32]`, `record_hook_id = [2; 32]`
and `read_hook_id = [3; 32]`, with public commitments. These are repeated
bytes. Override only the fields your chain actually changes.

For example, suppose chain zero uses the canister ID as its source,
`[0x72; 32]` as genesis and this contract in its `Chain` implementation.

```rust
const CONTRACT: RecordContract = RecordContract {
    schema_id: [0x73; 32],
    ..RecordContract::IDENTITY
};
```

Pass a fifth argument to **every** verification, including negative tests.
Pin these values from your trusted app configuration independently of the
reply. Adjust the helper's `headerCodec` lookup if your page method or
response layout differs from the starter.

```js
const expected = {
  chain: 0,
  genesis: new Uint8Array(32).fill(0x72),
  schema_id: new Uint8Array(32).fill(0x73),
  record_hook_id: new Uint8Array(32).fill(2),
  read_hook_id: new Uint8Array(32).fill(3),
};
await verifyHistory(ctx, image, blocks, proof, expected);
```
