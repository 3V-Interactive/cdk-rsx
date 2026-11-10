# Tenth verification batch: memory and migration integrity

Authorized on 6 November 2026 from factory `120bd9aa`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Eight isolated workstreams follow
the [memory-integrity priority](../../../verification/docs/memory-integrity.md). At most five subagents
are active, without nested workers; the other three assignments start as slots
become free. Integration and independent artifact review remain with root.

The public targets are preservation of live application objects during valid
memory operations, and a supported synchronous upgrade producing the specified
valid successor or restoring the prior application state through IC rollback.
These are work assignments, not qualified results. Full data-structure
functionality and Ashroot work remain deferred except for contracts required
by these memory/migration consumers.

| Lane | Assignment and acceptance target | Initial status |
| --- | --- | --- |
| B10-1 Sparse payload ownership | Connect actual non-root Store-window admission to the same initialized physical owner; end metadata loans before payload mutation and preserve neighboring owners and ordinary Err writes | First wave |
| B10-2 Slab allocation lifetime | Advance fresh owned span → actual typed header initialization → issued allocation → last release; check actual source without assuming the missing initialization/final-return contract | First wave |
| B10-3 Store frame ownership | Derive typed-cell guard/binding premises from actual Core/Active/frame construction and completion; global loan exclusion, stale binding refusal and exact retirement | First wave |
| B10-4 Hylix durable byte ownership | Actual record/working-set retirement, cache removal and flush ordering preserve live nested owners; successful finish/reopen publishes required bytes, abandoned state does not flush | First wave |
| B10-5 Minima physical publication | Connect actual clear/copy byte effects and live-neighbor frames to generation/mapping publication under one supplied stable authority; retain the Nyxus metadata dependency | First wave |
| B10-6 Store owner conversion | Actual typed old/new conversion, epoch/destructor transition, child adoption and orphan retirement preserve one owner and unrelated modules; fatal partial conversion cannot continue | Second wave |
| B10-7 Migration value relations | Actual key-preserving field transformations preserve keys/counts/unchanged values and moved nested owners; filtering/key-changing paths have explicit deletion/collision semantics | Second wave |
| B10-8 Installed migration boundary | Connect conversion/engine completion/rebinding to catalog publication and upgrade abort; extend actual installed data-preservation/failure cases across supported engines | Second wave |

Each worker owns a separate factory worktree, SDK clone, mutable cache/target
and ignored output. Root provisions existing immutable Creusot/Kani/Verus and
production compiler access. Workers do not install, update, repair or retarget
tools, invoke implicit Rustup setup, or source the product environment for Kani.
Missing dependencies are reported to integration for offline provisioning.

Prefer actual source and connected owning callers. Freeze clean source before
qualification, independently enumerate complete obligations, check reachable
valid cases and exact semantic/body negatives, and bind source, target, tool,
stage, report and actual process identities. A source-linked mathematical model,
supplied resource, bounded history, native witness and IC execution retain their
distinct scopes. No new broad trusted stub or vacuous premise may close a gap.
Unqualified experiments are reported honestly rather than merged as theorems.

Keep normal verifier caps. Avoid repeating known timed-out arena unrolls; use
source-preserving decomposition/induction or a smaller explicitly named contract.
Cross-verifier reuse needs an exact independently reviewed producer/consumer
connection. Batch-9 raw evidence was removed after review; historical ticket
paths and hashes are not available as fresh inputs or implicitly approved reuse.
Generate only the producers actually needed by a new consumer and retain their
real identities. Coordinate shared runner/frontend changes before editing them.

No runtime representation, registry, scan, journal or check is added for proof
convenience. Confirmed SDK defects are fixed through integration, with relevant
native/IC and matched performance qualification. User-facing runtime-defect
reporting uses only the running counter, initially **2**; proof/runner and host
environment repairs do not increment it. No push or external deployment is part
of this batch.

Migrations remain one synchronous upgrade with DTS across rounds. No application
continuations, dual live schema or partially migrated call-denial protocol is
introduced. Ordinary returned errors are not rollback; the fatal conversion
boundary and actual IC restoration must be distinguished from native quarantine.
No loan, guard, view or active Store frame crosses await; live owned allocations
may persist under their allocator contract.

Workers commit proof/runner/test source and concise closure notes beneath
`verification/`, preserving qualified code identities through later notes-only
commits. Generated evidence stays ignored for independent review. Root merges
approved contributions, runs integrated checks, then audits processes/leases and
removes completed worktrees, branches and generated evidence. Never remove
another process's server, viewer or live state.

## Reviewed integration

All eight distinct workers completed in two waves. The table records independently
reviewed component results. No SDK
implementation changed. Root independently reconsumed each listed original
cohort before its notes-only closure and merge.

| Lane | Qualified factory | Reviewed result and remaining boundary |
| --- | --- | --- |
| B10-1 [Sparse payload](../../../verification/docs/workstreams/sparse-payload-batch10.md) | `f4bce4af`; frame control `4d26e721` | Same initialized five-page owner through actual query, ended metadata loans, safe payload mutation and complete Vec frame; actual callback/as_ptr and general constructor history remain open |
| B10-2 [Slab lifetime](../../../verification/docs/workstreams/slab-lifetime-batch10.md) | `3ac3658c` | Actual typed class-0 initialization, first allocation and selected last release from a fresh exclusive span; explicit checked local return seam; full buddy/provider path has finite native evidence |
| B10-3 [Store frames](../../../verification/docs/workstreams/store-frame-batch10.md) | `35c698df` | Actual Core/Context construction, global Active exclusion and Loan counters/fence; finalization/public owning integration remains finite native evidence |
| B10-4 [Hylix flush](../../../verification/docs/workstreams/hylix-flush-batch10.md) | `4a558fff` | Exact selected finish consumes real byte owners with a supplied resident lookup and sparse initial image; actual nested-owner conversion, record reuse and reopen have finite full-SDK evidence |
| B10-5 [Minima bytes](../../../verification/docs/workstreams/minima-bytes-batch10.md) | `23366436` | One full byte owner through sixteen clear writes and selected reused-page publication; explicit source specialization and metadata premises; retained origin and generic whole-engine ownership remain open |
| B10-6 [Store conversion](../../../verification/docs/workstreams/store-conversion-batch10.md) | `ef34a70e` | Actual typed conversion and pending-retirement prefix; supplied root or actual detached creation; record finalization and implicit Context destruction remain unresolved, with separate finite native evidence |
| B10-7 [Migration values](../../../verification/docs/workstreams/migration-values-batch10.md) | `2605cc3c`; native `d5bc9a97` | Actual Drain/build/selected owner methods preserve five-row key/field/move relation under explicit finite codec/storage/vector contracts; real SDK tests cover 2,048 rows, filtering and collisions |
| B10-8 [Installed migration](../../../verification/docs/workstreams/migration-commit-batch10.md) | `ab7ae3f2` | Actual emitted publication sequencing with controlled callees; three canonical Wasm64 companions demonstrate mixed-engine field conversion, two late failures restoring every old stable byte, successful V2 publication, downgrade refusal and writable KEEP |

The SDK remains `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` and the confirmed
runtime-fix counter remains **2**. Component bounds and native/IC distinctions
are preserved in each linked scope; these counts do not measure application
coverage.

## Integration and cleanup

The complete verification-tool suite passed at factory
`d59f1148`/SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`:
**870 tests, exit 0**, in 402.408 seconds. Documentation checked 1,865 local
links across 303 Markdown files; research indexes and whitespace checks pass.
The command was:

```sh
PYTHONPATH=verification/tools python3 -B -m unittest discover -f -v -s verification/tools -p 'test_*.py'
```

Each component retains its independently reviewed original producer identity.
No fresh combined SMT, compiler, Wasm or IC execution is inferred from this
integration suite. The sparse frame-control repair and migration native
provenance repair have separate reviewed producers; unchanged proof stages
were compared explicitly and their original results were preserved.

All eight experiment branches were merged and their worktrees/SDK clones were
clean before removal. Root audited process cwd/exe/arguments/environment,
file descriptors and mappings, checked all component leases were free, then
removed the eight worktrees and branches, private caches, generated evidence
and provisioning template. Both owned short PocketIC state roots were removed.
The integration log was summarized here and removed. Shared pinned verifier,
compiler and host-tool installations remain available. Authored proof source,
fixtures and scope notes remain committed; historical raw-output paths in those
notes are no longer available as fresh proof producers.

The SDK implementation remains unchanged and the confirmed runtime-fix counter
remains **2**. The next memory/migration work should close built-in provider
authority and actual callbacks, general allocator/engine ownership, Store record
finalization/Context destruction, and production codec/tree correspondence.
Full data-structure and Ashroot proofs follow those explicit contracts.
