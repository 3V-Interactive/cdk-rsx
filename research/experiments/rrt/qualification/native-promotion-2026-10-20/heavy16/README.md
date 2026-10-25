# Promoted native RRT: Heavy16 and composed-root lifecycle

The ordinary production artifact completes the matched Heavy16 workload in
**107,757,066,864 instructions and 49 rounds (29.4 seconds)**. That is **8.974%
fewer instructions** than the independently audited latest Motoko ICWire control,
which uses 118,380,625,057 instructions in the same 49 rounds. Admission-to-completion
p50/p95/max is **4.8/11.4/18.6 seconds**, versus Motoko's 4.8/11.4/19.2 seconds.
The included page component is 63,962,320,000 instructions; it is not added again.
Fleet grown Wasm capacity after drain is 269,484,032 bytes (257 MiB).

The build is production `rrt-fourcans-canister` from `cacbc035`, Wasm
`c3346bd1f09908392f59d76fb5b38f81473df6252c66237902320a44728ac328`, without
features or Wasm instrumentation. Its canonical builder used the pinned compiler,
content fingerprints, locked offline full dependency metadata, a fresh native
Wire descriptor, sole typed-root preparation, inspection and check-wire. All
**507 build inputs** stayed unchanged. Packaging used the exact bytes committed
as `ceb72ff5`; all 18 artifact outputs were hash-checked before this archive copy.
The original build and host manifests remain unchanged, including absolute source
paths and hashes. The complete source archive makes those 507 inputs available
without the temporary worktree.

The run preserves sixteen same-subnet canisters, thirty 600 ms arrival rounds,
1,000 roots/second, a 500M instruction budget, concurrency 4096, callbacks 40,
batch 1024/1.9 MB, normal replica limits and DTS. It completes 18,000 roots plus
1,200 children, 594,000 visits, 202,800 task attempts, 180,000 endpoint deliveries,
360,000 frames and 27,600 blocks. All queues, waits, calls, permits and scheduled
reclamation drain, all sixteen certified tips reach 1724, and the harness checks
1,024 typed blocks. There are no rejections, reoffers, duplicate frames or traps.
The seven workflow graph files retain their qualified byte hashes.

`run/` preserves the exact result, original launch/process guard, audit, and
sixteen compressed raw traces with primary/completed indexes. Replay checks all
44,272 saved rows, hashes, page bounds and dirty subsets, and the exact 80,000
times accessed-plus-dirty-page formula. Complete replicated totals include the
ordinary one-round maintenance tail: 2,029,918 instructions, including 1,680,000
page instructions. Query/inspection work remains separately reported.

`fourcans-lifecycle/` records five passing actual-IC checks on the same artifact:
heavy graph and typed block behavior; drained KEEP preserving history, peers,
counts and metrics; fresh heavy work afterward; pending-work KEEP rejection
without state loss; and continuation of the original wait before successful
drained KEEP. The lifecycle runner verified 528 build input/output hashes and
cleaned its own PocketIC instance. SDK examples, nested conversion, callback and
timer recovery have their separate promotion qualification record.

Replay the archived metadata and raw traces from the repository root:

```sh
packet=rrt/research/qualification/native-promotion-2026-10-20/heavy16
node "$packet/auditors/audit-heavy.mjs" "$packet/run" "$packet/build" --archived-metadata
```

This explicit archive mode verifies every retained metadata output and reports
the five omitted executables and their original hashes. It does not recheck their
absent bytes. Ordinary `rrt/tools/audit-heavy.mjs RUN ARTIFACT` still requires
every executable output. The original launch guarded its runner, runtime harness,
build and packager inputs. The original auditor source is preserved; the replay
auditor adds its own SHA and explicit archive reporting. Future `run-heavy.py`
launches also include the auditor in their before/after guard. `receipt.json`
distinguishes these identities; no guard was retroactively added to the old launch.

The latest Motoko comparison and its exact source/trace audit are recorded in
[the external context](../../../../../research/experiments/2026-10-20-compute-reset/motoko-external-context.md).
Matching work and trace totals do not prove all compiler or failure semantics;
the separate lifecycle/native gates supply their stated coverage. Finished-entry
traces omit aborted DTS attempts and scheduler-only accounting. Simulated IC
duration is not a mainnet throughput prediction; grown memory is not live payload
or resident RAM. No neighboring repository was changed or rerun for this record.
