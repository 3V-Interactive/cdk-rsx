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
