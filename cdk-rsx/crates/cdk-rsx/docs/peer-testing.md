# Test two canisters in one PocketIC scenario

The desk asks a depot to advance its counter from 7 to 8. The test reads
the depot directly, repeats the request through the desk and confirms the
count is still 8. It also checks what happens when the peer has no code,
a visitor tries to write, or the desk asks to skip a number.

Use the [local test setup](consumer.md#try-the-generated-client-locally)
with Node.js 24 or newer and `POCKET_IC_BIN` set to an absolute path.
Start in an empty directory and run all commands there.

## Prepare two Quickstart apps

```sh
cdk-rsx new desk
cdk-rsx new depot
```

Append this method to `depot/src/counter/mod.rs`. Within one write scope
the owner accepts the current target again or takes a single step.

```rust
impl View<'_, Scope<'_>> {
    pub(crate) fn advance(&self, target: u32) -> Result<bool> {
        let current = self.count()?;
        if current == target {
            return Ok(true);
        }
        if current.checked_add(1) != Some(target) {
            return Ok(false);
        }
        self.increment(1)
    }
}
```

Append this endpoint to `depot/src/lib.rs`.

```rust
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn advance(target: u32) -> bool {
    root::with(|app| app.counter().advance(target))
}
```

Append the caller to `desk/src/lib.rs`. The desk sends an owned Wire
argument and holds no Store scope across `await`. A missing or undecodable
reply leaves the outcome unknown (`None`). Only a decoded `Some(false)`
confirms a refusal.

```rust
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
async fn request_step(depot: cdk_rsx::Principal, target: u32) -> Option<bool> {
    let reply = cdk_rsx::call::Call::bounded_wait(depot, "advance")
        .with_arg(target)
        .await
        .ok()?;
    reply.wire::<bool>().ok()
}
```

## Install and call the second image

Save this scenario as `desk/test/peers.mjs`. The CLI installs the desk,
checks its module hash and calls `seed`. Both `call` and `callAs` target
the desk. To address the depot, bind its own generated methods to its
canister ID and the same `pic` instance.

This disposable test makes the desk and the test runner's `sender`
controllers of the depot to reuse Quickstart's guard. Controllers can
also replace code. To grant the desk access to just one method, keep
`[sender]` as the controller list, store the desk principal at install
and check `cdk_rsx::api::msg_caller()` in that method's guard.

```js
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { createHash } from 'node:crypto'
import { IDL } from '@icp-sdk/core/candid'
import { Principal } from '@icp-sdk/core/principal'

async function installPeer(pic, sender, canisterId, stem, args) {
  const file = suffix => new URL(`${stem}.${suffix}`, import.meta.url)
  const wire = await import(file('wire.ts'))
  const { createPayloadCodec } = await import(file('wire.runtime.mjs'))
  const { constructor: init, types } = JSON.parse(await readFile(file('wire.json'), 'utf8'))
  const constructor = createPayloadCodec({
    schema: init.request, bytes: init.requestBytes,
    nodes: init.requestNodes, depth: init.requestDepth,
  }, types)
  const wasm = await readFile(file('wasm'))
  return installImage(pic, sender, canisterId, { wasm, constructor, wire }, args)
}

async function installImage(pic, sender, canisterId, { wasm, constructor, wire }, args) {
  await pic.installCode({ sender, canisterId, wasm, arg: constructor.encode(args) })

  // Only the IC management method uses Candid. Peer calls use IC Wire.
  const reply = await pic.updateCall({
    canisterId: Principal.managementCanister(), sender, method: 'canister_status',
    targetSubnetId: await pic.getCanisterSubnetId(canisterId),
    arg: IDL.encode([IDL.Record({ canister_id: IDL.Principal })], [{ canister_id: canisterId }]),
  })
  const [status] = IDL.decode(
    [IDL.Record({ module_hash: IDL.Opt(IDL.Vec(IDL.Nat8)) })], new Uint8Array(reply),
  )
  assert.deepEqual(Buffer.from(status.module_hash[0]), createHash('sha256').update(wasm).digest())

  return async (actor, name, ...values) => {
    const method = wire[name]
    const request = {
      canisterId, sender: actor, method: method.methodName, arg: method.encodeRequest(values),
    }
    const reply = method.mode === 'query'
      ? await pic.queryCall(request)
      : await pic.updateCall(request)
    return method.decodeResponse(new Uint8Array(reply))
  }
}

export function args() { return [0] } // Desk constructor

export async function seed({ pic, sender, canisterId, baseline, call, callAs }) {
  const id = await pic.createCanister({ sender, controllers: [sender, canisterId] })
  assert.notEqual(id.toText(), canisterId.toText())
  const address = id.toUint8Array()
  const step = target => call(baseline, 'request_step', address, target)
  assert.equal(await step(8), null) // Empty peer, no confirmation

  const depot = await installPeer(pic, sender, id, '../../depot/artifacts/depot', [7])
  const visitor = Principal.anonymous()
  const count = () => depot(visitor, 'count')
  assert.equal(await count(), 7)
  await assert.rejects(depot(visitor, 'advance', 8), /controller required/)
  await assert.rejects(
    callAs(visitor, baseline, 'request_step', address, 8), /controller required/,
  )
  assert.equal(await count(), 7)
  assert.equal((await step(9)).some, false)
  assert.equal(await count(), 7)
  assert.equal((await step(8)).some, true)
  assert.equal(await count(), 8)
  assert.equal((await step(8)).some, true)
  assert.equal(await count(), 8)
  assert.equal(await depot(sender, 'advance', 9), true)
  assert.equal((await step(8)).some, false) // Stale target
  assert.equal(await count(), 9)
}
```

Keep the peer's Wasm, descriptor, bindings, runtime and codec together.
The helper resolves their common filename stem relative to the scenario.
The `.wire.ts` file exports method bindings. The constructor schema and
limits come from `.wire.json`, with `types` as the registry. JavaScript
checks bytes, nodes and depth. Rust also enforces `requestAllocation`.

Pass the whole argument tuple to the constructor. For a peer that takes
the desk principal, replace `[7]` with `[canisterId.toUint8Array()]`.
For unit use `[null]`.

## Submit competing Wire updates

For a reservation race, submit both requests before driving either to
completion. The pinned `@dfinity/pic` 0.16.1 deferred actor encodes Candid.
Its low-level client lets a test use the generated Wire bytes directly.
For a market with `buy(item, price, nonce)`, use this inside `seed` with
two distinct, authorized buyer principals.

```js
const method = baseline.wire.buy
const payload = method.encodeRequest([1, 31, 7n])
const submit = sender => pic.client.submitCall({
  canisterId, sender, method: method.methodName, payload,
})
const finish = async ticket => {
  const response = await pic.client.awaitCall(ticket)
  return method.decodeResponse(new Uint8Array(response.body))
}
const first = await submit(alice)
const second = await submit(bob)
const replies = [await finish(first), await finish(second)]
```

Keep a single driver for the rounds. Either buyer can win. Read the
reservation to identify the winner, check each caller's own reply and
query the peer for the number of debits. A single tick may already include
the debit. To force a particular interleaving, give the test peer a gate
and check its state before opening it. Recheck the low-level client API
when changing the pinned test dependency.

## Install a clean copy of the same app

For replay in a fresh installation, the scenario already has a verified
image in `baseline`. It includes `wasm`, `wasmSha256`, the constructor codec,
`wire` methods, the Wire `descriptor` and `createPayloadCodec`. Reuse the
`installImage` function above with its imports for `assert`, `createHash`,
`IDL` and `Principal`. For example, inside a counter's `seed` function
with `{ pic, sender, canisterId, baseline }` in scope, run the following.

```js
const fresh = await pic.createCanister({ sender, controllers: [sender], cycles: 100_000_000_000_000n })
assert.notEqual(fresh.toText(), canisterId.toText())
const second = await installImage(pic, sender, fresh, baseline, [7])
assert.equal(await second(sender, 'count'), 7)
assert.equal(await second(sender, 'increment', 1), true)
assert.equal(await second(sender, 'count'), 8)
```

The helper checks the second installed module hash and directs calls
to `fresh`. The scenario's `call` and `callAs` still target the first
canister. Use the same initial business data and vary any unlogged
preference. Compare the selected state after each replayed action.
Keep external effects disabled during replay.

## Run a fresh install

```sh
(cd desk && cdk-rsx build)
(cd depot && cdk-rsx build)
cdk-rsx verify depot/artifacts/depot.manifest.json
npm ci --ignore-scripts --prefix desk/test
cdk-rsx test --artifact desk/artifacts/desk.manifest.json \
  --scenario desk/test/peers.mjs --output desk/artifacts/peers.json
```

Check for `"status": "PASS"` and `"assertionsPassed": true`. The CLI
stops its PocketIC server on success or failure. Choose a fresh report
path for each run. The report's installed hash covers the desk. The
separate `verify` command checks the depot's build files. The scenario also
checks the installed depot's module hash against the exact Wasm it sent.

This test exercises an unavailable peer and immediate replay of a target.
It does not simulate a lost reply after a remote commit. For a reservation
or other distinct effect, bind the caller and request ID to the original
payload and result at the peer. On uncertainty keep the same identity and
exact saved request bytes. For a fixed-slot peer, see **Save the bytes of a
typed peer request** in `cdk-rsx docs cdk-rsx-wire docs/guide.md`.
