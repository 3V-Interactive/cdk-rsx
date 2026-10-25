# Explicit retained Rechain state

Rechain history belongs to one module beneath the actor root. Its private
`memory/v1.rs` contains a retained map of chain states and retained history
vectors. Each stored block owns an immutable retained `Rc<Vec<u8>>`. Replay
records belong to a separate idempotency module, with retained ordered record
and expiry indexes. Neither module contains service bindings, callbacks, Global
containers or owning child handles.

The root attaches the tickets from `memory::new(scope, configs)` and
`idempotency::memory::new(scope, chain, max_records)`. Services bind once to the
resulting nonowning module references. Binding checks configured chain names,
descriptions and limits against saved values. The root then lends each service
its current frame with `service.view(scope)`. View methods use that frame;
Rechain never opens a nested actor scope. Only an update view has `dispatch`.
`replay.view(scope).with(reducer)` uses the same frame during ordinary Rechain
preparation and authorized commit.

Action encoding and hashing still use the exact public Wire representation.
`block::Block.payload` retains its bytes serde annotation. Dispatch encodes a
transient payload, completes all admission checks, and captures those bytes into
retained allocation once. Reply buffers are transient copies of immutable saved
bytes. Preparing all reducers still precedes any history/reducer mutation;
postcommit invariant failures trap for IC rollback. Replay keys retain their
framed fingerprint, original successful block ID and 24-hour expiry policy.

Each module compiles its complete `PhysicalModule` certificate. Saved optional
parent hashes use an explicit presence/hash record; public DTOs retain
`Option<Hash>`. The semantic contracts include the frozen state declaration and
its block-hash or replay-fingerprint interpretation source. Those certificates
are distinct from target lifecycle authorization. Native checks and source
checks do not establish actual IC growth, rollback or KEEP qualification.

The existing prototype still rejects archive fleet policies at construction.
This port adds no archive effects and changes no admission or response limits.
