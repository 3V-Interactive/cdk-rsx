# Evolve a Takt workflow with pending executions

A workflow definition, its retained owner and its peer message formats have
separate compatibility contracts. Freeze the first supported graph and its
complete interpretation inputs alongside the installed canister and client.
Keep definition-specific dependencies in the owner declaration so a successor
can enumerate the exact predecessor catalog. Shared root policies also apply
to predecessors. [Workflow authoring](authoring.md)

The [packaged venue desk](authoring.md#start-with-a-packaged-app) rehearses
KEEP with completed decisions. To rehearse pending work, add the appropriate
lifecycle below before freezing the production baseline, then seed an
execution at the checkpoint you intend to support.

## Keep the installed definition for existing work

Bind the frozen graph, operation handlers, and typed workflow memory under
their original namespace. Bind the new definition in a separate owner and
namespace on the same scheduler. Register both while the old owner has work.
Route new starts to the new definition and route existing IDs to their
original owner. Preserve the old handlers' interpretation of any shared state.
A change to shared state may therefore need a Store conversion even when the
old workflow owner can move unchanged. [Engine binding](../src/engine.rs) ·
[Runtime registration](../src/runtime.rs)

When a [local handler calls a thunk](authoring.md#call-a-thunk-from-a-local-step),
freeze the selectors, action mapping, reducer semantics and error codes
used by pending executions. A change to a helper can affect the next
decision even when the JSON is identical. If the owner uses Rechain,
preserve the ability to read and replay earlier actions independently of
the workflow definition. A saved Takt result, execution ID and block
index each have their own meaning and lifetime.

## Inspect an older storage limit block

The installed engine runs the pre-upgrade check. Supported KEEP paths
reject blocked or uncertain tasks. They also reject a resolved Local
reply awaiting consumption. A successor cannot repair such a task by
changing the new image's startup code.

On an image that did not save the Local continuation on overflow,
inspect the frozen definition, task key, attempt, actual writes and
any child binding. A missing continuation can mean either a terminal
task or a lost edge. A retry can even retain an earlier attempt's
continuation and error. Do not infer the destination from the next
numeric state or rerun the handler to find it.

Earlier engines could block a Remote step at attempt zero when its
prepared request or immediate reply exceeded a storage limit. Neither
the request nor the continuation was saved. Retry is refused and
`resolve` rejects attempt zero as stale. Such an execution still occupies
a pending slot. Inspect application records for effects and preserve the
installed state. The updated engine prevents new attempt-zero blocks
during remote preparation, but it cannot drain an older installation.

An older engine can also show `RetryExhausted` at attempt zero if
`safe_until` elapsed before the first launch. The same recovery limits
apply. A saved request means preparation ran. Inspect earlier writes
even though the call did not start. Under the updated engine, an
unstarted queued request that expires across a supported KEEP fails
with `Failure::Timeout` when dispatch resumes.

Use the predecessor's authorized recovery controls only when they can
establish the outcome and preserve the required follow-up actions.
A supplied success can skip those actions on the older engine. A
supplied error can schedule another attempt. If neither is safe, retain
the installation and blocked state for application-specific recovery.
Verify the business record and all required follow-up actions before
draining and upgrading. For an execution already marked successful,
check for missing actions before treating it as settled.

## Choose the supported KEEP boundary

The default lifecycle drains business work and transport. A root can use
`Runtime::suspend_local_work` before upgrade and `check_local_upgrade` after
restore to continue pending work under unchanged definitions. They validate the
bound definitions and namespaces and preserve Ready, timed Waiting and Joining
executions. They also preserve
queued requests that have never started an attempt and known native or handler
replies awaiting consumption after their physical work has retired. Rebind the
drivers before arming the controller on restore. Keep the root's SDK, Reactor,
scheduler and other owners' shutdown checks. The installed old program runs
the check and teardown, so include this lifecycle in the first supported image.
[Takt lifecycle](../src/runtime.rs#L155)

For a scoped generated workflow, set `LOCAL_UPGRADE_SOURCE` on the operations
type's implementation of `generated::Bindings`. The generator forwards it to
`generated::Workflow<Ops>`, which the driver's `DefinitionFactory::View` uses
for admission and execution. Include the same contract in the owner
declaration. Pin the graph, operation implementations, configuration, and
helpers that interpret pending work. The default is `None`, which keeps the
full-drain policy.
[Definition factory](../src/types.rs#L343) · [Workflow authoring](authoring.md)

Use the controller update `set_dispatch_paused(true)` before KEEP. Takt leaves
prepared requests queued with their exact bytes and gives live callbacks time
to retire. Queued work resumes automatically after KEEP, or call
`set_dispatch_paused(false)` if you decide to continue with the current image.
Rust futures, physical permits, callback environments and borrowed memory
are transient. The root's callback and work checks still apply, including when
a timeout or dropped waiter leaves a callback pending.
[Dispatch pause](../../cdk-rsx/docs/dispatch.md)

### Keep a queued Reactor reply

A root can opt into KEEP at the point where its shared Reactor has already
accepted a reply for every outstanding Takt call. Each call must be a
first attempt with an unchanged definition and the original saved request,
address and deadline. Reactor must hold one matching response frame per
address. Its sender, route and address must match the saved request and
completion. All physical callbacks must retire.

Keep those completion watches owned by the Takt driver. A Reactor watch can
replace a callback at the same address, so application code using this
checkpoint must leave the driver as the sole watch owner.

Use `Runtime::check_queued_reply_upgrade` from the root check and
`Runtime::suspend_queued_reply_work` from shutdown. The latter rechecks the
boundary and detaches both the Reactor IC controller and the Takt drivers.
Keep the scheduler and other owners' shutdown checks. On restore, register
every supported driver on the same Takt runtime and Reactor. If both V1 and
V2 can own pending work, register both at their retained namespaces. Call
`Runtime::restore_queued_reply_work` once in a write scope after registration,
then start the Reactor IC controller. Reactor consumes the retained frames
in their saved order and Takt applies its normal deadline and reply mapping.
A response can still require
application-level reconciliation. Ship the policy in the installed baseline
whose replies you plan to keep.

This checkpoint refuses requests still waiting for a reply, already-deposited
completions, retries, unresolved events, tasks already marked uncertain, and
unrelated transport work. It uses a single shared Reactor with unchanged
readable frames. Reactor's future-reader profile is a separate upgrade
boundary. The SDK's Chat fixture documents the queued-reply and rollback
commands.
[Takt lifecycle](../src/runtime.rs) ·
[Installed Chat lifecycle](../../../../tests/canisters/rrt-chat/README.md#rehearse-keep-with-a-queued-reply) ·
[Reactor reader evolution](../../cdk-rsx-reactor/README.md#author-bounded-replies-and-events)

## Convert selected executions

`migration::Planner<Source, Target>` supports unattempted Ready work,
absolute timed waits, active parallel joins and retained terminal results.
A typed planner can change the data carrier. The error carrier stays the same.
Both Ready and entered `AwaitEvent` stay on their source definition. Saved
tasks, uncertainty, physical handlers and unresolved addresses refuse
conversion. Preview with `memory::check_migration` and install through the
owning `memory::evolve` conversion. The planner checks the complete source
and target bounds without running handlers or creating a replacement request
identity. [Planner](../src/migration.rs) · [Owner conversion](../src/memory/mod.rs)

For a production rehearsal, populate V1 with a timed wait or other supported
pending state and record execution IDs, versions and absolute deadlines.
Upgrade to the admitted target, observe one existing execution continue, and
start fresh work on the new definition. If the app dispatches IC calls, hold a
real callback while paused and verify early KEEP refusal. When it retires,
rehearse KEEP with any supported attempt-zero request or known unaddressed
reply the app uses. Check that a request is sent once, a saved reply is consumed
without a resend, and a failed restore keeps the same work and pause.
[Dispatch pause fixture](../../../../tests/canisters/rrt-pending-local-probe/README.md#rehearse-the-dispatch-pause) ·
[Two-definition fixture](../../../../tests/canisters/rrt-cold-migration-probe/README.md#run-v1-and-v2-side-by-side)
