# Direct stable history on PocketIC

The [actor](src/root/mod.rs) uses one Hylix arena and a Rechain owner
with a three-record limit. The [runner](../../pocketic/rechain-stable.mjs)
checks stable bytes after the first update, a multi-page record, a deliberate
listener trap after the append, a populated same-image KEEP upgrade, the
next contiguous index and capacity refusal. It compares the entire stable
image across rollback, KEEP and refusal. It runs in its own local session.

The test configures eight 4 KiB cache segments. A 140,000-byte append
forces dirty segments out of the cache before the listener runs. The
[provider wrapper](src/writes.rs) counts successful writes during dispatch.
The listener requires at least 64 KiB written before it triggers the expected
trap. The runner repeats the test after KEEP and checks both original records
and the entire stable image after each trap.

A second chain records the authenticated caller and the original transfer.
The [credit owner](src/credits/mod.rs) uses a private Store reducer and a
one-slot Rechain replay index. The test supplies a deterministic receiver
clock separately from the transfer. A real receiver must use trusted time.
The runner compares the exact logged bytes, balance and receipt count after
the following events.

* Two submissions with only a deadline both credit the balance.
* A listener trap rolls back the append, credit and dated receipt together.
  The retry succeeds at the next contiguous block. A different caller,
  amount or expiry encounters the full receipt index.
* After KEEP, the deadline alone rejects at equality. A retained dated
  duplicate returns its original block. At the 24-hour boundary the old
  creation time rules out a replay even after a new commit prunes the slot.

The root harness registers this as `integration:rechain-stable`.
Run `python3 tools/test.py run --task integration:rechain-stable` from
a prepared checkout.

To run the same commands directly with the pinned SDK toolchain, locked
dependencies, Node 24, and `POCKET_IC_BIN` set to the benchmark binary,
choose a fresh output directory and run

```sh
source tools/env.sh
npm ci --prefix tests/pocketic
out=$(mktemp -d "$PWD/tmp/stable-probe-XXXXXXXX")
python3 cdk-rsx/tools/build-app.py \
  --manifest-path tests/canisters/rechain-stable-probe/Cargo.toml \
  --out-dir "$out" --name stable --offline --locked
node tests/pocketic/rechain-stable.mjs --pocket-ic "$POCKET_IC_BIN" \
  --artifact "$out/stable"
```

[Native tests](../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests/direct.rs)
also cover parity with retained history, private disclosure, archive
retirement and startup settings. This fixture uses a fresh history type.
It does not upgrade a Nyxus history to Hylix or qualify a release.
