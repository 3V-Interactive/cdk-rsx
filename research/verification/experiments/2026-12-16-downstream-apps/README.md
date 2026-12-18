# What a packaged SDK proof tells an app developer

This report describes the original SDK trials. The [follow-up](recheck.md)
records the subsequent native Takt proof, installed checks and limits on
applying that proof to a compiled application.

Three independent agents built separate prototype canisters from the packaged
templates using the app creation, build and test skills. Each wrote a business
rule, installed the prepared Wasm on local PocketIC and tried to check the
rule with the shipped tools. Two additional experiments compared a generated
model with the implementation of the same workflow.

**No application imported an SDK implementation theorem.** A passing bounded
run establishes a property of the specified finite model. Rebuilding after
changing a Rust handler produced a new receipt. The model could still have
exactly the same states, witnesses and results.

## What reached the application

| Evidence | What was checked | What the app received |
| --- | --- | --- |
| [Takt Rust harnesses](../../../../verification/docs/workstreams/takt-retry.md) | Kani checks selected engine methods with symbolic inputs, one task and bounded resources. The harness supplies storage and scheduler behavior. | Separate SDK results. The CLI neither consumes those results nor establishes the caller preconditions. |
| [SDK scenarios](../../../../verification/docs/workstreams/sdk-contracts.md) | Named native tests exercise particular guarantees. A separate example caller checks a paused call. | The installed checker compared resolved sources. It reported `importable: false` for all three apps. |
| [Retry model](../../../../cdk-rsx/crates/cdk-rsx-takt-generator/src/emit/retry.tla) | The generator selects a remote node, starts at an unknown outcome and explores policies. Its delivery rule assumes that an idempotent peer keeps deduplicating. | TLC checks properties of these transitions. A witness can select a safety mode absent from the installed app. |
| [IC and cluster rules](../../../../verification/docs/workstreams/ic-protocol.md) | Handwritten models represent selected IC rules, message turns, transport and upgrade behavior. | Separate finite searches. No step-by-step proof connects a compiled handler or the running IC implementation to these transitions. |
| [Order induction](../../../../verification/docs/workstreams/delivery-induction.md) | Initialization and preservation cover arbitrary trace lengths for one finite protocol. | No implication for a different workflow or an arbitrary compiled application. |

The [CLI](../../../../cdk-rsx/crates/cdk-rsx-cli/src/prove.rs) checks the build
identity and runs TLC. It records `imported: false` for every contract and
`implementation: unresolved`. A successful bounded run can have open peer
and Rust obligations. Strict mode correctly returned a failure. The
[packaged rehearsal](../../../../tests/tools/rehearse-packaged-sdk.py)
also rejected eight changes to the inputs or the recorded result. That
check establishes freshness. It cannot establish the behavior of new code.

## Three application trials

**Museum loans.** A Takt dispatcher used a native Wire update to a second
canister. After the custodian committed and returned a truncated reply,
the dispatcher kept the request bytes, refused manual retry, admitted other
work and resolved four blocked loans using the matching peer receipts.
Nine offers produced six effects. The generated retry property explored
316 states and correctly refuted the deliberately false claim that every
manual retry was accepted. The model lacked the loan records needed to
check dispatch after acceptance. An independent two-key model checked 144
states, with counterexamples for forgetting receipts and trusting an unknown
reply.

Removing the early return for a stored receipt in the custodian changed
**six effects to seven** on PocketIC. The dispatcher remained unchanged.
The rebuilt variant had identical results for all 14 model checks, including
a generic automatic retry witness under Idempotent. The real participant
declared Reconcile. This witness cannot establish that the app can retry.

**Telescope reservations.** Two competing requests for one slot produced
one winner. The app used a sparse Ashroot index and a Takt Wait, inspection,
Choice and release. A pending wait survived a populated same-image KEEP.
A variant passed zero to the deadline guard. PocketIC caught an approval
after the deadline. The five shared timer checks were identical across
builds. Both reports were unresolved because this workflow has no remote
operation. Extending WorkflowData directly generated zero states and
failed with `missing application base` before writing a report. A separate
model of two slots, three reservations and five clock values explored
61,093 states and detected four deliberate faults. It assumes atomic local
updates, fresh IDs and a monotonic clock.

**Calibration certificates.** A Rechain and Reactor app checked issuance,
cancellation, refusals and a projection of 24 authenticated events through
a same-image KEEP. The CLI requires a Takt workflow. The app instead
measured 18 transitions across prior states, roles and operations on the
installed image. Its own TLC model checked the two-number interleavings
in 19 states. The model detected a second cancellation and an event written
under the wrong number in separate installed variants. The cryptographic
history checks passed for both variants. The abstraction assumes the measured
transitions apply to other valid values and histories below capacity.

## Same task, same bytes, two effects

The [earlier pilot](../../reviews/downstream-proof-boundaries-20261216.md)
submitted a **new execution** after eviction. This experiment instead held
the first task open. It used the separate registry consumer and these steps.

1. Build the [Chat fixture](../../../../tests/canisters/rrt-chat/src/workflows/send/operations.rs)
   with `delivery-pilot`. Add `OneEffect == effects <= 1` to the
   [Chat property](../../../../verification/contracts/chat/ChatDelivery.tla)
   and its invariant list. Require the existing Reconcile refusal witness.
2. Build a second copy with both Rust safety declarations changed to
   Idempotent and the participant evidence changed to Receipt. Leave
   the workflow JSON, receiver and TLA+ properties unchanged. Reject the
   first report with `--check` and run a fresh bounded check on each build.
3. Install two instances of each image in separate local sessions. Follow
   the [pilot](../../../../tests/pocketic/rrt-chat/delivery-pilot.mjs) through
   the malformed reply. Keep the original execution blocked. Send nonces
   2 through 300, confirm receipt 1, send nonce 301 and confirm eviction.
4. Ask Takt to retry the first execution. Reconcile returned UnsafeRetry.
   The Idempotent version admitted attempt two. With the peer paused,
   the operation key and request bytes matched attempt one. After resume
   the receiver committed the same message again at sequence 302. The
   payload and original timestamp matched, with a later commit timestamp.

All 12 TLC check records agreed, including the 129-state application search
and a Reconcile witness even for the Idempotent build. The peer promise
was false for that build. The model assumes the promise when checking
OneEffect. The built-in ShortReceipt control demonstrates the consequence
of losing it, but never measures the actual receiver's retention window.
The original Reconcile pilot also completed all 13 checkpoints including
the populated two-shard KEEP from these packages.

## An outstanding read-only request at timeout

Use the generator's [remote fixture](../../../../cdk-rsx/crates/cdk-rsx-takt-generator/tests/remote.rs)
and its matching JSON and bindings. Regenerate Rust and compare it with
the fixture, then emit the proof model for the same document. Attach the
generated workflow to the [coordinated native harness](../../../../cdk-rsx/crates/cdk-rsx-takt/tests/coordinated_inline.rs)
using its configured peer. Keep ReadOnly, the three-retry budget and
exhaustion policy Fail. Set the request expiry and safe-until to 90 seconds
and advance the engine to its first logical timeout at 30 seconds.

The [engine](../../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) retained
the address and request, set uncertainty to false, entered Blocked(Unknown)
and returned Pending on manual retry. The generated model satisfied
`(safety = "ReadOnly" /\ pending) => phase # "Blocked"` in all 316 states.
A witness with expiry, budget remaining and a pre-expiry offer reached
Finished. The model begins at Unknown and lacks a separate transition for
the outstanding-address timeout. Using it to predict that timeout would
give the wrong answer. This is a model coverage defect. The runtime
correctly preserved the pending request.

## Experiment identity

The unified commit was `63de20b51a29ae1de485378747096709fcbd497f`.
The SDK tree was `6f9a4e3e685e2d4b905eca70c12040eb1cb19933`.
The local rehearsal staged 67 SDK archives with CLI 0.1.5, the pinned
nightly-2026-10-15 compiler, wasm64, PocketIC 16.1.0 and TLC 1.7.4.
Each app used a private Cargo home and target and the same frozen registry.
The source hashes use the CLI's canonical build input list including
build-local paths. They cannot qualify a relocated build.

| Image | Source closure SHA-256 | Installed Wasm SHA-256 |
| --- | --- | --- |
| Museum | `dfd5ae526cca78a772de4a32497ba419b9b03b0b6e57a7a2bd133cf5910f8f5c` | `c341a91c4a44d95d324c92df4285bab0b91e6f1dec0681189e9194e0e58c8fe8` |
| Telescope | `f88837cf4bb8b188596cb2e521b594fb366141364edb9901a11948f8076ba0d9` | `ea5364b295e66e3e6a27eb0a8431ec60c552076ad4efb48137f6d181ed816380` |
| Calibration | `39395c01aacc91efa948e9b36141d3ae92c7ff217e720fc2a268d6d7437b9142` | `f01ddaafcd5f19ee10acc1f5731a023fcf6ba01a28670886fb3251b255589d5b` |
| Chat Reconcile | `44444946541b7ef5ac15f76a490c469a1b2598626eeb3447233d67b368f3efd7` | `4faab29cf8a923a52836eaea1084688396d9190fc0f967d6593684c709a320a7` |
| Chat Idempotent | `579461ec9f37974c5bb5ec14dff88d414ba4af772eef40f0c4121006e28ca234` | `a8121d7c334d10b6c700d5ac9e3b2b99ce831913bbcae2b122d0d207728ecfa4` |

The prototypes and per-app reproduction instructions live in the local,
ignored `playground/rsx-proof-trials-63de20b51` directory. They are
disposable experiments. The [verification checklist](../../../../verification/docs/downstream-app-proofs.md)
records the follow-up work.
