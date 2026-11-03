# Selection ledger

Selection is complete. The final matched corpus and actual IC upgrade checks
qualify the selected production code; source proofs and microbenchmarks retain
their narrower scopes. Host-wall latency equivalence is not established.

| Trial | Source | Current decision |
| --- | --- | --- |
| Share planner expansion across root iterators | Factory `17cec6c4` | Rejected: small planner API intervals rise, including 4,685 to 4,783 instructions (+2.09%). Preserve the patch and measurements. |
| Inline recursive index delta commit | Factory `dd2e09f3` | Selected and fully qualified: Nyxus insert100 saves 18,800 instructions; Code grows 59 bytes, uncompressed module 175 bytes in the initial debug screen. |
| Separate physical facts and diagnostic names | SDK `9b04dbf2` | Selected and fully qualified: production catalogs retain scalar alignment; full names require explicit diagnostics. |
| Externalize Wasm function names by default | SDK `5feff385` | Selected and fully qualified: raw host image and origin map retain names; `--keep-names` provides installed names. |
| Compact bounded physical graph indices | SDK `1c0859ea` | Selected and fully qualified: Node 64 to 48 bytes, Edge 48 to 32 bytes on native64. Same digest values, one Wasm load, same pinned instruction fee. |
| Freeze non-ZST array lengths | SDK `3606d7f7` | Selected: 100-table Data 938,197 to 260,749 bytes; Code 68 bytes smaller. ZST fallback and exact digests preserved. |
| Enlarge the prototype static reservation | SDK `d1db2f1b` | Selected: 16 MiB control boundary, 30 MiB bootstrap, formats 4/33. Guest/page costs are neutral in matched geometry controls; logical heap/rent cost is explicit. No old-geometry compatibility system. |
| Inline both portable-record codecs | Factory `15dfb628` | Rejected: the matched Hylix screen saves 7,299 module bytes but raises several replace/delete instruction costs. |
| Outline both portable-record codecs | Factory `ed645bcc` | Rejected: −3,372 module bytes but +26,897 instructions across 111 matched Hylix calls, including hot CRUD/cascade increases with equal page fees. |
| Inline only portable-record encoding | Factory `ca6b1539` | Rejected: −230 module bytes and −3,073 aggregate instructions, but a valid cascade adds 32 instructions with equal page fees. Retain default placement. |
| Compact embedded Wire JSON | Isolated SDK trial | Fixed-raw proof saves 160,608 bytes on the 107-method image; every preceding section is byte-identical. Combined negative validation/client gates pass at SDK 75fac667. |
| Share exact generated Wire definitions | SDK `0b6de163` | Fixed-raw proof saves 178,083 bytes on the same image; runtime sections are byte-identical. Combined savings must be measured, not added. |
| Combined compact/shared Wire metadata | SDK `75fac667` | Selected: native/client/fixed-raw and final actual application gates pass. Fixed raw 1,868,368 to 1,654,137 bytes (−214,231); all 1,614,456 preceding bytes are identical. |
| Optimize release for size (`s`) | Isolated SDK trial | Rejected: −23% module size, but batch100 rises 25.06% and every screened hot operation regresses. |
| Actual Wasm-only Thin/Fat LTO | SDK `d711137` / `591288d` | Not selected: actual Thin/Fat LTO grows total bytes 8.81% / 7.21% for modest sampled instruction gains. Retain the ordinary profile. Earlier declaration-only fat settings produced no Code change. |
| Remap ordinary diagnostic source paths | SDK `522e303` / `444e1fe` | Selected: 111 matched Hylix calls have exact instruction/cycle/state parity, module −3,624 bytes; real cold traps save 7,476 / 7,470 instructions. Exact debug off/on and source mapping pass. |

The candidate factory source restores the original planner. The only Ashroot
runtime change relative to `579659c7` is the recursive commit inline attribute.
SDK metadata changes are qualified separately. The frozen D1 reference
is factory `4db1546b6416f0808c0d790b11c8747833bf6660`, SDK
`d1db2f1b2e2e3a6d98bb0f248a5022d1e1c62567`, including the matching gitlink,
current SDK web links, tools pin, host runner and prototype profile assertions.
Earlier experimental receipts retain their actual source/status identities.

The subsequent metadata-only SDK `75fac6670004811564808338e3bd0ec6bd50d4d0`
passes 1,211 native tests/doctests, 12 helper tests and 13 coordinator tests.
Its fixed-raw/client proof covers 107 methods and 208 declared Rust DTOs,
represented by 20 exact shared Wire definitions; 100 API codec/oversize cases
and 2,245 schema comparisons pass. The test-helper-only successor fixes a
new test's checked integer conversion; the earlier failed source/log is kept.
An initial stock-compiler setup failure is also preserved, separate from the
successful run on the pinned patched compiler.

The full old-layout 1c corpus passed 2,388 supported IC cells plus 33 N/A,
112 Ashroot tests, 2,211 native oracle cells and 270 counters. All 796 matched
ordinary-release Ashroot points against SDK 8038 had no positive whole-call
instruction delta. These are retained controls; they do not qualify the new
geometry without fresh measurement.

The first completed new-geometry Heavy16 pair uses the same RRT workload and
fresh SDK 3606/D1 installs. Both strict audits pass. Complete replicated-entry
instructions are exactly **91,511,933,178**, cycles exactly **356,950,378,356**,
and access/dirty regions exactly **317,293 / 280,260** in each arm. All 18,000
roots and 1,200 children complete: 594,000 steps, 180,000 endpoint messages and
360,000 Wire items. Simulated latency, queue/fairness fields, physical calls and
49 complete rounds match. These totals include the normal maintenance tail;
queries and setup are outside the replicated-entry interval.

Aggregate logical heap rises by 234,881,024 bytes (16 × 14 MiB), with no stable
memory change. This deliberate reservation cost is not a payload or resident
RAM measurement. The separate controlled-clock probe measures its storage
rent.

The RRts geometry pair also passes both strict audits with exactly
**370,659,624,517** complete replicated-entry instructions and **355,520 /
309,359** access/dirty events in each arm. Work, physical calls, simulated
latency/fairness and 67 complete rounds match. Aggregate heap again grows by
224 MiB; stable memory does not change. Cycles rise by 2,431,909; their detailed
attribution remains unverified after the user stopped RRts-specific analysis.
The additional current-main SDK 8038 RRT control also passes and is closed.
Against the same D1 candidate, complete instructions change from 91,990,893,178
to 91,511,933,178 (−478,960,000; approximately −0.52%). Access events change
from 323,280 to 317,293; dirty events remain 280,260. Exactly 5,987 fewer
included 80,000-instruction heap-access charges account for the entire saving.
Measured cycles decrease by 957,920,000. Work, calls, simulated latency/fairness
and rounds match. This is a page-charge saving, not faster guest computation.
The current-main RRts comparison completed with a regression: complete
instructions 370,091,969,418 to 370,659,624,517 (+0.1534%), complete rounds
66 to 67 and root receipt-to-completion p95 27.6 to 30.0 seconds. Logical work
is equal, while physical calls rise from 2,080 to 2,107. The user then explicitly
removed RRts from the release gates. Preserve these results accurately and stop
RRts-specific diagnosis; RRT and all three Ashroot engines remain gating.
Geometry pairs alone do not qualify the entire optimization set.

## Intermediate size measurements

Same first-generation 100-table fixture, six application methods and seven
named DTOs, ordinary release, 400 ordinary and 100 reverse indexes:

| Linked uncompressed bytes | SDK 7500 | SDK c417 |
| --- | ---: | ---: |
| Total | 10,561,651 | 5,602,108 |
| Code | 3,658,858 | 3,563,599 |
| Data | 4,705,568 | 1,213,103 |
| Name section | 2,176,514 | 813,491 |
| Defined functions | 5,285 | 2,355 |

Both images fail canonical preparation because Data exceeds the protected
static region. These are linked failures, not deployable capacity points. The
default name-section omission runs during preparation; the table therefore
reports the actual names still present in the linked images. Full source and
failure receipts are retained separately before Cargo target reuse.

Subsequent prepared 100-table Nyxus images pass: SDK 1c is 4,525,294 bytes
(Code 3,564,116, Data 938,197), and SDK 3606 is **3,847,739 bytes**
(Code 3,564,048, Data 260,749), both with no installed name section. The exact
same six-method/seven-DTO protocol is retained. SDK 1c Hylix/Minima prepared
totals are 6,778,120 and 4,316,881 bytes respectively. New-geometry measurements
remain a separate source generation and protocol axis.

For the existing broad Nyxus Ashroot fixture, matched ordinary release V1 is
2,394,681 to 1,699,286 prepared bytes (29.04% smaller), Code 1,598,644 to
1,466,713 bytes (8.25% smaller). This is the intermediate combined candidate
with planner outlining, not the final selected source. Old debug artifacts are
historical context and are not used as a matched ordinary-release baseline.

## Integrity and instruction evidence

The scalar alignment change has exact plain/named digest and interpretation
equality tests, every-node comparison against compiler vtable size/alignment,
and a native retention canary: no full type name in production rodata, names
present when diagnostics are requested. One compile-time graph walker supplies
both forms. Full c417 SDK qualification passed 1,191 baseline and 1,195 candidate
Rust tests and all eight actual lifecycle checks; its aliases remain unpublished.

Narrowing affects only bounded metadata indices. Types stay below the existing
512-node capacity; edge ranges stay within 4,096; each admitted Tagged variant
has a witness edge. Sizes, alignments, offsets and array lengths remain usize.
All digest integers still serialize as u64, and slice arithmetic widens first.
A frozen pre-narrowing native64 digest matches exactly. Pinned wasm64 codegen
uses `i64.load16_u` in place of `i64.load`, with no extra extension/check; the
pinned PocketIC catalog prices both at two instructions. Whole-call, page and
upgrade gates are still required.

The rejected planner screen covers eight cases on Nyxus and Hylix, each old/new,
with exact request, completed work and state parity. Hylix's saved heap pages
remain separate from small instruction increases inside the operation. Preserve
these results rather than hiding them in an aggregate or dropping the trial.

## Public API and migration fixture

The expanded fixture has seven common methods/eight DTOs. Its independent API
axis adds ten or 100 distinct methods and two DTOs per method. Actual native
registry/codec tests pass at 17/28 and 107/208 respectively. Do not compute table
marginals across the old six-method and new seven-method interface generations.

Native 100-table V2 migrates 10,000 actual stored records in one root upgrade,
checks all 500 indexes, preserves actual field mutations and changes Restrict
to Cascade. All three engines pass the smaller V1/V2 fixtures. Native execution
is semantic evidence; actual IC upgrade instruction limits require their own
measurement. The 100-table V2 native compile took 44m13s on this run, while its
tests took 1.56s. Build time is developer friction and is not a canister speed
claim.

## Final selection and qualification

The selected measured source is factory `51b3393031190e2ecd9b4bfc9aece68e22f4bc22`,
SDK `481bafd811cc34abb6536f446e7f21c49e73026c`. Ordinary compiler settings remain;
planner outlining, codec inlining/outlining and alternate optimization/LTO
profiles were rejected where speed or size tradeoffs failed the selection.
The [final report](README.md) gives all 14 capacity points, public-interface
counts, three-engine corpus results and actual API/upgrade scope. Final RRT
guest instructions fall 0.52066%, with equal work and simulated latency;
host-wall time increased from 229.774 to 388.960 seconds for an unresolved
reason. RRts is not a release gate. All successful and failed trial evidence
is retained in the [packet](evidence/README.md).
