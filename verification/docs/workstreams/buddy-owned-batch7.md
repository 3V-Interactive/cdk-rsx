# Native owned buddy seed and formal frontier

N5 now has a reproducible native owning consumer of the complete actual
`acquire_span` method. **No new formal physical-ownership theorem is admitted.**
The [reviewed assignment](../../../research/verification/experiments/2026-11-05-next-batch/plan.md) remains open at the physical/resource
bridge; the [allocator audit](../../../research/verification/experiments/2026-11-05-next-batch/allocator.md)
retains its distinction between metadata proofs and payload ownership.

The final [runner](../../tools/buddy_owned.py) defaults to native checks. Every
formal feasibility action first runs this exact representation's paired native
controls, and any completed model check stays `EXPERIMENTAL_UNQUALIFIED`; no
producer ticket exports a physical allocator law. Source is appended as a child
module after the unchanged complete SDK `transient.rs` prefix. There is no
rewritten allocation algorithm, stubbed selection/split, or erasure shadow.

## Real native consumer

The [fixture](../../proofs/allocator/kani/buddy_owned_support.rs) owns one
`std::alloc` allocation of size/alignment 65,536. It initializes the actual typed
`PageHeader` in that object. Standard allocation, pinning, exclusivity and
alignment are explicit native premises, not facts about production PageSource
or Wasm construction. One move-only owner retains that allocation until all
payload loans end; its destructor uses the exact allocation layout.

Its admitted seed contains the reserved first 512 bytes, six pre-existing live
spans `[512,1024)`, ..., `[16384,32768)`, and one free order-seven span
`[32768,65536)`. All other page bins are empty. These six live spans are admitted
directly; their allocation history and initialized user bytes are not assumed.
An independent forest oracle checks exactly one reserved/free/live owner for
every one of the 256 page cells, every bitmap word and summary, live cardinality,
intrusive links, and every bin of both supported heap policies.

Complete actual `acquire_span` runs cover:

- Order six: search the singleton order-seven bin, select/clear its free node,
  split once, increment live count, move the page to bin six, and return
  `[32768,49152)` while retaining its free sibling.
- Order seven: select/clear the same node, increment live count, remove the now
  exhausted page from all bins, and return `[32768,65536)`.

The consumer writes through the actual returned pointer and checks its origin.
Safe disjoint payload loans then issue one nonduplicable `Span` containing
`&mut [MaybeUninit<u8>]`, retaining separate old-live and remaining-free loans.
Only explicitly written witness bytes are read. The new write preserves a
distinct existing live byte; the entire reserved extent is lent without claiming
that user bytes were initialized. Provider allocation/release counters stay zero.
This is domain teardown after local loans end, not a proof of allocator release.

An [independent false-bin control](../../proofs/allocator/kani/buddy_owned_negative.rs)
starts from the same owned seed and executes actual acquisition without first
asserting the correct postcondition. Only its claim that the remaining free page
vanishes may panic. The [retirement control](../../proofs/allocator/kani/buddy_owned_native.rs)
executes acquisition, borrows its exact selected span, then attempts `drop(owned)`
before its later loan use: both compilers reject exactly E0505. Safe loan
exclusion does not constrain arbitrary unsafe callers retaining raw aliases.

## Final native qualification

Frozen factory `1ffe2a96565deb0d6372aa117ce7239748252c46`, unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, 5 November 2026:

| Compiler | Positive consumer | Independent false bin | Actual selected-span retirement |
| --- | --- | --- | --- |
| Production Rust 1.101.0-nightly (`7df81381d`, 2026-10-14) | Pass | Exact panic | Exact E0505 |
| Kani's native Rust 1.100.0-nightly (`8925ea358`, 2026-08-20) | Pass | Exact panic | Exact E0505 |

Each positive execution checks all 256 cells with first/last byte positions under
both policies and both orders: 2,048 actual acquisitions per compiler. Native
byte values are fixed distinct witnesses; this is a finite execution check.
Production positive run `20261105T201730Z-buddy-owned-production-positive-6bf74e1e`
and Kani-native positive `20261105T201801Z-buddy-owned-kani-rust-positive-94107115`
anchor their separate native negative and retirement runs. Original ignored
receipts record complete source/staged/compiler/tool identities. Compiler path,
version and bytes, original receipt, staging, clean factory/SDK HEAD/status and
installed-tool closure are rechecked after each action. Unrelated diagnostics
cannot qualify a control. The installed verifier is never provisioned or changed.

## Exact formal feasibility failures

The Kani/CBMC installation and normal **90-second per-harness budget** were
unchanged. None of the following is a proof or an accepted negative result.

| Frozen factory | Representation / probe | Result |
| --- | --- | --- |
| `c7d0dad4` | Typed page aggregate, full u16 payload-byte queries; run `20261105T195749Z-buddy-owned-kani-positive-d3878013` | First hinted split/exhaust pair timed out; remaining ordinary-Heap repetitions canceled |
| `915618ac` | In-place typed page, first-256-byte queries; run `20261105T200225Z-buddy-owned-kani-positive-bce9bd70` | Same pair timed out; remaining repetitions canceled; observed CBMC RSS about 18 GiB per process |
| `b620c4b9` | Std-owned page, first-256-byte queries; run `20261105T200722Z-buddy-owned-kani-positive-559822fd` | Same pair timed out; remaining repetitions canceled |
| `b620c4b9` | Independent wrong-bin control alone, without partition/payload consumer; run `20261105T201014Z-buddy-owned-kani-negative-4817bf49` | Timed out; refused for having no property checks |

The isolated control shows that this whole physical-object path is expensive
even without symbolic payload queries. No timeout was converted to success,
budget raised, method stubbed or remaining job left running. An initial
include-file doc-comment error was corrected before these solver probes and
established no allocator defect. No production bug was demonstrated.

At this original source, the byte-Slab/typed-Heap LINK discrepancy was quarantined. These native
page controls do not qualify it, repair Kani, or establish general byte/typed
correspondence. Orders zero through five, other bands, multiple pages, fresh
PageSource initialization, arbitrary histories, final return, Wasm origin and
general payload framing remain open. Existing [checked split contracts](buddy-acquire-batch6.md)
retain their earlier conditional header scope and exact qualification identities.

## Checks and next connection

At the final frozen source, seven focused admission tests pass; the relevant
buddy/Kani/source-inventory/receipt/native-witness set passes **65 tests in
43.405 seconds**. These tests use synthetic reports, not solvers. The final
documentation note follows the native-checked source without relabeling it.

```sh
python3 verification/tools/buddy_owned.py native
python3 -B tests/verification/run.py test_buddy_owned test_kani test_run_receipt test_native_witness
# Explicit unqualified feasibility probe; currently reaches the normal timeout:
python3 verification/tools/buddy_owned.py negative
```

The next N5 connection should compose strict-erasure actual selection/removal,
checked split and a live-span loan under an explicit physical PageSource
ownership premise, preserving complete one-page bins and partition. The physical
typed-header/payload embedding must remain visible until actually discharged.
Native tests complement that admission; they do not replace it. All product
source, layouts, tool pins and runtime performance are unchanged. Generated
evidence stays ignored; only authored source and this scope note are committed.

## Native artifact admission follow-up

The original native qualification recorded executable bytes only after execution.
The admission repair at `897ea1e0` seals each executable before its first use and
rechecks it after execution, independently from its source/compiler/staged-input
checks. Root replays all six phases at that source with SDK16:

| Compiler | Positive | Exact opposite | Retirement rejection |
| --- | --- | --- | --- |
| Production | `20261105T210001Z-buddy-owned-production-positive-f3cad7ff` | `20261105T210011Z-buddy-owned-production-negative-df8b0848` | `20261105T210021Z-buddy-owned-production-retirement-d5632308` |
| Kani-native | `20261105T210028Z-buddy-owned-kani-rust-positive-35ce4470` | `20261105T210038Z-buddy-owned-kani-rust-negative-79787aaf` | `20261105T210047Z-buddy-owned-kani-rust-retirement-6f095f67` |

All pass and the independent repair review consumes their sealed artifacts.
The native fixture checks finite first/last cell-byte positions. Historical
receipt wording about symbolic windows describes the separate unqualified Kani
experiment, not these native executions. The current runner selects a precise
native or symbolic window label; this metadata-only change leaves proof/native
fixtures and executable behavior unchanged. The [backend correction](kani-representation-batch7.md)
is separately qualified; these native witnesses neither prove that correction
nor close the formal physical-ownership frontier above.
