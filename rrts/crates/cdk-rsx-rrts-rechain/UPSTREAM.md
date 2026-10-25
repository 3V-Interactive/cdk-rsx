# Provenance

The Rust implementation derives from the earlier RSX port at `7bb84623`, itself
a port of Neutrinomic/rechain. See the repository licensing terms for this port.

The stable RRts implementation uses typed stable records and containers through
opaque module scopes. Canonical action values use headerless ic-wire 0.5 through
the local SDK codec. The user explicitly selected Wire
for internal and public application contracts; there is no Candid block reader
or alternate codec. Fixed IC management protocols retain their external codec in
the SDK management adapter.

Reducer validation/commit ordering, block hash framing, exact replay identity
bytes, bounded replay cleanup and adaptive certification preserve their intended
semantics. Archives and asynchronous Readers are outside this version's API;
their former implementation and example canisters are removed. The RRts
Fourcans workload uses local or unrecorded chains and does not depend on those features.
Historical source/build and behavioral evidence remains under research; it is
not an alternate production implementation.
