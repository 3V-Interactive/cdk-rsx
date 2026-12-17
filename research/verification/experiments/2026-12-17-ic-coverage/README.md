# Which IC behaviors can change the outcome of an app?

A payment can survive the loss of the sender's record. A query can
collect cycles while discarding its receipt. Old callbacks can enter
replacement code. These were gaps in our downstream examples. We started
with an application question for each interface rule. Can the rule change
who authorized an operation, whether it happened, what survived, or what
a caller can conclude?

The [earlier service review](../2026-12-17-ic-services/README.md)
covered siblings, management stop and restart, deposits, gateway requests
and ordinary HTTPS outcalls. The kit already modeled basic call turns,
rollback, cleanup, attached cycles, unknown replies and RSX delivery.
This review added 20 libraries and 20 small designs to exercise the
boundaries below. The [authoring guide](../../../../verification/docs/workstreams/ic-platform.md)
shows how to select them.

## Method and source boundaries

We compared the [IC interface specification](https://docs.internetcomputer.org/references/ic-interface-spec/)
through [0.72.0](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/changelog.md)
with the source of the replica and our previous TLA+ modules. The review
started at harness `9b79e9c5c3ad11121607aadaada39a79f8930659`, SDK tree
`9881a0c4751c6f30309c671e620188b1f267d971`. The [file inventory](../../../../verification/tools/ic_services.toml)
pins the actual bytes of 94 files from the local IC checkout based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4` with instrumentation,
eight specification files from developer-docs at
`5f3d36255d60e6eab4ff1127643b394bd63e7beb`, two gateway files and
four protocol files. PocketIC is a separate pinned binary.

We used two mechanical checks to find omissions and preserve the
differences when updating the sources. The [inventory reader](../../../../verification/tools/ic_coverage.py)
extracts headings and import rows from the specification and reads
the management DID and the two Wasm import maps from Rust. Independently,
TLC enumerates the [handwritten access rules](../../../../verification/proofs/app-kit/ICSystemAPI.tla).
The runner checks each complete table against the same reviewed digest.
Names and pointer widths are checked against the validator. Rust type
signatures and dynamic trap behavior require separate review.

- The [System API table](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L229-L385)
  contains 67 common and nine Wasm32-only imports. The cross product of
  76 imports, 16 execution contexts and two widths has 2,432 entries.
  A listed import still has argument, phase and resource preconditions.
  The validator in `rs/embedders/src/wasm_utils/validation.rs` adds
  `mint_cycles128`. We exclude it from the portable interface.
- Of 45 [public management methods](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/),
  38 have **partial** projections. The [seven exclusions](special.md)
  are five deprecated Bitcoin shortcuts and two local funding methods.
  Each must occur exactly once in the inventory. The service in
  `rs/types/management_canister_types/tests/ic.did` lines 789–853 omits
  the five Bitcoin methods and adds `rename_canister`. We exclude
  that extra method from the public count. A method count measures
  classification, never coverage of every argument, failure or interleaving.

## Where the public rules and executable observations differ

The import table uses an undefined `Q` for `msg_deadline`. Six cells
remain ambiguous for replicated, nonreplicated and transform queries
at the two widths. The [prose](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L421-L447)
says query deadlines are zero. The [replicated query probe](queries.md)
saw a nonzero deadline for a bounded incoming call. The design explores
both outcomes. A business deadline must be carried independently.

The same prose requires the four caller-info operations to trap in an
HTTPS transform. The [installed transform](../../../../tests/pocketic/ic-services/README.md)
observed empty caller info and a zero deadline from the management
caller. Both size calls returned zero and both zero-length copies
succeeded. A distinct transformed response makes omission of the
transform observable. See `rs/execution_environment/src/query_handler/query_context.rs`
lines 215–246, `execution/nonreplicated_query.rs` lines 74–87 under the
same source root, and `rs/embedders/src/wasmtime_embedder/system_api.rs`
lines 1990–2008 and 4239–4258. The implementation uses the nonreplicated
query path. `ICSystemAPI!TransformInfo` isolates this Wasm32 case. A
portable transform should avoid depending on these calls.

## Findings by application obligation

| Obligation | Evidence and model change |
| --- | --- |
| Authenticate a withdrawal | [Envelope](envelope.md) separates sender, delegation and issuer. [Ingress](ingress.md) checks inspection bypass, duplicate IDs, expiration, pruning and callback outcomes. |
| Know what an answer means | [Queries](queries.md) split persistent effects from transient frames. [Certification](certification.md) binds replies and published records to the request, canister, path and period. |
| Dispatch exactly the intended operation | [Call construction and clocks](calls.md) distinguish a refused send from a trap and receiver expiry from sender timeout. |
| Wake and persist safely | [System tasks](tasks.md) explore timer replacement and low-memory hooks. [Stable memory](stable.md) distinguishes a failed grow from a trapping access. |
| Recover pending work | [Code changes](upgrade.md), [chunk assembly](chunks.md), [ordinary snapshots](snapshot.md) and [uploaded images](image.md) expose incompatible callbacks, mutable staging, independent peer histories and missing receipts. |
| Operate a canister fleet | [Provisioning](provision.md) covers a lost child ID. [Resources](resources.md) separate freezing from deletion of code. [Visibility](visibility.md) checks retained logs and changing access. [Fleet observations](fleet.md) can lag a worker’s actual capacity. |
| Bind asynchronous services | [Randomness](random.md) binds the entrant roster. [Chain keys](keys.md) recheck the grant and request. [Flexible HTTPS](flexible.md) distinguishes a returned sample from payment evidence. |

## Remaining work in order of application risk

1. **Coordinated recovery.** Both ordinary loads and uploaded images
   now have local probes. Compose those actions with real service
   histories, pending remote calls, multi-party upgrades and replay
   guards when more than one participant can be restored. An isolated
   load test cannot establish fleet-wide consistency.
2. **Resource limits and scheduling.** Check actual fee arithmetic,
   instruction metering, deterministic time slicing, queue pressure
   and starvation with concrete subnet settings. The current safety
   checks allow delay and do not establish progress. Delayed reports
   cannot guarantee the resources available at execution.
3. **Protocol-specific behavior.** For Bitcoin, bind a separate peer
   contract to the network and provider in use. Treat local provisional
   funding as fixture setup. The optional token standards are independent
   of this inventory.

Signatures, certificate primitives, transport encoding, Wasm validation
and provider behavior still require their own checks. Selected installed
observations can refute a model. Agreement on those observations does
not prove every replica transition or any downstream application's Wasm.

## Reproducing the checks

Use the [repository tasks](../../../../verification/docs/workstreams/ic-services.md#check-the-suite)
for the full service suite and the installed projections. With local
copies of the four reviewed trees, run this from an exported kit's parent.
Use a fresh output directory and the [pinned verifier](../../../../verification/docs/workstreams/async-delivery.md#run-the-checks).

```sh
cdk-rsx model export kit
python3 -B kit/verification/tools/ic_services.py --jar "$jar" --jobs 3 \
  --replica "$ic" --spec "$developer_docs/docs/references" \
  --gateway "$gateway" --protocol "$protocol" --output reviewed
```

Source checks compare the specific bytes in the inventory. A plain
checkout of the IC base can differ from the instrumented files. Omit
a source option to run the models without checking that tree. Inspect
`checkedSourceFiles` for exactly which checks ran.

## Packaged rehearsal

We tested commit `c215912074cf4bbbbc988a78e04d6182d31eb9f5` and SDK
tree `9ea803d7b774e34e98760fa8c5598c5348fbaacf`. All 184 selected
tasks passed, including 1,607 verification tests, the static and TLA+
suites, five proof audits, native CLI and release documentation tests,
and the downstream payment, IC service and cycle checks.

The [packaging tools](../../../../tests/tools/rehearse-packaged-sdk.py)
staged 67 crates using `cargo package --locked --offline --no-verify`.
A fresh Cargo home outside the checkout installed the host CLI from a
local vendor directory using `cargo install --locked --offline --debug`.
The installed CLI exported the kit and checked safety and one witness
for every service design. This tested the packaged host tools. No SDK
release was qualified or published.

| Input | SHA-256 |
| --- | --- |
| SDK source manifest, 2,214 files | `7a684e0e7daefb31e80a9ccf32cf83959a4fc4df07ea35a8d155e3527adeed48` |
| SDK tools archive 0.1.5 | `f962b72ef9ab1f54695687281aa3562799cc8e8c766b2d6aa23e290cea0b284a` |
| CLI crate 0.1.5 | `ef736819c61e8bb8e22f427fd36534c1b918b1d636d4979f0a69df2fc6db5c9a` |

Both the checkout and exported runner completed 513 searches with
identical results, projections and model and tool hashes. The 25
safety searches visited 20,099 distinct states summed across designs.
TLC reached all 236 required schedules and rejected each of 252
deliberate faults at its designated invariant. The exported run also
verified all 108 reference files. Eight PocketIC fixtures matched
61 projected observations. The separate cycle suite matched 12.
The HTTP transform, callback heap growth and duplicate payment controls
are additional checks outside those counts.

### App-owned policy trial

A disposable DAO grant model imported `ICManagement`, `ICSnapshot`,
`ICCycles` and `ICClock`. A separate policy module supplied with
`--module` decided whether to issue a grant. The sender took one
snapshot while the grant was reserved. The peer kept one receipt
until its clock reached 2. Both clocks ranged independently from 0 to 2.
Each of two attempts attached one unit. The peer's minimum was one or
two at execution. Each round trip was a single step between stopped,
drained images. The first grant count was recorded separately to
require a paid first attempt in each witness.

The CLI rejected the first draft for leaving the clock unspecified
in the send action. After declaring it unchanged, TLC explored 108
states and reached three outcomes after restoring the sender. A retry
could find a receipt, be refused by a raised minimum, or arrive after
expiry and pruning. With duplicate suppression disabled, two grants
violated the one-payment invariant. Releasing the reservation on code 5
violated the evidence invariant with one prior payment. **A refund for
the latest attempt cannot settle an earlier attempt.** This exercised
application composition in TLC only. It omitted actual DAO code, votes,
concurrent grants, message loss and restoring the receiver.
