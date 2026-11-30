# cdk-rsx-tripwire

An experimental performance format for fixed areas and lazy, bounded field
reads from scoped IC messages. Use [IC Wire](../cdk-rsx-wire/docs/guide.md)
for ordinary application and peer protocols. The reexported `message` macro
generates named accessors, compile-time layout
checks and borrowed client builders. Opening a request does not copy its payload.
Producers and consumers must share the same compiled contract; no framing or
schema words are transmitted.

Read the [Tripwire guide](docs/guide.md) for SDK endpoints, layout and
buffer reuse. [SCOPE.md](SCOPE.md) contains lifetime examples and compile-fail
checks. Run `cargo test -p cdk-rsx-tripwire` from the SDK workspace.

## Package guides

[Tripwire guide](docs/guide.md).
