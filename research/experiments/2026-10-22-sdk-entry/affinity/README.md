# Nyxus allocation-priority experiment

These are frozen reports and deltas for `af832c11`, based on `c865965a`.
The candidate was selected for a combined follow-up, not independently installed
as the current SDK. [Results](RESULTS.md) retain the no-hint Heavy16 tradeoffs;
[fixture measurements](FIXTURE.md) isolate explicit placement hints.

The [input record](INPUTS.md), [porting notes](PORTING.md),
[verification](verification.json) and [full delta](candidate.patch) identify the
exact tested source. The product, fixture and guide patches are also separate.
Apply historical deltas only to their exact recorded base in an isolated checkout.
Original absolute and relative capture paths inside these frozen reports refer
to the experiment's local results; this directory is not the complete raw run.

The [ABI observation](ABI-OBSERVATION.md) proves catalog rejection before restore
and records the longer host gate's later rate-limit failure. It does not claim
that unexecuted post-rejection work passed. The
[independent review](../qualification/affinity-abi-observation-peer-review.json)
keeps that scope explicit.
