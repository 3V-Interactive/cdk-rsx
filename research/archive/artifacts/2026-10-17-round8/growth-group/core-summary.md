# Growth hints: core companion

All configurations use the same two Wasms. Negative changes mean fewer instructions.

Counters cover one ordinary root scope including finalization. These ascending, nonce-varied query workloads are a separate comparison from the shuffled ordinary benchmark suite.

| Placement / entries / operation | Default | 100k hint | 1m hint | 100k change | 1m change |
|---|---:|---:|---:|---:|---:|
| retained / 100 / lookup_hit | 94,449 | 94,449 | 94,449 | +0.00% | +0.00% |
| retained / 100 / lookup_miss | 94,429 | 94,429 | 94,429 | +0.00% | +0.00% |
| retained / 100 / put_new | 186,195 | 186,216 | 186,216 | +0.01% | +0.01% |
| retained / 100 / overwrite | 185,163 | 185,184 | 185,184 | +0.01% | +0.01% |
| retained / 100 / clear_step1024 | 476,027 | 475,806 | 475,806 | -0.05% | -0.05% |
| retained / 100 / put_directed_split | 654,489 | 655,558 | 655,558 | +0.16% | +0.16% |
| retained / 10,000 / lookup_hit | 255,361 | 255,361 | 255,361 | +0.00% | +0.00% |
| retained / 10,000 / lookup_miss | 255,433 | 255,433 | 255,433 | +0.00% | +0.00% |
| retained / 10,000 / put_new | 429,925 | 429,946 | 429,946 | +0.00% | +0.00% |
| retained / 10,000 / overwrite | 428,162 | 428,187 | 428,187 | +0.01% | +0.01% |
| retained / 10,000 / clear_step1024 | 7,155,310 | 7,708,128 | 7,708,128 | +7.73% | +7.73% |
| retained / 10,000 / put_directed_split | 929,957 | 940,734 | 940,734 | +1.16% | +1.16% |
| retained / 100,000 / lookup_hit | 336,005 | 336,005 | 336,005 | +0.00% | +0.00% |
| retained / 100,000 / lookup_miss | 256,261 | 256,261 | 256,261 | +0.00% | +0.00% |
| retained / 100,000 / put_new | 434,850 | 434,871 | 434,871 | +0.00% | +0.00% |
| retained / 100,000 / overwrite | 514,175 | 514,196 | 514,196 | +0.00% | +0.00% |
| retained / 100,000 / clear_step1024 | 2,467,008 | 3,329,201 | 3,329,201 | +34.95% | +34.95% |
| retained / 100,000 / put_directed_split | 895,855 | 1,069,605 | 1,069,605 | +19.39% | +19.39% |
| stable / 100 / lookup_hit | 179,140 | 179,140 | 179,140 | +0.00% | +0.00% |
| stable / 100 / lookup_miss | 179,120 | 179,120 | 179,120 | +0.00% | +0.00% |
| stable / 100 / put_new | 350,935 | 350,956 | 350,956 | +0.01% | +0.01% |
| stable / 100 / overwrite | 349,903 | 349,924 | 349,924 | +0.01% | +0.01% |
| stable / 100 / clear_step1024 | 473,858 | 473,637 | 473,637 | -0.05% | -0.05% |
| stable / 100 / put_directed_split | 806,469 | 807,218 | 807,218 | +0.09% | +0.09% |
| stable / 10,000 / lookup_hit | 181,794 | 181,794 | 181,794 | +0.00% | +0.00% |
| stable / 10,000 / lookup_miss | 181,866 | 181,866 | 181,866 | +0.00% | +0.00% |
| stable / 10,000 / put_new | 436,407 | 436,428 | 436,428 | +0.00% | +0.00% |
| stable / 10,000 / overwrite | 434,644 | 434,669 | 434,669 | +0.01% | +0.01% |
| stable / 10,000 / clear_step1024 | 7,398,524 | 7,672,593 | 7,672,593 | +3.70% | +3.70% |
| stable / 10,000 / put_directed_split | 926,105 | 928,849 | 928,849 | +0.30% | +0.30% |
| stable / 100,000 / lookup_hit | 182,438 | 182,438 | 182,438 | +0.00% | +0.00% |
| stable / 100,000 / lookup_miss | 182,694 | 182,694 | 182,694 | +0.00% | +0.00% |
| stable / 100,000 / put_new | 441,332 | 441,353 | 441,353 | +0.00% | +0.00% |
| stable / 100,000 / overwrite | 440,657 | 440,678 | 440,678 | +0.00% | +0.00% |
| stable / 100,000 / clear_step1024 | 2,482,283 | 3,329,459 | 3,329,459 | +34.13% | +34.13% |
| stable / 100,000 / put_directed_split | 898,187 | 1,060,628 | 1,060,628 | +18.09% | +18.09% |

Memory is committed state for all ten attached maps, including inactive empty siblings. Pool and group reserve columns can overlap in this candidate; they are not added. Wasm/stable capacities are IC backing capacities, not peak execution memory.

| Placement / scenario / entries / hint | Allocated bytes | Pool reserve | Group reserve | Wasm capacity | Stable capacity |
|---|---:|---:|---:|---:|---:|
| retained / ordinary / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / none | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / none | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / none | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / none | 250,624 | 225,280 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / none | 2,876,160 | 2,850,816 | 0 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / none | 6,320,896 | 6,295,552 | 0 | 24,444,928 | 65,536 |
| retained / directed / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / directed / 100 / none | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / directed / 10,000 / none | 3,605,248 | 3,579,904 | 0 | 21,299,200 | 65,536 |
| retained / directed / 100,000 / none | 3,605,248 | 3,579,904 | 0 | 21,299,200 | 65,536 |
| retained / interleaved / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 1 / none | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100 / none | 32,256 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100,000 / none | 27,231,744 | 27,197,440 | 0 | 44,367,872 | 65,536 |
| retained / ordinary / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / 100k | 250,880 | 225,280 | 212,992 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 100k | 2,876,416 | 2,850,816 | 2,834,432 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 100k | 6,321,152 | 6,295,552 | 6,307,840 | 24,444,928 | 65,536 |
| retained / directed / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / directed / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / directed / 10,000 / 100k | 3,605,504 | 3,579,904 | 3,620,864 | 21,299,200 | 65,536 |
| retained / directed / 100,000 / 100k | 3,605,504 | 3,579,904 | 3,620,864 | 21,299,200 | 65,536 |
| retained / interleaved / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100 / 100k | 32,256 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100,000 / 100k | 27,233,792 | 27,197,440 | 27,394,048 | 45,416,448 | 65,536 |
| retained / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / 1m | 250,880 | 225,280 | 212,992 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 1m | 2,876,416 | 2,850,816 | 2,834,432 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 1m | 6,321,152 | 6,295,552 | 6,307,840 | 24,444,928 | 65,536 |
| retained / directed / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / directed / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / directed / 10,000 / 1m | 3,605,504 | 3,579,904 | 3,620,864 | 21,299,200 | 65,536 |
| retained / directed / 100,000 / 1m | 3,605,504 | 3,579,904 | 3,620,864 | 21,299,200 | 65,536 |
| retained / interleaved / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100 / 1m | 32,256 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100,000 / 1m | 27,233,792 | 27,197,440 | 27,394,048 | 45,416,448 | 65,536 |
| stable / ordinary / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / none | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / none | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / none | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / none | 250,624 | 225,280 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / none | 2,876,160 | 2,850,816 | 0 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / none | 6,320,896 | 6,295,552 | 0 | 18,153,472 | 7,667,712 |
| stable / directed / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 100 / none | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 10,000 / none | 3,605,248 | 3,579,904 | 0 | 18,153,472 | 4,521,984 |
| stable / directed / 100,000 / none | 3,605,248 | 3,579,904 | 0 | 18,153,472 | 4,521,984 |
| stable / interleaved / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 1 / none | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100 / none | 32,256 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100,000 / none | 27,231,744 | 27,197,440 | 0 | 18,153,472 | 27,590,656 |
| stable / ordinary / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / 100k | 250,880 | 225,280 | 212,992 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 100k | 2,876,416 | 2,850,816 | 2,834,432 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 100k | 6,321,152 | 6,295,552 | 6,307,840 | 18,153,472 | 7,667,712 |
| stable / directed / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 10,000 / 100k | 3,605,504 | 3,579,904 | 3,620,864 | 18,153,472 | 4,521,984 |
| stable / directed / 100,000 / 100k | 3,605,504 | 3,579,904 | 3,620,864 | 18,153,472 | 4,521,984 |
| stable / interleaved / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100 / 100k | 32,256 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100,000 / 100k | 27,233,792 | 27,197,440 | 27,394,048 | 18,153,472 | 28,639,232 |
| stable / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / 1m | 250,880 | 225,280 | 212,992 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 1m | 2,876,416 | 2,850,816 | 2,834,432 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 1m | 6,321,152 | 6,295,552 | 6,307,840 | 18,153,472 | 7,667,712 |
| stable / directed / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 10,000 / 1m | 3,605,504 | 3,579,904 | 3,620,864 | 18,153,472 | 4,521,984 |
| stable / directed / 100,000 / 1m | 3,605,504 | 3,579,904 | 3,620,864 | 18,153,472 | 4,521,984 |
| stable / interleaved / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100 / 1m | 32,256 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100,000 / 1m | 27,233,792 | 27,197,440 | 27,394,048 | 18,153,472 | 28,639,232 |

| Placement / scenario / entries / hint | Cumulative population instructions |
|---|---:|
| retained / ordinary / 100 / none | 2,097,216 |
| retained / ordinary / 10,000 / none | 224,319,441 |
| retained / ordinary / 100,000 / none | 2,201,865,653 |
| retained / directed / 100 / none | 1,901,554 |
| retained / directed / 10,000 / none | 237,119,195 |
| retained / directed / 100,000 / none | 2,141,484,743 |
| retained / interleaved / 100 / none | 1,931,113 |
| retained / interleaved / 100,000 / none | 2,970,632,916 |
| retained / ordinary / 100 / 100k | 2,101,803 |
| retained / ordinary / 10,000 / 100k | 226,318,548 |
| retained / ordinary / 100,000 / 100k | 2,207,516,608 |
| retained / directed / 100 / 100k | 1,911,952 |
| retained / directed / 10,000 / 100k | 238,666,170 |
| retained / directed / 100,000 / 100k | 2,144,386,326 |
| retained / interleaved / 100 / 100k | 1,931,114 |
| retained / interleaved / 100,000 / 100k | 3,053,442,937 |
| retained / ordinary / 100 / 1m | 2,101,803 |
| retained / ordinary / 10,000 / 1m | 226,318,548 |
| retained / ordinary / 100,000 / 1m | 2,207,516,608 |
| retained / directed / 100 / 1m | 1,911,952 |
| retained / directed / 10,000 / 1m | 238,666,170 |
| retained / directed / 100,000 / 1m | 2,144,386,326 |
| retained / interleaved / 100 / 1m | 1,931,114 |
| retained / interleaved / 100,000 / 1m | 3,053,442,937 |
| stable / ordinary / 100 / none | 2,366,170 |
| stable / ordinary / 10,000 / none | 246,683,761 |
| stable / ordinary / 100,000 / none | 2,517,908,078 |
| stable / directed / 100 / none | 2,011,190 |
| stable / directed / 10,000 / none | 258,355,889 |
| stable / directed / 100,000 / none | 2,456,426,049 |
| stable / interleaved / 100 / none | 2,312,194 |
| stable / interleaved / 100,000 / none | 3,191,431,155 |
| stable / ordinary / 100 / 100k | 2,370,437 |
| stable / ordinary / 10,000 / 100k | 248,315,621 |
| stable / ordinary / 100,000 / 100k | 2,524,680,218 |
| stable / directed / 100 / 100k | 2,021,508 |
| stable / directed / 10,000 / 100k | 260,155,611 |
| stable / directed / 100,000 / 100k | 2,463,330,939 |
| stable / interleaved / 100 / 100k | 2,312,195 |
| stable / interleaved / 100,000 / 100k | 3,290,286,453 |
| stable / ordinary / 100 / 1m | 2,370,437 |
| stable / ordinary / 10,000 / 1m | 248,315,621 |
| stable / ordinary / 100,000 / 1m | 2,524,680,218 |
| stable / directed / 100 / 1m | 2,021,508 |
| stable / directed / 10,000 / 1m | 260,155,611 |
| stable / directed / 100,000 / 1m | 2,463,330,939 |
| stable / interleaved / 100 / 1m | 2,312,195 |
| stable / interleaved / 100,000 / 1m | 3,290,286,453 |

Interleaving uses eight maps and 100,000 total records (12,500 each). Point samples remain separate per map in JSON; get32 is the median of three calls.

| Placement / hint | Population instructions | get32 instructions |
|---|---:|---:|
| retained / none | 2,970,632,916 | 1,916,503 |
| retained / 100k | 3,053,442,937 | 3,515,845 |
| retained / 1m | 3,053,442,937 | 3,515,845 |
| stable / none | 3,191,431,155 | 668,957 |
| stable / 100k | 3,290,286,453 | 669,946 |
| stable / 1m | 3,290,286,453 | 669,946 |

Verified 324 core timing observations and 66 interleaved observations.
Empty, one-entry and 100-entry allocations/capacities match across estimates. Lifecycle receipts distinguish exact stable-image rollback from retained logical values, counters and capacities. KEEP reopens the same compiled contract; it is not a typed conversion or historical-format migration.
