# Growth hints: large companion

All configurations use the same two Wasms. Negative changes mean fewer instructions.

Counters cover one ordinary root scope including finalization. These ascending, nonce-varied query workloads are a separate comparison from the shuffled ordinary benchmark suite.

| Placement / entries / operation | Default | 100k hint | 1m hint | 100k change | 1m change |
|---|---:|---:|---:|---:|---:|
| retained / 1,000,000 / lookup_hit | 336,093 | 336,093 | 336,093 | +0.00% | +0.00% |
| retained / 1,000,000 / lookup_miss | 336,441 | 336,441 | 336,441 | +0.00% | +0.00% |
| retained / 1,000,000 / put_new | 514,793 | 514,814 | 514,814 | +0.00% | +0.00% |
| stable / 1,000,000 / lookup_hit | 183,397 | 183,397 | 183,397 | +0.00% | +0.00% |
| stable / 1,000,000 / lookup_miss | 183,745 | 183,745 | 183,745 | +0.00% | +0.00% |
| stable / 1,000,000 / put_new | 442,146 | 442,167 | 442,167 | +0.00% | +0.00% |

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
| retained / ordinary / 1,000,000 / none | 57,373,440 | 57,348,096 | 0 | 75,038,720 | 65,536 |
| retained / ordinary / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / 100k | 250,880 | 225,280 | 212,992 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 100k | 2,876,416 | 2,850,816 | 2,834,432 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 100k | 6,321,152 | 6,295,552 | 6,307,840 | 24,444,928 | 65,536 |
| retained / ordinary / 1,000,000 / 100k | 57,373,696 | 57,348,096 | 57,360,384 | 75,038,720 | 65,536 |
| retained / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 65,536 |
| retained / ordinary / 4,097 / 1m | 250,880 | 225,280 | 212,992 | 18,153,472 | 65,536 |
| retained / ordinary / 10,000 / 1m | 2,876,416 | 2,850,816 | 2,834,432 | 20,250,624 | 65,536 |
| retained / ordinary / 100,000 / 1m | 6,321,152 | 6,295,552 | 6,307,840 | 24,444,928 | 65,536 |
| retained / ordinary / 1,000,000 / 1m | 57,373,696 | 57,348,096 | 57,360,384 | 75,038,720 | 65,536 |
| stable / ordinary / 0 / none | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / none | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / none | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / none | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / none | 250,624 | 225,280 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / none | 2,876,160 | 2,850,816 | 0 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / none | 6,320,896 | 6,295,552 | 0 | 18,153,472 | 7,667,712 |
| stable / ordinary / 1,000,000 / none | 57,373,440 | 57,348,096 | 0 | 18,153,472 | 58,261,504 |
| stable / ordinary / 0 / 100k | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / 100k | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / 100k | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / 100k | 250,880 | 225,280 | 212,992 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 100k | 2,876,416 | 2,850,816 | 2,834,432 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 100k | 6,321,152 | 6,295,552 | 6,307,840 | 18,153,472 | 7,667,712 |
| stable / ordinary / 1,000,000 / 100k | 57,373,696 | 57,348,096 | 57,360,384 | 18,153,472 | 58,261,504 |
| stable / ordinary / 0 / 1m | 24,064 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 1 / 1m | 25,088 | 0 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 100 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 257 / 1m | 41,728 | 16,384 | 0 | 18,153,472 | 1,376,256 |
| stable / ordinary / 4,097 / 1m | 250,880 | 225,280 | 212,992 | 18,153,472 | 1,376,256 |
| stable / ordinary / 10,000 / 1m | 2,876,416 | 2,850,816 | 2,834,432 | 18,153,472 | 3,473,408 |
| stable / ordinary / 100,000 / 1m | 6,321,152 | 6,295,552 | 6,307,840 | 18,153,472 | 7,667,712 |
| stable / ordinary / 1,000,000 / 1m | 57,373,696 | 57,348,096 | 57,360,384 | 18,153,472 | 58,261,504 |

| Placement / scenario / entries / hint | Cumulative population instructions |
|---|---:|
| retained / ordinary / 100 / none | 2,097,216 |
| retained / ordinary / 10,000 / none | 224,319,441 |
| retained / ordinary / 100,000 / none | 2,201,865,653 |
| retained / ordinary / 1,000,000 / none | 49,351,751,705 |
| retained / ordinary / 100 / 100k | 2,101,803 |
| retained / ordinary / 10,000 / 100k | 226,318,548 |
| retained / ordinary / 100,000 / 100k | 2,207,516,608 |
| retained / ordinary / 1,000,000 / 100k | 49,408,102,166 |
| retained / ordinary / 100 / 1m | 2,101,803 |
| retained / ordinary / 10,000 / 1m | 226,318,548 |
| retained / ordinary / 100,000 / 1m | 2,207,516,608 |
| retained / ordinary / 1,000,000 / 1m | 49,408,102,166 |
| stable / ordinary / 100 / none | 2,366,170 |
| stable / ordinary / 10,000 / none | 246,683,761 |
| stable / ordinary / 100,000 / none | 2,517,908,078 |
| stable / ordinary / 1,000,000 / none | 53,301,569,700 |
| stable / ordinary / 100 / 100k | 2,370,437 |
| stable / ordinary / 10,000 / 100k | 248,315,621 |
| stable / ordinary / 100,000 / 100k | 2,524,680,218 |
| stable / ordinary / 1,000,000 / 100k | 53,378,472,244 |
| stable / ordinary / 100 / 1m | 2,370,437 |
| stable / ordinary / 10,000 / 1m | 248,315,621 |
| stable / ordinary / 100,000 / 1m | 2,524,680,218 |
| stable / ordinary / 1,000,000 / 1m | 53,378,472,244 |

Verified 54 core timing observations.
Empty, one-entry and 100-entry allocations/capacities match across estimates. Lifecycle receipts distinguish exact stable-image rollback from retained logical values, counters and capacities. KEEP reopens the same compiled contract; it is not a typed conversion or historical-format migration.
