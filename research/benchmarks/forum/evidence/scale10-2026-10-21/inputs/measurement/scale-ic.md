# Scale artifact and IC source constraints

The selected Motoko Wasm `74b5022ba83f834b2f7330f8cd2f432be2c778ddcd3b83ea2ddb9b3f5b5cc29c`
is **memory64**. Read-only `wasm-objdump` 1.0.36 inspection reports:

```text
 - memory[0] pages: initial=65 i64
  - [+] memory64
```

[scale-ic.json](scale-ic.json) records the exact artifact/tool hashes, complete
inspection-output hash, selected original lines and source-file hashes.

The experiment retains `wasm_memory_limit = 3221225472` (**3 GiB**). Local IC
source permits at most 4 GiB for Wasm32 and 6 GiB for Wasm64, but seed updates
still enforce the configured limit. Queries, callbacks, system tasks and
pre-upgrade are exempt in the reviewed source. The inspected EOP RTS uses
64 MiB partitions and estimates at least 4 GiB capacity for GC scheduling, so
the 3 GiB setting can bind before its 80% critical threshold. Neither this
heuristic nor prior capacity figures proves that one million posts fit.

Current source snapshot behavior is suitable for these drained synchronous apps:

- Take/load/delete validate access but require no stop/start. Load rejects an
  active long execution/install. The default limit is ten snapshots; loading
  leaves the snapshot available for reuse.
- Load restores the module, main/stable memory, globals, certified data and chunk
  store without application lifecycle hooks. Current system/scheduler state,
  cycles, queues and call contexts remain; canister version increases. Taken
  snapshot timers are not restored. Outstanding callbacks cannot be rewound.
- Snapshot logical storage includes full memory capacities and adds to subnet
  storage, canister accounting and freezing/reservation requirements. Shared
  page backing does not eliminate that accounting. This storage is separate
  from the 3 GiB Wasm limit.
- Successful take/load memory work charges `2,000,000,000 + snapshot_bytes`
  instructions; load also charges compilation. Delete releases snapshot storage
  with zero additional snapshot-memory-work charge. Heap-delta debits and cycles
  remain changed after controls, so snapshot operations belong outside captures.

Line references for every claim are in the JSON. The IC checkout is dirty at
`ee8086a9773725fd1058832a9400297cf0990112`; source findings are separate from
measured PocketIC binary evidence. No IC-source/binary or RTS-source/compiler
identity is established here, and no scale-run outcome is asserted.
