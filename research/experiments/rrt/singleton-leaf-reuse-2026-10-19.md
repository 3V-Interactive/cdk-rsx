# Singleton outgoing leaf reuse: unselected native trial

**Unselected after the [short IC screen](singleton-leaf-reuse-ic-screen-2026-10-19.md).**
The native microbenchmark result below remains valid only for its isolated
eligible replacements; whole Fourcans instructions improve just 0.1494% with no
round reduction. This report, fixture and packet are retained as research only.
No singleton runtime or kernel-production change is selected.

This trial addresses the transient degree-two replacement observed in the
[degree investigation](graph-degree-2026-10-19.md). It is based on `8efd07be`,
whose relevant runtime matches `3a2c1606`. No inline edge, descriptor format,
payload contract or application behavior is changed. This is a candidate for
review, not an accepted IC throughput improvement.

Read-only Motoko source comparison at `b7d42910`: `takt/src/Engine.mo`'s
`advanceVia` (`node.data := data`, line 318) and task-preparation paths (lines
561–570) validate payload size and then assign the new data within the synchronous
transition. No outgoing-trie allocation appears in that engine path. RSX's
explicit persistent counted graph introduced the temporary leaf/branch work;
this trial removes that representation cost when one complete replacement is
provable. It preserves the admission and transition work. This source comparison
does not claim Motoko data assignment or runtime memory management is free.

## Narrow operation and safety boundary

`ReferenceChanges::apply` still sorts and coalesces complete ResourceIds. Only
exactly two coalesced entries with opposite nonzero signs attempt the new
`StoreWrite::replace_singleton_reference` operation. Entries containing canceled
third identities conservatively use the ordinary path. Empty/same-reference
changes and all other batches keep ordinary behavior.

Store admits the active source, requires one existing leaf, and matches that
leaf's complete old target and full multiplicity against the removed count.
Both old and new targets must have saved ranks; unrestricted, partial-count and
multi-target shapes decline without mutation. Strict source-to-new rank descent,
owner/liveness/Store identity, leaf allocation incarnation, incoming-count
consistency, checked inbound and revision arithmetic remain enforced. Source
may itself be unrestricted because a ranked closure cannot return into it.

After validation, Store acquires all new inbound occurrences, rewrites that same
checked leaf to the new target/count, publishes the source revision, then drops
the old inbound custody. It allocates/frees no graph nodes and keeps distinct
degree one. No callbacks or awaits intervene. The public primitive aborts on any
mutation error through the existing IC rollback boundary; it adds no journal.
The old target's disposal remains deferred to scope finalization. New/old aliases
owned by other sources remain counted, and bounded reclaim sees an ordinary leaf.
Stable/retained placement and all reverse-link identities remain unchanged.

Every descriptor save uses the existing cache invalidation. Old/new revisions
advance by their changed multiplicities and source revision by both; checked
overflow traps. Source revisions no longer include the removed allocation/free
steps. Their contract remains monotonic conservative cursor invalidation, not
an exact operation count.

Independent public `retain` and `release` are unchanged: they still allocate
and expose the intermediate two-target graph. Migration's ordinary forwarding
adapter forwards the batch hook. The constructor-only BirthWrite declines it
so its existing per-attachment capture bookkeeping remains authoritative.

## Focused native evidence

The original focused gate passes 97 library tests, 11 graph-scaling tests,
nine ValueSlot tests, three native Cell tests and four native reference tests.
One new test initially tried to manufacture revision overflow through public
`set_meta`, which intentionally derives its own revision. That fixture expected
an error incorrectly. It was moved to a raw descriptor unit fixture; no runtime
change was required. Its failed log is retained in the evidence packet.

The corrected focused gate passes four singleton unit tests and seven new
integration tests. A further test-only follow-up verifies attachment of a fresh
pending-disposal target through scope finalization and reopen, then complete
bounded disposal. That additional test passes in 0.867 seconds Cargo wall time.
Coverage includes:

- exact aliases in both old/new serial orders and shared sibling custody;
- all stable/retained source/target combinations and whole-count release;
- declined partial, multi-target, unrestricted, wrong-old and zero-count shapes;
- no-op typed writes and ordinary partial-old fallback;
- descendant disposal, same-scope reattachment and budget-one reclaim/reopen;
- freshly created, pending-disposal new target survives its first attachment;
- rank/owner/stale ResourceId failures, stale leaf incarnation, inbound overflow
  and all three descriptor revision-overflow boundaries;
- injected failure at every backing-write position with whole-execution native
  host rollback, including failures after new ownership publication;
- unchanged leaf BlockId/incarnation and unchanged allocation-incarnation counter
  for replacement; independent retain/release still allocate a leaf and branch.

These are native model/host checks. Actual IC trap rollback, same-format KEEP,
full SDK gates and unchanged application performance remain selection gates.

## Matched tiny screen

The [probe](experiments/singleton-leaf-reuse) uses ordinary native `Cell::set`
with precreated children. It validates every result, exact inbound multiplicity,
complete cleanup and Store accounting. The final comparison builds identical
probe bytes/lockfile against exact baseline SDK files and the candidate files,
using the pinned compiler, 16 jobs, one exclusive target, checksum freshness
enabled and content fingerprints selected. Baseline and candidate sources are
hashed before/after each build. No other build uses this target.

Native elapsed time is a mechanism screen. It includes neither IC metering nor
Takt/transport work, and the fallback control's small timing difference is noise.
Final median times, source/binary hashes, build/run wall times and raw paired
rows are recorded in the accompanying qualification receipt. Each reported row
uses 11 alternating binary pairs at 16 sources with eight or 128 replacements
per source. The measured baseline/candidate resource, block, allocated-byte and
physical-byte counts are identical for every paired case.

| Shape | Replacements/source | Control median µs | Candidate median µs | Change |
| --- | ---: | ---: | ---: | ---: |
| One alias | 8 | 421.981 | 165.041 | −60.89% |
| Two repeated aliases | 8 | 588.972 | 165.251 | −71.94% |
| One/two alternating aliases | 8 | 500.251 | 166.961 | −66.62% |
| Two-target fallback | 8 | 446.491 | 448.522 | +0.45% |
| One alias | 128 | 6,644.471 | 2,631.528 | −60.40% |
| Two repeated aliases | 128 | 9,496.390 | 2,725.899 | −71.30% |
| One/two alternating aliases | 128 | 8,060.385 | 2,683.688 | −66.71% |
| Two-target fallback | 128 | 7,188.663 | 7,152.492 | −0.50% |

Final control/candidate builds took 7.697/7.811 seconds; paired execution took
0.684 seconds. Initial cold target population took 13.605 seconds. The broad
focused Cargo gate took 24.238 seconds including compilation and 1.13 seconds
reported test execution; the corrected focused gate took 2.649 seconds including
compilation and 0.06 seconds reported test execution.

The native timing reduction and exact no-allocation leaf-identity test justified
the now-completed isolated application screen. Its 0.1494% instruction reduction
and unchanged drain rounds leave the candidate unselected; no further full-heavy
or canonical/lifecycle gate is planned. The native result remains a mechanism
microbenchmark and does not establish application throughput. The
[evidence packet](qualification/singleton-leaf-reuse-2026-10-19/receipt.json)
records the raw rows, source/binary hashes, flags, build/test logs and corrected
fixture history from the original native-only trial. The later IC build and
screen evidence are recorded separately in the linked short-screen report.
