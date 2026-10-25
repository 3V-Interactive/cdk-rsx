# Accepted Minima-only cohort: independent audit

All three completed qualification runs pass the independent offline audits.
These audits replay saved replies against models, recompute complete committed
trace ledgers and row statistics, verify frozen source/artifact/session pins,
and check owned server shutdown. No extra IC calls or builds were made.

| Suite | Rows | Saved primary replies | Profile replies | IO replies | Committed executions | Raw traces | Lifecycle stages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Paper | 32 | 1,024 | 26 | 32 | 1,083 | 91 | 9 |
| Core | 159 | 5,056 | 34 | 0 | 5,122 | 193 | 5 |
| Sketches | 150 | 4,800 | 18 | 0 | 4,818 | 168 | 4 |
| Total | 341 | 10,880 | 78 | 32 | 11,023 | 452 | 18 |

Core includes 32 no-op executions without saved business replies; paper includes
one setup capture. All captured executions are complete committed updates, with
unique physical/logical identities, the expected installed module hashes and no
truncated detail. Every retained raw trace was audited. Profile observer deltas
are zero. The three audit JSON files retain the exact auditor, shared helper,
source archive, manifest, interface, module, raw/gzip trace and result pins.

- `selected-minima-only-paper-audit.json`: all 32 workloads, independently
  reconstructed PHOBIC witness, all 32 IO diagnostics, same-contract IO upgrade,
  rollback, owner exclusion, static replacement and KEEP lifecycle assertions.
- `selected-minima-only-core-audit.json`: all saved varied replies, HLL bounds,
  scalar/batch accuracy equivalence, modifier behavior and retained population
  samples across all five lifecycle stages.
- `selected-minima-only-sketches-audit.json`: independent complete Count-Min
  baseline/mutation matrices, lookup sums, admitted mutation intervals,
  membership predicates, and retained frequency/member snapshots across all
  four lifecycle stages.

Primary paper Wasm is
`07d86d24bb2db8866443f07626e7e8b284be18f6d99cece0f699e81cb8a9ee70`.
Core/sketches share normal Wasm
`cdb662144bad76967e9f813cec97206735945b1bdf5eb8d66a0eb5826e47d0e5`.
Paper's normal, IO and rejecting companions use uniform debug build flags;
admission was not relaxed. Original SDK/Store sources remain selected. Shared
SDK/control-placement experiments are rejected evidence and confer no acceptance
on this cohort.

`selected-paper-source-and-io-audit.json` proves the selected worktree trial and
main full-paper Rust/Cargo sources match; only two README inputs differ. Exact
saved replies and instruction/heap/body statistics match for all 32 primary
rows. The trial's `117b917c…` and full main's `07d86d24…` modules have distinct
absolute remap/compiler-class pins; no cross-class KEEP claim is made.

The matched frozen trial is 74.1334% lower in complete workload instructions than
baseline-v4: 6,028,095,402 to 1,559,264,311. Heap fees fall 40,960,000; the remainder
falls 4,427,871,091. The remainder includes stable/API/copy costs and is not a
pure CPU measure. All 32 means improve; the no-op is unchanged. Do not substitute
these trial totals for a differently prepared historical full suite.

The historical full-paper IO comparison has matching populated state and exact
diagnostic inputs. Aeris point payload reads fall from five to two and bytes
from 20,480 to 3,080; Aeris range32 from 160 to 64 and 655,360 to 98,560 bytes;
Memento range32 bytes fall 262,144 to 65,968 with 64 calls unchanged. These are
collection-provider payload counters, excluding allocator/growth/initialization
traffic. The graph endpoint's local prefix array is fixture preparation inside
the measured endpoint, not a graph collection algorithm improvement.

`accepted-source-current-audit.json` independently compares all qualified project
inputs against current main. Every Rust, Cargo, tool and host input matches.
Only the post-qualification collection README clarification differs:
`c67369b1…` to `005c88a2…`. It removes the caller-buffer alignment claim and
clarifies stable source alignment. The qualified artifacts and results are
unchanged; their old manifests are not claimed fresh against that edited README.

Lifecycle transitions also rely on assertions executed by the pinned runner;
offline replay covers the retained snapshots, not unretained intermediate
replies. Rateless per-ID difference arrays are not retained, though complete
difference checks ran in the pinned driver. Bounded physical stack attribution
remains explicitly partial where the profile says so; instruction ledgers are
complete. Server exit is zero, temporary state is removed and original process
identities are absent or reused in all three runs.
