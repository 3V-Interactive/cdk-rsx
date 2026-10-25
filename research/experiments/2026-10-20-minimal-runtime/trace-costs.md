# Where the minimal runtime still spends instructions

These are complete endpoint costs from the frozen, independently audited
Heavy16 runs, including normal maintenance. No new guest instrumentation or
benchmark execution was added. Reproduce with `python3
research/experiments/2026-10-20-minimal-runtime/trace-costs.py` from the repository.
The script verifies both fleet totals and the page-charge formula.

| Execution category | Minimal calls | Minimal instructions | Included page charges | Motoko calls | Motoko instructions | Included page charges |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Workflow/transport turns | 872 | 49.744B | 12.253B | 3,625 | 82.098B | 21.890B |
| Peer reply/reject callbacks | 2,385 | 24.333B | 23.553B | 2,325 | 16.847B | 14.888B |
| Ingress admission queue | 18,000 | 23.891B | 23.576B | 18,000 | 25.900B | 25.228B |
| Receive peer batch | 2,385 | 22.582B | 18.250B | 2,325 | 15.236B | 7.114B |
| Turn self-call callbacks | 872 | 0.739B | 0.736B | 3,625 | 4.175B | 4.160B |
| Global timer | 502 | 0.572B | 0.560B | 487 | 0.485B | 0.478B |

Categories combine equivalent roles, not identical functions or batches.
Minimal uses `timer_executor`; Motoko uses `__motoko_async_helper`. Callback
table indices identify functions only within each exact artifact. Public and
batch acknowledgement codecs differ as documented in the matched comparison.

The native turn computation is already much cheaper. Remaining opportunities
are concentrated in page traffic around message arrival, disposal and callbacks:

| Per execution, mean 64 KiB tracking regions | Minimal accessed | Minimal dirty | Motoko accessed | Motoko dirty |
| --- | ---: | ---: | ---: | ---: |
| Peer callback | 62.4 | 61.1 | 56.2 | 23.8 |
| Receive peer batch | 48.1 | 47.5 | 27.3 | 11.0 |

Accessed includes writes. These counts reset for every execution and do not
describe unique fleet memory. A page touched once and a page touched repeatedly
contribute equally within that execution. Included page instructions must never
be added to the total again. The remainder includes runtime APIs, allocation and
copying as well as application computation.

Separating transient and retained allocation may reduce incidental page traffic,
but this is a hypothesis for the next measured candidate. These traces do not
attribute individual pages to an allocator, collection or source statement, and
do not establish why minimal takes 51 rounds versus Motoko's 47. Preserve the
full workload, timers, callback limits and delivery behavior when testing it.
