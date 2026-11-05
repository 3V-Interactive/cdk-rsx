# Slab unlink representation correspondence

Starting factory `f1aa554f1d755f3e5e83de12e1420d634a7e9476`, unchanged SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. This work adds independent
true/false correspondence controls to the admitted
[partial-allocation checkpoint](slab-allocation-batch6.md) and the earlier
[ordinary Heap class-zero allocation](slab.md). No production source, data
layout, algorithm, runtime check or tool pin changes.

## Why a separate unlink check

Concurrent research found that a minimal byte-owned Slab plus typed HintedHeap
`link_slab` fixture produced contradictory Kani/native outcomes: Kani accepted
the false claim that linking retained the old head, while native executions
rejected it. That LINK research is unqualified. This work neither repairs nor
qualifies that fixture and does not infer a general verifier-soundness result.

The admitted allocation fixtures use a byte-owned slab with a typed heap and
can execute UNLINK when their existing partial head fills. They do not execute
fresh-span LINK on this path. Their existing false controls test a wrong slot
or lost chain tail; those are not matching negatives for the partial-head
write. The new controls test this specific write on the same initialized
representation, without assuming the correct postcondition first.

The production UNLINK body is distinct from LINK: it reads the removed slab's
neighbors, directly assigns the selected partial cell when removing the head,
and updates the successor's predecessor. LINK instead keeps a mutable reference
to the partial cell while writing the slab header. This source distinction
motivates operation-specific checks; it is not a proof about compiler aliasing.

## Real local owners and identical prestates

The new [fixture](../../proofs/allocator/kani/slab_unlink_correspondence.rs)
contains nine true wrappers and nine separate false wrappers:

| Actual operation | Heap policies | Class / byte owner | Paired cases |
| --- | --- | --- | ---: |
| Production `unlink_slab` | Ordinary and Hinted | 0 / Span512; 15 / Span512 | 4 |
| Exact partial-allocation fragment | Ordinary and Hinted | 0 / Span512; 15 / Span512 | 4 |
| Production complete `allocate`, existing-partial branch | Ordinary | 0 / Span256 | 1 |

The owners are aligned `MaybeUninit<[u8; N]>` objects. Their selected Slab
headers are fully initialized by typed raw writes; uninitialized payload bytes
are never read. A distinct initialized typed Slab supplies a real nonnull
successor, with its predecessor pointing back to the removed head. Both owners
remain live and unmoved throughout the operation and all raw observations.
No opaque pointer is dereferenced and no reference to a byte view is materialized
across typed header access. A fresh ordinary typed heap is initialized by the
actual `empty()` constructor and its selected partial cell points at the head.

Literal geometry is independent of the production helpers: 32-byte header,
eight-byte class unit, class-zero extent 256/capacity 28 and class-fifteen extent
512/capacity 3. Assertions check these against the actual helpers, owner
alignment, distinctness, domain and class bounds, and the initial selected
partial cell. Ordinary Heap uses domain zero; HintedHeap uses its last domain
two. The head has no predecessor or free cells and has issued/live counts one
below capacity. Partial allocation takes the final bump cell, increments both
counts and unlinks the now-full head before the distinct successor. Direct
unlink removes that same valid partial head without changing its counts.

The successor is an owned initialized local header, not an invented complete
provider span. The fixture establishes local list/header preconditions, not
an allocator's arbitrary construction history, all live payload ownership or
a global heap/list invariant. The complete ordinary allocation uses the actual
public method, actual layout classification and the existing-partial branch.
A `PageSource` whose callbacks fail checks that no provider call occurs.

The common constructor records observations only. It contains no `assume`,
successful-head assertion or high-level stub. Each false wrapper invokes the
same constructor and exact operation instantiation as its matching true wrapper,
then asserts only the false claim that the partial cell still names the removed
slab. Computing an observation introduces no proof premise. Source regressions
check paired wrapper equivalence and exclude the true-head assertion from the
false obligation inventory.

Each true wrapper checks replacement by the successor, inequality with the
removed head, correct successor predecessor, unchanged other initialized
neighbor/header fields, exact counters, returned final-slot pointer where
applicable and no source callbacks. Each independent false wrapper must fail
only `NEGATIVE_CONTROL_SLAB_UNLINK_RETAINED_HEAD`. Every wrapper requires a
post-operation reachability cover. Memory-safety, bounds, overflow, unwinding
and all other normal Kani properties remain enabled.

## Qualification

The source was committed before proof execution at
`2d5fe4ad77a3d8194b87a48fa964a5d34e2f0445`. The existing pinned native64 Kani
0.68.0, rustc `1.100.0-nightly (8925ea358 2026-08-20)` and CBMC 6.11.0
installation runs in this worktree's private mutable directories. No tools were
installed or updated. Each harness retains the normal 90-second cap, one solver
worker and unwind bound 80.

The complete frozen default command exits zero with all twelve required actions
admitted. Its results are:

| Required action | Harnesses | Required covers | Result |
| --- | ---: | ---: | --- |
| Original symbolic partial allocation | 10 | 66 | PASS |
| Original chain-tail loss control | 1 | 1 | Exact expected counterexample |
| New true unlink correspondence | 9 | 9 | PASS |
| Nine independent wrong-head controls | 9 | 9 | One exact expected counterexample each |

All **29 harnesses**, **355 source-required assertions** and **85 required
covers** are accounted for. All 19 positive harnesses pass. Each negative exits
one and fails only its designated false assertion; other required assertions
and all reachable safety checks pass. All covers are satisfied. No matching wrong-head
false property was accepted, so these controls do not trigger a new UNLINK
quarantine. The separate LINK research remains unqualified.

Reported verifier durations are 382.114 seconds for the original symbolic
suite, 1.223 seconds for its tail-loss control, 16.783 seconds for the new true
suite and 16.305 seconds combined for its nine independent negatives. The total
is 416.425 seconds of reported verification time, not application execution
cost. Earlier targeted true/false authoring runs also passed on this same source;
the complete default replay above is the qualifying result.

All **386 verification-tool tests** pass in 185.308 seconds, including the two
new same-prestate/independent-negativity and source-pin regressions. All existing
manifest entries and proof bodies remain unchanged. Documentation links,
research indexes and whitespace checks pass. No SDK defect was found. Native
execution was not needed to investigate an outcome mismatch in this matrix;
these results are Kani checks of actual native64 Rust bodies.

```sh
python3 verification/tools/slab_allocation.py all --timeout 90
python3 -m unittest discover -s verification/tools -p 'test_*.py'
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

The existing runner's default now requires the new nine true and nine false
cases in addition to its original ten symbolic harnesses and tail-loss control.
The new true suite selects all nine exact full harness names; each false suite
selects exactly one independent harness so the validator can require exactly
one designated failure and exit code one. Report population checks refuse
omitted or extra harnesses. Independently derived inventories pin the complete
new source and require every constructor assertion, postcondition and cover.
Source, metadata, full staged compilation inputs, factory/SDK checkouts and
authenticated installed tools are checked again after each invocation.
Complete report, source, staging, metadata, checkout and installed-tool
reconsumption also passes for all twelve frozen default outputs before the
documentation-only result commit.

These bounded native checks do not qualify the known LINK discrepancy, byte/typed
representations for other operations or configurations, arbitrary allocation
histories, fresh pages, release, Wasm or Rust's complete memory model. No claim
of compiler/verifier soundness follows from passing these controls. Their
purpose is to close the specific missing head-negative at an existing admission
boundary, keeping counterexamples distinguishable from a real SDK defect.
Generated logs and receipts remain ignored and outside the authored result.
