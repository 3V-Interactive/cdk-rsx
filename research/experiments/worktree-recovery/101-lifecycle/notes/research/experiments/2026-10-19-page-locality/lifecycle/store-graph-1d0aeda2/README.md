# Store graph simplification: focused SDK gate

Candidate `1d0aeda2` passed the unchanged populated application screen against
`296f6309`: 24 intervals and 214 measured updates per arm, at 100,000 accounts,
100,000 stock records and 10,000 prior receipts. All records were populated in
prior committed updates. The ordinary no-op precedes each restored trace; no
warmup is inserted between its 32 business calls.

| All 107 measured calls per backend | Control wrapper instructions | Candidate | Change |
|---|---:|---:|---:|
| Retained | 227,980,733 | 227,983,757 | +0.001326% |
| Stable | 204,473,617 | 204,474,625 | +0.000493% |

Distributed transfer and checkout each add 42 instructions per retained call
and 14 per stable call. Distributed previews are exactly unchanged. Total
observed cycles are 1,157,519,466 → 1,157,525,514 retained and 1,110,505,234 →
1,110,507,250 stable; these are cycles, not instructions. Main/stable capacities
are unchanged. All operation outcomes and affected state match the control.

This is a small application regression gate, not the Heavy16 verdict. No native
page trace was required for these tiny differences. Production allocator,
Store format, canister contracts and protocol are unchanged. The implementation
owner separately reports 917 native tests across 127 targets passing.

The server is the same immutable `1fc9e6f5` binary used for the renewed control.
Its control replay was byte-for-byte equal to the earlier `ee3ef3cd` results for
all 96 intervals/856 calls. Qualified control Wasms were reused, not rebuilt.
The fresh candidate artifacts passed canonical Candid/preparation checks;
428 source hashes match before build, after build, and after execution. The
observer and server hashes are recorded and the owned server was terminated.

[Comparison](comparison.json), [raw samples](candidate.json.gz),
[provenance](provenance.json.gz), and [qualification](qualification.json) contain
exact values and identities. The full unchanged control is
[archived once](../sdk-screen/baseline.json.gz).
