# Scalability diagnostics

Run `./benchmarks/run-scaling.sh` from `ver1/`. The runner builds a release binary,
copies it beside its measurements, and checks source fingerprints before build,
after build, and after measurement. A concurrent source change invalidates the
run. `--out <directory>` selects another output directory. `--case startup`,
`attachment`, `scalar`, `lookup`, `maps`, `disposal`, or `dynamic` selects one family for
development; the saved qualification uses the default complete suite.

Every case uses one `HybridMemory` over two independently instrumented native
`VecMemory` stores. Counters include requested backing reads, writes and growth,
including allocator and transaction-journal traffic. They do not measure IC
instructions, stable-memory syscall cost, host physical page faults, or replicated
execution cost. Timings include instrumentation and have no comparative IC claim.
Setup and final validation are excluded; the workloads explicitly named `open`
and the bounded maintenance/upgrade turns include opening as described below.

| Family | Scales and operations | Enforced invariant |
| --- | --- | --- |
| Kernel/root opening | 0, 64, 1,024, 8,192 and 70,000 live or retired resources; one or many retirement owners; root catalog created last | Exact kernel-open counts remain constant. Root lookup stays within a small fixed lookup allowance, performs no writes, and does not read stable payloads. |
| Graph attachment | A shallow pinned parent receives a child with 0, 64, 1,024 or 8,192 descendants | Attachment succeeds with a fixed read allowance independent of child size. A real reverse edge is rejected as a cycle and rolls back. |
| Typed module attachment | A live parent Map receives a stable ModuleRef containing a map with 0, 64, 1,024 or 8,192 Cells | Typed attachment makes no stable calls, preserves the child identity, and does not traverse its descendants. |
| Scalar parent update | 64 edits with a stable child containing 0, 64, 1,024 or 8,192 independently allocated Cells | No stable calls; the child's pin and values remain intact after reopening. |
| Fresh and batched point lookup | Root → Map → Cell with 1,024, 8,192 or 70,000 Cells alternating tiers; 256 varied keys | Compare fresh kernel/root binding for every key with one read view for the entire batch. All values match, neither path writes, and average requested bytes per fresh lookup stay below 64 KiB. |
| Interleaved maps | 16 maps, alternating retained/stable, 1,024 entries each; 4,096 lookups per tier covering 512 distinct keys per map | Values match an independent oracle; retained-only searches make no stable calls and all searches make no writes. |
| Recursive disposal | 0, 64, 1,024 or 8,192 descendants alternating tiers, plus a child shared externally | Request and bounded reclaim are distinct. Each measured reclaim turn reopens and consumes at most eight work units. Shared child stays readable until its final external pin goes; all requested descendants eventually disappear. |
| Dynamic child upgrades | 16, 128 or 1,024 unique children, each appearing twice in a map; a grandchild module and four-entry nested map per child, alternating placement | Every turn reopens. A shared child has one persisted replacement; recursive records and nested values convert correctly, saved placement survives, old resources are reclaimed, and charged work respects the 16-item/64-KiB allowance. |

The fixed read allowances are regression guards for bounded metadata paths; they
are not maximum IC instruction estimates. Native resource counts beyond 65,536
prove removal of that specific prototype limit, not usable capacity at the full
platform memory limit. The graph attachment case measures shallow ancestry;
pathological ancestor graphs remain a separate bounded-check concern.

For disposal and dynamic upgrades, total rows sum individual measured turns.
Worst rows preserve one actual whole turn selected by combined retained/stable
requested bytes. They are not sums of independently selected counter maxima.
Dynamic converter functions may be replayed; alias assertions prove one durable
replacement and one value conversion, not exactly one Rust function invocation.
Logical work allowances do not bound instructions directly.

`summary.csv` contains both backing meters, elapsed nanoseconds, workload scale,
operation count and an assertion checksum. Dynamic `max_charged_items` and
`max_charged_bytes` rows use their checksum column for that logical quantity.
The saved executable and three source lists provide measurement provenance.
