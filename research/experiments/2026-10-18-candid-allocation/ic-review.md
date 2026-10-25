# IC review of Candid allocation experiments

Reviewed 2026-10-18. These are wasm64 experiments against the unchanged typed
application protocol, not a replacement wire format or a restoration of wasm32
SDK support. The costly heap control does not serialize its application maps;
the earlier [allocation-path audit](../2026-10-18-candid-cost/allocation-path.md)
separates the small transport values from the live map nodes.

## Observed intervention

The baseline is `b8e099dcc9deb293cc38ff6d81f216e5cccb9bea`. The terminal-first
screen is `cb5b01e6912d2cddd1fba40c43d8184c641323e3`, the benchmark cherry-pick
of allocator change `b9d8d06b`. Independently comparing its 326 frozen input
hashes against baseline finds exactly one changed file:
`ver1/crates/cdk-rsx-platform/src/transient.rs`. Request types, Candid, business
methods, population, observer and runner are unchanged. The candidate tries a
fitting terminal extent before interior free bins; block representation,
ownership, coalescing and allocation lifetime are unchanged.

Complete generated-endpoint instructions per call, 100,000 accounts + 100,000
stock entries + 10,000 prior receipts, all 32 distributed calls included:

| Backend | Transfer baseline → terminal-first | Checkout baseline → terminal-first | Preview baseline → terminal-first |
|---|---:|---:|---:|
| Ordinary Rust heap | 8,679,063 → 1,848,732 | 8,877,936 → 2,707,553 | 7,175,316 → 2,501,891 |
| RSX retained | 1,821,763 → 2,196,888 | 2,408,153 → 2,859,639 | 1,678,106 → 2,310,167 |
| RSX stable | 2,189,849 → 2,178,453 | 3,148,890 → 3,136,390 | 833,152 → 1,012,533 |

Changing only allocator policy reduces the heap workloads by 65–79%. This is
causal evidence that allocator policy is a major cost driver in these workloads.
It is consistent with reduced amplification from accessing scattered allocator
metadata. It does not establish exact accessed/dirty-region counts or separate
allocator CPU work from memory tracking. Changing selection also changes executed
allocator branches and the placement of subsequent application allocations.

The original allocator uses bounded bitmap selection, not a linear scan of the
heap (`transient.rs:214`). Allocation/free can still read or change headers,
successor tags and free-list neighbors at separated addresses
(`transient.rs:111`, `:257`, `:263`, `:277`, `:315`). Constant algorithmic work
therefore does not guarantee a small memory-tracking working set.

Terminal-first is rejected as a production fix: retained workloads regress, and
the author's matched native mixed-lifetime model leaves only 430,320 bytes in
its largest free extent versus 8,289,616 for baseline, despite similar total free
bytes. That model is synthetic allocation pressure, not a replay of Candid or a
replica fault trace. Its results and rejected variants are recorded in allocator
lane commit `b101b73e`, `allocator-locality.md`.

## Independent screen audit

The baseline, terminal-first and 256-KiB codec-domain screens respectively pin
`b8e099dc`, `cb5b01e6` and `378284f3` (codec SDK change `b4d843f2`). Each archive
has 12 cohorts at sizes 100 / 10,000 / 100,000, 432 measured intervals and 3,852
actual business updates. Three trials repeat the same deterministic input trace.
Independent checks confirmed:

- All before/build/after-run source inventories agree: 326 / 326 / 327 inputs.
- All 12 original/observed Wasm and observer-receipt files per screen match their
  recorded SHA-256 and lengths; population counts and target widths agree.
- Every raw observer sum/count delta matches its reported complete instructions,
  operation count and one no-op; all observed cycle debits are positive.
- All 432 matched actions, outcomes, setup actions and affected-state inspections
  agree between baseline and each candidate. Size-100 original-versus-observed
  outcome/state/memory gates pass. All owned servers report successful cleanup.

The 256-KiB codec domain also lowers heap costs (1,941,904 / 2,761,917 / 2,401,956
instructions), but adds approximately 161–179 thousand instructions to retained
and stable distributed calls. This screen alone does not qualify it as the fix.
Its source changes allocation routing; it does not reset escaped allocations or
replace Candid. The independent upstream control is exactly unchanged in both
screens. Whole counters include the small common end observer and exclude its
remaining tail; no no-op subtraction or cycle-to-instruction conversion is used.

Canonical raw packets are [baseline](bench/baseline/audit.json),
[terminal-first](bench/terminal-first/audit.json), and
[256-KiB domain](bench/codec256/audit.json), with gzip raw data, frozen input
inventories and artifact hashes in each directory. Their gzip bytes independently
match the audited working archives. Binaries remain in the ignored build archive.

The unchanged baseline artifacts also passed the host-only longer trace:
12 uninterrupted intervals, each containing 1,024 calls, for 12,288 business
updates. Independent checks reproduced all observer totals/counts, confirmed
before/after source equality, and compared every control's actions, outcomes and
affected state. Each trace's first 32 actions/outcomes exactly match the short
baseline. Heap means remain 8,639,190 / 8,963,961 / 7,211,185 instructions, so
its high cost persists beyond the original 32 calls. This is one 1,024-input
trace per operation, not a per-call whole-instruction distribution.

The 32-KiB codec-domain follow-up (`920f4928`, SDK `b4d843f2` + `1342f5ef`)
passed the same full screen. Independent checks again cover all 327 source
hashes, 12 artifact files, 432 intervals / 3,852 calls, and every matched
action/outcome/affected-state record. Its 100k distributed means are:

| Backend | Transfer | Checkout | Preview |
|---|---:|---:|---:|
| Ordinary Rust heap | 1,704,404 | 2,526,917 | 2,176,956 |
| RSX retained | 1,822,624 | 2,409,914 | 1,681,064 |
| RSX stable | 2,204,516 | 3,167,612 | 848,038 |

The independent upstream control is unchanged in every summary row. The largest
regression among all 144 matched case/size/control rows is stable distributed
preview, +1.79%. The general arena starts within the same initial 64-KiB region
as the compact arena, unlike the 256-KiB partition. The result is consistent with
the proposed locality mechanism; it is still not a direct observation of charged
regions. This screen supports further qualification rather than proving async
or upgrade safety. The [32-KiB packet](bench/codec32/audit.json) records exact
reuse from the frozen [focused screen](bench/codec32-screen/artifacts.json).

The 32-KiB candidate then passed the same 1,024-call traces using the exact
screen artifacts and unchanged long-runner binary. All 20 host/artifact/server
input hashes agree before/after; all 12 intervals / 12,288 calls have exact
observer count/sum deltas and identical actions, outcomes and affected state
against the long baseline. Heap means are 1,720,667 / 2,552,195 / 2,196,553
instructions, reductions of 80.08% / 71.53% / 69.54%. Retained changes are
+0.044% / +0.072% / +0.175%; stable changes are +0.652% / +0.594% / +1.829%;
upstream is exactly unchanged. Full and long archives both record successful
owned-server cleanup. This demonstrates persistence of the gain over these
traces, not a universal bound on fragmentation or codec-domain occupancy.
The [long baseline](bench/long-baseline/audit.json) and
[long candidate](bench/long-codec32/audit.json) retain the exact raw records and
input inventories; their copied gzip bytes also match the audited originals.

## IC interpretation and remaining qualification

PocketIC 16 uses IC revision
`fc21803c3c3a8dd452b3b58b959751c41fecb89c` (server SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`). Its
[deterministic tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs#L305)
charges first access and first dirtying by subtracting from the instruction
counter. Regions are 64 KiB, made of 4-KiB OS pages. The application-subnet
[page overhead](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs#L124)
is applied by the
[hypervisor](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/execution_environment/src/hypervisor.rs#L341)
and charged through the embedder's instruction-counter callback. This supplies
a concrete mechanism for placement to affect complete instruction totals.
These measurements do not count faults by dividing savings by 80,000, demonstrate
disk reads, or imply that the complete live heap is copied or scanned per call.

Any selected segregated domain must preserve ordinary owned-allocation lifetime:
no scope/message reset, origin-based free/realloc, safe exhaustion fallback and
failure preserving the old allocation. Its reserved capacity is unavailable to
ordinary allocations even when the domain is empty. Native tests alone do not
qualify query discard, late-trap rollback, KEEP startup or small decoded values
held across an await while other codec calls run. The selected candidate therefore
received the separate actual IC test below; none of its lifecycle acceptance is
inferred from synchronous performance screens.

## Selected allocation lifecycle

The [lifecycle packet](codec-lifecycle-final/result.json), fixture `08f16d16`,
uses SDK crates byte-identical to `1342f5ef`. The independent
audit verified 25 before/after execution input hashes, all 385 source-manifest
lines before build / after build / after run against current files, nine
artifact/tool hashes and the three executed host-source hashes. The two actual
Wasm artifacts have different SHA-256 values, are memory64, and retain the
unchanged 6-GiB declared profile and guarded runtime-reset order. The static heap
base is 1,146,496, below the 2-MiB runtime allocator boundary.

The real generated decoder allocated a 4-KiB argument in the compact partition;
that owned Vec survived an actual suspended cross-subnet call while other
messages ran. A peer gate, explicitly closed before submission and released only
after competing operations, prevents timing-dependent completion. Its loop
resumes through real call callbacks, preserving IC call context. Twelve pinned
decoded arguments positively cover four compact and eight fallback allocations.

The observed test additionally proves:

- An early query positively allocates a compact decoded argument; query mutation
  and reply allocation are discarded. A second query under exhausted compact
  capacity exercises general fallback and again preserves committed pins.
- A trap from inside an active encoding allocation scope restores selection:
  the following ordinary allocation positively originates in general memory.
- A late trap corrupts a known compact pin and edits the retained root before
  failing; exact committed pins and root state remain unchanged.
- The held Vec's original bytes survive continuation; resizing to 64 KiB moves
  it to general memory and preserves the complete expected byte checksum.
  Separate 64-KiB decoded input tests fallback directly. Freeing escaped pins
  outside the codec scope permits compact reuse.
- A quiescent changed-binary KEEP preserves root state and resets transient
  pins/counters with allocator state; another decoded-Vec suspension and resize
  succeeds afterward. This is a same-contract upgrade, not heap persistence.

The first attempt's fixed 64-callback delay completed too early and failed its
overlap assertion. It is retained as a fixture preflight failure, not evidence
of allocator corruption; the successful gate-based run uses a fresh source and
artifact freeze. No IC/lifetime blocker remains from this focused test.

The main [native check receipt](native-check.json) records 1,513 Rust test
executions in 275 groups, including repeated feature configurations, zero
failures and three ignored tests, plus the named tooling/compile checks. I
independently verified its log SHA-256 and all six selected SDK-file hashes
against main. This is additional native/build evidence, not another IC
performance campaign.

## Broad encoded-family check

The [broad qualification report](api-qualification/README.md) records matched
fresh baseline `b8e099dc` and candidate `d9c61658` builds covering all 13
encoded collection families in both placements, size 100, one trial. This is
separate from native retained collections and the typed application workloads.
Independent audit verified 581 / 582 frozen source entries, compiler dependency
closure with no missing input, all 26 worker artifact hashes and original-body
preservation receipts, execution guard equality and worker/server cleanup.
Exactly the six selected SDK source files differ between campaigns.

All 1,024 matched cases / 1,026 measured updates have valid whole sum/count and
no-op deltas, successful model/original-versus-observed checks, equal outputs
and identical committed before/after memory. Population and multi-message work
retain the existing separate diagnostic replay; no diagnostic calls are counted
inside measured sequences.

The sum across these catalog cases increases from 1,256,125,948 to 1,259,408,203
instructions (+0.261300%); observed cycle debits increase +0.068111%. These are
catalog sums, not a representative production workload average. Of 1,024 rows,
933 increase, five increase more than 1%, two more than 2%, and none more than
5%. The worst whole-call regression is stable RadixMap `insert_new_batch32`,
+2.262727%; retained RadixMap for that operation is +2.182140%. These residuals
remain visible alongside the large heap-application gain; there is no blanket
no-regression claim. The broad packet adds no new upgrade or fault-telemetry
claim. No remaining IC or measurement blocker was found in the selected change.
