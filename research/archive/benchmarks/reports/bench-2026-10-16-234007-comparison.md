# Store and collection optimization comparison

The full suite has **1,966 improved, 38 regressed and 0 unchanged rows** out of 2,004; 6,012 verified samples, three trials per row. These counts compare the original `205256` baseline with the accepted `234007` iteration, weight every case equally, and are not an aggregate application speedup. Body and inner counters repeat exactly across all three trials.

Instructions are measured method-body intervals: body includes root admission/finalization; inner includes service and collection work. Candid, host snapshots and verification are excluded. These are not whole IC-call totals. Multi-message cases sum their bounded calls; batch 32 is one call containing 32 operations.

## Persisted 100,000-entry Map

The point fixture restores one fully verified spaced-key map before every measured update. Medians cover eight hit/insert positions and four misses; the separately labeled key 651 historical split candidate is excluded from those distributions. A candidate label does not assert the current tree shape.

| Placement | Case | Old body / inner | Final body / inner | Body change |
|---|---|---:|---:|---:|
| retained | Hit median | 664,611.5 / 570,925.5 | 395,563 / 303,422 | -40.5% |
| retained | Miss median | 656,970.5 / 563,284.5 | 357,691 / 265,550 | -45.6% |
| retained | One-insert median | 1,039,549.5 / 942,085.5 | 667,714 / 572,537 | -35.8% |
| retained | Tail insert | 1,104,904 / 1,007,440 | 630,897 / 535,720 | -42.9% |
| retained | Historical split candidate | 1,675,532 / 1,578,068 | 1,095,804 / 1,000,627 | -34.6% |
| retained | Batch 32 neighbor total | 6,595,507 / 6,497,348 | 3,583,277 / 3,488,111 | -45.7% |
| retained | Batch 32 scatter total | 15,304,900 / 15,199,792 | 11,044,213 / 10,949,047 | -27.8% |
| retained | Batch 32 append total | 5,886,256 / 5,788,803 | 3,210,716 / 3,115,550 | -45.5% |
| stable | Hit median | 706,449.5 / 612,434.5 | 288,970.5 / 196,371.5 | -59.1% |
| stable | Miss median | 624,026.5 / 530,011.5 | 291,168 / 198,569 | -53.3% |
| stable | One-insert median | 1,034,049 / 936,218 | 717,382 / 621,995 | -30.6% |
| stable | Tail insert | 1,029,239 / 931,408 | 723,700 / 628,313 | -29.7% |
| stable | Historical split candidate | 1,756,674 / 1,658,843 | 1,270,584 / 1,175,197 | -27.7% |
| stable | Batch 32 neighbor total | 6,914,622 / 6,816,096 | 4,105,929 / 4,010,553 | -40.6% |
| stable | Batch 32 scatter total | 15,616,428 / 15,511,199 | 10,604,180 / 10,508,804 | -32.1% |
| stable | Batch 32 append total | 5,967,056 / 5,869,225 | 3,728,702 / 3,633,326 | -37.5% |

Net committed allocation changes for tail / historical split-candidate inserts (blocks, bytes): retained tail: 0/0 → 0/0, candidate: 2/1,280 → 2/1,536; stable tail: 0/0 → 0/0, candidate: 2/1,280 → 2/1,536. Net counters do not measure allocation/free traffic.

## Immediate point checkpoint → final

This is the immediate `local-buddy-delete` checkpoint → private-access change, separate from the combined original → final results above. The checkpoint contributes only the matched 52-case Map point matrix per placement. Its [16-cohort comparison](bench-2026-10-16-233430-focused.md) is not a full API suite. Body and inner columns use the same measured intervals as above.

| Placement | Case | Checkpoint body / inner | Final body / inner | Body / inner change |
|---|---|---:|---:|---:|
| retained | Hit median | 406,360 / 314,219 | 395,563 / 303,422 | -2.7% / -3.4% |
| retained | Miss median | 364,599 / 272,458 | 357,691 / 265,550 | -1.9% / -2.5% |
| retained | One-insert median | 677,967.5 / 582,790.5 | 667,714 / 572,537 | -1.5% / -1.8% |
| retained | Tail insert | 641,935 / 546,758 | 630,897 / 535,720 | -1.7% / -2.0% |
| retained | Historical split candidate | 1,117,610 / 1,022,433 | 1,095,804 / 1,000,627 | -2.0% / -2.1% |
| retained | Batch 32 neighbor total | 3,893,144 / 3,797,978 | 3,583,277 / 3,488,111 | -8.0% / -8.2% |
| retained | Batch 32 scatter total | 12,022,349 / 11,921,332 | 11,044,213 / 10,949,047 | -8.1% / -8.2% |
| retained | Batch 32 append total | 3,467,405 / 3,372,239 | 3,210,716 / 3,115,550 | -7.4% / -7.6% |
| stable | Hit median | 499,475 / 406,876 | 288,970.5 / 196,371.5 | -42.1% / -51.7% |
| stable | Miss median | 457,766 / 365,167 | 291,168 / 198,569 | -36.4% / -45.6% |
| stable | One-insert median | 770,302.5 / 674,915.5 | 717,382 / 621,995 | -6.9% / -7.8% |
| stable | Tail insert | 734,270 / 638,883 | 723,700 / 628,313 | -1.4% / -1.7% |
| stable | Historical split candidate | 1,291,615 / 1,196,228 | 1,270,584 / 1,175,197 | -1.6% / -1.8% |
| stable | Batch 32 neighbor total | 4,414,807 / 4,319,431 | 4,105,929 / 4,010,553 | -7.0% / -7.2% |
| stable | Batch 32 scatter total | 12,526,295 / 12,425,068 | 10,604,180 / 10,508,804 | -15.3% / -15.4% |
| stable | Batch 32 append total | 3,984,743 / 3,889,367 | 3,728,702 / 3,633,326 | -6.4% / -6.6% |

## Upstream stable-structures reference

Each value is median body / inner instructions; the original, checkpoint and final RSX cohorts share their root-scoped intervals.

| Implementation | Target / placement | Hit body / inner | Miss body / inner | One-insert body / inner |
|---|---|---:|---:|---:|
| Original RSX retained | wasm64 / retained | 664,611.5 / 570,925.5 | 656,970.5 / 563,284.5 | 1,039,549.5 / 942,085.5 |
| Original RSX stable | wasm64 / stable | 706,449.5 / 612,434.5 | 624,026.5 / 530,011.5 | 1,034,049 / 936,218 |
| Checkpoint RSX retained | wasm64 / retained | 406,360 / 314,219 | 364,599 / 272,458 | 677,967.5 / 582,790.5 |
| Checkpoint RSX stable | wasm64 / stable | 499,475 / 406,876 | 457,766 / 365,167 | 770,302.5 / 674,915.5 |
| Final RSX retained | wasm64 / retained | 395,563 / 303,422 | 357,691 / 265,550 | 667,714 / 572,537 |
| Final RSX stable | wasm64 / stable | 288,970.5 / 196,371.5 | 291,168 / 198,569 | 717,382 / 621,995 |
| Upstream direct | wasm32 / stable | 467,497 / 467,056 | 506,283 / 505,842 | 721,299.5 / 720,869.5 |
| Upstream managed | wasm32 / stable | 474,822 / 474,381 | 513,460 / 513,019 | 732,455.5 / 732,025.5 |

All 52 logical requests and their returned values/checksums, inserted-key/neighbor checks and population lengths match across the three-trial fixtures, on the same PocketIC binary and key trace. The runners and implementations differ: upstream uses a thread-local BTreeMap, directly on stable memory or through MemoryManager; RSX includes rooted module access, ownership and lifetime machinery. Wasm32 versus wasm64 and these different guarantees prevent attributing a gap solely to the tree algorithm. Upstream is a measured reference, not a drop-in equivalent.

## Map API across sizes

This API fixture has its own fixed probe keys; its single-key rows differ from the preceding multi-position distributions. Values are body totals: old → final (change).

| Entries | Case | Messages | Retained | Stable |
|---:|---|---:|---:|---:|
| 100 | get_hit_single | 1 | 120,230 → 110,553 (-8.0%) | 206,194 → 200,412 (-2.8%) |
| 100 | put_new_single | 1 | 255,283 → 221,584 (-13.2%) | 419,986 → 391,142 (-6.9%) |
| 100 | put_existing_single | 1 | 248,302 → 218,044 (-12.2%) | 414,161 → 387,602 (-6.4%) |
| 100 | iter_full | 1 | 265,260 → 201,604 (-24.0%) | 353,357 → 294,051 (-16.8%) |
| 100 | keys_full | 1 | 198,819 → 168,851 (-15.1%) | 287,920 → 261,738 (-9.1%) |
| 100 | clear_all_bounded1024 | 1 | 10,372,043 → 5,402,627 (-47.9%) | 10,753,249 → 6,059,960 (-43.6%) |
| 10,000 | get_hit_single | 1 | 451,714 → 435,180 (-3.7%) | 538,456 → 288,527 (-46.4%) |
| 10,000 | put_new_single | 1 | 970,137 → 708,343 (-27.0%) | 1,131,381 → 721,164 (-36.3%) |
| 10,000 | put_existing_single | 1 | 761,877 → 701,504 (-7.9%) | 847,048 → 714,325 (-15.7%) |
| 10,000 | iter_full | 1 | 19,693,495 → 10,018,830 (-49.1%) | 19,978,393 → 10,429,361 (-47.8%) |
| 10,000 | keys_full | 1 | 12,065,276 → 6,931,120 (-42.6%) | 12,382,807 → 7,381,867 (-40.4%) |
| 10,000 | clear_all_bounded1024 | 10 | 1,928,476,046 → 974,280,206 (-49.5%) | 1,970,810,228 → 1,091,667,912 (-44.6%) |
| 100,000 | get_hit_single | 1 | 624,186 → 441,223 (-29.3%) | 711,134 → 294,570 (-58.6%) |
| 100,000 | put_new_single | 1 | 1,189,974 → 702,906 (-40.9%) | 1,034,704 → 715,727 (-30.8%) |
| 100,000 | put_existing_single | 1 | 957,941 → 717,352 (-25.1%) | 1,043,060 → 730,173 (-30.0%) |
| 100,000 | iter_full | 1 | 184,050,854 → 98,221,138 (-46.6%) | 186,176,014 → 101,430,981 (-45.5%) |
| 100,000 | keys_full | 1 | 111,500,515 → 67,427,060 (-39.5%) | 114,567,676 → 71,031,055 (-38.0%) |
| 100,000 | clear_all_bounded1024 | 98 | 25,076,030,377 → 11,523,631,156 (-54.0%) | 25,663,089,844 → 12,803,749,097 (-50.1%) |

## Representative operations across collections

Population is 100,000 entries, or 100,000 bytes for Cell/Blob. Values are body totals; the declared operation count/unit prevents interpreting a 32-key or byte operation as a single lookup.

| Collection | Case | Count / unit | Retained old → final | Stable old → final |
|---|---|---:|---:|---:|
| map | get_hit_single | 1 / entries | 624,186 → 441,223 (-29.3%) | 711,134 → 294,570 (-58.6%) |
| map | put_new_single | 1 / entries | 1,189,974 → 702,906 (-40.9%) | 1,034,704 → 715,727 (-30.8%) |
| set | contains-hit-32 | 32 / keys | 851,513 → 553,134 (-35.0%) | 987,172 → 1,055,380 (+6.9%) |
| set | insert-new-one | 1 / keys | 934,492 → 556,733 (-40.4%) | 780,463 → 569,872 (-27.0%) |
| deque | get_hit_single | 1 / entry | 268,713 → 267,146 (-0.6%) | 270,621 → 267,953 (-1.0%) |
| deque | push_back_single | 1 / entry | 352,030 → 349,721 (-0.7%) | 513,908 → 510,502 (-0.7%) |
| history-ring | get_hit_single | 1 / entry | 268,711 → 267,144 (-0.6%) | 270,619 → 267,951 (-1.0%) |
| history-ring | push_overwrite_single | 1 / entry | 352,169 → 349,860 (-0.7%) | 514,051 → 510,641 (-0.7%) |
| append-log | get_hit_single | 1 / entry | 268,733 → 267,166 (-0.6%) | 270,641 → 267,973 (-1.0%) |
| append-log | append_single | 1 / entry | 352,874 → 350,565 (-0.7%) | 514,756 → 511,346 (-0.7%) |
| node-store | get-single | 1 / call | 460,841 → 432,562 (-6.1%) | 547,576 → 286,459 (-47.7%) |
| node-store | insert-single | 1 / call | 1,236,486 → 938,724 (-24.1%) | 1,398,358 → 1,127,991 (-19.3%) |
| rtree | search-point-hit | 1 / call | 3,009,197 → 2,347,712 (-22.0%) | 3,114,410 → 2,531,866 (-18.7%) |
| rtree | insert-single | 1 / call | 1,564,732 → 1,236,252 (-21.0%) | 1,489,316 → 1,320,433 (-11.3%) |
| cell | get | 100,000 / byte | 1,430,051 → 1,428,109 (-0.1%) | 2,033,281 → 2,030,300 (-0.1%) |
| cell | set_same_size | 1 / call | 1,294,159 → 1,291,475 (-0.2%) | 1,376,112 → 1,372,504 (-0.3%) |
| blob | read_range_middle128 | 128 / byte | 198,649 → 196,332 (-1.2%) | 280,378 → 276,828 (-1.3%) |
| blob | append_chunk16000 | 16,000 / byte | 408,713 → 404,842 (-0.9%) | 734,106 → 727,402 (-0.9%) |

## All 38 regressions against the original baseline

This table lists every regressed full-suite row against the original `205256` baseline, including small changes. These are combined iteration deltas, not the cost of the final private-access change alone. NodeStore’s 10,000-entry insertion regression is `insert-single` in both placements.

| Collection / placement | Size | Operation | Messages | Original body | Final body | Additional body | Change |
|---|---:|---|---:|---:|---:|---:|---:|
| append-log / retained | 10,000 | populate | 20 | 57,942,777 | 58,030,860 | +88,083 | +0.2% |
| append-log / stable | 100,000 | get_hit_batch32 | 1 | 846,449 | 923,044 | +76,595 | +9.0% |
| deque / retained | 10,000 | populate | 20 | 56,459,366 | 56,547,449 | +88,083 | +0.2% |
| deque / stable | 100,000 | get_hit_batch32 | 1 | 845,499 | 922,094 | +76,595 | +9.1% |
| history-ring / retained | 10,000 | populate | 20 | 50,823,762 | 50,911,845 | +88,083 | +0.2% |
| history-ring / stable | 100,000 | get_hit_batch32 | 1 | 845,807 | 922,402 | +76,595 | +9.1% |
| map / retained | 10,000 | keys_range_rev_seek75_page32 | 1 | 508,279 | 530,546 | +22,267 | +4.4% |
| map / retained | 10,000 | read_keys_rev_seek75_page32 | 1 | 508,587 | 530,683 | +22,096 | +4.3% |
| node-store / stable | 100 | contains-batch | 1 | 580,693 | 642,167 | +61,474 | +10.6% |
| node-store / retained | 10,000 | contains-missing | 1 | 298,708 | 359,505 | +60,797 | +20.4% |
| node-store / retained | 10,000 | get-missing | 1 | 298,803 | 359,601 | +60,798 | +20.3% |
| node-store / retained | 10,000 | insert-single | 1 | 735,536 | 994,036 | +258,500 | +35.1% |
| node-store / stable | 10,000 | insert-single | 1 | 898,511 | 1,167,103 | +268,592 | +29.9% |
| node-store / retained | 10,000 | iter-from-after-last | 1 | 261,647 | 369,911 | +108,264 | +41.4% |
| node-store / retained | 10,000 | remove-missing | 1 | 348,335 | 379,170 | +30,835 | +8.9% |
| node-store / retained | 10,000 | remove-single | 1 | 1,177,520 | 1,421,753 | +244,233 | +20.7% |
| node-store / stable | 10,000 | remove-single | 1 | 1,351,697 | 1,537,855 | +186,158 | +13.8% |
| node-store / retained | 10,000 | scan-after-last | 1 | 260,465 | 368,965 | +108,500 | +41.7% |
| node-store / retained | 100,000 | remove-batch | 1 | 35,208,835 | 36,500,076 | +1,291,241 | +3.7% |
| node-store / retained | 100,000 | remove-single | 1 | 1,871,643 | 2,150,264 | +278,621 | +14.9% |
| node-store / stable | 100,000 | remove-single | 1 | 1,962,316 | 2,274,506 | +312,190 | +15.9% |
| rtree / stable | 10,000 | insert-batch | 1 | 4,078,601 | 4,137,944 | +59,343 | +1.5% |
| rtree / retained | 10,000 | remove-batch | 1 | 8,051,032 | 8,133,567 | +82,535 | +1.0% |
| set / stable | 100 | contains-hit-32 | 1 | 501,254 | 620,044 | +118,790 | +23.7% |
| set / stable | 100 | contains-miss-32 | 1 | 599,270 | 708,280 | +109,010 | +18.2% |
| set / stable | 100 | get-hit-32 | 1 | 499,883 | 619,411 | +119,528 | +23.9% |
| set / stable | 100 | get-miss-32 | 1 | 597,643 | 707,231 | +109,588 | +18.3% |
| set / stable | 100 | remove-miss-32 | 1 | 982,224 | 1,027,175 | +44,951 | +4.6% |
| set / stable | 100 | take-miss-32 | 1 | 981,658 | 1,027,353 | +45,695 | +4.7% |
| set / stable | 10,000 | contains-hit-32 | 1 | 765,113 | 930,438 | +165,325 | +21.6% |
| set / stable | 10,000 | get-hit-32 | 1 | 763,870 | 930,061 | +166,191 | +21.8% |
| set / retained | 10,000 | insert-new-one | 1 | 517,738 | 557,783 | +40,045 | +7.7% |
| set / retained | 10,000 | iter-reverse-prefix-32 | 1 | 424,102 | 512,843 | +88,741 | +20.9% |
| set / retained | 10,000 | last | 1 | 324,453 | 417,254 | +92,801 | +28.6% |
| set / retained | 10,000 | range-empty | 1 | 324,796 | 365,517 | +40,721 | +12.5% |
| set / retained | 10,000 | try-next-reverse-prefix-32 | 1 | 422,931 | 511,672 | +88,741 | +21.0% |
| set / stable | 100,000 | contains-hit-32 | 1 | 987,172 | 1,055,380 | +68,208 | +6.9% |
| set / stable | 100,000 | get-hit-32 | 1 | 986,057 | 1,055,003 | +68,946 | +7.0% |

## Memory after population

100,000 entries or Cell/Blob bytes. Values are old → final committed bytes. Allocated Store bytes and IC capacities are different, overlapping measures; do not sum them. No dirty-page, temporary peak or cycle measurements are claimed.

| Collection | Placement | Allocated Store bytes | Wasm capacity | Stable capacity |
|---|---|---:|---:|---:|
| map | retained | 6,890,496 → 7,108,864 | 24,248,320 → 24,444,928 | 65,536 → 65,536 |
| map | stable | 6,890,496 → 7,108,864 | 17,891,328 → 18,153,472 | 7,471,104 → 7,667,712 |
| set | retained | 4,767,744 → 4,746,240 | 22,151,168 → 22,347,776 | 65,536 → 65,536 |
| set | stable | 4,767,744 → 4,746,240 | 17,891,328 → 18,153,472 | 5,373,952 → 5,570,560 |
| deque | retained | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 65,536 → 65,536 |
| deque | stable | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 1,114,112 → 1,376,256 |
| history-ring | retained | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 65,536 → 65,536 |
| history-ring | stable | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 1,114,112 → 1,376,256 |
| append-log | retained | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 65,536 → 65,536 |
| append-log | stable | 966,400 → 966,400 | 17,891,328 → 18,153,472 | 1,114,112 → 1,376,256 |
| node-store | retained | 10,017,536 → 10,016,512 | 27,459,584 → 27,590,656 | 65,536 → 65,536 |
| node-store | stable | 10,017,536 → 10,016,512 | 17,891,328 → 18,153,472 | 10,682,368 → 10,813,440 |
| rtree | retained | 10,848,000 → 10,848,000 | 28,508,160 → 28,639,232 | 65,536 → 65,536 |
| rtree | stable | 10,848,000 → 10,848,000 | 17,891,328 → 18,153,472 | 11,730,944 → 11,862,016 |
| cell | retained | 281,344 → 281,344 | 17,891,328 → 18,153,472 | 65,536 → 65,536 |
| cell | stable | 281,344 → 281,344 | 17,891,328 → 18,153,472 | 1,114,112 → 1,376,256 |
| blob | retained | 136,448 → 136,448 | 17,891,328 → 18,153,472 | 65,536 → 65,536 |
| blob | stable | 136,448 → 136,448 | 17,891,328 → 18,153,472 | 1,114,112 → 1,376,256 |

## Evidence

[Full API report](bench-2026-10-16-234007.md); [API comparison CSV](../../artifacts/2026-10-16-compact-private-access/api-comparison.csv); [API provenance JSON](../../artifacts/2026-10-16-compact-private-access/api-comparison.json); [point comparison CSV](../../artifacts/2026-10-16-compact-private-access/points-comparison.csv); [point provenance JSON](../../artifacts/2026-10-16-compact-private-access/points-comparison.json). Source checksums, compiler inputs and artifact hashes remain with those frozen runs. This generator cross-checks every displayed/CSV median against the raw samples and requires the point and API Map artifact hashes to match.

Raw API runs: [baseline](../results/2026-10-16-205256-parallel/merged/api.json); [candidate](../results/2026-10-16-234007/merged/api.json). Point runs: [new-retained](../../artifacts/2026-10-16-compact-private-access/points-candidate/new-retained/results.json); [new-stable](../../artifacts/2026-10-16-compact-private-access/points-candidate/new-stable/results.json); [old-retained](../../artifacts/2026-10-16-compact-access/points-baseline-final/old-retained/results.json); [old-stable](../../artifacts/2026-10-16-compact-access/points-baseline-final/old-stable/results.json).

Upstream raw runs: [direct](../../artifacts/2026-10-16-upstream-map-points/measurements/upstream-direct/results.json); [managed](../../artifacts/2026-10-16-upstream-map-points/measurements/upstream-managed/results.json). Their embedded provenance records the wasm32 builds and source hashes.

Immediate checkpoint raw runs (point-only): [retained](../../artifacts/2026-10-16-compact-access-local-buddy-delete/points-candidate/new-retained/results.json) (`ea72e3354b7bf0b70e650121741f0ca8fbb112e7e70076bdb64c2b57d9117ff5`); [stable](../../artifacts/2026-10-16-compact-access-local-buddy-delete/points-candidate/new-stable/results.json) (`0d505792fb8ada4dff20e37788b108321de567c9225cc1325ec4402a6d433f72`). Their embedded provenance records source and artifact hashes; no matching full-suite artifact is assumed.

The regression section was expanded from the verified comparison CSV to include all 38 rows; measured inputs are unchanged. Generator SHA-256: `38e35debc5883e8da5628812b53d8d78c4c5555d67e959572b0b3336339a6666`. API CSV/JSON: `fcdf368fd23c296dc92d8c2073cc50096ef34d8edf0444611f1ad35754cc84e8` / `880d5d05361fbaae6c87a8693ef60ef081e7b09086021cb361fa01af5c68a9a4`. Point CSV/JSON: `c4e525eb8414c01f2cb7345bc97e409f8c195a9d1052e52a1f5a39af4de59c99` / `1d0e4de019fe7f93a411eac02750bc5248905901ad96518b3e0eb9fdfca778e3`.
