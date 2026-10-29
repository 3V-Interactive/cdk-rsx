# cdk-rsx-tripwire

Fixed headers and lazy, bounded field reads from scoped IC messages. The
reexported `message` macro generates named accessors, compile-time schema/layout
checks and borrowed client builders. Opening a request does not copy its payload.

Read the [Tripwire guide](../../../docs/tripwire.md) for SDK endpoints, layout and
buffer reuse. [SCOPE.md](SCOPE.md) contains lifetime examples and compile-fail
checks. Run `cargo test -p cdk-rsx-tripwire` from the SDK workspace.
