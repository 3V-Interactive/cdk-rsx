# IC review of the hybrid placement model

**PASS for the supported model and its final packet.** This is a
successful-replicated heap placement experiment, not production, upgrade or
PocketIC qualification. Shared implementation files were read-only in this review.

Reviewed final SHA-256 identities:

- `model.py`: `85c7d8af82688a7906a02d79f314ac816704a0004fb009e659b567ec2254d389`
- `policies.py`: `60b4ce2275a9c767e45252ba3a424c20f724b52f48b25b916d1f8d5a8cc1b1c1`
- `ledger.py`: `1a2a739db8c20efa07f3364a1e124c5a11588f31a4d819fc84dcb858e57b57ad`
- `test_ic.py`: `299df2f8b2198a60b7ea11ceae8a68de8b4ebc632a38f628f7fcf796e94961f1`

## Target semantics and implementation

Addresses are Wasm-linear-memory offsets, not host addresses or arena-relative
region numbers. On the checked Linux target, first access costs 80,000 per
64 KiB region and the first dirty transition another 80,000. Repeated accesses
inside an entry do not repeat either transition. A new physical entry resets
tracking; internal calls, allocator operations and DTS continuations do not.
Four-KiB columns are geometric diagnostics, not another charge.

Transient `[16 MiB, 256 MiB)` and retained `[256 MiB, 6 GiB)` extents are disjoint.
Their metadata and payload enter one canister-wide execution union. These bounds
are model assumptions. `wasm_logical_size_bytes` is the page-rounded minimum
size through the highest allocated address; `heap_logical_growth_bytes` subtracts
the assumed 16 MiB prefix. Neither equals occupied or reserved slab bytes.
Untouched gaps add no A/D transitions but still increase required logical size.

The finite class-head catalog has paid control accesses. Directory paths read
the saved root pointer and each selected child pointer. Lazy 4 KiB leaves hold
128 compact 32-byte segment rows; branch pages hold 512 pointers. New pages,
head changes, neighbouring links and slot-header/free-link operations have
explicit reads/writes. Ordinary payload operations use admitted direct addresses,
without an invented object-directory lookup. Metadata pages are interleaved with
payload reservations: compact rows do not promise one permanently hot global
metadata region. Their capacity, growth and actual offsets remain charged.

Sparse population establishes occupied slots and allocator state in unmeasured
setup. It is not a free runtime directory, a future-access oracle or lazy
canister initialization. Materialized comparisons cover partial tails, cold
objects, cross-class reuse, later mutation and free/reallocation. Construction
costs are excluded explicitly; inserting/splitting during measurement remains
paid. The 2/4 GiB targets mean occupied size-class slots, not logical value bytes.

Three review findings are resolved in the final source: ledger split copies
preserve right-side source entries before shifting left entries; the saved
radix-root pointer is read and counted only once in metadata residency; sparse
handles use their recorded new stride after cross-class empty-segment reuse.
These checks do not prove a Rust allocator or retained-memory format safe.

## Independent verification

The final **60 tests passed in 1.462 seconds**. All nine simulator Python source
hashes remained unchanged through the suite and twelve selected GiB replays.
The new [seven IC tests](../sim/test_ic.py) retain independent byte enumeration,
offsets above 4 GiB, joint metadata/payload/arena sets, actual replay entry
resets, in-entry repeats and setup exclusion. Forty-two of 44 saved heap
calibration rows match; two retain the known identical-address-copy exception.
No new IC execution was performed.

For twelve independent replays, every emitted measured touch was intercepted
and recounted into separate 4 KiB/64 KiB read/access/dirty sets. Every entry and
aggregate matched the model without summing overlapping categories. Work,
trace and final-state identities matched across policies. Row-capacity,
metadata-residency, disjoint-extent and absolute logical-size arithmetic passed.

The [75-row qualification packet](qualification.json) has SHA-256
`bb7976e7d374a5c0f3c968198ddc0e730f911daa4be4419abb93c8d815533154`.
All 25 three-policy groups pass source identity, work/state equivalence,
per-entry/phase/aggregate arithmetic and memory-field checks. All twelve
independent replay rows match it. The [six-row smoke packet](smoke.json), SHA-256
`4c9bcb6cbba03d73603b6dd1fe1990e084557c5b8e9c180cc1ac10a9c436077b`,
passes the same packet checks. Source hashes match the current frozen files.

| Seed 1 case | Entries | Dense | Segmented | Hybrid |
| --- | ---: | ---: | ---: | ---: |
| 2 GiB uniform, batch 32, offset 4 KiB | 8 | 119.68M | 118.56M | 119.04M |
| Same, offset 60 KiB | 8 | 119.68M | 119.12M | 119.04M |
| 4 GiB hot, batch 32, offset 4 KiB | 8 | 64.88M | 66.72M | 65.92M |
| 4 GiB uniform with runtime overlay | 24 | 153.92M | 149.20M | 148.16M |

Values are complete-trace modeled heap transition surcharges. The overlay is
synthetic ingress/self-call/reply work. At 4 GiB hot, reserved metadata is
2,117,632 / 31,367,168 / 30,801,920 bytes respectively: small segments create
more descriptors. Reservation and minimum Wasm size must both accompany charges.

## Interpretation boundary

There is no universal winner in the independently reproduced cases. The three
controls share one metadata kernel, so these comparisons isolate geometry;
they do not separately measure compact metadata's benefit. Batch boundaries
are fixed useful-work assumptions, not instruction-budget feedback or latency.
`80000 * (A64 + D64)` is a logical transition component, not complete instructions,
cycles, throughput, or an exact fault oracle. Stable helpers, query modes,
failed attempts, relocation, upgrades and production Store authority/reference
costs remain excluded. A placement hypothesis at GiB scale is the supported
conclusion.

Source basis: [heap recheck](../../page-profiling/heap-charge-recheck.md),
[stable recheck](../../page-profiling/stable-charge-recheck.md),
[IC conformance](../ic-conformance/README.md),
[ledger geometry and content checks](ledger-notes.md).
