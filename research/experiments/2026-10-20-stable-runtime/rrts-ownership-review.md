# RRts ownership review

Reviewed production candidate `b300ea5cc5fe5e168dea1a2d967b4d3590888817`
(predecessor `f78ab698`). The RRts source tree was committed and unchanged during
the final inventory; the worktree had a separate `ver1/Cargo.lock` modification.
This is an independent source review, not a passing native or PocketIC result.
No RRts files were edited and no builds were run in this review lane. The port
owner separately reported canonical artifact `9da923`; its first smoke attempt
failed while creating PocketIC instances, before application execution.

## Reviewed boundaries

- `rrts-common/src/stable.rs`: Bytes, fixed-record Rc, frozen Wire Payload,
  SharedSlice and SharedString own stable allocations. Snapshot aliases are
  explicitly unsafe and inert; only share/retain adds another persisted edge.
  Lazy decoded OnceCells belong to these transient carriers, not module memory.
  SharedSlice is restricted to Copy codec elements; current schemas use bytes
  and node IDs, and its constructor rejects zero-sized elements.
- All eleven production ModuleMemory implementations in the three runtime
  crates and Fourcans application select `stable::Record<...>`. Their growing
  fields use stable Map/Queue/Vec/Set or purpose-built shared carriers. Native
  Store directory/attachment descriptors and transient service, scheduler,
  callback and transport buffers remain distinct from the encoded domain state.
- Workflow application Data/Error types use ordinary owned Serde DTOs, including
  std Vec fields. Takt freezes them into Payload Wire bytes before publication;
  the DTOs are not native durable module records. The unrelated copied examples
  and probes are outside this candidate's RRts workspace membership.
- Normal application, coordination and Reactor request decoding uses bounded IC
  Wire/Serde DTOs. The owning stable carriers implement Codec for trusted storage
  infrastructure but do not implement Deserialize. No ordinary request decoder
  was found interpreting client bytes as a Block or saved collection carrier.

## Owning-edge paths checked

Takt's private Node/Task/Execution clones are nonowning snapshots. `save_node`
and `save_execution` compare only the concrete schema's owning fields and retire
the displaced edges; unchanged handles transfer without refcount churn. They do
not retire an entire replaced snapshot. `consume` explicitly shares successful
reply payloads and application failures before saving them in a new data/result
owner. The terminal Waiting path shares its existing node payload before node
retirement.

The review found that old/final row comparison misses resources created and
discarded inside one inline Local step. The candidate adds
`retire_unsaved_task`: it releases fresh task input/reply edges before task
clearance while leaving the saved predecessor to the subsequent row replacement.
Completion similarly handles unsaved changed fields, then deeply retires the
actual removed node. `forget_inner` deeply retires the removed execution;
`set_tracing` history replacement is covered by Execution's owning-field recipe.

The direct reply edit returns its displaced owner after releasing row guards
and explicitly retires it once. It does not also run the save-path comparison.
Trace history queue pops contain scalar TraceEvent values and own no child
resources. Work, wake and physical-call indexes likewise contain scalar records.

Reactor completion take transfers its actual owned outcome to a private helper.
Public result/take_result return transient Outcome DTOs, and take_result retires
the removed stable owner after conversion. Takt addressed replies and coordination
events use this consuming DTO boundary. Incoming-frame completion, acknowledged
outgoing queue pops, fenced completions, empty topics and completed publications
explicitly retire removed owning records. Fanout shares origin/body before
queuing the second persisted owner.

The candidate also removes public Clone implementations that returned
persistable nonowning SharedOutcome/SharedPayload/SharedFrame aliases. IntoBytes
disposes a consumed stable input on UnknownPeer, disposes a captured body on
TooLarge, and consumes stable Vec buffers through into_transient.

## Admission and callback ordering

Source comparison against current native RRT found the Takt admission checks
before stable capture: send checks payload/pending capacity first; Remote checks
route/argument/combined payload limits before request retention; Parallel checks
all branch sizes before creating stable payloads; signal and resolve check size
before publication. Existing replay/deadline and logical/physical accounting
ordering remains in the corresponding engine transitions.

Native call tickets now contain a transient exact Request DTO. Handler futures
receive cloned transient application data. Their callbacks reacquire a Store
scope. Reactor serializes its outgoing packet while the supplied stable frame
is active, before spawning its future; lazy stable payload decoding is not left
to execute after that frame closes.

## Limits and required evidence

No additional blocking ownership defect was found in the inspected candidate
paths after the fixes above. This is not proof that every path is leak-free or
behaviorally equivalent. Qualification still needs complete local, remote,
parallel, retry, tracing-toggle and retention/forget cycles with allocation/free
or reuse evidence, normal native tests, actual wasm64 install/rollback/KEEP
checks, and the matched complete Heavy16 workload.

The later ContextLoan/Cell guard finalization changes (`2c294d9d`, diagnostic
follow-up `95c1942b`) are separate SDK work. They change STABLE_POLICY and require
a fresh artifact and actual Cell fixture qualification; this review does not
transfer the older artifact's evidence to those changed sources. Byte length
reads before shared payload reads remain a measured-performance follow-up,
without an authoritative native payload cache.
