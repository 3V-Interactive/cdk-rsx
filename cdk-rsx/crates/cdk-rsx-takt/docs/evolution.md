# Evolve a Takt workflow with pending executions

A workflow definition, its retained owner and its peer message formats have
separate compatibility contracts. Freeze the first supported graph and its
complete interpretation inputs alongside the installed canister and client.
Keep definition-specific dependencies in the owner declaration so a successor
can enumerate the exact predecessor catalog. Shared root policies also apply
to predecessors. [Workflow authoring](authoring.md)

## Keep the installed definition for existing work

Bind the frozen graph, operation handlers, and typed workflow memory under
their original namespace. Bind the new definition in a separate owner and
namespace on the same scheduler. Register both while the old owner has work.
Route new starts to the new definition and route existing IDs to their
original owner. Preserve the old handlers' interpretation of any shared state.
A change to shared state may therefore need a Store conversion even when the
old workflow owner can move unchanged. [Engine binding](../src/engine.rs) ·
[Runtime registration](../src/runtime.rs)

## Choose the supported KEEP boundary

The default lifecycle drains business work and transport. A root can use
`Runtime::check_local_upgrade` and `suspend_local_work` to continue pending work
under unchanged definitions. They validate the bound definitions and namespaces
and preserve Ready, timed Waiting and Joining executions. They also preserve
queued requests that have never started an attempt and known native or handler
replies awaiting consumption after their physical work has retired. Rebind the
drivers before arming the controller on restore. Keep the root's SDK, Reactor,
scheduler and other owners' shutdown checks. The installed old program runs
the check and teardown, so include this lifecycle in the first supported image.
[Takt lifecycle](../src/runtime.rs#L155)

For a scoped generated workflow, the driver's `DefinitionFactory::View`
is the definition used for admission and execution. Set `LOCAL_UPGRADE_SOURCE`
on that definition and include the same contract in the owner declaration.
A wrapper around `generated::Workflow<Ops>` can supply the source contract
and forward the generated signature, bounds, and behavior. Build it from the
active Store write scope when starting an execution and during driver turns.
Include the graph, operation implementations, configuration, and helpers that
interpret pending work in the frozen source contract.
[Definition factory](../src/types.rs#L343) · [Workflow authoring](authoring.md)

Use the controller update `set_dispatch_paused(true)` before KEEP. Takt leaves
prepared requests queued with their exact bytes and gives live callbacks time
to retire. Queued work resumes automatically after KEEP, or call
`set_dispatch_paused(false)` if you decide to continue with the current image.
Rust futures, physical permits, callback environments and borrowed memory
are transient. The root's callback and work checks still apply, including when
a timeout or dropped waiter leaves a callback pending.
[Dispatch pause](../../cdk-rsx/docs/dispatch.md)

Attempted requests awaiting retry, unresolved response or event addresses, and
uncertain effects still need a separate supported boundary. Reactor's
future-reader profile retains eligible inbox frames for a newer transport
reader. Restoring addressed Takt work would require rebuilding watches and
ready notifications from retained task identities and validating the matching
transport state before teardown. Keep original retry bytes and attempt
identities through any such restore.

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
