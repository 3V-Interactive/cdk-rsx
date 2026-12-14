# Building applications with the packaged 0.1.4 candidate

14 December 2026 · Linux x86-64 · local PocketIC

**Seven agents built seven working prototypes.** All seven first canonical
wasm64 builds succeeded. Three agents passed their first installed scenario.
The other four fixed their JavaScript tests without changing a canister.
For each repair I compared both manifests. Only `test/rehearse.mjs` changed
in the input list and the prepared Wasm SHA-256 stayed identical.

The parcel, lending and roastery agents passed their first installed run.
The routing, reservation and weather agents corrected rejection assertions.
The release agent changed a hex decoder. All agents completed their work
with the staged packages. None needed a change to the SDK.

The clearest improvement is a worked malformed-request test. Three agents
independently predicted different wording for the same rejection. A second
recurring gap was binding transient fields on a service. The signing, timer
and Minima agents all looked up the packaged macro implementation.

## What the agents received

Each agent started with a separate conversation, a business problem, a technology
choice and outcomes to prove. Five started together. Two more started when slots
opened. They shared a read-only release kit and had separate app directories,
Cargo homes, targets, temporary files and npm caches. The coordinator prepared
the compiler, local package mirror, CLI and PocketIC. This measures application
development after setup. It leaves public package discovery, installation on a
clean machine and other operating systems untested.

The common brief asked each agent to read the repository orientation and
[creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md), generate
a project with `cdk-rsx new PATH --agent codex`, then use the installed creation,
build, test and library skills. For local evolution the brief included the
[evolution guide](../../../../docs/evolution.md) and required a frozen populated
baseline, its original client and a write after restore. The agents used the
resolved consumer, Store and Wire guides. They recorded when they had to look
beyond those guides. The checkout was visible for orientation. Every app
resolved SDK crates through Cargo against the staged package mirror.

The agents chose data models, limits, authorization rules and assertions.
They had to implement their own domain, exercise failure and recovery with a
generated client, verify a real installed artifact and record failed attempts.
No agent received another agent's application or an implementation patch.

## Application results

| Assignment and starter | What the installed tests established |
| --- | --- |
| Parcel lockers · Quickstart | A desk and depot used distinct Wasm images. A real peer call failed before the depot was installed, then succeeded on retry. Direct assignment was denied. Caller-specific replay, conflict, private receipts, eight occupied slots and a ninth refusal passed. A lost reply after commit remains untested. |
| Tool lending · Ashroot | A Nyxus tool table and Hylix loan table held 24 tools and 24 active loans. Four-page reads, unique tags, borrower checks and restricted retirement passed. V2 rebuilt a shelf index using Reindex. Both clients read and wrote the upgraded app. Two deliberately invalid uniqueness changes independently rejected, left stable memory unchanged and allowed subsequent V1 writes. |
| Fulfillment desk · Takt | A generated Choice routed typed orders to pickup, courier or refusal. Thirty-six unsupported orders consumed no business capacity. Twenty-four accepted orders and eight recent refusal receipts survived same-image KEEP. Expiry, duplicates and retry worked. Both graph and project validation passed. |
| Coffee roastery · Rechain | Ten original blocks survived KEEP. A new dispatch linked to the saved tip. The log reached 48 events. The test reconstructed BLAKE3 headers and the CBOR witness, then verified the certificate against the local server's root key and simulated time. It also checked pagination, exact retries and invalid transitions. |
| Release register · Quickstart | A native helper signed synthetic releases with ML-DSA-44. Wasm32 and wasm64 verified a controller-enrolled key, independent verdicts for three submissions with an invalid middle signature, tampering, replay and eight-package capacity. The largest request and populated reply matched byte-for-byte across widths. The shared-key path used one 28,736-byte workspace. |
| Studio bookings · Quickstart | Real timer self-calls left a replacement booking intact after an earlier cancellation. A deliberately skipped teardown rejected. After a successful same-image KEEP, all three deadlines survived and the bookings expired once each. The first restored wake was observed using only time, ticks and queries. A different caller rebooked the room. |
| Weather station · Quickstart | An experimental Minima FixedVec stored 5,137 fixed-width readings across two stable payload blocks. Stale offsets, malformed frames, invalid ranges and oversized batches left the physical bytes unchanged. The V1 client read every page after KEEP. A 512-row append reached 5,649 readings and the independent byte check passed. |

The coordinator separately built a print intake service using
`cdk-rsx new pressroom --agent claude`. This checked the Claude directory
layout and repeated skill synchronization using the same Codex operator.
The first compile caught a Rust equality comparison on a decoder error type.
Matching the successful decoded length fixed it. Fresh installs and populated
same-image KEEP passed on both Wasm widths. A 526,386-byte Wire request and
a 2,066-byte repeating block each decoded to 512 KiB. The service checked
SHAKE256 against Node's independently computed value and retained only the
receipt. Anonymous access, truncated frames and nine business refusals left the
last accepted receipt intact. This control is excluded from agent counts.

## Improvements for the next handoff

1. **Show one complete two-canister test.** The CLI host's default client
   addresses the primary image. Derive the peer constructor from its own
   `.wire.json` descriptor and runtime, use its `.wire.ts` method bindings
   and check both installed hashes. The parcel agent assembled this from
   separate pieces of guidance.
2. **Add a compact Rechain verifier example.** The agent needed the packaged
   block and certification source for V3 header framing, including the empty
   trailing extension byte, and for the chain witness path and index encoding.
   A client example should verify the certificate and witness as well as the tip.
3. **Include a branching Takt example.** The agent found the selector signature
   in shipped generator fixtures. Show ordered selectors taking `&Input` and
   returning `Option<NextPayload>`, with an explicit final refusal covering
   the remaining inputs.
4. **Explain feature matching before compiling an upgrade.** The lending
   agent first used `--upgrade-from` with a changed rejection feature. The CLI
   rejected that pairing after compilation. The normal successor used the
   original features. Building the two deliberate rejection images separately
   and running preflight and rehearsal let both rollback checks proceed.
5. **Show transient service fields in the Store guide.** The release agent
   found platform scratch through a package README search and checked the
   service macro source to bind transient fields. Show one example that holds
   a platform workspace on a service, borrows a verifier workspace per call
   and stores just the business result. Show how to rebind a stable provider
   or recreate transient timer registrations from retained state on restore.
6. **Teach test portability.** Node 24.22.3 lacked `Uint8Array.fromHex`.
   Decoding with `Buffer.from(hex, 'hex')` fixed the release test. The routing,
   booking and weather scenarios expected different malformed-frame text.
   The installed canisters reported `invalid or excessive evolving Wire arguments`.
   The test below accepts both current Wire decode paths, distinguishes
   unrelated errors and checks business state and recovery. Use an authorized
   caller so the guard cannot hide a decode error.

```js
const before = await readState();
await assert.rejects(sendTruncatedRequest(), /invalid or excessive (?:evolving )?Wire arguments/);
assert.deepEqual(await readState(), before);
assert.deepEqual(await sendValidRequest(), expectedReceipt);
```

In this example the three helpers are app-defined. Use the generated method
to encode a valid frame, remove a required byte and submit the raw bytes to
PocketIC. For oversized requests, separately assert the byte-limit rejection.
After editing a scenario inside the app, rebuild into a fresh output directory
to keep the source receipt current.

## Reproduction and scope

The local workspace is `playground/rsx-014-rehearsal/`. Its shared brief,
environment, individual notes, prototype sources, locks, tests, replay script
and independent receipt checker are local working material. The checkout
ignores this directory. From that workspace, `bash replay.sh parcel trail`
rebuilds two selected assignments. Calling it without arguments exercises the
whole set. Each run uses fresh result directories and requires the staged kit,
pinned toolchain and npm dependency access. The original measurements below
identify the first accepted archived builds. Rebuilds can have different file
paths and compiler identities, especially when evolving a separate app copy.

The SDK source was unified commit
`057f5ccdc1da5ce886e7cc3175b8cc0cc94d2092`, tree
`611ec538d18707ca0dba3a6fc831cb582b6bc584` under `cdk-rsx/`.
Rust was nightly-2026-10-15, commit
`7df81381d027710708209f36b98d11b1c88f8d2e`. The host used Node 24.22.3.
The 0.1.4 release set includes libraries with independent versions, including
ML-DSA 0.1.0, LZ4 0.1.0 and hash 0.1.1.

| Input | SHA-256 |
| --- | --- |
| Staged release inputs | `e32bdd64da535baccb52b2f86b668def1cdab7786ab0fac5597011b6c81abcbd` |
| Installed CLI 0.1.4 | `f7d1207b52173034d70807992493de109c8b346cfb07e6c3f111c322b429b22d` |
| PocketIC 16.1.0 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Across the seven apps and the control, the audit covered 14 build manifests,
36 distinct SDK packages and 21 passing PocketIC reports. That count includes
two repeated studio checks and two intentional lending rejections. A passing
rejection report requires the expected failure and successful recovery.
The audit matched each locked SDK checksum to the release inventory, archive
and compatibility receipt. It checked the source and output bytes, compared
resolved SDK files and installed skill text with archive contents, and checked
the test reports, scenarios and Wasm identities. For the lending baseline it
used the frozen V1 source after V2 took over the original path. A separate
check matched both installed parcel canisters to their artifacts.

The coordinator also rebuilt the saved projects. All 19 replay reports
passed across 14 images. All seven distinct SDK source hashes below matched
the first builds. This replay included one pair of studio checks.
The first replay script had a wrong peer artifact path. Editing the running
script later interrupted a shell after all lending assertions had passed.
Fresh invocations used the corrected script and separate output directories.
Both issues were confined to the coordinator's replay tooling.

For each build, take the files in the manifest's `sources` under the staged
vendor directory. Sort the UTF-8 lines made from relative path, byte count and
lowercase file SHA-256 separated by spaces, each ending in LF. The final
column hashes their concatenation. Builds sharing a row used the same SDK
files even when their app source or target differed.

| App | SDK packages | SDK files | SDK source SHA-256 |
| --- | ---: | ---: | --- |
| Parcel, both images, and studio | 21 | 274 | `9fb7589721221b58602c369bbef1ae32f329d1757db191b03752e887c4e7fd39` |
| Lending, all four images | 24 | 360 | `54a905196ce6aa89d60ec258bf20fbb70bc6c7119a98cba47a1f5c460758d6e6` |
| Fulfillment | 28 | 629 | `1650e513ff58c04775a1310951d8a4abc4665926c95adcd7478fea1f8147c07a` |
| Roastery | 26 | 478 | `8f571f45d1a307d4e31885ae86b8796712b826dbafa64561373d09ab97e1b765` |
| Release register, both widths | 26 | 478 | `cdb4c0071310b55c83596bb196f1229f1f47c198b868f88206a0349afd9c8fd1` |
| Weather station | 24 | 389 | `f8a824101c1ca2b47ba5b4705bf89dd7d4bcad1875cc2b7655e5b70d7d2ddc19` |
| Print intake, both widths | 24 | 425 | `dbd60b32f784e870f93cbca92b6973ae300f3e3efe29631700c89e4b720bc08f` |

These exercises use synthetic inputs and independent local installations.
They leave live deployments, production security, performance qualification
and the separate [supported SDK release chain](../../../../docs/release-keep.md)
outside their scope.
