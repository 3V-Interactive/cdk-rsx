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
| Recover pending work | [Code changes](upgrade.md), [chunk assembly](chunks.md) [ordinary snapshots](snapshot.md) and [uploaded images](image.md) expose incompatible callbacks, mutable staging, independent peer histories and missing receipts. |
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
