# Cedar Court Forum from packaged SDK releases

A fresh terminal app lets enrolled neighbors post repair and tool-sharing
threads, reply, and read visible topics as a visitor. Moderators enroll
residents and close or hide discussions. The scripted demo and command shell
use synthetic actors and an owned PocketIC instance. App code, working notes,
and commands live under ignored `playground/xx1-wave4/`.

## Package-first setup

The fresh lane staged `0.1.0` with the maintained Quickstart rehearsal. The
extracted bundle supplied the pinned builder, the typed Quickstart and the host
lock. Its own Quickstart kept 33 scores and accepted fresh writes. Cold
preparation through that installed check took about 147 seconds. The forum
installed both app skills from the extracted bundle with gh 2.105.0, in its own
directory outside Git. The creation skill led to the typed root. The evolution
skill kept the ordinary prototype separate from the explicit release test.
[Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) ·
[Release rehearsal](../../../../tests/tools/rehearse-packaged-sdk.py)

Both forum builds used a standalone manifest with registry versions and no
checkout dependency paths. Cargo metadata resolved every registry dependency
under the staged vendor tree. All 23 selected SDK lock entries matched staged
archive SHA-256 values, and IC Wire resolved once at 0.34.0. The forum's
application and host files ran outside the checkout. The pinned PocketIC
executable was copied into the lane and verified against the bundle's pin.

The facade guide's package and file table led to the resolved Store authoring
and upgrade texts and the Wire guide and evolution text. Link checks inside
the selected registry sources found 17 unresolved relative link occurrences
in Store authoring and 17 in Store upgrades, including shared engines and
evolution docs. The Wire guide had four unresolved occurrences and the Wire
evolution guide had two, including its Store upgrades cross-link. The facade
consumer guide's relative targets were present. Using the package names and
resolved `manifest_path` locations recovered the needed reading.

## Installed behavior and day-two change

A single generated root binds a private Nyxus board with an ordered topic
map, resident map, retained shared text and reply vectors. Views use the
read scope for bounded queries and the write scope for validation and
updates. Separate DTOs carry public data using generated IC Wire. Public
thread IDs increase monotonically and pages use exclusive continuation
IDs. Reply IDs are local to a thread. Hidden rows remain available to
moderation and are excluded from public reads.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

The frozen V1 fixture installed ten topics and seven replies. It verified an
exact full eight-row list at 1,197 bytes, a full six-row reply page at 1,661
bytes, and continuation past a hidden row. It rejected an unenrolled writer,
noncontroller moderator, duplicate enrollment, invalid text, a 513-byte
request above the 512-byte cap, a page beyond the configured count, and
replies to closed or hidden threads. The initial installed full list under
the 192-node response allowance trapped with
`Wire reply rejected: wire nodes limit`. A native preflight using the
single-field evolving reply tuple reproduced the refusal. Raising response
nodes to 512 passed both native controls and installed full pages. The
2,048-byte response cap, depth 12 and allocation allowance stayed the same.
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

The explicit production rehearsal froze the V1 client and populated V1.
V2 adds tag 1, an optional reply count per list entry, computed from the
existing rows. The common source enables it only for the V2 image. The
original client and the new client decoded the same 1,221-byte V2 page.
V2 saw all eight optional fields present. The first count was seven and
the others were zero. The new client decoded the original V1 reply with
all counts absent. The original V1 client then posted reply eight and
V2 read count eight. The status and data of closed and hidden topics
survived KEEP. The demo and a piped shell separately exercised enrollment,
posting, replying, moderation and readback.
[Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

## Build path control

The first V2 used a different physical app directory. That upgrade returned
`root catalog rejected`. Its source bytes and V2 generated client matched
a second V2 built from the original V1 app directory. The canonical
`--remap-path-prefix=<app>=/workspace` flag differed. The ABI recipe hashes
`CARGO_ENCODED_RUSTFLAGS`, so this changed the compiler identity. The
side-by-side output comparison confirmed that the recipe identity matched.
The same-path preparation restored the V1 compiler identity and admitted
KEEP. Its overall policy context changed with the app feature.

The final runner tries the relocated image first, then confirms the same
installed V1 module hash and exact page bytes before installing the
same-path V2. The result is scoped to those exact emitted artifacts.
[Store admission](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#contract-admission) ·
[Compiler ABI recipe](../../../../cdk-rsx/crates/cdk-rsx-memory-abi/build.rs)

## Skill and SDK findings

- Add package-safe targets for the cross-crate and shared guide links. A
  small release check can validate the links from the extracted bundle and
  installed archive layouts alongside the existing checkout check.
- Put the real-path KEEP requirement near the consumer guide's pinned
  toolchain directions. Show how to compare emitted policy scope and
  identity, since whole policy files also carry a context. Keep relocation
  qualification separate from the ordinary same-path rehearsal.
- Add a small custom app client example beside the bundled Quickstart
  runner. Its session and receipt helpers were reusable directly. The
  app adapted the Quickstart constructor codec and call wrapper to its
  own endpoints. Include the maximum reply preflight on the exact
  evolving tuple shape in the Wire links that agents follow first.

## Evidence and reproduction

Unified revision `8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b`, SDK Git tree
`d405961cde695504e25d8d1e0618ddd37f13d886`. The prepared wasm64 images used
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`, Node
24.22.3, and PocketIC 16.1.0 with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The warm initial, corrected V1, and accepted V2 builds took approximately
37, 39, and 40 seconds. The first generated reply in the corrected V1
session arrived 5.35 seconds after runner start, including receipt and
session setup.

| Input | SHA-256 |
| --- | --- |
| Extracted SDK release archive | `dcc40082ebcdafd536f14aaf0de2a0979a4b4c3366d7c0980695b9cee8662d51` |
| Release source manifest, 1,632 inputs | `c2a7fb935a5fbe54feec2a699efa420a7064a71166a875286f57803b2b503800` |
| Resolved forum lock | `3d3bd7d6a84160255a1ca5bf576ab0cf7ec63364ae3c402582d498dc6726e9b8` |
| Normalized canonical inputs, 1,610 records | `9dc41c6f8c5409a139aa3adc3cae8cef046ed1c0faa9428db3527b4a647021f6` |
| Frozen V1 prepared Wasm | `ab0f83c840b8df5bdde7f37af68961177a646e4151a76b80dda9d9c59f8ca843` |
| Accepted V2 prepared Wasm | `598b43e9297e6e6be2de70d2d74eca68c6b201591406bb89a4d42d67c083bdb0` |
| Relocated V2 prepared Wasm | `3f7884a239d9001c96106258f154eb3c356452277a39a8ac4784e2181d508a9c` |
| V1 descriptor and generated TypeScript | `8ae06d1b18523120e9aa3e8849302ef26a0cd3bb156c93c51ce11692a31b9042`, `ae0086f46898fafa19fff142a7da6c974d5d26a030f37c8742ae995ae2af46f6` |
| V2 descriptor and generated TypeScript | `0b21b05ac8ced5ad79d41f163aae7628b6169cd69ba14faeb3b37243d49397b2`, `db08f273a040edb2830a848ea137ae86c2356ca2e74e8f041ed667544483d9fa` |
| Runner | `4aedf269b6ad92ddfc95303c111873334f52333c806c13bc1b6b8e67f23c7e59` |

The canonical manifests each verified 1,630 inputs and outputs. The normalized
source digest uses sorted `sha256 bytes path` records relative to the lane with
each app directory renamed to `app`. It covers 1,596 bundle inputs, 13 app
inputs and one Cargo source replacement file. Registry package identity is
recorded separately by the archive and lock checks above.

Run `./run.sh test` in the ignored app directory to replay the qualification
on its retained artifacts. If the outputs have been cleared, use
`./run.sh prepare`, `./run.sh build` and `./run.sh build-relocated` first.
`./run.sh demo` and `./run.sh shell` take an independent local session.
