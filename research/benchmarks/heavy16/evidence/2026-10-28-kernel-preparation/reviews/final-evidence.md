# Final D evidence reconciliation — complete

Reviewer: `/root/kernel_ic_review`. Read-only review on 2026-10-28. No Cargo,
build, product-test or server commands were run. Machine-readable receipts and
exact paths/hashes are in `final-evidence.json`. Final artifacts and all 33 lifecycle checks are reconciled below.

## Final source and canonical artifact provenance

The final SDK is `b0fb29b2b99a7ea7b86408a11d6d219c7a5d45da`; executable code is
`712f14a`. The three intervening changes are Markdown documentation only. The
primary SDK, paired SDK, final RRT archive and final RRts archive all contain
Hylix `arena.rs` SHA256
`4b63654dc1d5baaeba927ba3ac7b4ec0bc5422ba0f591b614e849c552c2699a4`,
identical to isolated D `545a561d225a730cdaaee9d286a00826a5a175fd` reviewed in
`optimized-source.md`. Compact Store backend remains
`4a8791c9706dbfd7def2f02f515f25956d0d00a719e4379ffda078c4a35544a1`.
Paired harness commit remains `f90b228eba1a33effbd6b37a6f408f963c849d5f`.

Independently decoded and rehashed every archived source, joined source-before
to both manifests, rehashed every app-manifest output, and checked every final
live source against its receipt: RRT has 958 source records and RRts 861. All
370 common SDK inputs are identical between final RRT and RRts and current
primary SDK. Both source-unchanged build guards are true. These build receipts are joined below to the completed final RRts run and all
actual lifecycle results.

Compiler is rustc 1.101.0-nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM 23.1.3, toolchain nightly-2026-10-15, wasm64, thin LTO, one codegen unit,
opt-level 3, panic abort. Exact rustflags, Cargo profile, preparation tool hash,
compiler path and host match the R2 RRT measured build and final RRts build.
Preparation tool SHA256 is
`423b312486df04cde8db1f306bf8ce5ed3da77101bd68382c0f6b63ef5f1d68d`.

## RRT performance: explicit reuse by whole executable identity

`/dev/shm/newstack-kernel-prep-r3-20261027/rrt-performance-reference.json`
explicitly references the real measured R2 audit. Its audit SHA256
`224b53349f8e2c8d2e672e9d098cdd0126cf508820bda992f1368c4f0f572a56`
was rehashed and matches. This is reused evidence for the exact same executable;
there is no new R3 RRT performance run or copied result row.

Compared every byte of R2 and R3 RRT's complete prepared Wasm (3,397,828 bytes),
raw Wasm, Wire JSON, Wire TypeScript, both Wire runtimes, toolchain text and
memory contract. All are identical. Whole prepared Wasm SHA256 is
`f18512904eb1128a03337827c5042a2b73002561b42fa7f74808f75533107cde`.
Raw Wasm SHA256 is
`c1d5d835d18cee78d451850384c4baa3492268d3ec3481c843016058152f50a3`.
Decoded complete Cargo metadata also matches. R2→R3 source differences are
limited to Hylix arena, its README and prefix test; the unchanged executable is
the basis for reuse, with each source cohort retained under its own provenance.

Rehashed the recorded server binary: SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`
(320,847,376 bytes). Both final manifests, R2 launch/result and the reference name
this exact server. This is the frozen PocketIC binary, separate from dirty local
IC source HEAD `49a947...`. All 23 archived runtime harness inputs, runner,
complete workload configuration and eight host dependency receipts match the
original control. Every archived harness body and current harness file was
rehashed; all 958 measured build source hashes appear in the launch guard.
Process receipt has returncode 0, unchanged sources and no changed inputs.

Independently summed all 2,432 primary/completed shard-ledger references and
joined both phases to the measured audit; shared phase prefixes are expected,
so that figure is not a unique-file count. Independently rehashed, decompressed
and checked first/middle/last completed shards for each of 16 canisters:
48 distinct shards, 1,145 execution rows. Sampled rows carry the exact installed
Wasm/server identities, complete detail and valid accessed/dirty page ranges;
80000 × (accessed + dirty 64KiB pages) matches each recorded page component.
Root's frozen auditor receipt covers all 44,272 raw rows. This reviewer does not
claim to have rehashed every raw shard in this pass.

| Finished replicated metric | Original control | R2 measured = final R3 executable |
|---|---:|---:|
| Instructions, including normal maintenance tail | 91,443,115,478 | 91,443,118,419 |
| Page-access instructions | 47,635,120,000 | 47,635,120,000 |
| Complete simulated duration | 29.4 s | 29.4 s |
| Root p95 | 12.6 s | 12.6 s |
| Workflow p95 | 11.4 s | 11.4 s |
| Physical calls | 2,434 | 2,434 |
| Wasm memory after drain | 269,484,032 bytes | 269,484,032 bytes |
| Stable memory after drain | 0 bytes | 0 bytes |

The difference is +2,941 instructions (+0.0000032162%); page component, latency,
calls and memory are unchanged. Exact work matches the control: 18,000 root +
1,200 child workflows, 594,000 steps, 202,800 attempts, 180,000 endpoint messages,
27,600 dispatches, 360,000 Wire items, 1,024 verified blocks, zero rejected ingress,
reoffers or traps. All 16 canisters drain queues, transport and scheduler permits;
retry bytes match and the maintenance tail is certified through 1,724 each.

Scope is finished replicated primary execution plus the normal maintenance tail.
Query/inspect entries are separately discarded. Aborted DTS attempts and
scheduler-only accounting are absent. No mainnet throughput or host RSS claim.

## Final RRT actual lifecycle

Final R3 RRT result:
`/dev/shm/newstack-takt-ux-20261027/integration/rrt/tmp/kernel-prep-r3-20261027/lifecycle-rrt/result.json`.
SHA256 is `4b24316b130be0163e08bdd282284a1332fcd305f42942fc5e5c12eb38dcc45d`.
Its installed Wasm equals the final canonical executable above, filesChecked
978 equals the expected full manifest verification scope, and all five checks
are true. The lifecycle runner was rehashed as
`b5301ac70c6129916d38709e6337c89be85746246e4e58e6d86f54fdc0a31d60`;
source review confirms it uses manifest.server.path and verifies build bytes.

The gate checks typed heavy graph/block bytes; drained KEEP preserving history,
replay counters, peers and metrics; new work after KEEP; pending KEEP rejection
without refreshing/losing the original saved wait; and continuation followed by
successful drained KEEP. Final four-canister state has 121 root and 129 total
workflow admissions, 185 business dispatches, matching retry bytes and drained
queues/transport/scheduler. This is a fresh final-candidate installation and
same-candidate KEEP. It proves no old-SDK→D migration or compatibility.

## Final RRts Heavy16 direct measurement

Final RRts Wasm is
`0c405c98ec25fe9aff1648e4ba1b5cd97a1cec2a710e04b2082d64d1562a44e9`.
It is measured directly under
`/dev/shm/newstack-kernel-prep-r3-20261027/results/rrts/`.
`heavy16-audit.json` SHA256 is
`fa89d380096718c5b2b065a37cc7e254f317a873b910e70649845ce153f512ef`.
The audit, actual result, launch, process receipt and final canonical manifest
join by exact hashes. Source-before covers every one of the 861 build inputs;
process receipt reports unchanged sources and no changed inputs. All 23 runtime
harness bodies/current files, eight host dependency receipts, seven selected
workflow graphs and complete workload configuration match the original control.
All execution/install/server identities point to the final D artifact and the
same frozen PocketIC binary used by the control.

Independently summed every primary/completed shard ledger, per-canister and
fleet: 2,832 phase-ledger references, including shared prefixes, with 1,840
unique completed-phase shards. Both phases and their difference match the audit
and embedded result. Root's frozen full raw audit covers 43,680 execution rows.
Independently rehashed/decompressed first/middle/last completed shards for each
canister: 48 distinct shards, 695 rows (653 replicated and 42 nonreplicated
queries). Sample identities, complete/no-drop flags, page ranges, page-charge
arithmetic and replicated/discarded totals all pass. This independent pass does
not claim to have rehashed every raw shard.

| Complete metric | Original RRts control | Final D RRts | Change |
|---|---:|---:|---:|
| Finished replicated instructions | 369,549,382,483 | 368,554,918,082 | −0.26910% |
| Recorded heap page-access instructions | 51,906,080,000 | 53,246,880,000 | +2.58313% |
| Instructions excluding recorded page component | 317,643,302,483 | 315,308,038,082 | −0.73518% |
| Complete simulated duration | 39.0 s | 36.6 s | −6.15385% |
| Root p95 | 28.2 s | 26.4 s | −6.38298% |
| Workflow p95 | 27.0 s | 25.2 s | −6.66667% |
| Stable memory after drain | 273,940,480 bytes | 245,039,104 bytes | −10.55024% |
| Wasm memory after drain | 269,484,032 bytes | 269,484,032 bytes | unchanged |
| Physical calls | 2,009 | 2,160 | +7.51618% |
| Charged cycles, including maintenance tail | 915,498,714,840 | 914,959,909,099 | −0.05885% |

The instruction reduction is 994,464,401. Recorded page-access charges increase
by 1,340,800,000 while the remaining instruction component falls by 2,335,264,401.
Stable highwater decreases by 28,901,376 bytes (27.5625 MiB). Physical calls rise
by 151 and total charged cycles remain nearly flat. These costs are part of the
result; this is not a claim that every fee/call component improves. No individual
helper is assigned causality from this end-to-end comparison.

Exact work equals the original control and RRT cohort listed above, with zero
rejected ingress, reoffered frames or traps; saved retry identities/bytes match. All 16
canisters drain business, transport and scheduler state; exact retry bytes match,
all canonical blocks verify, and the maintenance tail is certified through 1,724
per canister. Scope remains finished replicated primary plus normal maintenance
tail, separately excluding query/inspect entries and omitting aborted DTS and
scheduler-only accounting. No mainnet throughput or host RSS inference.

## Final nine fixtures and all actual lifecycle checks

Rehashed all critical canonical/app manifest records and every archived source
for nine fixtures, plus both fourcans canonical/app manifests: 1,942 unique
physical file paths. Each fixture has 481 source + 14 output records (495 total).
Canonical fourcans totals are RRT 972 / RRts 875; application manifest verification
scope is 978 / 881. Every source-before list equals its manifest; every archived
base64 body equals its recorded length/hash and resolves to that exact source
map. All final live source/output records match. The nine primary fixtures share
the identical 481-source closure, and all 370 common SDK source records match
both paired builds exactly, with no documentation exception.

Compiler, toolchain, flags, target, profile, preparation tool and full source
closure match within each companion set. Complete Cargo package graphs,
resolved dependency edges and shared dependency features match. Intended feature
differences are composition normal/reject-contract/trap-upgrade and Hylix
v1/v2/trap-upgrade+v2/bad-codec/bad-hylix-contract. Within each selected dependency
closure only the application's features change; unrelated unbuilt workspace
fixture nodes carrying shared feature names are recorded in the JSON receipt.
No unrecorded compiler or dependency change explains a lifecycle result.

All prepared artifacts preserve the checked memory64/64-bit pointer contract,
KEEP option, startup replay/admission order, catalog admission hook and target
publication boundary. Raw/prepared Wasm, generated Wire, toolchain and memory
inspection outputs match their own manifests. This verifies source/catalog
admission guards along with actual successful and rejected lifecycle behavior.

| Final actual gate | Checks | Evidence |
|---|---:|---|
| Composition | 8/8 | sole stable capability, shared Minima/Hylix reuse, update rollback, populated KEEP, late upgrade rollback, wrong-owner rejection, post-KEEP writes/query purity |
| Hylix | 10/10 | nested ownership/collections, retirement/reuse, update rollback, matching KEEP, codec/policy rejection, late upgrade rollback, owner-local typed conversion |
| Store Shop | 5/5 | interior branch retirement before KEEP, survivor preservation, separate refills, second retirement/KEEP/refill, checkout and third KEEP |
| RRT fourcans | 5/5 | complete graph/history/transport preservation, fresh post-KEEP work, pending rejection and original wait continuation |
| RRts fourcans | 5/5 | same complete graph/history/transport preservation and rejection/continuation behavior |

Actual fixture results are
`/srv/shared/code/newstack/tests/tmp/kernel-prep-r3-20261027/{composition,hylix,store}/result.json`.
Fourcans results are
`/dev/shm/newstack-takt-ux-20261027/integration/rrt/tmp/kernel-prep-r3-20261027/lifecycle-{rrt,rrts}/result.json`.
Every result's artifact hash, source commit, checked-file count and runner hash
match its final manifest. All runners and the frozen server were rehashed.
Composition's optional admitted-restore rollback is PASS. Both final fourcans
results have identical final logical state: 121 root/129 total workflow admissions,
matching retries and drained business/transport/scheduler state.

Independently reproduced all three composition blob hashes, saved slot generations
1/2/4, owner identity and exact Map/Blob carrier lengths/counts. Independently
reproduced all eight Shop public business snapshot hashes from its item/tax/stock
oracle. The Shop gate observes public business keys and values, not private slot
selection, and explicitly records update-trap rollback NOT_RUN because the
unchanged Shop API has no deliberate trap endpoint. Composition and Hylix supply
the actual update/upgrade rollback coverage.

These gates begin with fresh final-candidate installations and use matching
candidate KEEP. Hylix's fixture v1→v2 is an explicit owner-local application
conversion inside this SDK cohort. None proves or assumes an old-SDK→D upgrade,
legacy adapter or historical allocator layout migration.

## Review conclusion and limits

No source-safety or evidence-integrity blocker found for this final candidate.
Final lifecycle checks total 33/33. RRT qualifies through an explicit exact-byte
reference to the measured R2 executable; RRts is directly measured from final D.
The measured tradeoff is lower total instructions, latency and stable highwater,
higher heap page charges/physical calls, and nearly unchanged charged cycles.
The initial rejected cohort and intermediate experiments retain their distinct
source/artifact identities and are not relabelled as this result.

Native full-SDK 1,013 passes/10 ignored and focused Hylix 86 passes are reported
by root and were not rerun by this reviewer. This pass invoked no build, product
test or server. Detailed source proofs remain in `optimized-source.md`; numeric,
byte/source joins and all result hashes remain in `final-evidence.json`.

The frozen root comparison at
`/dev/shm/newstack-kernel-prep-r3-20261027/comparison.json` was independently
joined after completion. Every audit/manifest hash, source/artifact/work link,
control/candidate metric, percentage delta and complete latency object matches
the underlying receipts. Its RRT reference exactly equals the separately verified
reuse proof. The comparison correctly labels page fees as heap-only and capacity
as distinct from live payload/RSS. Its hash and producer-script hash are retained
in the JSON receipt.

These performance receipts use the frozen paired harness `f90b228e`. Current
primary native tests can include the separately updated crypto harness; they are
a distinct validation scope and do not change this benchmark's archived inputs.
