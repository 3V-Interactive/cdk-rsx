# Public Wire application conversion

RRT and HRRT public methods, constructors, native calls, DTOs and clients now
use bounded positional Wire. Parameter tuples and declared returns are the
contracts. The heap facade mirrors the SDK without Store initialization.
Shared token DTOs replace actor/peer conversion structs; basic and multichain
examples no longer maintain duplicate transport replies. Arbitrary numbers
remain exact until their existing checked domain bounds apply.

The native batch passed 205 RRT tests across 51 targets and 131 HRRT tests across
17 targets. Passed unchanged core/compiler checks were reused while remaining
fixture/app targets were completed. Heap SDK feature qualification passed nine
unit tests and ten doctests. Logs and the target-level summary are preserved at
`rrt/tmp/perf-round9/wire-apps/`; this native evidence is separate from actual
Wasm and workload qualification.

Existing zero-extent content markers now identify the public Wire call contract,
so old queued public Candid bytes are rejected with the old root contract.
This intentional fingerprint change needs its own final artifact/upgrade proof;
the earlier native behavior suite does not claim that proof.

Binary DTO fields use bulk bytes. Public probe parameters/results use ByteBuf
and finite diagnostic overrides, preserving the existing IC-specific limit
checks. A shared native-safety Snapshot carrying 1.9 MB passed SDK encode/decode
under explicit 2 MiB bytes, 32 MiB allocation, 1M nodes and depth64. Plain per-byte
Serde traversal would exceed that node allowance. No performance measurement
is inferred from this functional test.
