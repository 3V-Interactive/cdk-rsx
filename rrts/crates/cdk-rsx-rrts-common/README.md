# cdk-rsx-rrts-common

Shared RRT errors and logical payload-size bounds. Errors distinguish rejected
business input from storage/runtime invariant failures; persistent mutation
failures trap through the canister boundary so IC rollback restores the message.
`PayloadSize` implementations are pure, truthful and independent of encoding or
other reducers' memory.

`stable` owns the RRts immutable byte, payload, string, scalar-slice and fixed
record carriers. Their authoritative bytes live in stable memory. Lazy decoded
buffers belong only to the current row, query or call packet. Stable ownership
is explicit: `share` creates another saved edge; `retire` releases an owner.
Trusted nonowning snapshots require an unsafe boundary and cannot be treated as
another persistent owner.
