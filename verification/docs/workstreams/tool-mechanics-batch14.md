# Shared verification mechanics — batch 14

Development begins at factory `e9f496ca6`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is tooling source, not a
runtime theorem or a product change. Final merged-source qualification follows
the common admission work and is recorded in the batch report.

## Smaller ownership boundaries

- `recorded_process.py` owns bounded subprocess execution, group termination,
  stream capture and strict invocation/outcome re-reading. ChildMap, dirty Store
  and Minima wrappers bind their own diagnostic descriptions. Commands,
  environments, budgets, semantic exit expectations and record formats remain
  component declarations. Three duplicate process/reader pairs are removed.
- `native_sdk.py` owns the existing pinned/offline product environment and
  dependency-source capture. Twenty-six consumers now import these mechanics
  directly; the authority component retains its own native source/scenarios.
  All consumers' source inventories capture the new helper, through existing
  complete tool inventories or an explicit helper input. Generic mechanics no
  longer require an unrelated proof component as their owner.
- `creusot.cache_lease()` binds an exclusive nonblocking file lease to the
  resolved mutable installation directory, not an output directory or symbolic
  tool alias. The lease surrounds current CLI entrypoints that import Creusot
  support. Same-process/thread nesting retains the outer lease; another
  process/thread refuses, and exceptions release ownership. Separate private
  worktrees retain independent caches. Imported writer calls must remain under
  their owning CLI lease. Existing component leases still protect their own
  output populations; commands, solver jobs, safety checks and budgets do not
  change. A source-policy regression detects new direct Creusot CLIs missing
  the common lease.
- The existing Kani profile declares its explicitly unqualified prototype
  suites. The common report validator retains generic research/experimental
  suffix handling and never promotes those declared fixtures to a qualified
  pass. No format compatibility layer or universal runner class is added.

Completion records with different semantics remain component-owned. This
extracts mechanics whose behavior actually agrees rather than introducing one
abstract protocol for all verifiers.

## Development checks and qualification boundary

Twenty same-root comparisons against the branch baseline preserve staged
ChildMap/Store/Minima programs, native source staging, complete process-record
bytes and the pinned native environment/import-source map. Twenty-seven native
consumer inventories include the moved helper. These are staging/provenance
checks, not evidence of unchanged measured runtime performance.

The focused 113-test suite passed after private tool provisioning and tracking
the newly authored helper files. Initial attempts correctly refused absent
private tool homes and untracked physical tool inputs. The larger Kani staging
fixture also requires clean committed source; an uncommitted attempt refused
before its synthetic launch. None of these setup/admission refusals is a proof
or a runtime defect.

New subprocess tests execute only tiny owned Python children: one nonzero
exit with binary stdout/stderr and one capped parent/child process group. The
reader rejects changed invocation/environment/budget, capped outcomes, extra
metadata and boolean exits. New cache tests use separate Python processes to
check contention, nested ownership, exception release and independent private
installations; no compiler or verifier runs in these tests.

Actual proof/native regressions must be refreshed after the admission and
mechanics changes are merged. Historical worker receipts retain their original
identities and do not qualify a changed helper closure. The final batch report
records those executions separately from tooling tests. Generated comparisons,
logs and receipts remain ignored and are removed after independent review.

## Reviewed tooling checkpoint

At clean source `9e004468b20620711157c2dc29f57281f9f6b328`/SDK16, all
**1,342** verification-tool tests pass in 483.231 seconds (484.237 seconds
wall time). An earlier run stopped because the isolated checkout lacked the
existing PocketIC Node dependency installation. Copying that already-installed
dependency into its private checkout resolved the setup failure; no package,
compiler or verifier was downloaded. The focused final suite passes 160 tests.

Admission and mechanics were then combined at `c649e2843`, resolving import
ownership only; 187 focused combined tests pass. A separate read-only reviewer
found no blocker in process-record preservation, native provenance, cache
ownership or unqualified-suite handling. The imported-writer/owning-CLI lease
boundary remains explicit. These are tool-maintenance checks and review,
separate from fresh actual proof/native results in the batch report.

The final [batch-14 record](../parallel-batch14.md#tooling-follow-up-and-qualification-identities)
adds corrected full-tool qualification at `8a1959c83` (1,438 tests) and the
separately qualified 64-artifact proof/native/control integration at `22fa4b1af`.
The new bulk CLI's outer shared lease retains safe same-owner inner reentry.
Original checkpoint results above remain attached to their original sources.
