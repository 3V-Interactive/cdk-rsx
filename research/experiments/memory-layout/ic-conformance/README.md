# IC conformance of the memory placement model

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Four independent reviews checked the whitepaper and Python model against the
verified IC/PocketIC source and saved calibration. **The supported heap projection
is consistent with those rules.** No recorded placement result needed repricing.
The review did find input/reporting gaps and wording that could imply broader
coverage than the model provides. Production Store and runtime are unchanged.

## Fresh tracking for every modeled physical entry

`begin` constructs a new `Execution` with empty read/access/dirty sets; `end`
finishes that entry. Persisted bytes and allocator state survive, but their
previous tracking sets do not. With one byte at the same address in each entry:

| Sequence | Modeled page surcharge on the checked Linux target |
| --- | ---: |
| Read twice in each of seven separate entries | 80,000 per entry; 560,000 total |
| Write twice in each of seven separate entries | 160,000 per entry; 1,120,000 total |
| Read, internal work, read again in one entry | 80,000 total |
| Read then write repeatedly in one entry | 160,000 total |

The seven tested boundaries are ingress update, timer, heartbeat, self-call
receiver, reply callback, reject callback and cleanup. They are distinct
successful execution envelopes in this check. Ordinary function calls, future
polls and DTS continuations stay within an envelope; labels for intervening work
do not emulate DTS or make it a new call.

The generated mixed workload also separates sender send, receiver receive and
sender ACK entries. Incoming payload consumption occurs in a later receiver
turn. Its `cleanup` phase is application expiry/pruner work, not IC trap cleanup.
Reject/recovery paths and omitted SDK wrapper/continuation work are not qualified
by this success-only synthetic workload. See the
[workload review](workload-review.md) for the exact coverage and remaining target.

## Corrections applied

- Reject unknown event fields. A hypothetical `memory:"stable"`, `api:"query"`,
  `status:"trap"` or DTS continuation annotation no longer silently receives
  heap-update semantics. `phase` and `time` remain descriptive.
- Require nonnegative integer canister IDs. Previously `0` and `"0"` created
  separate allocators but collided when output keys were stringified, understating
  reported memory. Existing generated traces already use integer IDs.
- Add `model_scope` to results: heap only, successful physical entries, access
  plus dirty tracking, complete-attempt boundaries and logical page surcharges.
- Clarify that absolute addresses are Wasm-linear-memory offsets. Heap subarenas
  share the canister's region space; stable memory is separate. The 80,000 price
  is the checked Linux configuration, not every possible host build.
- State that page charges debit the instruction balance without an immediate
  page-fault trap/yield. Stable helper eligibility requires all requested 4 KiB
  pages to be previously unaccessed, including unwritten.

All input checks are Python research assurance, with no simulated physical access
or added production runtime validation. Stable/query/failed-attempt support was
not added. The unchanged self-copy limitation remains explicit: logical writes
can predict a dirty transition that an optimized identical-address native copy
does not perform.

## Evidence and reproduction

The suite passes **49 tests**. Independent byte enumeration checks 15 primitive
cases and eight replay cases. Against saved IC measurements, 42 of 44 paired
calibration rows match; the other two are the known identical-address copy case
(logical 160,000 versus observed 80,000). These are isolated page-charge deltas,
not complete endpoint instruction totals. No new IC/PocketIC run was needed.

[Frozen pre-correction results](heap-results.json) preserve the discoveries.
[Post-correction verification](fixed-results.json) requires all 14 invalid inputs
to reject, the supported conformance cases to remain identical, and every prior
result field in 15 selected allocator rows to match. Only the declared scope is
added to those valid results. Source and input hashes accompany the check.

```sh
python3 -m unittest discover -s research/memory-layout/sim -p 'test_*.py'
python3 research/memory-layout/ic-conformance/verify_conformance.py
```

Reviews: [whitepaper](whitepaper-review.md), [model](model-review.md),
[scope](scope-review.md), [workloads](workload-review.md).
The broader [audit summary](../audit-summary.md) still applies: several ledger
B+trees totaling 2–4 GiB require scalable paid metadata and realistic populated
tree paths before selecting a production layout. Correct page arithmetic alone
does not qualify that workload or establish throughput.
