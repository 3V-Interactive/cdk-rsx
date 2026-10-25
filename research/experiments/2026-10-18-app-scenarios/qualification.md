# Typed application endpoint qualification

The [dated tables](../../archive/benchmarks/reports/bench-2026-10-18-141550-app-scenarios.md) compare normal
typed application calls across RSX retained Map, RSX stable Map, ordinary
`BTreeMap` under RSX, and upstream stable structures. The canister endpoints use
the same shared business rules, while the PocketIC runner implements a separate
state oracle. No SDK implementation changed for this campaign.

## Frozen inputs and scope

Source commit `1bc96ec` contains the fixtures, runner and build/report scripts;
`6f807f8` generalizes the existing benchmark-only observer. The campaign uses the
pinned compiler, PocketIC 16, upstream ic-cdk 0.20.3 and stable-structures 0.7.2.
RSX artifacts are wasm64; the upstream control is wasm32. Each control was built
fresh and its original and observed Wasm hashes are retained. The generalized
observer also produces byte-identical outputs for the four previously qualified
default inputs; see [that proof](observer-default-identity.json).

Each population N contains N balances, N inventory records and max(10, N/10)
receipts in three u64-to-u64 maps. All controls use identical shuffled insertion
history and exact counts. All populated records are checked before taking the
snapshot. The 100,000 case therefore has 210,000 total records and fits the
existing 14-MiB RSX ordinary-heap arena; no larger-heap experimental profile or
population reduction was used.

Twelve scenarios cover successful, duplicate and rejected transfers/checkouts;
available/missing preview; a three-call mixed sequence; and three separate
32-call distributed traces. There are 32 distinct inputs per distributed case,
not one repeated key. One fixed permutation seed, independent of population
order, is reused across the three distributed cases. The three trials repeat
each trace for reproducibility, not additional independent input diversity.

After snapshot restoration and any recorded duplicate setup, exactly one normal
no-op update precedes the measured interval. No query or extra warmup intervenes
between its business calls. All calls contribute to the primary means.

## Passed checks

- Four controls at three populations, with three trials: 12 cohorts, 432
  intervals and 3,852 measured business updates.
- All replies and the complete affected-key state/counts match the independent
  model; their action/outcome/state sequences also match across controls.
- Duplicate, rejected and preview calls preserve inspected state. Successful
  transfers/checkouts update balances/stock and insert the expected receipts.
- Every observer sum/count delta matches the actual measured-call count, with
  the no-op accounted separately. All repeated instruction/cycle samples match
  exactly across the three trials.
- The 324-file source fingerprints match before build, after build and after
  execution. Original function bodies/imports/data/layout are unchanged by the
  observer, with exact artifact hashes recorded.
- At size 100, all twelve scenarios run against both original and observed
  artifacts for every control; actions, outcomes, inspected state and memory
  capacities match exactly. These 428 original-artifact updates are outside the
  primary measurement totals.

An independent IC research reviewer checked all source/artifact hashes,
counter/summary arithmetic and repeated samples, reconstructed the complete
initial maps and all business transitions from the raw actions, and verified
every affected-key inspection and original-artifact smoke result. That read-only
review found no correctness, measurement-boundary or reporting blocker.

## Interpretation and limitations

At 100,000 accounts plus 100,000 inventory entries, distributed transfer means
are 1.822M / 2.190M / 8.679M / 2.487M instructions for retained / stable / heap /
upstream stable. Checkout means are 2.408M / 3.149M / 8.878M / 3.652M. RSX stable
leads preview at 0.833M, versus retained 1.678M, heap 7.175M and upstream 2.700M.
Ordinary heap leads the small size-100 workloads. These are results for the
complete endpoints and their actual runtime/allocation history, not isolated
collection algorithm costs or a universal ordering between storage backends.

The appended observer samples the IC counter after the original generated
wrapper returns. Its small call/counter/basic-block overhead is included;
scheduler-only round accounting is outside that counter. No body-only timer is
used. Cycle debits are independently observed and reported separately: wasm64
and wasm32 have different instruction-to-cycle pricing. Never convert these
cycle totals into instruction counts or subtract a state-dependent no-op as a
fixed baseline.

Memory figures are committed IC main/stable capacities, not live payload bytes,
allocator headroom, host RAM or intra-call peaks. Ordinary heap lacks the durable
controls' upgrade guarantee. This campaign does not measure upgrades, traps,
large migrations, out-of-stock or arithmetic-overflow paths. The scalar receipt
and unauthenticated account API are a benchmark fixture, not a production
financial service or idempotency/authentication design.

## Compact evidence

The [archive](final-2026-10-18-141700/audit.json) retains compressed aggregate
results, the original-artifact smoke results, exact hashes, observer receipts,
source fingerprints, tool identities, summary/min/max and the audit. Binary
Wasms and duplicate uncompressed worker results stay local and are not committed.
Rebuild binaries from the frozen source to verify their recorded hashes. Absolute
paths inside raw receipts identify the original local run; logical relative
artifact names and content hashes are the durable identity.

Use [the runner instructions](../../archive/docs/bench/app-scenarios/README.md) to repeat
the campaign. Historical re-audits must use the frozen source revision rather
than a later working tree.
