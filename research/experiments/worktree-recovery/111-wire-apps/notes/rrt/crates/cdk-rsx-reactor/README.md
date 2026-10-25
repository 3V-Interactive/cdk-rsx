# Reactor for cdk-rsx

Reactor supplies one shared priority scheduler and durable batched transport.
Attach `memory::v1::MemoryHandle` to your root memory, construct it with
`memory::v1::new(tx, settings)`, and bind the transient
`Reactor::bind(saved.reactor, runtime)` once. The runtime owns no persistent state:
`Runtime::new(canister_id, reader_version, shared_scheduler)`.

A root service exposes its Reactor through an ordinary `Bindings` field. Generate
the standard transport endpoints and fresh-scope controller adapter:

```rust,ignore
cdk_rsx_reactor::reactor_canister!(
    root = crate::root,
    route = crate::route,
    after_start = crate::start_application_drivers,
);
```

Set the root marker's runtime callback to `crate::start_reactor`. The optional
`after_start` callback attaches Takt, Rechain and application drivers to the same
scheduler. Startup reconstructs indexes once; ordinary requests do not scan the
root graph. Only authorized installation/controller code adds peers.

Business methods use a typed `Endpoint<Input, Output>` with an immutable route.
Its request method saves exact native IC Wire bytes and returns a durable
`Address`. Application routes use `Endpoint::dispatch`; handlers return `Reply`,
`Later` or `Blocked`. A deferred/blocked handler must make no business effects.
Watchers wake a library driver when results arrive; they never retain Store views.
The IC controller prepares owned packets inside a short root scope, awaits outside
it, then finishes in a fresh scope. IC rollback supplies atomicity.
Publication fanout shares immutable stored origin/payload bytes with outgoing
events. Outbound Wire serialization borrows its already-loaded packet; saved
frame bytes, sequences and acknowledgement prefixes retain their usual ownership.
Received replies and events also share their saved payload with the completion
mailbox. Reactor attaches that ownership before waking consumers or removing the
inbox entry; consuming the result materializes the public owned byte value.
Owed replies and committed publications retain their complete bytes even when
they exceed the batch admission limit. The sender retries an oversized first
frame alone; the receiver can reject it while the original output stays queued.
New requests, notifications and received batches still obey admission limits.

Batches, acknowledgements and self continuations use distinct method identities
and request/response directions in raw Wire envelopes. Public application
endpoints use bounded unframed Wire. A zero-extent compiled protocol marker changes the opaque
memory contract, so roots containing the former Candid message format are
rejected before interpretation; there is no old-format reader or migration.

Shared scheduler drivers publish readiness and deadlines through leases, execute
bounded synchronous commands and account for physical callbacks through weighted
permits. Each command returns `scheduler::Step`: `Step::done` keeps a synchronous
batch eligible for up to 32 commands, while `Step::launched` rotates the driver
after one physical launch. Owned asynchronous launches retain their permits until
physical exit. Driver registration and lease changes coalesce controller wakeups.
`ic::stats()` reports actual timer/continuation state; `scheduler.stats()` alone
cannot prove that the controller is drained.

`examples/reactor-probe` is an adversarial qualification fixture with deliberate
fault/gate endpoints, not a security template. Ordinary application composition
is demonstrated by the chat example. Source-derived native tests, formal models
and actual IC evidence are recorded separately in `rrt/research/reactor.md`.

The scheduler is a transient service, not another persistent module. Its queues
contain driver tickets; the durable messages and deadlines belong to each
module's `memory/vN.rs`. Startup rebuilds readiness from those owned queues.
`WorkDriver` provides a typed Interactive/Maintenance-only registration so local
workflow prefixes can run inline without reentering Store scopes.
