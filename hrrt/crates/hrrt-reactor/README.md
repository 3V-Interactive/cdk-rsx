# HRRT Reactor

Ordinary Rust heap implementation of the shared scheduler and authenticated,
batched messaging protocol. Upgrades are unsupported and discard heap state;
reinstall starts fresh. No persistence system is initialized or accessed.

Construct one scheduler, one `Runtime::new` and one `Reactor::new` per canister.
Bind Takt and reducer drivers to that scheduler. `ic::Host` connects direct heap
methods to zero-timer scheduling and fresh-message self-continuations. Receive,
ACK and private continuation calls use the shared framed Wire method/direction
contract; typed payloads use headerless Wire. Queued bytes, sequence/ACK prefixes,
peer authentication, retries, physical permits, priorities and fair instruction
budgets keep their source semantics. There is no old Candid peer reader or direct
Motoko wire interoperability claim.

See [provenance](UPSTREAM.md) and [current Wire qualification](../../../research/experiments/hrrt/notes-icwire.md).
Native tests cover source-derived scheduler behavior, ACK/retry, single reply
consumption, admission, Wire envelopes/bounds, fairness and shared payload bytes.
Complete-entry IC heavy measurements remain distinct from native tests.
