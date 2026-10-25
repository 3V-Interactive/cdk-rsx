# Growth hints: core companion

All configurations use the same two Wasms. Negative changes mean fewer instructions.

Counters cover one ordinary root scope including finalization. These ascending, nonce-varied query workloads are a separate comparison from the shuffled ordinary benchmark suite.

| Placement / entries / operation | Default | 100k hint | 1m hint | 100k change | 1m change |
|---|---:|---:|---:|---:|---:|
| retained / 100 / lookup_hit | 94,449 | 94,449 | 94,449 | +0.00% | +0.00% |
| retained / 100 / lookup_miss | 94,429 | 94,429 | 94,429 | +0.00% | +0.00% |
| retained / 100 / put_new | 186,201 | 186,222 | 186,222 | +0.01% | +0.01% |
| retained / 100 / overwrite | 185,169 | 185,190 | 185,190 | +0.01% | +0.01% |
| retained / 100 / clear_step1024 | 476,068 | 475,847 | 475,847 | -0.05% | -0.05% |
| retained / 100 / put_directed_split | 654,515 | 655,512 | 655,512 | +0.15% | +0.15% |
| retained / 10,000 / lookup_hit | 255,361 | 255,361 | 255,361 | +0.00% | +0.00% |
| retained / 10,000 / lookup_miss | 255,433 | 255,433 | 255,433 | +0.00% | +0.00% |
| retained / 10,000 / put_new | 429,931 | 429,952 | 429,952 | +0.00% | +0.00% |
| retained / 10,000 / overwrite | 428,168 | 428,193 | 428,193 | +0.01% | +0.01% |
| retained / 10,000 / clear_step1024 | 7,155,746 | 7,364,746 | 7,364,746 | +2.92% | +2.92% |
| retained / 10,000 / put_directed_split | 929,983 | 929,908 | 929,908 | -0.01% | -0.01% |
| retained / 100,000 / lookup_hit | 336,005 | 336,005 | 336,005 | +0.00% | +0.00% |
| retained / 100,000 / lookup_miss | 256,261 | 256,261 | 256,261 | +0.00% | +0.00% |
| retained / 100,000 / put_new | 434,856 | 434,877 | 434,877 | +0.00% | +0.00% |
| retained / 100,000 / overwrite | 514,181 | 514,202 | 514,202 | +0.00% | +0.00% |
| retained / 100,000 / clear_step1024 | 2,467,084 | 2,791,751 | 2,791,751 | +13.16% | +13.16% |
| retained / 100,000 / put_directed_split | 895,892 | 1,061,503 | 1,061,503 | +18.49% | +18.49% |
| stable / 100 / lookup_hit | 179,140 | 179,140 | 179,140 | +0.00% | +0.00% |
| stable / 100 / lookup_miss | 179,120 | 179,120 | 179,120 | +0.00% | +0.00% |
| stable / 100 / put_new | 350,941 | 350,962 | 350,962 | +0.01% | +0.01% |
| stable / 100 / overwrite | 349,909 | 349,930 | 349,930 | +0.01% | +0.01% |
| stable / 100 / clear_step1024 | 473,899 | 473,678 | 473,678 | -0.05% | -0.05% |
| stable / 100 / put_directed_split | 806,495 | 807,160 | 807,160 | +0.08% | +0.08% |
| stable / 10,000 / lookup_hit | 181,794 | 181,794 | 181,794 | +0.00% | +0.00% |
| stable / 10,000 / lookup_miss | 181,866 | 181,866 | 181,866 | +0.00% | +0.00% |
| stable / 10,000 / put_new | 436,413 | 436,434 | 436,434 | +0.00% | +0.00% |
| stable / 10,000 / overwrite | 434,650 | 434,675 | 434,675 | +0.01% | +0.01% |
| stable / 10,000 / clear_step1024 | 7,398,960 | 7,427,466 | 7,427,466 | +0.39% | +0.39% |
| stable / 10,000 / put_directed_split | 926,131 | 920,587 | 920,587 | -0.60% | -0.60% |
| stable / 100,000 / lookup_hit | 182,438 | 182,438 | 182,438 | +0.00% | +0.00% |
| stable / 100,000 / lookup_miss | 182,694 | 182,694 | 182,694 | +0.00% | +0.00% |
| stable / 100,000 / put_new | 441,338 | 441,359 | 441,359 | +0.00% | +0.00% |
| stable / 100,000 / overwrite | 440,663 | 440,684 | 440,684 | +0.00% | +0.00% |
| stable / 100,000 / clear_step1024 | 2,482,359 | 2,648,528 | 2,648,528 | +6.69% | +6.69% |
| stable / 100,000 / put_directed_split | 898,224 | 1,054,449 | 1,054,449 | +17.39% | +17.39% |

Memory is committed state for all ten attached maps, including inactive empty siblings. Pool reserve includes materialized slabs and spare fragments exactly once; group reserve is zero. Wasm/stable capacities are IC backing capacities, not peak execution memory.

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
| retained / ordinary / 4,097 / 100k | 250,624 | 229,376 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 100k | 2,876,160 | 2,850,816 | 0 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 100k | 6,320,896 | 6,324,224 | 0 | 24,444,928 | 65,536 |
| retained / directed / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / directed / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / directed / 10,000 / 100k | 3,605,248 | 3,637,248 | 0 | 21,299,200 | 65,536 |
| retained / directed / 100,000 / 100k | 3,605,248 | 3,637,248 | 0 | 21,299,200 | 65,536 |
| retained / interleaved / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100 / 100k | 32,256 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100,000 / 100k | 27,231,744 | 27,525,120 | 0 | 45,416,448 | 65,536 |
| retained / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / 1m | 250,624 | 229,376 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 1m | 2,876,160 | 2,850,816 | 0 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 1m | 6,320,896 | 6,324,224 | 0 | 24,444,928 | 65,536 |
| retained / directed / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / directed / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / directed / 10,000 / 1m | 3,605,248 | 3,637,248 | 0 | 21,299,200 | 65,536 |
| retained / directed / 100,000 / 1m | 3,605,248 | 3,637,248 | 0 | 21,299,200 | 65,536 |
| retained / interleaved / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100 / 1m | 32,256 | 0 | 0 | 18,153,472 | 65,536 |
| retained / interleaved / 100,000 / 1m | 27,231,744 | 27,525,120 | 0 | 45,416,448 | 65,536 |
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
| stable / ordinary / 4,097 / 100k | 250,624 | 229,376 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 100k | 2,876,160 | 2,850,816 | 0 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 100k | 6,320,896 | 6,324,224 | 0 | 18,153,472 | 7,667,712 |
| stable / directed / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 10,000 / 100k | 3,605,248 | 3,637,248 | 0 | 18,153,472 | 4,521,984 |
| stable / directed / 100,000 / 100k | 3,605,248 | 3,637,248 | 0 | 18,153,472 | 4,521,984 |
| stable / interleaved / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100 / 100k | 32,256 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100,000 / 100k | 27,231,744 | 27,525,120 | 0 | 18,153,472 | 28,639,232 |
| stable / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / 1m | 250,624 | 229,376 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 1m | 2,876,160 | 2,850,816 | 0 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 1m | 6,320,896 | 6,324,224 | 0 | 18,153,472 | 7,667,712 |
| stable / directed / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / directed / 10,000 / 1m | 3,605,248 | 3,637,248 | 0 | 18,153,472 | 4,521,984 |
| stable / directed / 100,000 / 1m | 3,605,248 | 3,637,248 | 0 | 18,153,472 | 4,521,984 |
| stable / interleaved / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100 / 1m | 32,256 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / interleaved / 100,000 / 1m | 27,231,744 | 27,525,120 | 0 | 18,153,472 | 28,639,232 |

| Placement / scenario / entries / hint | Cumulative population instructions |
|---|---:|
| retained / ordinary / 100 / none | 2,097,248 |
| retained / ordinary / 10,000 / none | 224,312,077 |
| retained / ordinary / 100,000 / none | 2,201,850,258 |
| retained / directed / 100 / none | 1,901,580 |
| retained / directed / 10,000 / none | 237,109,861 |
| retained / directed / 100,000 / none | 2,141,475,541 |
| retained / interleaved / 100 / none | 1,931,125 |
| retained / interleaved / 100,000 / none | 2,970,569,766 |
| retained / ordinary / 100 / 100k | 2,101,763 |
| retained / ordinary / 10,000 / 100k | 224,402,451 |
| retained / ordinary / 100,000 / 100k | 2,203,287,845 |
| retained / directed / 100 / 100k | 1,911,906 |
| retained / directed / 10,000 / 100k | 236,259,981 |
| retained / directed / 100,000 / 100k | 2,141,980,269 |
| retained / interleaved / 100 / 100k | 1,931,126 |
| retained / interleaved / 100,000 / 100k | 3,035,146,131 |
| retained / ordinary / 100 / 1m | 2,101,763 |
| retained / ordinary / 10,000 / 1m | 224,402,451 |
| retained / ordinary / 100,000 / 1m | 2,203,287,845 |
| retained / directed / 100 / 1m | 1,911,906 |
| retained / directed / 10,000 / 1m | 236,259,981 |
| retained / directed / 100,000 / 1m | 2,141,980,269 |
| retained / interleaved / 100 / 1m | 1,931,126 |
| retained / interleaved / 100,000 / 1m | 3,035,146,131 |
| stable / ordinary / 100 / none | 2,366,202 |
| stable / ordinary / 10,000 / none | 246,676,397 |
| stable / ordinary / 100,000 / none | 2,517,892,683 |
| stable / directed / 100 / none | 2,011,216 |
| stable / directed / 10,000 / none | 258,346,555 |
| stable / directed / 100,000 / none | 2,456,416,847 |
| stable / interleaved / 100 / none | 2,312,206 |
| stable / interleaved / 100,000 / none | 3,191,368,005 |
| stable / ordinary / 100 / 100k | 2,370,385 |
| stable / ordinary / 10,000 / 100k | 246,851,134 |
| stable / ordinary / 100,000 / 100k | 2,521,450,626 |
| stable / directed / 100 / 100k | 2,021,450 |
| stable / directed / 10,000 / 100k | 258,317,050 |
| stable / directed / 100,000 / 100k | 2,461,492,510 |
| stable / interleaved / 100 / 100k | 2,312,207 |
| stable / interleaved / 100,000 / 100k | 3,276,311,578 |
| stable / ordinary / 100 / 1m | 2,370,385 |
| stable / ordinary / 10,000 / 1m | 246,851,134 |
| stable / ordinary / 100,000 / 1m | 2,521,450,626 |
| stable / directed / 100 / 1m | 2,021,450 |
| stable / directed / 10,000 / 1m | 258,317,050 |
| stable / directed / 100,000 / 1m | 2,461,492,510 |
| stable / interleaved / 100 / 1m | 2,312,207 |
| stable / interleaved / 100,000 / 1m | 3,276,311,578 |

Interleaving uses eight maps and 100,000 total records (12,500 each). Point samples remain separate per map in JSON; get32 is the median of three calls.

| Placement / hint | Population instructions | get32 instructions |
|---|---:|---:|
| retained / none | 2,970,569,766 | 1,916,503 |
| retained / 100k | 3,035,146,131 | 3,515,845 |
| retained / 1m | 3,035,146,131 | 3,515,845 |
| stable / none | 3,191,368,005 | 668,957 |
| stable / 100k | 3,276,311,578 | 669,946 |
| stable / 1m | 3,276,311,578 | 669,946 |

Verified 324 core timing observations and 66 interleaved observations.
Empty, one-entry and 100-entry allocations/capacities match across estimates.
Lifecycle receipts distinguish exact stable-image rollback from retained logical values, counters and capacities. KEEP reopens the same compiled contract; it is not a typed conversion or historical-format migration.
