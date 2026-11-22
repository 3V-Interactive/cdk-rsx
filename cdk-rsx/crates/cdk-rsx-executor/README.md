# Canister async executor

Runs SDK futures inside explicit update, query, callback and trap-recovery
contexts. Protected tasks stay attached to their originating method; migratory
tasks can resume in whichever method wakes them. The SDK's generated endpoints
and call machinery normally establish these contexts for applications.

Protected wakes stay with their owning method, including wakes issued from
inside a poll. Plain queries must finish within their entry. A composite query
can resume when an inter-canister query callback arrives within its evaluation.

Tasks and callback contexts are transient. `is_idle` reports whether they have
drained; `shutdown` releases empty executor backing and refuses active contexts.
They are not persisted workflow state. Use [Takt](../cdk-rsx-takt/README.md) for
durable workflow records and [the executor API source](src/lib.rs) when writing
a runtime integration directly.
