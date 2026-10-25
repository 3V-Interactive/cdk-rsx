# Native scalability qualification

This report comes from the complete `run-scaling.sh` suite. Every case completed
its invariant assertions. These are requested backing-operation counts from two
instrumented native VecMemory stores, including allocator and rollback-journal
traffic. They are **not IC instructions, stable-memory syscall timings, physical
page faults, or a platform-capacity qualification**. Each case has one execution;
elapsed time in the CSV is diagnostic, not a statistical timing comparison.

See [methodology and assertions](../../scaling.md), [raw rows](summary.csv),
[environment](environment.md), [executable hash](executable.sha256), and
[build inputs](source-before-build.sha256). The build/run source lists must match.

## Opening and descriptor scale

The root catalog was deliberately created after all filler resources. The
many-owner case creates one retirement queue per resource. `root_open` includes
root binding and reading its scalar record, separately from kernel opening.

| Retired resources / owners | Kernel reads | Kernel requested bytes | Root reads | Root requested bytes |
| --- | --- | --- | --- | --- |
| 0 | 12 | 240 | 154 | 2711 |
| 64 | 12 | 240 | 171 | 2900 |
| 1,024 | 12 | 240 | 171 | 2900 |
| 8,192 | 12 | 240 | 171 | 2900 |
| 70,000 | 12 | 240 | 171 | 2900 |

The live-resource and single-owner retirement cases enforce identical kernel
opening counters at the same scales. Root lookup has bounded directory/index
work; it does not scan intervening descriptors. A 70,000-resource image crosses
the former 65,536-descriptor cap, but does not test the full platform memory limit.

## Populated-child attachment and unchanged references

Raw attachment uses the unknown-rank plugin path and a shallow pinned parent;
the benchmark also asserts that a real cycle is rejected and rolled back. Typed
attachment inserts a saved stable ModuleRef into a live parent's Map. Its stable
payload is not read. Counts include transaction writes and allocator work.

| Child descendants | Raw attach read bytes | Typed attach read bytes | 64 scalar edits read bytes | Scalar stable reads |
| --- | --- | --- | --- | --- |
| 0 | 3517 | 9196 | 237696 | 0 |
| 64 | 4036 | 9196 | 237696 | 0 |
| 1,024 | 4036 | 9196 | 237696 | 0 |
| 8,192 | 4036 | 9196 | 237696 | 0 |

Attachment costs do not grow with the child's descendants. Raw unknown-rank
graphs still have a bounded ancestor-cycle check; arbitrary deep/wide ancestry is
not covered by this shallow-parent workload. Scalar edits preserve the unchanged
child's pin and persisted values. Their measured range excludes final checks.

## Point lookups with direct descriptor locations

Every fresh lookup reopens the kernel and root, reads a Map entry and follows its
Cell handle. Cells alternate retained/stable placement. The batched case opens
once and resolves the same 256 varied keys through one read view. Both verify
the same independent value oracle and make no writes.

| Cells | Fresh reads / key | Fresh bytes / key | Batched reads / key | Batched bytes / key |
| --- | --- | --- | --- | --- |
| 1,024 | 252.3 | 6692.6 | 29.1 | 2945.6 |
| 8,192 | 252.6 | 6696.8 | 46.3 | 3105.0 |
| 70,000 | 268.0 | 7719.5 | 78.4 | 4307.5 |

This reports the real metadata cost of point access, rather than implying a
constant-size kernel anchor makes complete lookups free. Descriptor locations
resolve directly. Bounded metadata caching helps a batch; collection tree depth,
owner/kind indexes and cache misses still cost reads.

The suite also interleaves writes to 16 maps, eight in each tier, then checks
4,096 reads per tier covering 512 distinct keys per 1,024-entry map. Retained-only searches make
zero stable calls; the stable cases read their payload backing. Setup writes are
outside those lookup counters.

## Bounded recursive disposal

The disposal request is measured separately from reclaiming. Every reclaim turn
reopens and has an eight-work-unit allowance. The worst row is one actual whole
turn selected by combined requested read bytes, not a synthetic sum of maxima.
An externally shared child stays readable after its parent's disposal; removing
the last alias finishes the pending disposal and all requested resources vanish.

| Descendants | Request read bytes | Reclaim turns | Worst turn read bytes | That turn write bytes |
| --- | --- | --- | --- | --- |
| 0 | 1616 | 2 | 8504 | 1801 |
| 64 | 1616 | 26 | 132218 | 18426 |
| 1,024 | 1616 | 386 | 179962 | 18426 |
| 8,192 | 1616 | 3074 | 215770 | 18426 |

Bounded work units still include owner-index and edge-index traversal. Worst-turn
byte traffic increases with path depth; the allowance is not an IC instruction
limit. The total number of turns grows with the graph being disposed.

## Dynamic recursive upgrades

Each unique child appears twice in the root map and contains a separately placed
grandchild module plus a four-entry nested map. Modules alternate placement, with
nested maps in the opposite tier. Every turn reopens. The converted graph retains
one replacement per shared child, correct recursive values and original placement;
source handles become stale and final live-resource count returns to baseline.

| Unique children | Copy turns | Charged copy items | Worst copy read bytes | Max turn charged items | Max turn charged bytes |
| --- | --- | --- | --- | --- | --- |
| 16 | 6 | 96 | 709712 | 16 | 1152 |
| 128 | 48 | 768 | 896278 | 16 | 1152 |
| 1,024 | 384 | 6144 | 1016815 | 16 | 1152 |

All 101 saved rows belong to completed workload assertions. Copy work is
scheduled with a 16-item / 64-KiB logical allowance. The measured requested bytes
include metadata, allocator and journal access, so they can be much larger than
charged encoded-item bytes. The CSV separately records activation, cleanup,
reclamation and actual worst read/write turns. Converter code may replay; the
assertions concern durable replacement identity and values, not Rust invocation
counts. Native completion does not establish an IC instruction ceiling or prove
arbitrarily expensive application constructors fit one message.
