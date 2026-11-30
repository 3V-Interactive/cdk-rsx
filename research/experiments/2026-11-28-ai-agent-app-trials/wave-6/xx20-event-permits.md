# xx20 Event permit portal

The 29 November 2026 release-consumer rehearsal passed on a private PocketIC
canister. One generated Takt workflow joined independent safety and site
reviews and opened an applicant evidence window. The entered wait survived
a Running KEEP. The original generated V1 client continued to read and write
against V2, including a reply with 8,192 bytes of evidence and a populated
optional field.

## Installed checks

- The prototype accepted review orders site then safety and safety then site.
  An outsider could neither read the permit nor post a review. The second
  review from the same desk, a score outside 1–10, and premature,
  unauthorized, duplicate, oversized and late evidence all received refusals.
  The max-length fixture used a 120-byte event name, 240-byte venue and
  8,192-byte evidence record.
- Timely evidence produced one approval and repeated reads returned the same
  terminal record. A different permit reached an entered wait with both
  reviews present. PocketIC time crossed its absolute evidence deadline and
  the workflow produced a single expiry. The runner compared completion time
  with the saved deadline in both cases.
- The locally declared production V1 froze the graph, its retained owner and
  interpretation closure, the prepared Wasm, receipts, and the original
  generated client. The Running KEEP run paused dispatch with zero SDK call
  and timer callbacks while V1 permit `(1, 2)` was in Takt's timed Waiting
  phase. It held scores 7 and 8, threshold 14, absolute review deadline
  `1620328692102000006`, absolute evidence deadline `1620328712102000006` and
  next wake `1620328674152000000`, all times in simulator nanoseconds.
- V2 restored the same V1 record and scheduled wake. It ran the original
  definition and approved the same execution after the old client submitted
  evidence. A fresh old-client submission reached V2 permit `(2, 0)` and
  received a denial with the same scores at threshold 17. V2's deadlines are
  25 and 60 seconds from submission, compared with 20 and 40 seconds in V1.
  The V2 client read the policy text on the populated V1 outcome and the
  original client read the same core fields with its original runtime and
  codec. The Wire endpoints used the 400 KiB default.
- A reverse V2-to-V1 KEEP while V2 held an entered evidence wait failed
  catalog admission. The V2 module remained Running and its pending record
  and dispatch pause survived. The runner submitted evidence, advanced time
  past the next wake, and observed work finish only after manual resume.

The app keeps caller inputs in one private Nyxus owner keyed by namespace
and execution. Takt owns the parallel join, time bounds and terminal result.
The graph reads durable inputs on a one-second cadence through the shared
Reactor timer. It schedules the absolute deadline for the final wake. The
retained V1 owner declarations, role and input logic, scoped operations, and
graph source are byte-identical in V2. The generated typed root declares the
exact predecessor. Its conversion moves five existing child attachments and
creates the namespace-2 workflow owner in one scope. Restore binds both
drivers before restarting the shared controller. The rehearsal covers local
timed work. Physical remote calls and addressed events were outside this app.

## Release inputs and evidence

The unified repository commit was
`a24fde63b53d13ac3ce2fa940504b330c0c2b5d6` and the SDK tree was
`325fc94eacb63dd97b37b53434d4c4e546ba176f`. Authoring began outside Git with
the extracted 0.1.0 tools bundle, its Chat example, and locally copied
creation, evolution and Takt evolution skills. Both locked Cargo graphs
selected the same 28 of 61 staged SDK packages. All selected SDK packages
resolved at version 0.1.0 except `cdk-rsx-crypto-blake3` 1.8.7. IC Wire and
its derive resolved at 0.34.0. Metadata, Cargo lock checksums and the selected
vendored archive checksums matched. The SDK dependency inventory is
`/tmp/rsx-wave6-permits.BE9z1j/selected-packages.json`, SHA-256
`8a10971c31e2301a416ff5fcd831f4b9f3ef239dbce7b393b6bd76480def8928`.

The pinned toolchain was `nightly-2026-10-15`, rustc
`7df81381d027710708209f36b98d11b1c88f8d2e`, with Node 24.22.3. Both builds
used `wasm64-unknown-unknown` and the same real app, SDK, compiler, Cargo
home and target paths. Preflight returned `compiler-policy-match` with
policy identity `b3e1c5501560d8c52a391ae78deb6297876a0270dd285eacdcd3ea772a992e3d`.
The first prepared build completed at 20:29:47 UTC and the first valid
submission through generated Wire ran at 20:31:21 UTC. V1 source was frozen
at 20:31:49 UTC. V2 preparation completed at 20:34:22 UTC. The complete replay
verified 1,654 records for V1 and 1,659 for V2.

| Evidence | SHA-256 |
| --- | --- |
| 0.1.0 tools bundle | `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987` |
| SDK source inventory | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| All-archive staging receipt | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| App lock for both builds | `ac2ac05900fb6fcd533c9f8bb392b76c32d2a9d49bdc10f0d7a9d113b9351e5e` |
| V1 prepared Wasm | `439c4d11e82a5cf5d72986e1c25b0626eab1a6fc68c00e5ba5962c4bcb53614d` |
| V2 prepared Wasm | `0218634f9b092c59843873dc6ae492263ce40db16f5f24060aafbcce489e2fcd` |
| V1 canonical manifest | `bad2c107cce2cbfba8b0116933078fbdd43169c92d0f90cce7c35b68214f1cba` |
| V2 canonical manifest | `ccb843aeb12a5bee7635681af22a5dfc89685a57500570ea834de35b613816f6` |
| V1 source archive | `fc6bf1881526f92c2af8a126f0774a6a63e7790e438915492435d18333a1480a` |
| V2 source archive | `a66de339b6ebdda39cafef57ba9511edce11ff2693202f2ad787373d2d8c5ad5` |
| Original V1 generated client | `db4313f4d3d766fb27a4da74a50d48e04c8e3012e64b6aaca626ec106742c460` |
| V2 generated client | `a9ee398bea8adef815626e7847526cb4d79c3beceea17c51b6b88e3303a2196e` |
| Pinned PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Replay harness result | `c7a50fe776da6a74839c492b702b0ded69d3d6aba76f0c4531e03d4b2c8ee630` |

The original build workspace is `/tmp/rsx-wave6-permits.BE9z1j`. It holds
`frozen-v1/`, `app/` (V2), `artifacts-v1/`, `artifacts-v2/`, the
`harness/tools/pocketic-quickstart/permits.mjs` runner, `prototype-2.json`
and `keep-2/result.json`. The prepared stems are
`artifacts-v1/event-permits` and `artifacts-v2/event-permits`. Source copies
and the replay entry point are in ignored `playground/xx20-wave6`.

```sh
run=/tmp/rsx-wave6-permits.BE9z1j
sdk=/tmp/rsx-wave6-release.mySqCt/release/cdk-rsx-0.1.0
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target" TMPDIR="$run/tmp"
source "$sdk/tools/env.sh"
cd "$run/app"
cargo metadata --offline --locked --format-version 1
cargo check --offline --locked
# For each version, prepare from its source at this real app path with a fresh output.
python3 "$sdk/tools/build-app.py" --manifest-path "$PWD/Cargo.toml" \
  --out-dir /absolute/fresh-artifact-directory --name event-permits --offline --locked
```

From the repository root, `./playground/xx20-wave6/replay.sh` verifies both
original prepared artifact receipts, runs the compiler-policy preflight and
installs a fresh canister without compiling. It temporarily restores the
frozen V1 source at its original manifest path while verifying that receipt.
It then reinstates the V2 source and verifies the candidate.

## Authoring friction

The first actionable application error was
`SharedString: Default is not satisfied` in the intake record. The app now
constructs an empty `SharedString` explicitly. The initial lifecycle wiring
also treated generated root `read` and `with` as fallible outer scopes. Their
generated helpers trap on outer errors. The app returns the lifecycle result
through the successful scope so the installed old pre-upgrade guard receives
it. The first V2 native check passed, then wasm64 exposed two integration
errors in the target-gated restore code. Store catalog construction needs a
const block, and `ChildSlot::attach` returns the displaced owner. Both were
fixed locally. The first runner iteration assumed the tagged shape from the
Chat example's custom result DTO. The generated permit methods expose
`{ok}`, `{err}`, and `{some}` wrappers. The runner now reads the actual
generated types, including the V2 optional extension wrapper.

The packaged Chat example supplied shared scheduler wiring and a drained
lifecycle. The Takt evolution guide supplied the local-work boundary, and
the generated dispatch guide supplied the pause procedure. The full
two-definition fixture referenced by that guide lives outside the release
examples. The app assembled the scoped `DefinitionFactory::View` wrapper,
source digest, exact typed predecessor, and driver startup order from the
shipped APIs. A small packaged two-definition timed-wait example could show
those four points together and exercise an unchanged pending deadline. The
current `AwaitEvent` JSON schema has an event source and continuation, and
the local-work gate admits timed Waiting and Joining states. A short guide
example for timed owner input would show how a workflow can accept evidence
and still expire at an absolute deadline within that boundary. The observed
failures were app and runner integration errors. No SDK changes were needed.
