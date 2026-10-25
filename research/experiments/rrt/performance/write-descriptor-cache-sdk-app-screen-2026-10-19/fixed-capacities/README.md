# Smaller fixed caches do not clear the SDK gate

Two bounded variants change only the cache array capacity, index mask and
compile-time footprint assertion: `8da9a436` selects 16 slots and `39824f07`
selects 32. Neither is selected. Each passes the two existing focused descriptor
lifetime/collision tests and the same full 2,568-call, 96-row SDK screen. All
business outcomes, population and inspected state match phase-four control;
reported memory capacities are unchanged. Every case reproduces the same
instruction total in all three trials. Fresh canonical native/Wasm builds keep
the same DID, profiles, features, observer and source checks.

| Fixed entries | Box bytes | Retained sum | Stable sum | Heap sum | Heap worst |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 64 | 18,432 | −0.54798% | −0.26892% | +1.05840% | +21.05749% |
| 16 | 4,608 | −0.54798% | −0.56599% | +1.32979% | +14.03833% |
| 32 | 9,216 | −0.54798% | −0.56599% | +1.54689% | +14.03833% |

All upstream cases remain exact. The 16/32 variants regress all 12 N=100,000 heap
rows; all N=100 heap rows remain exact. The original 64-entry candidate regresses
ten large heap rows. Fixed capacity is therefore not a monotonic cure, and none
passes the overall SDK nonregression requirement. The native working-set screen
is owned and archived separately by the cache author; reducing capacity also
needs its hot-set/collision tradeoff, not just a smaller allocation.

## Source facts and remaining inference

Heap endpoints bypass `root::with`, including population and preview. Installation
still constructs the marker-only Market ModuleRef and actor root. Their first
`save_descriptor` calls allocate the lazy cache; `Store::write` returns it to
Store after finalization. A default Store alone does not eagerly allocate the
box. In this fixture, normal root installation can allocate it before heap table
population. The cache adds no owning edges and does not pin payload lifetimes.

The runtime general allocator starts at fixed `STATIC_LIMIT + 32 KiB`, independent
of exported `__heap_base`. Its header/alignment and bin rounding turn the 64/32/16
payload requests into minimum 20,480/10,240/5,120-byte extents, before possible
small-tail absorption. That is source-derived, not a recorded allocation address.

Pinned PocketIC 16 source charges 5,000 per OS 4-KiB page and tracks all 16 pages
of a 64-KiB region together on its first access, and again on its first write.
Thus 80,000 is one accessed **or** dirty tracking-region charge. Independent
review verifies all 30 regressing original-64 trial deltas and zero corresponding
no-op deltas. No charge is subtracted or relabeled as business instructions.

WABT 1.0.36 decoding of the existing 16/64 heap artifacts finds the same exported
stack pointer, `__heap_base` (1,118,064), `__data_end` (1,118,049), all nine
query/update wrapper function texts, all 373 defined direct-call closure function
texts, and element table text. This comparison includes the public heap population
and measured wrappers. Forty-four indirect-call operators remain in that closure;
it is not a complete dynamic trace. The boxed startup allocation changes while
those code/static boundaries stay fixed. Allocation state affecting subsequent
region touches is consequently the strongest hypothesis, not a proved address
trace. Equal memory capacity does not imply equal accessed/dirty regions.

The [diagnostics](../diagnostics/) preserve that comparison, its small script,
independent raw-pair review and exact pinned tracking-source bytes/provenance.
No whole-benchmark profiler, diagnostic endpoint, arbitrary padding or workload
change was introduced. The fixed-capacity sweep stops here.

## Iteration cost

The 16-slot variant's focused native compilation takes 10.23 s, its three complete
canonical builds 12.695/8.113/5.087 s, and the PocketIC screen 21.110 s. The 32-slot
variant takes 8.02 s native, 12.812/7.713/4.641 s canonical and 19.352 s PocketIC.
Observer rebuilds are warm (0.178/0.074 s); reports take about 0.1 s. These are
elapsed stage costs on a shared host, not a controlled build speed comparison.
Two sparse-checkout preflights (initial 64 and later 32) failed before any app
Cargo build because the new driver was not materialized; exact committed bytes
were restored and clean retries passed. Failure logs are retained.

This cheap populated screen should precede expensive RRT builds for shared Store
changes. When two exclusive warm targets are available, a promising heavy
candidate can use the reviewed parallel full canonical stages directly; that can
avoid a provisional Wasm build followed by another native qualification compile.
Provisional screening remains useful when resources or native cost favor it.
No new builder API or heavy build was added for this observation.

[Receipt](receipt.json) records every comparison and artifact/source hash.
[`packet.tar.gz`](packet.tar.gz) preserves both raw runs, guards, stage/Cargo
provenance, focused test logs, scripts and the exact two tiny source patches.
The two heap binaries used by the WAT comparison are included as unique diagnostic
inputs. Other prepared artifacts remain in the ignored frozen run directories.
