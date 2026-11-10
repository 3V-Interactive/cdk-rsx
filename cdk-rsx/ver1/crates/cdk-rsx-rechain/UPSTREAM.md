# Provenance

The Rust implementation derives from the earlier RSX port at `7bb84623`, itself
a port of Neutrinomic/rechain. See the repository licensing terms for this port.

The current implementation replaces the earlier Store representation with typed
native retained values and opaque module scopes. Canonical action values use
headerless ic-wire 0.4.4 through cdk-rsx-wire. The user explicitly selected Wire
for internal and public application contracts; there is no Candid block reader
or alternate codec. Fixed IC management protocols retain their external codec in
the SDK management adapter.

Reducer validation/commit ordering, block hash framing, exact replay identity
bytes, bounded replay cleanup and adaptive certification preserve their intended
semantics. Archives and asynchronous Readers are outside this version's API;
their former implementation and example canisters are removed. The Fourcans and
chat workloads use local or unrecorded chains and do not depend on those features.
Historical source/build and behavioral evidence remains under research; it is
not an alternate production implementation.
