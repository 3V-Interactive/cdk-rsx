# Supplementary operation selection, 2026-10-22

Keep both optional collection changes: Bloom construction `311bdcec` and bounded Cuckoo search `6ed851ae`. Final E (`8dd48fb1`) passes the production supplementary runner: 37 rows, 32 fresh committed updates per row, exact independent work/result oracles, all six bounded diagnostic profiles complete, zero observer instruction deltas, equal saved profiled/unprofiled replies, before/after capacity inspections and clean server shutdown. Construction, input preparation, sorting, mutation/merge, complete verification and Drop are inside each temporary exercise endpoint. No no-op subtraction or native-wall-time performance claim is used.

The old `9ede538d` control fixture is `3318fc1a`, with absent new APIs represented only by explicit benchmark scalar loops. Its already complete 37 primary windows are reused by exact hashes; they were not rebuilt or rerun to make the comparison. The old and final production hosts have identical primary row recipes, independent oracle/check functions, count/start series and timing loops. The guest exercise module matches the previously validated candidate. Descriptor guard and bounded diagnostic scheduling differ outside primary measurement. The public generated Wire interface hash matches.

## Optional source evidence

The first matched candidate (`a58a7b00`, combined A plus both explicit optionals and full-node HLL/CMS refinement) excludes the final thin allocator changes. It provides selection evidence separate from final E:

| Complete endpoint | Old instructions | A plus optionals | Change | Heap fee change |
| --- | ---: | ---: | ---: | ---: |
| Bloom build+verify+drop, 32 keys | 1,194,047.125 | 1,183,168.3125 | -0.91% | 0 |
| Bloom build+verify+drop, 4096 keys | 9,970,694.5 | 7,371,183.09375 | -26.07% | +160,000 |
| Bloom build+verify+drop, 4097 keys | 9,972,802.5 | 7,373,227.09375 | -26.07% | +160,000 |
| Cuckoo 192 attempts+verify+drop | 1,868,791.8125 | 1,776,331.375 | -4.95% | 0 |
| Cuckoo 480 attempts+verify+drop | 3,805,003.25 | 3,116,526.8125 | -18.09% | 0 |
| Cuckoo 640 attempts/Full+verify+drop | 19,955,732.3125 | 9,909,583.65625 | -50.34% | 0 |

Bloom's bounded probe vector/sort costs are included. The measured extra heap region at the 4096/4097 boundary does not erase the complete endpoint gain. The 32-key complete diagnostic reduces stable replacements from 112 to 50 while total read/write payload increases from 68,608 to 74,176 bytes; this demonstrates why byte reductions alone are not the selection criterion. Do not extrapolate that 32-key ledger to the larger rows.

Cuckoo attempts all supplied inputs, including each unsuccessful Full case, and verifies every admitted key. The independent host BFS keeps the original exact queue/order and max64 probe limit. Old and new admitted/rejected counts and checksums match at every measured start. The source change introduces no eviction before a successful path and no lost fingerprint on Full. Payload remains one exclusive block in these cases. These comparisons include other selected collection improvements; they do not isolate each optional patch's causal contribution.

Final E vs the same old control improves Bloom4096/4097 by 28.49%/28.48%, and Cuckoo192/480/640 by 14.13%/23.23%/52.19%. Those totals additionally include final allocator and inline block metadata improvements. Final Bloom large-row heap fees equal old; Cuckoo final heap fees are 160,000 lower. Temporary reserved blocks remain equal.

## SlotArena is an explicit workload tradeoff

Keep `get_many` as an opt-in grouped API. It is useful when a caller has repeated or nearby slots; do not replace arbitrary scalar reads automatically.

Final E repeated/neighboring 32/128-item requests improve 9.78%–12.23%. Distant32 regresses from 758,890.375 to 775,920.15625 instructions (+2.24%); distant128 regresses from 826,473.375 to 882,063.03125 (+6.73%). Heap fees remain 720,000 in all these cases. Preparing/sorting widely separated reads adds work without the same stable source reuse. The neighboring32 complete diagnostic retains exactly 768 stable payload bytes while reducing 32 reads to one and eliminating 31 native rereads and their 80,000-instruction stable-region charge. The production API remains explicitly chosen by the caller; scalar methods remain available as the ordinary separate APIs, not compatibility adapters.

Prefix grouping improves every measured pattern (15.68%–49.56%). Its neighboring32 complete diagnostic retains 512 stable payload bytes while reducing 64 reads to two and eliminating native rereads and their 160,000 stable charge. FixedVec slice build/verify/drop improves 15.11%–38.10% in final E. HLL fresh merge rows improve 10.73%–13.03%; sparse Count-Min construction/merge rows improve 20.00%–20.60%. All nine frozen builder rows improve 1.95%–9.63%, with unchanged temporary reserved blocks.

## Qualification boundaries and memory

All 74 old/final primary trace windows were audited offline: exactly 32 complete, committed expected-method updates each, no dropped executions/instructions, no truncated primary trace, complete memory details, exact instruction/heap-region totals, equal starts, equal business work/results and consistent independent saved oracles. Final E's `results.json` is PASS and lists its six qualified diagnostic labels explicitly. Each temporary owner is dropped before return and the live layout is asserted restored after every row.

The six complete diagnostics are neighboring Slot/prefix32, Vec append/set32, Bloom32 and HLL P8-32. Their API calls/bytes, direct/native read decisions, stable replacement fees, heap fees and native stable fees remain separate in the reports. P12 HLL, CMS, frozen builders and full Cuckoo have no default final-E stack/API attribution. Historical old/A P12 count32/count1 and CMS32 stack-detail truncations, and FrozenMap128 trace truncations, remain preserved as failed captures. No completeness check was suppressed. These limitations do not invalidate the independently complete primary timing/page/work windows.

Final E heap capacity remains 16,842,752 bytes. Physical stable capacity grows from 4,259,840 to 4,456,448 bytes (three 64KiB growth pages) while temporary owners retire; IC stable capacity does not shrink when the arena returns blocks to its free pool. Per-call reserved block counts and live ownership checks are the memory comparison for temporary collections. The rejected historical old/A run did not reach its end inspection, so no old final-capacity value is invented. KEEP/rollback qualification belongs to the separate lifecycle suites, not these supplementary operations.

## Evidence

- Final raw run: `results/e/operations-run/` and `results/e/operations-run.log`.
- Final exact per-row/profile comparison: `results/e/operations-comparison/comparison.json` and `comparison.md`.
- First optional-source comparison: `results/ops/comparison-v2/`.
- Old complete windows and six valid profiles: `results/ops/control-run-v2/` (the later full-profile failure is retained).
- Historical failed profile lanes: `results/ops/{control,current}-profiles-v3/` and `{control,current}-run-v2/`.
- Host/profile fixes were applied only in final E; frozen original fixture sources remain unchanged. Separate fixture and optional patches, native logs, host receipts and comparison scripts are under `results/sketch-filters/`.
- Four redundant, already-shutdown owned PocketIC binaries were deduplicated by exact SHA256 hard links; contents/paths/receipts are unchanged, documented in `results/ops/session-binary-deduplication.json`. No active server or another owner's files were changed.
