# Store and collection optimization comparison

> **Experimental candidate, not the accepted final layout.** Point operations improve, but the complete API matrix exposes material Map/Set deletion and other allocation/free regressions. These measurements are preserved while the implementation is corrected.

The full suite has **1,630 improved, 374 regressed and 0 unchanged rows** out of 2,004; 6,012 verified samples, three trials per row. These counts weight every case equally and are not an aggregate application speedup.

Instructions are measured method-body intervals: body includes root admission/finalization; inner includes service and collection work. Candid, host snapshots and verification are excluded. These are not whole IC-call totals. Multi-message cases sum their bounded calls; batch 32 is one call containing 32 operations.

## Persisted 100,000-entry Map

The point fixture restores one fully verified spaced-key map before every measured update. Medians cover eight hit/insert positions and four misses; the separately labeled key 651 historical split candidate is excluded from those distributions. A candidate label does not assert the current tree shape.

| Placement | Case | Old body / inner | Final body / inner | Body change |
|---|---|---:|---:|---:|
| retained | Hit median | 664,611.5 / 570,925.5 | 370,081.5 / 277,940.5 | -44.3% |
| retained | Miss median | 656,970.5 / 563,284.5 | 364,623 / 272,482 | -44.5% |
| retained | One-insert median | 1,039,549.5 / 942,085.5 | 605,883 / 510,706 | -41.7% |
| retained | Tail insert | 1,104,904 / 1,007,440 | 641,960 / 546,783 | -41.9% |
| retained | Historical split candidate | 1,675,532 / 1,578,068 | 1,117,617 / 1,022,440 | -33.3% |
| retained | Batch 32 neighbor total | 6,595,507 / 6,497,348 | 3,733,920 / 3,638,754 | -43.4% |
| retained | Batch 32 scatter total | 15,304,900 / 15,199,792 | 12,182,927 / 12,081,910 | -20.4% |
| retained | Batch 32 append total | 5,886,256 / 5,788,803 | 3,467,989 / 3,372,823 | -41.1% |
| stable | Hit median | 706,449.5 / 612,434.5 | 463,196.5 / 370,597.5 | -34.4% |
| stable | Miss median | 624,026.5 / 530,011.5 | 458,151 / 365,552 | -26.6% |
| stable | One-insert median | 1,034,049 / 936,218 | 698,218 / 602,831 | -32.5% |
| stable | Tail insert | 1,029,239 / 931,408 | 734,295 / 638,908 | -28.7% |
| stable | Historical split candidate | 1,756,674 / 1,658,843 | 1,291,622 / 1,196,235 | -26.5% |
| stable | Batch 32 neighbor total | 6,914,622 / 6,816,096 | 4,255,583 / 4,160,207 | -38.5% |
| stable | Batch 32 scatter total | 15,616,428 / 15,511,199 | 12,606,873 / 12,505,646 | -19.3% |
| stable | Batch 32 append total | 5,967,056 / 5,869,225 | 3,985,327 / 3,889,951 | -33.2% |

Net committed allocation changes for tail / historical split-candidate inserts (blocks, bytes): retained tail: 0/0 → 0/0, candidate: 2/1,280 → 2/1,536; stable tail: 0/0 → 0/0, candidate: 2/1,280 → 2/1,536. Net counters do not measure allocation/free traffic.

## Upstream stable-structures reference

| Implementation | Target / placement | Hit body median | Miss body median | One-insert body median |
|---|---|---:|---:|---:|
| Final RSX retained | wasm64 / retained | 370,081.5 | 364,623 | 605,883 |
| Final RSX stable | wasm64 / stable | 463,196.5 | 458,151 | 698,218 |
| Upstream direct | wasm32 / stable | 467,497 | 506,283 | 721,299.5 |
| Upstream managed | wasm32 / stable | 474,822 | 513,460 | 732,455.5 |

All 52 logical requests and their returned values/checksums, inserted-key/neighbor checks and population lengths match across the three-trial fixtures, on the same PocketIC binary and key trace. The runners and implementations differ: upstream uses a thread-local BTreeMap, directly on stable memory or through MemoryManager; RSX includes rooted module access, ownership and lifetime machinery. Wasm32 versus wasm64 and these different guarantees prevent attributing a gap solely to the tree algorithm. Upstream is a measured reference, not a drop-in equivalent.

## Map API across sizes

This API fixture has its own fixed probe keys; its single-key rows differ from the preceding multi-position distributions. Values are body totals: old → final (change).

| Entries | Case | Messages | Retained | Stable |
|---:|---|---:|---:|---:|
| 100 | get_hit_single | 1 | 120,230 → 116,518 (-3.1%) | 206,194 → 206,066 (-0.1%) |
| 100 | put_new_single | 1 | 255,283 → 388,941 (+52.4%) | 419,986 → 396,922 (-5.5%) |
| 100 | put_existing_single | 1 | 248,302 → 223,407 (-10.0%) | 414,161 → 392,652 (-5.2%) |
| 100 | iter_full | 1 | 265,260 → 340,934 (+28.5%) | 353,357 → 348,069 (-1.5%) |
| 100 | keys_full | 1 | 198,819 → 189,560 (-4.7%) | 287,920 → 281,672 (-2.2%) |
| 100 | clear_all_bounded1024 | 1 | 10,372,043 → 8,511,416 (-17.9%) | 10,753,249 → 9,289,737 (-13.6%) |
| 10,000 | get_hit_single | 1 | 451,714 → 366,046 (-19.0%) | 538,456 → 458,927 (-14.8%) |
| 10,000 | put_new_single | 1 | 970,137 → 558,391 (-42.4%) | 1,131,381 → 651,194 (-42.4%) |
| 10,000 | put_existing_single | 1 | 761,877 → 551,553 (-27.6%) | 847,048 → 644,356 (-23.9%) |
| 10,000 | iter_full | 1 | 19,693,495 → 19,457,962 (-1.2%) | 19,978,393 → 19,736,928 (-1.2%) |
| 10,000 | keys_full | 1 | 12,065,276 → 11,842,086 (-1.8%) | 12,382,807 → 12,221,595 (-1.3%) |
| 10,000 | clear_all_bounded1024 | 10 | 1,928,476,046 → 2,510,769,630 (+30.2%) | 1,970,810,228 → 2,670,135,685 (+35.5%) |
| 100,000 | get_hit_single | 1 | 624,186 → 372,147 (-40.4%) | 711,134 → 465,028 (-34.6%) |
| 100,000 | put_new_single | 1 | 1,189,974 → 872,404 (-26.7%) | 1,034,704 → 885,207 (-14.4%) |
| 100,000 | put_existing_single | 1 | 957,941 → 567,374 (-40.8%) | 1,043,060 → 660,177 (-36.7%) |
| 100,000 | iter_full | 1 | 184,050,854 → 180,332,395 (-2.0%) | 186,176,014 → 182,130,411 (-2.2%) |
| 100,000 | keys_full | 1 | 111,500,515 → 108,842,242 (-2.4%) | 114,567,676 → 111,751,585 (-2.5%) |
| 100,000 | clear_all_bounded1024 | 98 | 25,076,030,377 → 31,455,054,660 (+25.4%) | 25,663,089,844 → 33,224,198,221 (+29.5%) |

## Representative operations across collections

Population is 100,000 entries, or 100,000 bytes for Cell/Blob. Values are body totals; the declared operation count/unit prevents interpreting a 32-key or byte operation as a single lookup.

| Collection | Case | Count / unit | Retained old → final | Stable old → final |
|---|---|---:|---:|---:|
| map | get_hit_single | 1 / entries | 624,186 → 372,147 (-40.4%) | 711,134 → 465,028 (-34.6%) |
| map | put_new_single | 1 / entries | 1,189,974 → 872,404 (-26.7%) | 1,034,704 → 885,207 (-14.4%) |
| set | contains-hit-32 | 32 / keys | 851,513 → 624,842 (-26.6%) | 987,172 → 1,047,050 (+6.1%) |
| set | insert-new-one | 1 / keys | 934,492 → 564,227 (-39.6%) | 780,463 → 657,056 (-15.8%) |
| deque | get_hit_single | 1 / entry | 268,713 → 347,146 (+29.2%) | 270,621 → 267,953 (-1.0%) |
| deque | push_back_single | 1 / entry | 352,030 → 349,721 (-0.7%) | 513,908 → 510,502 (-0.7%) |
| history-ring | get_hit_single | 1 / entry | 268,711 → 347,144 (+29.2%) | 270,619 → 267,951 (-1.0%) |
| history-ring | push_overwrite_single | 1 / entry | 352,169 → 349,860 (-0.7%) | 514,051 → 510,641 (-0.7%) |
| append-log | get_hit_single | 1 / entry | 268,733 → 347,166 (+29.2%) | 270,641 → 267,973 (-1.0%) |
| append-log | append_single | 1 / entry | 352,874 → 350,565 (-0.7%) | 514,756 → 511,346 (-0.7%) |
| node-store | get-single | 1 / call | 460,841 → 442,973 (-3.9%) | 547,576 → 536,026 (-2.1%) |
| node-store | insert-single | 1 / call | 1,236,486 → 978,587 (-20.9%) | 1,398,358 → 1,152,834 (-17.6%) |
| rtree | search-point-hit | 1 / call | 3,009,197 → 2,267,712 (-24.6%) | 3,114,410 → 2,531,866 (-18.7%) |
| rtree | insert-single | 1 / call | 1,564,732 → 1,236,252 (-21.0%) | 1,489,316 → 1,320,433 (-11.3%) |
| cell | get | 100,000 / byte | 1,430,051 → 1,508,109 (+5.5%) | 2,033,281 → 2,110,300 (+3.8%) |
| cell | set_same_size | 1 / call | 1,294,159 → 1,451,475 (+12.2%) | 1,376,112 → 1,532,504 (+11.4%) |
| blob | read_range_middle128 | 128 / byte | 198,649 → 196,332 (-1.2%) | 280,378 → 276,828 (-1.3%) |
| blob | append_chunk16000 | 16,000 / byte | 408,713 → 724,830 (+77.3%) | 734,106 → 887,336 (+20.9%) |

## Regressions

Material rows below have either ≥5% and ≥10,000 additional body instructions, or ≥1,000,000 additional instructions. Selection combines the five largest absolute and five largest percentage regressions, without counting a row twice. All remaining cases are in the full report.

| Collection / placement | Size | Case | Messages | Old body | Final body | Change |
|---|---:|---|---:|---:|---:|---:|
| set / stable | 100,000 | clear-full-bounded | 98 | 21,355,528,363 | 31,192,417,799 | +46.1% |
| set / retained | 100,000 | clear-full-bounded | 98 | 20,737,319,909 | 29,400,610,409 | +41.8% |
| map / stable | 100,000 | clear_all_bounded1024 | 98 | 25,663,089,844 | 33,224,198,221 | +29.5% |
| map / retained | 100,000 | clear_all_bounded1024 | 98 | 25,076,030,377 | 31,455,054,660 | +25.4% |
| set / stable | 100,000 | retain-even-full-bounded | 98 | 13,671,200,129 | 18,983,383,562 | +38.9% |
| cell / retained | 10,000 | set_empty | 1 | 198,993 | 515,466 | +159.0% |
| cell / stable | 10,000 | set_empty | 1 | 360,734 | 675,798 | +87.3% |
| set / stable | 100,000 | remove-present-32 | 1 | 7,288,880 | 13,514,277 | +85.4% |
| set / stable | 100,000 | take-present-32 | 1 | 7,292,346 | 13,517,711 | +85.4% |
| set / stable | 100,000 | pop-first-32 | 1 | 7,421,989 | 13,538,120 | +82.4% |

## Memory after population

100,000 entries or Cell/Blob bytes. Values are old → final committed bytes. Allocated Store bytes and IC capacities are different, overlapping measures; do not sum them. No dirty-page, temporary peak or cycle measurements are claimed.

| Collection | Placement | Allocated Store bytes | Wasm capacity | Stable capacity |
|---|---|---:|---:|---:|
| map | retained | 6,890,496 → 7,108,864 | 24,248,320 → 24,707,072 | 65,536 → 65,536 |
| map | stable | 6,890,496 → 7,108,864 | 17,891,328 → 18,415,616 | 7,471,104 → 7,929,856 |
| set | retained | 4,767,744 → 4,746,240 | 22,151,168 → 22,609,920 | 65,536 → 65,536 |
| set | stable | 4,767,744 → 4,746,240 | 17,891,328 → 18,415,616 | 5,373,952 → 5,832,704 |
| deque | retained | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 65,536 → 65,536 |
| deque | stable | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 1,114,112 → 1,638,400 |
| history-ring | retained | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 65,536 → 65,536 |
| history-ring | stable | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 1,114,112 → 1,638,400 |
| append-log | retained | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 65,536 → 65,536 |
| append-log | stable | 966,400 → 966,400 | 17,891,328 → 18,415,616 | 1,114,112 → 1,638,400 |
| node-store | retained | 10,017,536 → 10,016,512 | 27,459,584 → 27,852,800 | 65,536 → 65,536 |
| node-store | stable | 10,017,536 → 10,016,512 | 17,891,328 → 18,415,616 | 10,682,368 → 11,075,584 |
| rtree | retained | 10,848,000 → 10,848,000 | 28,508,160 → 28,901,376 | 65,536 → 65,536 |
| rtree | stable | 10,848,000 → 10,848,000 | 17,891,328 → 18,415,616 | 11,730,944 → 12,124,160 |
| cell | retained | 281,344 → 281,344 | 17,891,328 → 18,415,616 | 65,536 → 65,536 |
| cell | stable | 281,344 → 281,344 | 17,891,328 → 18,415,616 | 1,114,112 → 1,638,400 |
| blob | retained | 136,448 → 136,448 | 17,891,328 → 18,415,616 | 65,536 → 65,536 |
| blob | stable | 136,448 → 136,448 | 17,891,328 → 18,415,616 | 1,114,112 → 1,638,400 |

## Evidence

[Full API report](bench-2026-10-16-230515.md); [API comparison CSV](../../artifacts/2026-10-16-compact-access-final/api-comparison.csv); [API provenance JSON](../../artifacts/2026-10-16-compact-access-final/api-comparison.json); [point comparison CSV](../../artifacts/2026-10-16-compact-access-final/points-comparison.csv); [point provenance JSON](../../artifacts/2026-10-16-compact-access-final/points-comparison.json). Source checksums, compiler inputs and artifact hashes remain with those frozen runs. This generator cross-checks every displayed/CSV median against the raw samples and requires the point and API Map artifact hashes to match.

Raw API runs: [baseline](../results/2026-10-16-205256-parallel/merged/api.json); [candidate](../results/2026-10-16-230515/merged/api.json). Point runs: [new-retained](../../artifacts/2026-10-16-compact-access-final/points-candidate/new-retained/results.json); [new-stable](../../artifacts/2026-10-16-compact-access-final/points-candidate/new-stable/results.json); [old-retained](../../artifacts/2026-10-16-compact-access/points-baseline-final/old-retained/results.json); [old-stable](../../artifacts/2026-10-16-compact-access/points-baseline-final/old-stable/results.json).

Upstream raw runs: [direct](../../artifacts/2026-10-16-upstream-map-points/measurements/upstream-direct/results.json); [managed](../../artifacts/2026-10-16-upstream-map-points/measurements/upstream-managed/results.json). Their embedded provenance records the wasm32 builds and source hashes.

Generator SHA-256: `22533b91bd468048c3762a3be549b2804e0ac8a1658b12cc6221ea4a93b0a9d6`. API CSV/JSON: `b17e6d5a2645331f0fa330c222d1c1c7a5c4823d61a818bb26fc4c7231918d35` / `8a29cb0b102ed717b2476249bd9a63bbd04ec61f016c1d9d00b489ef27f291be`. Point CSV/JSON: `286739f1efdba5fe1747c0c5b5b724f2e03faf1ddb6fd6435fcb499787003d8b` / `4cce399508fb05344254a726c86b4ea5f002716c6e6b3a11157f95ca32d25741`.
