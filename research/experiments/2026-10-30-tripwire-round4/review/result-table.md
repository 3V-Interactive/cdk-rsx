# Round 4 independent result table

All deltas and selection checks use the fresh Round 4 control. Full precision, exact work and individual checks are retained in the adjacent selection JSON.

| Lane | Complete I | Included page I | Other I | Cycles | Peer bytes / calls | Model ms | Grown heap B | Installed / raw B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| control | 81,740,424,932 | 42,200,160,000 | 39,540,264,932 | 343,267,008,864 | 23,367,143 / 2,428 | 29,400 | 269,484,032 | 3,659,917 / 3,548,896 |
| clock | 81,001,697,612 | 42,200,160,000 | 38,801,537,612 | 341,789,554,224 | 23,367,143 / 2,428 | 29,400 | 269,484,032 | 3,659,811 / 3,548,790 |
| metadata | 81,705,476,854 | 42,199,680,000 | 39,505,796,854 | 342,072,062,708 | 22,242,093 / 2,428 | 29,400 | 269,484,032 | 3,663,917 / 3,552,896 |
| compression | 82,035,187,731 | 42,595,040,000 | 39,440,147,731 | 329,231,014,462 | 8,741,623 / 2,428 | 29,400 | 269,484,032 | 3,674,373 / 3,563,352 |
| combined-envelope | 81,296,460,411 | 42,595,040,000 | 38,701,420,411 | 327,753,559,822 | 8,741,623 / 2,428 | 29,400 | 269,484,032 | 3,674,148 / 3,563,127 |
| workspace | 81,295,083,464 | 42,588,960,000 | 38,706,123,464 | 327,750,805,928 | 8,741,623 / 2,428 | 29,400 | 269,484,032 | 3,674,175 / 3,563,154 |

| Lane | Root p50 / p95 / max ms | Workflow p50 / p95 / max ms | Queue p50 / p95 / max ms | Performance gate |
| --- | ---: | ---: | ---: | --- |
| control | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | reference |
| clock | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | PASS |
| metadata | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | PASS |
| compression | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | REJECT_OR_REVIEW |
| combined-envelope | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | PASS |
| workspace | 4,800 / 12,600 / 19,800 | 4,800 / 11,400 / 18,600 | 600 / 600 / 1,200 | PASS |

Source, native, compiled catalog and actual IC lifecycle/callback gates remain separate. A passing performance gate alone does not select an implementation.
