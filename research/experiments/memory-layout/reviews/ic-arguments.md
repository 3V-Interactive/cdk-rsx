# Arguments under the IC region-cost objective

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

The useful first question is how a proposal changes the number of **distinct
64 KiB regions accessed and dirtied per physical execution**, including allocator
metadata. Native allocator CPU benchmarks do not answer that question. A design
with more scalar arithmetic can be preferable if it avoids additional region
transitions. Conversely, an O(1) linked-list operation can be expensive when its
few pointer updates dirty several unrelated regions.

The [pinned source and calibration](../../page-profiling/README.md) establish the
heap projection `80000 * (A64 + D64)`. This review accepts that as the optimization
objective; it does not claim our perturbed profiles establish an exact production
percentage attributable to that surcharge. Read counts alone are insufficient:
writes imply access, and a first read after a write adds no further access fee.

## Costed counterexamples

Use absolute addresses `Q=65536`, `C=0x01000000`, `B_i=C+i*Q`. `C` is a shared
control region. All named ranges below fit within their region; `RW` means a
read followed by a write. Each row is one fresh successful replicated execution.
The tables include the control region rather than assuming a free directory.

| Same logical operation, different physical organization | A64 | D64 | Projection |
| --- | ---: | ---: | ---: |
| Allocation: `C RW`; scan controls in `B_1..B_16 R`; write selected `B_16` | 17 | 2 | 1,520,000 |
| Allocation: exact availability lookup/update within `C RW`; write selected `B_16` | 2 | 2 | 320,000 |
| Availability transition: `C RW`, selected `B_16 W`, intrusive neighbor links in `B_3 RW` and `B_7 RW` | 4 | 4 | 640,000 |
| Same transition with those link rows inside `C`; selected `B_16 W` | 2 | 2 | 320,000 |
| Free 32 trivial objects: `C RW` and headers in `B_1..B_32 RW` | 33 | 33 | 5,280,000 |
| Same frees, with all required lifetime/occupancy/free-state rows in `C RW`; no payload inspection needed | 1 | 1 | 160,000 |
| One header `RW` and body `R`, together in `B_1` | 1 | 1 | 160,000 |
| Same header in `C RW`, body in `B_1 R` | 2 | 1 | 240,000 |
| Turn advances eight tiny heads: `C RW`, one head `RW` in each `B_1..B_8` | 9 | 9 | 1,440,000 |
| Same turn, all eight heads packed in `B_1`, plus `C RW` | 2 | 2 | 320,000 |

These are constructive examples, not estimates of current Store addresses.
The stated sets and prices passed an independent small Python calculation.
The free example deliberately uses trivial payloads: reference destruction,
foreign-edge release or required dynamic validation may need other regions. All
such accesses must be added. Moving lifetime metadata does not authorize removing
generation, ownership, current-path or bounds checks.

The examples settle several arguments:

- **Avoid scattered discovery probes before inventing better affinity.** Packing
  can be defeated by discovery of free space. The indexed allocation saves
  1.2 million projected instructions in this constructed case without moving a
  live object; a compact summary scan can eliminate the same distant accesses
  while retaining linear search.
- **Compact metadata is a substantive placement policy.** Central controls can
  serve allocations, frees and turns in the same charged region. Keeping a
  header beside each cold payload is not automatically better locality.
- **Centralization is conditional.** The single-object example penalizes splitting
  a header from a co-used body. A central table that spills or probes into further
  regions also loses the assumed one-region bound.
- **Workflow identity is not the charging unit.** A turn advancing eight workflows
  can favor a dense shared hot area over private workflow regions. A different
  trace using one workflow's several collections might favor cohort placement.
- **Constant time does not imply a compact footprint.** Moving intrusive links
  out of scattered backing headers can matter even when the operation count is
  already bounded. Count head, predecessor and successor updates explicitly.

For the same two-region `RW` working set, one physical execution pays 320,000
projected instructions; 32 new executions pay 10,240,000. This explains why cleanup
batching is a useful sensitivity, but it is a **changed execution trace**, not a
placement gain. The optional `cleanup_batch=32` experiment must remain separate
from default-1 layout comparisons. A DTS continuation, nested function or future
poll does not create that reset; a new callback, self-call or cleanup entry does.

## Mechanisms worth transferring, with their costs

The [mimalloc technical report](https://www.microsoft.com/en-us/research/wp-content/uploads/2019/06/mimalloc-tr-v1.pdf)
describes page-local free lists that cluster successive same-class allocations
(§2), a direct small-size availability table (§3.1), aligned-segment metadata
lookup (§3.2), and a separate full-page list to avoid repeatedly scanning long-lived
full pages (§3.4). These are concrete mechanisms, not an IC performance result.
Its local free path also writes a link into the freed block, which is precisely
the potential cold-payload dirty transition in the table above.

The selected first ablation is a **compact backing-summary policy**. It retains
the shared-packed geometry, first-fit order and payload addresses. Instead of
reading every candidate's distant backing header during discovery, it reads a
paid 32-byte summary row for each candidate, then reads/writes the chosen header.
Allocation and empty-subslab release update both the summary mask and the backing
header mask. This isolates metadata location without changing search order,
choosing a different placement or claiming fewer scalar search operations.

The proposed default bank is 512 rows, 16 KiB inside the common directory. It
displaces descriptor capacity; it is not free extra memory. Summary initialization,
lookup, mirrored writes, bounds and reuse must be counted. A larger directory is
a separate matched sensitivity for both policies. A bank crossing a charged
boundary must be tested explicitly, along with allocation-address digest equality.

In the 16-backing example, all summary rows can fit in the already touched `C`.
Discovery then has `A64=2,D64=2`, including the chosen backing, while preserving
the same linear first-fit scan. Conversely, a new summary row outside the current
accessed/dirty sets can add 160,000 when read/written. That penalty is conditional:
it does **not** apply when the row shares the already read/written root region.
This is the cleanest first experiment because it tests address span directly.
The frozen model qualification below covers this ablation.

An **indexed backing-availability policy** remains a later, separate hypothesis:

1. Keep the present per-size-class nonfull-subslab heads and direct typed access.
2. Replace new-subslab backing scans with compact classes for a free run of at
   least one or at least four of the 15 usable units.
3. Keep occupancy bits and class/link rows in bounded compact controls where
   possible. Recompute a 15-bit largest-run classification with scalar operations;
   do not silently scan all backing headers to maintain the index.
4. Pay for class changes on allocation, subslab-empty release, backing-empty
   release and reuse, including neighbor updates. Bound table growth and spill.
5. Compare indexed shared packing against indexed cohort packing with identical
   geometry and traces. This separates search bookkeeping from affinity quality.

Whether one list with a sufficient-run class or multiple eligibility lists wins
depends on update frequency and physical row placement. An index is not free,
and no particular representation has yet been selected or measured here.

The [existing reproduced results](ic-model.md#frozen-result-review) already reject
an unconditional affinity claim: mixed seed 1 has shared-packed projection
219.36 million versus cohort-packed 219.84 million, with 37.5% more reserved
memory in the latter. Dense wins over cohort-packed on the uniform reducer trace.
This does not reject regions; it favors establishing a compact shared-metadata
baseline before attributing a result to semantic grouping. Availability indexing
can then be evaluated as an additional mechanism.

## Hot mutable state and cold payload

“Hot” must name the relevant execution access distribution, not object age.
Immutable shared routing, mutable control, payload bytes and reference/free state
have different write sets. A header update can dirty a region without any logical
write to its cold body, while a read-only payload scan needs access but no dirty
transition. Design tables should show both sets for admission, turn, receive,
reply/ACK and cleanup, rather than labeling a whole object hot or cold.

Absolute alignment is necessary for a claimed one-region extent, but does not
ensure objects used together occupy it. Sixteen 4 KiB extents plus a header do not
fit into 64 KiB; the current proposed 64-byte backing header leaves fifteen units
and a 4,032-byte tail. Count initialization only where the algorithm writes:
fresh Wasm growth supplies zeros, and reservation does not imply clearing every
payload or slack byte. Global metadata/payload unions charge shared regions once.

Stable memory remains outside these heap examples. Its wholly unaccessed
(neither read nor written) first-read helper can bypass native stable mapping
charges, while the heap destination still incurs heap tracking. No heap table
here is a formula for stable reads.

The paper's next claim can therefore be specific: **organize paid memory traffic
so that common complete executions reuse a small set of mutable control regions,
then place required data densely under bounded availability indexing.** Prove the
result with explicit A/D sets and equal work; do not substitute cache-locality
terminology or CPU-only allocator results for that argument.

## Independent compact-summary qualification

The frozen model passes all 40 Python tests. Source review confirms paid summary
reads during first-fit discovery, chosen-header access, both mask writes on
subslab allocation/release, and both summary/header neighbor-chain updates. The
16 KiB bank reduces descriptor capacity from 2,428 to 1,404 in a 64 KiB directory,
and from 6,524 to 5,500 in a 128 KiB directory. Reserved backing capacity is not
increased invisibly; used summary bytes and bank capacity are reported separately.

Independent transition checks confirmed both addressed writes for 13 mask changes
across allocation, release and empty-backing reuse, with live payload addresses
unchanged. A 2,048-row bank in a 128 KiB directory crosses a charged boundary
between rows 1,213 and 1,214. With the root region already dirty, writing the first
row adds no region fee; writing the second adds 160,000. The last summary ends
exactly at the descriptor bank. This tests absolute geometry, not a claim that
the default 512-row bank spans multiple charged regions.

Checked all 15 rows in [compact](../results/compact.json) and
[compact-large](../results/compact-large.json) for charge/phase/memory arithmetic
and equal trace, work, logical state, payload-placement digest, probe count and
reservation within each shared-packed/compact pair. Reproduced every output
field of the following five rows. An independent interval-boundary walker
recounted all page unions and metadata byte/range counters in their 478 measured
executions. Sources and result files stayed unchanged.

**All these rows use `cleanup_batch=32`.** They are matched placement comparisons
within that changed-trace sensitivity, not comparisons against default-1 totals.

| Synthetic trace | Policy | Directory | A64 | D64 | Projection | Fit probes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| mixed-batched | shared-packed | 64 KiB | 1,052 | 718 | 141,600,000 | 1,042 |
| mixed-batched | shared-compact | 64 KiB | 750 | 718 | 117,440,000 | 1,042 |
| reducer-large | dense | 128 KiB | 612 | 420 | 82,560,000 | 0 |
| reducer-large | shared-packed | 128 KiB | 3,646 | 437 | 326,640,000 | 14,816 |
| reducer-large | shared-compact | 128 KiB | 637 | 437 | 85,920,000 | 14,816 |

The paired projected reductions are entirely fewer accessed regions: 302 and
3,009 respectively, with unchanged dirty counts and fit-probe counts. Extra
mirroring raises metadata write bytes from 699,656 to 710,344 in mixed and from
337,184 to 340,128 in large. Those writes share already dirty regions here. Thus
this model demonstrates a span/locality benefit without needing an assumed CPU
search-speed improvement. Dense still beats compact on the large trace; one
successful ablation does not make small subslabs universally preferable.

The shared-packed/compact payload-placement digests match for all five families
in the two packets, including each allocation's event, identity, address, extent
and stride. The large pair also reserves exactly the same 33,816,576 bytes.
This is a metadata-location experiment rather than live-object movement.

Independently regenerated the original default-1 mixed seed-1 trace digest
`c66488b3fb68d6e8402ac6ca7e1a4009c893df4d5343e5b8b77c6e01e4bc92b4`.
Cleanup batching preserves its 26,648 non-boundary operations, canisters, phases,
due ticks and order, but reduces cleanup entries from 256 to 20 and all measured
entries from 436 to 200. That reduction changes surcharge amortization and must
not be attributed to metadata placement.

| Frozen input/result | SHA-256 |
| --- | --- |
| `sim/model.py` | `012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705` |
| `sim/policies.py` | `475db21e94af1265c8b7f102ac9ed2e7623f92e122ab603220610b837b6dd1fd` |
| `sim/run.py` | `63475782ec32d030779ee9227d1615a972d729873b6a272c5e5036729671d66c` |
| `sim/workloads.py` | `33200bea1f590b90623052924146ed08347bdf2a7c356d754041dd2ac3b35a94` |
| `results/compact.json` | `2a0b1fa33ba8655b418abc29d22715adb6edf6ce27b3599b050cc9e7b3a5202d` |
| `results/compact-large.json` | `20b1feec130c50d8e21eb33b467256f328351177d69b6431e25e1cbfc903159f` |

No IC-semantic accounting blocker remains in this proposed heap traffic model.
It models the two mask copies' traffic using one logical occupancy state; this
is not an implementation or persistence proof for a real mirrored allocator.
No production edits, IC executions, builds or commits were performed.
