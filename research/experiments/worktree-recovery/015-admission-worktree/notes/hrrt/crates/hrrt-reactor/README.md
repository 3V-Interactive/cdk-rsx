# HRRT Reactor

Ordinary Rust heap implementation of the RRT shared scheduler and authenticated,
batched canister messaging protocol. Reinstall starts fresh; upgrades are unsupported and discard heap state. No persistence system is initialized or accessed.

Construct one scheduler for the canister, one `Runtime::new` and one
`Reactor::new`. Bind Takt and reducer drivers to that scheduler. `ic::Host` connects
the direct heap methods to the source zero-timer and self-continuation controller.
Wire Candid remains compatible with the Motoko n-reactor protocol.

See `UPSTREAM.md` for provenance and `../../notes-reactor.md` for guarantees and
current qualification limits. Native tests include source-derived scheduler,
ACK/retry, completion, admission, Candid, fairness and heap payload sharing checks.
