# Native structural observations

Opt0 instrumentation; these are algorithm counters, not IC instructions. All populations below are 1,024. The complete observations and source receipts are in [counter-summary.json](counter-summary.json). An uninstrumented retirement counter is N/A.

| Case | Engine | Baseline comparisons | Final comparisons | Direct split / flat comparisons | Baseline / final value decodes |
| --- | --- | ---: | ---: | ---: | ---: |
| insert-zero | nyxus | 44 | 22 | 22 / 22 | 0 / 0 |
| insert-zero | hylix | 18 | 18 | 18 / 18 | 0 / 0 |
| insert-zero | minima | 66 | 22 | 22 / 22 | 0 / 0 |
| insert-four | nyxus | 71 | 49 | 49 / 49 | 0 / 0 |
| insert-four | hylix | 28 | 28 | 28 / 28 | 0 / 0 |
| insert-four | minima | 93 | 49 | 49 / 49 | 0 / 0 |
| remove-zero | nyxus | 33 | 11 | 11 / 11 | 0 / 0 |
| remove-zero | hylix | 30 | 20 | 20 / 20 | 2 / 2 |
| remove-zero | minima | 44 | 11 | 11 / 11 | 2 / 2 |
| remove-four | nyxus | 53 | 31 | 31 / 31 | 0 / 0 |
| remove-four | hylix | 42 | 32 | 32 / 32 | 2 / 2 |
| remove-four | minima | 64 | 31 | 31 / 31 | 2 / 2 |
| replace-identical | nyxus | 22 | 11 | 11 / 11 | 0 / 0 |
| replace-identical | hylix | 20 | 20 | 20 / 20 | 2 / 2 |
| replace-identical | minima | 22 | 11 | 11 / 11 | 1 / 1 |
| scan-keys | nyxus | 0 | 0 | 0 / 0 | 0 / 0 |
| scan-keys | hylix | 0 | 0 | 0 / 0 | 100 / 100 |
| scan-keys | minima | 0 | 0 | 0 / 0 | 0 / 0 |
| insert-duplicate | nyxus | 11 | 11 | 11 / 11 | 0 / 0 |
| insert-duplicate | hylix | 10 | 10 | 10 / 10 | 1 / 1 |
| insert-duplicate | minima | 11 | 11 | 11 / 11 | 1 / 0 |

ID comparisons include primary keys used for index ties; they are not counts of whole tree calls. Hylix and Minima codecs transport stored records; no Serde record encoding is added by Ashroot. Exact logical additions/removals are derived separately for every measured operation.
