# Collection API expansion

This implementation pass extends the standard collections without moving their
algorithms back into Store. The goal is a useful Rust application interface over
root-owned memory: a service operates on its own generated memory view, streams
bounded results, and composes with other services in one root scope.

The APIs and documentation are implemented and source-reviewed. Fresh
[correctness qualification](../../archive/artifacts/2026-10-16-collection-api-expansion/qualification/qualification.md)
passed; the complete [API measurement matrix](../../archive/benchmarks/reports/bench-2026-10-16-205256.md) is
published and [passed independent review](2026-10-16-collection-api-benchmark-review.md). The preceding
[crate extraction report](../../archive/benchmarks/reports/bench-2026-10-16-201108.md) qualifies its frozen source,
not these additions. Figures belong in the dated report, not the whitepaper.

The [application guide](../../archive/docs/ver1/docs/collections.md) records ordinary service
usage. [Map and Set](../../archive/docs/ver1/docs/map.md) describes exact mutation, ordering,
progress and copy semantics; the other structure guides cover their own
position/ID rules. Independent documentation review checked these claims against
the implementation. Twenty-one current documents passed local-link validation.

## Decisions

- Keep standard structures in `cdk-rsx-collections`, using the same public Store
  capabilities available to independent collection crates.
- Expose existing useful operations through scoped views. Application code
  should not drop to raw Store access to use both ends of a queue, inspect an
  ordered endpoint, stream a log or read blob statistics.
- Use fallible Rust iterators with owned results. `Iterator<Item = Result<T>>`
  supports `take`, `map`, `collect::<Result<Vec<_>>>()` and `try_fold`; it does not
  pretend that persistence access cannot fail. A failed iterator yields its
  error once and then ends.
- Separate lazy traversal from allocated pages. Page methods name the allocation
  explicitly; iteration should not materialize a whole collection implicitly.
- Preserve the key-only path and the cheap mutation paths that do not decode
  discarded values. Richer replacement/edit operations should reuse a search
  where possible rather than silently multiply lookup cost.
- Make bulk work explicit. A bounded clear/retain pass has an explicit item
  budget and progress semantics; full construction or copying scales with its
  complete input. Limits are not a promise about IC instruction cost.
- Keep ordinary handle copying distinct from copying a structure. A copied
  persistent handle aliases the same identity. An independent collection copy
  owns different tree nodes while retaining any child handles it contains.

## Ownership and execution

The API does not add a transaction layer, persistent guard, or garbage
collector. Each collection operation borrows the existing execution capability
briefly. Root scopes still finalize unattached resources, and the IC restores
failed persistent execution. A mutation callback may edit its supplied decoded
value; it must not reenter bound memory while an operation holds the exclusive
Store borrow. Scoped read-helper callbacks run between reads and may compose
with other services, subject to source-iterator invalidation.

Iterators own decoded continuation state and carry the same execution capability
as their collection view. They release each short read before returning an item.
Update traversal detects mutation of its source collection before reusing cached
state. An immutable query proof can skip redundant revision checks only within
that exact scope. Iterators never cross `await` or outlive the root scope.
Multi-message pagination starts a fresh traversal from a saved logical key or
position; it is not a snapshot.

Removing references during bounded cleanup uses the ordinary reference-accounting
path. A child can be moved and reattached elsewhere in the same root scope.
Local iterator items, copied handles and transient service instances do not pin
persistent resources after scope finalization.

## Measurement contract

The API benchmark must execute application scoped views in wasm64 canisters on
PocketIC, with both retained and stable placement and several input sizes.
Coverage records must connect public operations to actual measured cases or
state an explicit exclusion. Lookup hit/miss, inserted/replaced keys, empty/full
boundaries, early/full scans and continuation work are distinct workloads.

Instruction samples are operation intervals, not wall time or complete cycle
charging. Memory snapshots distinguish live allocator occupancy from grow-only
retained/stable capacity, reserved pool/group space and transient heap data.
Reserved subcategories overlap total allocation figures; they must not be added
as independent memory use. Before/after snapshots show net changes and do not
establish a transient peak unless the runner measures that peak explicitly.

The repeatable command, API inventory, source/artifact hashes, result validation,
and final measured cohorts are owned by the benchmark runner. A successful run
must produce numbers and verify the operation's results. Passing correctness
tests alone is not a performance claim.

Run `bash bench/run.sh` from the repository root. The default is all nine
collection families, both placements, sizes 100/10,000/100,000 and three trials.
Cell/Blob sizes are payload bytes; other structures use entries. The
[inventory](../../../bench/api-coverage.json) classifies every scoped method and iterator
operation, selected constructors and representative Rust adapters. The
[checker](../../../bench/tools/check-api-coverage.py) detects public declaration drift
and requires coverage at every selected size/placement. It does not label
untimed installation, author/lifecycle APIs or deliberate rejection as successful
operation timings. Those exclusions and their correctness evidence are explicit.

The [bulk-clear investigation](2026-10-16-bulk-clear-investigation.md) explains
why current bounded clear remains expensive: it repeats ordinary B+ tree
deletion and path repair for each entry. Its leaf-wise prefix deletion and
identity-preserving content-reset alternatives are proposals, not changes in
this frozen API/benchmark source. Measured clear costs belong to the subset
identified there and reproduced unchanged in the published full report.

## Published evidence

The [full report](../../archive/benchmarks/reports/bench-2026-10-16-205256.md) contains 2,004 case rows and 6,012
verified samples, covering both placements, three sizes and three trials. Its
22,050 measured calls comprise API cases and population work; these are explicit
canister calls, not DTS slices. [Coverage](../../archive/benchmarks/results/2026-10-16-205256-parallel/merged/coverage.json)
passed against the archived source inventory and case catalog. The report links
raw results, per-message counters, trial/summary CSVs and committed memory
snapshots. [Independent final review](2026-10-16-collection-api-benchmark-review.md)
passed source, artifact, provenance and numerical reconciliation.

The run combines completed serial cohorts with disjoint parallel PocketIC
cohorts using the same frozen runner and all 18 measured Wasms. A separate
concurrent Map control matched the serial instruction, output and memory fields;
its observations are excluded from the main matrix. The
[merge provenance](../../archive/benchmarks/results/2026-10-16-205256-parallel/merged/merge-provenance.json)
records original inputs, selected cohorts and separately attested orchestration.
This is a comparison of scheduling the measurement, not a new canister algorithm
or a speed comparison with mo:fast or upstream stable structures.

After publication, the ordinary command was wired to the same explicit shard
plan and checked merge workflow. `BENCH_JOBS` defaults to eight, accepts any
positive requested concurrency and uses at most the number of selected cohorts.
This host-only wiring has separate source/provenance from the frozen measured
runner and Wasms. Its [focused actual-PocketIC qualification](../../archive/benchmarks/results/2026-10-16-214941/qualification.json)
passed through the ordinary command: 18 cohorts, eight concurrent workers, 668
verified samples and 670 measured calls at size 100 with one trial. Every sample
field matches the full matrix's size-100/trial-1 counterpart, and all 18 Wasm
artifacts are identical. The [focused report](../../archive/benchmarks/reports/bench-2026-10-16-214941.md) validates
the new orchestration path; the latest complete matrix remains the
[full report](../../archive/benchmarks/reports/bench-2026-10-16-205256.md).
