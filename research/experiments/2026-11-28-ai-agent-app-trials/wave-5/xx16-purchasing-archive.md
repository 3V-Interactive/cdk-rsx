# Public purchasing archive

A municipal office publishes contract awards. Residents look up awards or
browse a department index. A separate canister archives acknowledged prefixes
and an independent Node reader verifies the certified tip, body commitments,
and parent links before saving its cursor and projected rows together. The
publisher uses a typed Store root, Rechain reducers and archive coordination,
and shared Reactor permits. The replay consumer uses its own checkpoint file.

## Installed rehearsal

The Git-free build resolved 25 SDK archives and IC Wire 0.34.0. The agent
installed the packaged creation, evolution and Rechain skills. A disposable
V1 passed the publish, refusal and public read journey. The agent then froze
V1 and its generated client and populated the local simulated production
baseline with 106 awards. A full 32-row department reply was 135,716 bytes.
The V1 source history reply was 477,080 bytes with its explicit 2 MiB reply
cap. Ordinary award requests and replies used 400 KiB.

The paused source still served queries and prepared a durable archive
transfer. The old pre-upgrade hook refused KEEP with that transfer pending
despite zero outstanding SDK callbacks. The source remained paused until
the controller resumed it and six records transferred. A subsequent Running
KEEP passed and dispatched another transfer without manual resume. The
original archive remained installed, with 31 records transferred in total.

The original reader committed seven projected rows, resumed through the
archive redirect and verified 109 records through certified tip index 108.
Its award-only projection produced 108 rows and skipped an informational
notice. The strict projection refused that same valid notice and retained
its checkpoint. V2 observed a present tagged award URL, and the old client
read the new source and wrote another award. The verifier rejected an altered
archive body and altered tip. Earlier header and payload digests were
byte-identical across the two images. The checkpoint and projection ran in
the standalone Node reader.

## What the agent changed

- The documented standalone `createPayloadCodec` recipe failed with a
  named fixed `WireType` alias such as `LedgerHeader`. The generated runtime
  refused the fixed root with `WireError: wire value` in `minimumRootBytes`.
  A direct named evolving `AwardPayload` worked. Wrapping the fixed reference
  in a one-slot extension tuple with no extensions matched `block::encode`
  and verified the actual Rust hashes. An independent control reproduced
  all three cases. The existing Rechain and Wire guides need the fixed-root
  recipe alongside the evolving one.
  [Rechain payload recipe](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)
- The packaged guides led to the right APIs. The agent reconstructed typed
  install and restore, the scheduler-only Reactor host, and archive
  maintenance from shipped source because key examples point to the hosted
  checkout. A focused runnable Rechain example in the tools bundle could
  demonstrate those parts and certificate verification together.
- A growing in-package build log failed the source freeze check. Moving
  the package under `canister/` and outputs and logs into sibling `run/`
  resolved it. The runner checked the generated constructor, signature,
  witness freshness and leaves against the pinned local replica.

## Replay inputs

The ignored `playground/xx16-wave5` app contains its independent reader,
`NOTES.md`, and installed runner. Its README gives the commands for the
default V1 and `next` V2 builds, KEEP preflight, and fresh PocketIC runs.
[Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `e37dcb13eb618d695b32d23ef2974dc0480eb27c49eb0110a82cdf7d5a1821ef`.
- V1 Wasm SHA-256 `b8e1dd8530b5ca5e81acc90d44cf79d7522fac2bd5ca5a635554aa48d0f328e5`.
- V2 Wasm SHA-256 `60933ecfb17521c21410af8a817d3b92da3754090de604e4790c31aad97e2492`.
