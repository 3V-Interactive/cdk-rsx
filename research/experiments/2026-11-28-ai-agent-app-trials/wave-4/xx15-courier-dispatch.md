# Courier Board with standalone Reactor

The operator console dispatches simulated pickups to North and East Depot,
shows delivery progress, and collects the business ticket. Each depot is a
separately installed canister and records its own ordered receipts. A pickup
ID stays separate from its Reactor address and its depot's ticket number.
The app starts as a disposable prototype. The additive depot board exercise
freezes a populated V1 locally and uses its original client after V2 KEEP.

## Installed results

- Generated clients bound both depots to one typed dispatcher. Controller
  authorization, unregistered routing, and pickup bounds refused before
  queueing. A direct peer attempt with the exact saved packet but an
  unauthorized principal raised Reactor's refusal count without another
  depot receipt.
- North returned a deliberately malformed ACK after admitting a real request.
  The subsequent dispatcher query showed one outgoing frame and zero
  physical calls or permits. The business receipt then became ready while
  the prefix was still unacknowledged. Ordinary KEEP refused that state and
  preserved the existing ready receipt.
- First and second single-frame packets were byte-identical when compared
  during `Host::prepare`. The second call returned another unusable ACK.
  North counted a duplicate frame and retained exactly one receipt for the
  original pickup.
- North held two additional queued pickups while East finished and its
  receipt was collected. With usable ACKs restored, North produced ticket
  order `101, 102, 103`. Repeated collection returned the existing
  ticket, and each row matched the respective depot's independent retained
  readback.
- After all peers drained, KEEP installed the V2 depot board query. The
  original V1 client still read the old job, submitted pickup 104, and
  collected North's fourth ticket. The board then counted four collected
  North pickups.
- A separate capacity run collected and compared all 64 rows with
  maximum-width u64 identities and a full parcel count. The bounded reply
  returned every row, and a 65th pickup was refused before queueing.
- A piped operator shell dispatched pickup 301, read its ready state,
  collected its ticket, and upgraded the drained dispatcher. The board
  displayed one collected pickup in that separate session.

The canister uses the generated typed Store root and attaches the exact
versions of its Nyxus ledger, Reactor owner and shared scheduler runtime.
The operator uses a bounded Wire endpoint. A transient `watch` closure takes
the supplied write scope and marks the already-saved job ready. Operator
collection uses `take_result`, verifies the decoded identity, and saves the
business ticket in the same Store frame. The peer router checks the original
operation identity and deduplicates commits. The ACK fault is restricted to
the synthetic depot controller. Rechain and Takt were unnecessary for this
standalone delivery and readback journey.
[Typed Quickstart](../../../../tests/canisters/quickstart/README.md) ·
[Reactor recipe](../../../../cdk-rsx/crates/cdk-rsx-reactor/README.md#send-a-standalone-request) ·
[Store service views](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#bind-services-once-borrow-access-per-call)

## Authoring and skill feedback

The creation and evolution skills led through the package consumer guide,
Quickstart and the standalone Reactor recipe with the callback probe.
The snapshot required a private registry copy and the local node package
installation already linked in the worktree. The first generated client
registration was at approximately 22:56 UTC. The successful canonical
builder reported 44.73 seconds for V1 and 45.40 seconds for V2 on seeded
and partly warm targets.

The first native pass copied a raw endpoint size attribute into a typed
method. It rejected the use of `max_arg_bytes` and the assumed
`max_reply_bytes` spelling. The typed endpoints use constant
`request_limits` and `response_limits`, and raw ingress keeps
`max_arg_bytes`. The native descriptor check later passed while the first
canonical Wasm build rejected a direct call to the crate-private peer
decoder. The public `ic::receive_wire` wrapper supplied the required
behavior. The bad-ACK shim uses the public ACK decoder to make the fault
conditional on successful admission. The first installed run exposed a host
assertion that read `.some` on an absent option. The generated codec uses
`null` in accordance with the guide. Correcting the JS assertion needed
no rebuild.
[Wire limits and client values](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
[Installed callback probe](../../../../tests/canisters/rrt-callback-probe/README.md)

One useful addition to the standalone skill route would be a compact
installed cookbook example that combines public IC ingress, concrete
typed endpoint limits, `watch` and a generated client. The existing
callback fixture crosses into Takt setup, so a new author currently
connects several examples. The cold Wasm build was the first check of the
actual raw ingress body. Exact retry comparisons should say whether a
single-frame packet or a frame's saved bytes and sequence are being checked.
The observed failures were corrected in the app or its runner.

## Reproduction and source identity

The ignored app is in `playground/xx15-wave4/` with its authored sources,
operator shell and working `notes.md`. With the frozen source and prepared
images available, run from the harness root.

```sh
playground/xx15-wave4/run.sh replay
playground/xx15-wave4/run.sh capacity
playground/xx15-wave4/run.sh shell
```

The runner starts its own short-path local PocketIC sessions and verifies
1,626 input and artifact hashes per image. The pinned build uses
`nightly-2026-10-15`, compiler commit
`7df81381d027710708209f36b98d11b1c88f8d2e`, and the canonical wasm64
profile with default IC Wire 0.34.0. The unified revision was
`8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b` and its SDK tree
`d405961cde695504e25d8d1e0618ddd37f13d886`.

| Input or artifact | SHA-256 |
| --- | --- |
| SDK closure, 1,596 files | `c6575d3242b2e76552415079dc506c64b1dcbb72c0d70ff4490ec946b7d6c593` |
| App closure, 10 files | `de6dd6eb0cc09aaf545a66d4fa45a0a3ad24c8c2aa9a7323fd859a4e1cf0e038` |
| App Cargo.lock | `cd5085355b96ef79f5d1a7699206bf0dbdd8267c61a2e5526f481ac53f734406` |
| V1 Wasm | `55cc0fed45a6e0ec25e0c5d27f23a1da4fd2d6cf7b5a240e2d33c54684c4a582` |
| V2 Wasm | `4df01adcbdd1d760ff40eae6d63944faa141d386fbec95ecd1d0c1bb93d27b91` |
| V1 Wire descriptor | `f3c26821ca199d44c75f018b899f81c80bf6e288ca148f34a8c85803cb2d79df` |
| V2 Wire descriptor | `3523002904ed8fdd6f870de10cedbd3703d7e992612bc683f9554cfa4a24778b` |
| V1 generated TypeScript client | `d66626103e60d420965348ccc3f4f62ea57384b7277e73a965857abb828f8629` |
| V2 generated TypeScript client | `1b6c089484057f01cef9fc938a84f62948e898cd36f60af73c3e2cfe9fe8afb7` |
| PocketIC 16.1.0 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Closure hashes use sorted newline-terminated `sha256 bytes relative_path`
records. Paths are relative to the frozen SDK and app canister roots
respectively. Features selected the V2 board in the same app source closure.
