# A static proof for forwarding a freshly saved Local success

A bounded opt-in proof appears feasible, but exact lower/lift bytes alone are
insufficient. This is a source-only assessment: no capability, shortcut, test,
timing probe or IC build was added. The ordinary Native/custom path must remain
available. The completed-mailbox candidate and the frozen projection/parent
experiments are unchanged.

## The proposed scope is one synchronous command

Engine's Step::Local arm first checks the fresh outcome's payload bound, then
stores it in an immutable ValueSlot, sets the task reply and Received phase, and
immediately calls consume. For a success, consume lifts that same slot only to
check its bound again; advance_saved then forwards the original slot. There is
no application callback, await or write-frame finalization between successful
store_outcome and that success branch. The new resources remain in the same
Write, and their owning occurrences are published through the existing final
head mutation. No borrowed pointer needs to survive growth.

The earlier materialization diagnostic (`1c07cf30`, report
`rrt/research/immutable-payload-materialization-2026-10-19.md`) measured seven
Data lifts for three successful Local rounds, versus four for the
control loop. A proven shortcut would remove those three lifts and their owned
byte/vector reconstructions. It would retain every original lower, fresh
resource allocation, domain clone, task assignment, transition, ownership delta
and scope-finalization boundary. This does not remove NativeMap's whole Node
read or turn an opaque Task read into a Data decode.

The scope cannot extend to a persisted Received task, handler callback, event,
retry, resolution or later command. A type proof does not establish that an
arbitrary saved slot still has valid backing, root admission or schema. Large
ValueSlot Cell fallback must still be constructed and published exactly as
before; this proposal does not narrow its former maximum payload support.

## Conditions a capability must actually establish

For a successfully lowered value in this fresh, matching Store scope, lifting
must preserve the logical value, have no application effects and have no new
conversion failure. Standard bytes/string/natural/vector wrappers can establish
this compositionally: fresh strings already satisfy UTF-8, bounds and natural
canonicality hold at construction, and vectors require their element proof.
Derived structs/enums can combine all field proofs conservatively at build
time. Native::lift remains fallible for ordinary persisted reads; this is not
a blanket claim that resource admission, corrupt storage or backend reads can
never fail.

There are two additional observable boundaries:

* A derived source record can implement Drop even when every field has a pure,
  exact Native conversion. The old extra lift constructs and drops a second
  domain value; skipping it would omit that destructor's effects. An opt-in
  derive must statically prohibit a user Drop on that source record and require
  recursive field/element proofs. Standard Vec/String destruction is ordinary
  allocation cleanup only when the element proof also covers destruction.
  `needs_drop` is insufficient: it rejects the useful Vec/String cases too.
* The size function must be pure and depend on the logical immutable payload,
  as required by Takt's storage contract. Equality of wire bytes or an Eq impl
  alone does not establish that: a callback observing allocation identity,
  capacity, mutable global state or destructor effects would invalidate this
  substitution. A custom Native may also normalize the value or deliberately
  return a lift error. Such types need the ordinary path unless explicitly
  covered by an equally strong trusted proof.

The existing cached pin-project-lite 0.2.17 source demonstrates a compile-time
no-user-Drop guard using conflicting trait impls, without a runtime check or
specialization. That is feasibility evidence for the guard, not a compiled
prototype of this proposal. A Native associated capability defaulting to false,
with opt-in derives combining their existing field Native capabilities, could
avoid new generic bounds at Engine call sites. A safe default must not grant
an effect-free read proof to arbitrary custom Retained implementations merely
because their identity Native::lift returns Ok. Library primitives can provide
their own proofs. The opt-in attribute/API spelling is deliberately undecided.

Any eventual optimized branch should remain lexical to this Step::Local
Known::Ok arm and execute store_outcome before forwarding the saved slot. No
persisted flag, extra field, cache, alternate record, runtime proof scan or
unchecked general-purpose get is needed. Error outcomes still require their
materialized failure for retry/catch policy and are outside this first scope.

## Actual application opportunity

Source inspection finds the following successful engine Local opportunities
per complete traversal, excluding retries and distributed multiplicity:

| Workflow | Local success opportunities |
| --- | ---: |
| Fourcans local / sequence | 2 / 2 |
| Fourcans parallel / scheduled | 1 / 1 |
| Fourcans child | 3 |
| Fourcans relay / fanout | 3 / 1 |
| Chat send | local delivery, plus optional direct copy |

Child has two declared Local states plus ScheduleWorkflow, which the generator
also emits as NodeKind::Local and Step::Local. All seven Fourcans Request and
Progress records, and Chat's Request/Progress, use derived Native with builtin
fields and have no user Drop implementation in the inspected source. They are
plausible opt-in users; this is not a completed proof implementation.

The eight JSON definitions have no DataBytes override. Structural Codec maximum
bounds calculated from their source are 936–968 bytes for Fourcans Progress and
5,391 bytes for Chat Progress, below their generated 16KiB data limit. Thus the
second fits check on these paths already selects its bound shortcut; this
candidate would primarily save Data::lift and owned buffer reconstruction,
not a second top-level encoding. Actual Fourcans start topic bytes are empty;
its nonempty block vector is the relevant dynamic field. The separate tiny
BoundedVec experiment may reduce that lift's cost, so the gains cannot simply
be added. Chat may benefit more from nonempty body/failure byte fields, but
neither application's runtime cost is measured by this source assessment.

The [source audit](experiments/native-head-engine/evidence/fresh-local-proof/source-audit.json)
records exact hashes, field-bound arithmetic and declared state counts, and
reuses the earlier diagnostic by commit. Static traversal counts are not IC
frequency shares or new profiler evidence. Decision: a narrow opt-in prototype
could be sound with all these conditions; there is no performance selection
and no reason for a heavy build before a matched ordinary native workflow test
shows a material gain. Initial proof tests would need nested custom fallible or
normalizing fields and user destructors to retain the ordinary path or fail
opt-in compilation, plus unchanged aliases, fallback and transition cleanup.
