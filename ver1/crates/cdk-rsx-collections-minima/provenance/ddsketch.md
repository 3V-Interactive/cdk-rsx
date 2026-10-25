# DDSketch provenance and scope

Independently implements Section 2.1 of Masson, Rim and Lee,
[DDSketch: A Fast and Fully-Mergeable Quantile Sketch with Relative-Error Guarantees](https://www.vldb.org/pvldb/vol12/p2195-masson.pdf),
PVLDB 2019, DOI [10.14778/3352063.3352135](https://doi.org/10.14778/3352063.3352135).
No reference implementation or paper text is copied.

The mapping is `ceil(log_gamma(value))`, where
`gamma = (1 + accuracy) / (1 - accuracy)`. A bin represents
`gamma^index * (1 - accuracy)`. Exact zeros have their own retained count.
The supported positive interval and accuracy are configured at construction;
negative, nonfinite, out-of-range and zero-weight observations reject before
mutation. There is no bin collapsing or unbounded numeric-range promise.
Floating-point mapping corrects adjacent boundary rounding; accuracy assertions
allow floating-point rounding at the mathematical boundary.

`BINS` bounds the counter array at compilation. Actual bin count follows the
configured range. LE `u64` counters occupy collection-owned stable blocks, with
lazy allocation and complete-block reclamation. Descriptor/control fields are
rooted Nyxus Data. No provider, ordinary heap vector or workspace is persisted.
Scalar updates read eight bytes. Batches group counters by node and read one
covering span per affected node; planned next counters are transient scratch.
Merge stages a bounded proposed counter array. These are not undo buffers.

All weights are positive integers. Total-count admission proves no individual
counter or zero count can overflow. Merge is additive and not idempotent.
Configuration must match. Rational quantiles compute the exact lower rank in
`u128`, avoiding an implicit conversion of large observation counts to `f64`.
The returned representative is approximate; zero remains exact. Late backend
mutation failures trap and rely on IC rollback.

Native tests use sorted exact values, compare full scalar/batch/merged counter
arrays, and exercise bin neighbors, extreme supported ranges, multiple blocks,
counts near `u64::MAX`, foreign ownership, rejection before mutation, narrow
read spans, late write faults and provider reopen. Actual wasm64 lifecycle and
cost qualification belongs to the integrated paper-collection fixture.
