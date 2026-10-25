# Descriptor-cache complete API N100 screen

**Adoption is on hold.** All functionality and memory checks pass, and summed
endpoint instructions improve slightly, but four population cases regress by
12.8–15.3%. This is mixed performance evidence, not a blanket nonregression pass.

Fresh selected control `f1a1804f` (NativeMap/Takt, no descriptor cache) is compared
with frozen `a44f211a` (the qualified c124 startup-cleanup cache). Only two Store
runtime files and the descriptor-cache test differ. No benchmark fixture changed.
All 1,024 cases across 13 encoded families / two placements run once at N=100,
totalling 1,026 measured update messages. Native retained collections and larger
populations are outside this catalog/screen.

| Metric | Control | Cache candidate | Change |
| --- | ---: | ---: | ---: |
| Whole generated-endpoint instructions | 1,258,495,626 | 1,257,785,501 | -0.056426% |
| Observed cycle debits | 9,642,763,252 | 9,641,343,002 | -0.014729% |
| Positive instruction cases | — | 407 | 35 above 1%,27 above 2%,11 above 5%,4 above 10% |

The unweighted case mean is -0.089719% and median
-0.057802%; neither replaces the complete suite sum.
All outputs, operation/message counts, all 2,052 intermediate step memory
boundaries and all aggregate before/after memory rows match exactly. Fresh DIDs
are byte-identical for all 26 artifacts. Both arms pass original-versus-observed
endpoint checks; all 52 observer-preservation receipts and all worker cleanup
receipts pass. No measured case/sample was discarded.

## Material regressions

| Family / placement | Operation | Control instructions | Candidate | Change |
| --- | --- | ---: | ---: | ---: |
| cell / retained | `populate` | 1,040,121 | 1,199,105 | +15.2851% |
| cell / stable | `populate` | 1,194,820 | 1,353,872 | +13.3118% |
| blob / stable | `populate` | 1,225,295 | 1,383,958 | +12.9490% |
| blob / retained | `populate` | 1,240,306 | 1,398,896 | +12.7864% |
| bloom-filter / retained | `populate` | 1,662,446 | 1,800,841 | +8.3248% |
| bloom-filter / stable | `populate` | 1,761,224 | 1,899,745 | +7.8650% |
| hash-map / retained | `populate` | 2,135,713 | 2,266,304 | +6.1146% |
| hash-map / stable | `populate` | 2,173,198 | 2,304,611 | +6.0470% |
| hash-set / stable | `populate` | 2,196,725 | 2,329,045 | +6.0235% |
| hash-set / retained | `populate` | 2,161,871 | 2,290,663 | +5.9574% |
| set / stable | `union-half-overlap` | 2,653,517 | 2,793,300 | +5.2678% |
| map / retained | `populate` | 3,174,851 | 3,325,179 | +4.7350% |
| set / retained | `populate` | 2,669,229 | 2,788,875 | +4.4824% |
| map / stable | `populate` | 3,362,909 | 3,510,865 | +4.3996% |
| node-store / retained | `populate` | 3,968,907 | 4,124,575 | +3.9222% |

[regressions.csv.gz](regressions.csv.gz) contains **all 407 positive rows**, sorted
by percentage, with body/inner counters, cycles and noops. [cases.csv.gz](cases.csv.gz)
retains all 1,024 rows. Every positive case is also retained in
the packet's comparison/summary.json; nothing is filtered from the primary mean.

For Cell-retained population, whole instructions increase 158,984 and body
increases 158,962 while the inner collection interval decreases 1,413. For Blob
retained, the corresponding deltas are +158,590 / +158,590 / −1,785. Several
population cases have exactly 160,375 more instructions in body-minus-inner.
The actual `benchmark_warmup()` is empty and does not admit Store. These facts
locate the penalty outside the inner collection loop. Cold cache allocation or
tracking is a hypothesis to test separately; this packet makes no address or
stack-temporary causation claim and subtracts no tracking charge.

## Every family and placement

| Family | Placement | Cases | Whole instructions | Cycle debits |
| --- | --- | ---: | ---: | ---: |
| append-log | retained | 32 | -0.2969% | -0.0666% |
| append-log | stable | 32 | -0.2476% | -0.0567% |
| blob | retained | 22 | +0.5995% | +0.1186% |
| blob | stable | 22 | +0.5872% | +0.1174% |
| bloom-filter | retained | 18 | +0.8364% | +0.2058% |
| bloom-filter | stable | 18 | +0.7759% | +0.1923% |
| cell | retained | 9 | +1.2410% | +0.2873% |
| cell | stable | 9 | +1.1153% | +0.2849% |
| deque | retained | 37 | -0.3983% | -0.0911% |
| deque | stable | 37 | -0.3448% | -0.0817% |
| hash-map | retained | 64 | -0.1336% | -0.0321% |
| hash-map | stable | 64 | -0.1246% | -0.0318% |
| hash-set | retained | 45 | -0.0888% | -0.0211% |
| hash-set | stable | 45 | -0.0763% | -0.0192% |
| history-ring | retained | 29 | -0.2258% | -0.0502% |
| history-ring | stable | 29 | -0.1803% | -0.0405% |
| map | retained | 92 | -0.0891% | -0.0235% |
| map | stable | 92 | -0.1938% | -0.0531% |
| node-store | retained | 31 | +0.4326% | +0.1133% |
| node-store | stable | 31 | +0.5104% | +0.1377% |
| radix-map | retained | 51 | +0.0738% | +0.0213% |
| radix-map | stable | 51 | +0.3117% | +0.0893% |
| rtree | retained | 22 | +0.0370% | +0.0100% |
| rtree | stable | 22 | +0.1028% | +0.0284% |
| set | retained | 60 | -0.6069% | -0.1906% |
| set | stable | 60 | -0.6358% | -0.2114% |

## Qualification and build evidence

The unchanged typed shard planner/runner/publisher uses eight independent PIC16
instances at a time. Every sequence restores committed population and performs
one untimed no-op before measurement, with no warmup inside the sequence. Whole
instructions include generated decoding/reply/teardown plus the small identical
observer overhead; body and inner counters are separate intervals. Cycle debits
are a separate metric. No no-op subtraction or traffic weighting is applied.
One trial is a regression screen, not a variance estimate or a larger-size claim.

Pinned content freshness is enabled for all builds. Captured Cargo metadata
shows both native/Wasm Collections link to content-mode Store fingerprints,
including host derive provenance. Old mtime entries remain distinct and unused.
Compiler-emitted transitive source closures and unchanged source/artifact guards
pass. All26 control raw Wasms, DIDs, inspection/memory/prepared hashes and serial
Cargo durations are preserved for a later same-checkout grouped-build byte check.
That future tooling experiment does not alter this frozen qualification.

Three infrastructure failures are preserved separately: missing workspace-member
manifests stopped the first control launch before compilation; a missing exact
documentation witness stopped control publication after all 26 workers passed
(only publication was repeated); and the candidate's cached host runner retained
the control checkout's `env!("CARGO_MANIFEST_DIR")` at api.rs:331. All26 candidate
workers then failed the output-root assertion before creating PIC. The cached
runner SHA equals the control's; its compiler dep-info explicitly records the
control path despite content mode. After preserving its binary/fingerprints,
only the final host crate was forced fresh with unused cfg
`rrt_api_gate_fresh_checkout` (13.43s). The candidate shards then passed using
the **unchanged 26 Wasms**. No control or canister build/measurement was repeated.
The proper orchestration fix will use an explicit runtime root rather than an
embedded build-checkout path; repeated cache-busting flags are not the design.

[receipt.json](receipt.json) indexes the verified [packet](packet.tar.gz): exact
merged raw outputs, all comparison/memory data, source guards/base source archive
plus candidate patch, compiler/fingerprint provenance, stage timings, failures
and scripts. Original/observed canister binaries and all 52 raw Wasms remain in
the ignored run/control directories identified there. The failed reused host
binary is archived once. Runtime/source artifacts stay frozen for follow-up.
