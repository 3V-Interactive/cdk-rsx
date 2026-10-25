# What the heavy16 workload reads

This interprets the existing [qualified page-profile runs](page-profile-2026-10-19.md),
not a new performance experiment. RRT uses native retained collections and HRRT
ordinary Rust heap collections. Every stable-memory counter is zero in this
workload. Both kinds of heap access become ordinary Wasm loads, stores and copies.

The workload admits 18,000 roots: 14,400 Fanout and 1,200 each Relay, Scheduled
and Child, using the [heavy mix](../bench/fourcans-rsx/bench/support.mjs).
Fanout performs twelve remote scalar observations followed by a committed local
close. The workload exercises workflow state transitions, transport, scheduling
and ledger commits; the observation handlers read small business values.
See the [graph](../bench/fourcans/src/workflows/fanout/fanout.takt.json),
[operations](../bench/fourcans/src/workflows/fanout/operations.rs) and
[selectors](../bench/fourcans/src/ledger/selectors.rs).

## Regions used per execution

A page read means a Wasm load/copy or counted host-buffer read accessed bytes in
that aligned region. IC reply and call-building APIs can read heap bytes without
executing an original Wasm load instruction.
It does not imply loading an entire collection or copying the entire region.
Repeated reads of the region within one execution count once; a later execution
can count it again. R is read, A is read/write union, and D is write-touched.
A region's first read can follow a previous write, so **R is not the charged
first-access count**. These are distinct logical events, not hardware fault logs.

| Physical entry | RRT entries | RRT mean 64 KiB R / A / D | HRRT entries | HRRT mean 64 KiB R / A / D |
| --- | ---: | --- | ---: | --- |
| Start | 18,000 | 19.21 / 19.84 / 13.58 | 18,000 | 18.17 / 20.56 / 14.16 |
| Receive batch | 15,549 | 19.35 / 20.70 / 16.98 | 2,350 | 88.13 / 89.74 / 85.79 |
| Reply/reject callback | 23,427 | 11.81 / 12.00 / 8.02 | 3,093 | 77.06 / 83.11 / 79.12 |
| Workflow self-turn | 7,878 | 86.53 / 91.30 / 74.02 | 743 | 215.12 / 218.39 / 210.32 |

These entries do different amounts of work. Both runs deliver 360,000 frames,
but HRRT receives about 153 frames per batch and RRT about 23. Selected HRRT
also admits some coordinated work immediately where RRT queues it. Neither
equal entry names nor equal start counts establish equal per-entry work.
Instrumentation raised complete instructions to 4.35 times HRRT's control and
8.64 times RRT's control, changing budgeted scheduling and packing. The table
describes those instrumented executions, not ordinary runtime performance.

## Which code first reads a region

Shares below count exclusive **logical first-read events at 64 KiB**, summed
over successful executions. They are not shares of instructions or charges.
Rows are selected hotspots, not an exhaustive partition.

| Runtime | First-reader scope | Events | Share of that runtime's first-read events |
| --- | --- | ---: | ---: |
| RRT | Store read | 524,866 | 31.78% |
| RRT | Store write | 254,132 | 15.39% |
| RRT | Store allocation | 115,145 | 6.97% |
| RRT | Ownership | 104,953 | 6.35% |
| HRRT | Heap allocation | 301,260 | 31.98% |
| HRRT | ACK removal | 101,649 | 10.79% |
| HRRT | Start admission | 88,062 | 9.35% |
| HRRT | Heap release | 48,366 | 5.13% |

Unscoped code owns another 17.82% of RRT's first reads and 19.17% of HRRT's.
Public Candid decoding owns 3.27% and 4.06%, respectively. These codec rows
exclude nested allocator ownership and later reads of already-read regions.
They cannot establish total codec cost or justify removing the wire format.

RRT repeatedly loads execution and node records, runs a transition, replaces
the node and publishes changed execution progress. These operations touch map
indexes, stored values and resource metadata. Store read/write scopes wrap the
collection or application callback: they do **not** isolate Store bookkeeping.
Module projection resolves fields; allocation touches pool controls and slot
bitmaps; ownership applies reference changes; reclamation follows retired
resource metadata and releases backing blocks. Sources:
[Takt engine](../crates/cdk-rsx-takt/src/engine.rs),
[collection access](../../ver1/crates/cdk-rsx-store/src/binding.rs),
[Store](../../ver1/crates/cdk-rsx-store/src/storage.rs),
[private pools](../../ver1/crates/cdk-rsx-store/src/storage/pool.rs) and
[owning values](../../ver1/crates/cdk-rsx-store/src/retained.rs).

HRRT allocates and frees ordinary workflow records and transport buffers.
Receive converts accepted borrowed frames into owned `Rc` storage and inserts
them into queues/indexes. ACK handling pops acknowledged frames, touching queue
storage and reference counts; final destruction can happen when the saved
exchange batch drops later. A reply callback resumes that work as well as
handling reply bytes and future state. Sources:
[heap allocator](../../hrrt/crates/hrrt-cdk/src/codec_heap/mod.rs),
[transport](../../hrrt/crates/hrrt-reactor/src/transport.rs),
[exchange lifecycle](../../hrrt/crates/hrrt-reactor/src/ic.rs),
[workflow records](../../hrrt/crates/hrrt-takt/src/engine.rs) and
[callbacks](../../hrrt/crates/hrrt-cdk/src/call.rs).

The next useful diagnosis is to separate RRT's value traversal/publication from
its resource metadata, and follow HRRT frame/buffer allocation through final
destruction. Current counters retain no addresses or repeat-load frequencies;
they do not identify exact objects, fragmentation, hot pages or avoidable fees.
Allocation placement and fewer repeated state copies are candidates to test,
not established speedups. Qualify any change on ordinary matched heavy16 runs.

The numbers are derived from each ordinary report's
`runs[0].pageProfile.completedWithMaintenance.entries`: sum `global[3]`, `[4]`
and `[5]` for 64 KiB R/A/D, and `exclusive[].values[3]` for first-reader owners; divide entry
totals by `completedCount` for means. Raw reports and hashes are in the
[qualification packet](../../research/page-profiling/rrt-hrrt-qualification-2026-10-19/README.md).
