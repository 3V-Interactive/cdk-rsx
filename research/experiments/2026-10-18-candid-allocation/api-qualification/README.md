# Codec allocation: broad collection API qualification

The selected 32 KiB codec allocation policy passed all 1,024 cases across 13 encoded collection families and both Store placements. It adds a small cost to this N=100 suite: **+0.2613% summed whole-endpoint instructions**, with the worst individual increase **+2.2627%**. This is a regression screen, not a speedup claim for these collections. The separate populated application results motivate the policy.

## Scope and measurement

- One trial per case, N=100, eight independent PocketIC workers. The 26 cohorts execute 1,026 measured update messages. This does not establish behavior at larger sizes or estimate run-to-run variance.
- These are the encoded collection APIs on retained/stable Store placement, not the native retained Map/HashMap/Vec implementation. Cell/Blob use payload-byte size; Bloom uses configured capacity.
- Population commits before later operations. The runner restores the same populated snapshot, performs one untimed noop update before each measured sequence, and measures cycle debit afterwards. No warmup is inserted inside a sequence.
- Whole instructions include the generated endpoint, Candid decode/reply and cleanup, plus the small identical observer overhead; they exclude scheduler-only round accounting. Body and inner-loop counters are separate. Cycles are observed debits, not converted instruction estimates. No noop subtraction is used.
- Each N100 case was also run against the uninstrumented original: reply, body/loop counters and committed memory match the instrumented binary. All baseline/candidate operation outputs and every step memory boundary match.
- Fresh original and observed Wasms, compiler-input closures and unchanged before/build/after source guards are recorded for both variants. The only six changed compiled inputs are the selected SDK implementation files listed in `receipt.json`; no benchmark fixture changed.

## Aggregate results

| Metric | Baseline | Codec policy | Change |
|---|---:|---:|---:|
| Whole instructions, suite sum | 1,256,125,948 | 1,259,408,203 | +0.2613% |
| Whole instructions, mean per measured message | 1,224,294.3 | 1,227,493.4 | +0.2613% |
| Observed cycle debit, suite sum | 9,638,023,896 | 9,644,588,406 | +0.0681% |
| Body instruction sum | 387,986,230 | 387,320,350 | -0.1716% |
| Inner-loop instruction sum | 350,588,853 | 349,846,137 | -0.2118% |

The unweighted mean of the **1,024 per-case percentage changes** is **+0.3708%**; the median is **+0.4448%**. These differ from the summed-suite percentage because case costs differ. 933 cases increase, 91 decrease, five increase by more than 1%, two by more than 2%, and none by more than 5%.

## Every collection cohort

Means below divide each cohort’s summed whole instructions by its measured message count, including population. Population delta is separately exposed. These are means over the fixed API catalog, not a production traffic model.

| Collection | Placement | Cases | Baseline instructions/message | Candidate instructions/message | Whole change | Population change |
|---|---|---:|---:|---:|---:|---:|
| append-log | retained | 32 | 967,166.9 | 971,238.1 | +0.421% | -0.366% |
| append-log | stable | 32 | 993,427.8 | 998,829.6 | +0.544% | -0.355% |
| blob | retained | 22 | 998,911.9 | 999,977.4 | +0.107% | -0.312% |
| blob | stable | 22 | 1,010,649.0 | 1,013,336.9 | +0.266% | -0.334% |
| bloom-filter | retained | 18 | 1,716,064.3 | 1,710,557.2 | -0.321% | -0.158% |
| bloom-filter | stable | 18 | 1,731,966.9 | 1,727,077.1 | -0.282% | -0.263% |
| cell | retained | 9 | 1,014,347.0 | 1,018,229.0 | +0.383% | -0.332% |
| cell | stable | 9 | 1,155,848.7 | 1,159,083.9 | +0.280% | -0.230% |
| deque | retained | 37 | 993,429.6 | 997,719.0 | +0.432% | -0.247% |
| deque | stable | 37 | 1,039,372.4 | 1,044,707.5 | +0.513% | -0.281% |
| hash-map | retained | 64 | 1,063,665.2 | 1,068,777.9 | +0.481% | -0.104% |
| hash-map | stable | 64 | 1,154,903.9 | 1,158,811.5 | +0.338% | -0.275% |
| hash-set | retained | 45 | 1,057,549.8 | 1,062,644.3 | +0.482% | -0.105% |
| hash-set | stable | 45 | 1,142,909.8 | 1,146,650.9 | +0.327% | -0.435% |
| history-ring | retained | 29 | 957,996.3 | 962,059.7 | +0.424% | -0.383% |
| history-ring | stable | 29 | 970,691.7 | 976,000.7 | +0.547% | -0.370% |
| map | retained | 92 | 1,191,041.5 | 1,194,953.9 | +0.328% | +1.340% |
| map | stable | 92 | 1,254,475.4 | 1,259,432.3 | +0.395% | +0.432% |
| node-store | retained | 31 | 1,258,783.5 | 1,256,889.0 | -0.151% | -0.221% |
| node-store | stable | 31 | 1,307,839.6 | 1,308,099.5 | +0.020% | -0.233% |
| radix-map | retained | 51 | 1,353,492.5 | 1,359,804.7 | +0.466% | -0.664% |
| radix-map | stable | 51 | 1,338,697.2 | 1,345,080.9 | +0.477% | +0.128% |
| rtree | retained | 22 | 1,247,639.7 | 1,251,343.3 | +0.297% | -0.086% |
| rtree | stable | 22 | 1,295,247.8 | 1,298,718.6 | +0.268% | -0.058% |
| set | retained | 60 | 1,551,978.6 | 1,550,403.4 | -0.101% | -0.268% |
| set | stable | 60 | 1,687,815.8 | 1,686,869.7 | -0.056% | +0.150% |

## All increases above one percent

| Collection / placement | Operation | Baseline whole instructions | Candidate | Change |
|---|---|---:|---:|---:|
| radix-map / stable | `insert_new_batch32` | 2,434,938 | 2,490,034 | +2.2627% |
| radix-map / retained | `insert_new_batch32` | 2,382,707 | 2,434,701 | +2.1821% |
| set / stable | `from-iter-full` | 3,164,263 | 3,216,429 | +1.6486% |
| map / retained | `populate` | 3,127,781 | 3,169,680 | +1.3396% |
| radix-map / retained | `clear_step32` | 3,096,755 | 3,128,807 | +1.0350% |

`cases.csv.gz` preserves all 1,024 case rows, including every smaller increase, body/loop counts, cycle debit, message counts and noops. `comparison.json.gz` also records every regression and all per-cohort extrema. No increase was discarded.

## Instruction maxima and memory

The largest single measured endpoint fell from 13,587,948 to 13,413,334 instructions; both are retained Bloom filter `contains_miss_batch4096`. This is the maximum in this finite suite, not a bound on arbitrary client input.

Every reported before/after memory boundary and every intermediate step boundary is identical between variants. Peak Wasm capacity in this suite is 18,153,472 bytes; peak stable capacity is 1,376,256 bytes. Store exposed/high-water/allocated/pool/resource counters and entry counts are unchanged. These counters do not measure transient allocator occupancy: the candidate still reserves 32 KiB from the general runtime arena even when the codec partition is empty. Original and observed Wasm files grow by 1,774–1,952 bytes depending on collection.

## Reproduction and provenance

Baseline: `b8e099dcc9deb293cc38ff6d81f216e5cccb9bea`. Candidate adds only `b4d843f2`, documentation `389a1cf5`, and `1342f5ef` (local replay HEAD `d9c61658`). Reconstruct the measured SDK from the baseline plus the committed [selected SDK patch](../bench/codec32/sdk.patch), following its [reconstruction proof](../bench/codec32/source-reconstruction.json); this does not require retaining the temporary experiment branches. No duplicate SDK source archive is committed here. The exact source file hashes are embedded in each raw result; compiler audits and `receipt.json` identify source closure and artifact hashes. All 266 measured candidate SDK source hashes match main at packaging, independently of main’s later async-test-only additions.

Pinned execution: PocketIC 16.0.0; compiler `rustc 1.101.0-nightly (7df81381d 2026-10-14)` with LLVM 23.1.3; wasm64 final artifacts. Both phases use:

```sh
BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_JOBS=8 CARGO_BUILD_JOBS=8 bash bench/run.sh
python3 compare.py baseline.json.gz candidate.json.gz comparison
```

`baseline.json.gz` and `candidate.json.gz` are exact copies of the canonical merged raw outputs, without reserialization. Original/observed binaries and full source archives remain in the two original run directories identified in `receipt.json`; they are omitted from this compact committed packet. The canonical publisher, all workers, source guards and observer oracles passed.

The first baseline launch (`163538`) failed before creating any IC instance because the new worktree lacked the runner’s pinned PocketIC symlink. The symlink was added; the unchanged canonical baseline rerun (`164213`) completed. Candidate run is `164321`. This setup failure is retained in the receipt and original logs.

Independent IC/source/measurement review passed. The reviewer independently replayed all artifact hashes, 26 worker receipts, source/compiler closure guards, observer-preservation flags, counter/noop deltas, outputs, memory comparisons and aggregate arithmetic. All server cleanup receipts passed; no measurement or provenance blocker remained.
