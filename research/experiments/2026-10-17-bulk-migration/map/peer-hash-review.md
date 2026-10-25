# Independent Hash writer source review

Reviewed frozen source `c622e979703e886e613779eb9ef45bbf12258e72` against baseline
`1eadee26811bbee62521ae24abee52154adda695` on 2026-10-18. The Hash worktree was
read-only; this review made no SDK edits or builds. Runtime inputs:

- `hash_map/bulk.rs` SHA256
  `e455c16cd98c3a30ac525da1d87e34462d129568aeb22246bd4211e3dbc6cf8a`.
- `hash_map/upgrade_scan.rs` SHA256
  `5568a508ab41f76b6f95464b5a0c838f743bc43bde1f0c2ed4e56228d767480e`.
- Hash-only `upgrade.rs` adapter changes, the private prehashed cursor-resume
  helper, and owned-array HashMap/HashSet binding methods.

No source correctness blocker was found. Actual IC performance is not decided
by this review.

## Traversal and continuation

The frozen source scan retains the public cursor's pending directory/group/chain
frontier within a conversion turn. It locates each inline/external value once;
its `SourceEntry` carries only a source-owned inline pair or exact entry/header
capability. No persisted pointer continuation is introduced. Reopen still uses a
logical key and reconstructs the unchanged source path. Chain groups retain their
stored hash, avoiding redundant hashing for fresh entries. An active replay has
no pending located entry and rehashes its logical key once for insertion.
Cursor resume and the ordinary fallback value read can also hash that saved key;
this is not a whole-replay one-hash claim.

The engine may look ahead before discovering an exhausted budget. That unused
hash/source capability is transient and discarded. After a successful insert,
the pending hash is taken; an active nested-entry replay therefore cannot reuse
the hash of a later entry. The writer flushes before frame publication and final
cardinality validation.

## Grouped target and duplicates

Each batch contains at most 64 owned entries. Directory work partitions by the
existing 16-way prefix structure, preserves input order within each partition,
and mutates each reached leaf as a group. The temporary leaf may hold its existing
32 groups plus the bounded batch before the existing split helper restores
normal representation. No whole-source gather/sort or new persisted mode exists.

The private `UNIQUE` path is valid for the current engine's frozen, key-preserving
stream: each completed entry is published before its saved cursor advances,
while active entries are not already in the target. Public batches use equality
checks instead. They preserve the first stored key representative and apply the
last supplied value. Equal HashSet duplicates neither rewrite nor revise the
collection, preserving a previously created cursor. Unequal colliding keys are
promoted to the existing external-chain representation, retaining the old inline
pair without invoking its value decoder.

Replacement preserves the old representative's encoded key and reference ledger.
In-place updates retain new references before releasing old ones; growing
updates allocate/link the replacement before releasing the former entry. Capacity
and private-pool allocation helpers are the ordinary ones. Grouped allocation
order can nevertheless differ from successive insertion; equal final allocation
totals do not prove identical addresses or later IC cost.

## Deferred references and ownership

`GroupedWriter` retains references when flushing rather than at enqueue time.
The copy engine does not reclaim targets between enqueue and `finish`.
`free_operations` frees bookkeeping allocations, not resource pins. New resources
are captured by `MigrationWrite` at the enclosing scope boundary, after the
collection finish has attached them. Existing adopted children remain protected
by the frozen source. Constructors cannot independently reclaim/dispose those
resources. These facts make deferred retention sound within the current engine
order; changing that order would require a new review.

Owned arrays are evaluated before the bound writer borrow, so input construction
can read another bound collection without reentering a live mutation borrow.
Ordinary codecs and StableHash implementations retain their existing trusted
collection-infrastructure contract. A late encoder failure traps through the
existing mutation boundary and relies on IC rollback.

## Evidence and remaining performance scope

Read the Hash lane's `evidence/native-second.log` (44 passes before two extra
tests), `native-final-focused2.log` (ten passes) and `const-batch.log` (the static
65-entry compile-fail control). The tests cover variable replacements, forced
collisions, duplicate representatives with reference-bearing keys, exact inbound
counts, duplicate-only HashSet cursor validity, a late codec failure with native
whole-execution rollback, both placements, reopens, staged collision conversion,
alias reuse and adopted indexes. No additional test was run by this reviewer.
The lane is adding a separate focused nested-child constructor/pin control.

`GroupedWriter::new` eagerly reserves a 64-entry transient vector, including for
an empty input. A flush reserves the next vector before consuming its old batch,
including an exactly-full last batch. This stays bounded, but can change transient
heap allocation patterns and should remain visible in empty/tiny actual IC cost
controls. It is a performance observation, not evidence of a safety defect or a
request to alter the frozen source without measurement.

## Narrow publication and static public policy follow-up

Read-only follow-up reviewed `3788e22fe93819a8a619444a0747c64aa3f8d5c5`
and final `d135ec590a630aec6f7a86c964b7cf88fa0b3284` on 2026-10-18.
All 123 inputs in the Hash lane's `evidence/freeze-d135.json` match the
current frozen files. Final `hash_map/bulk.rs` SHA256 is
`36270d056f701e9f44ee9c9e739e064b3f06135784d0a46d2e934a331f2acba6`.
This reviewer made no builds or SDK edits.

The narrow-write helper preserves existing group positions. An existing group
publishes its 16-byte inline pair or chain head; an appended group additionally
initializes its eight-byte hash. Count and inline mask are published on append
or inline-to-chain promotion. Such a header change also has a dirty group while
the leaf has at most 32 groups. A larger leaf takes the existing full split path.
The compiled 32-group maximum bounds every dirty-bit shift and the header plus
group range array. Root writes use the live BlockId capability; child writes use
the already admitted live private node. No callback can free either while the
exclusive writer is held. No initialization or partial-publication blocker was
found. A returned error still relies on the existing trapping mutation boundary
and whole-execution rollback, not a newly introduced local transaction.

The final public policy is selected by const evaluation: every inline profile,
and every zero/one-entry batch, uses the existing `put_inner` operation under one
writer borrow. HashMap overwrites values for equal keys while retaining the
stored key; HashSet's equal duplicates remain unchanged. External public windows
with more than one entry use grouping. There is no runtime policy test on
ordinary HashMap operations, no persisted mode and no compatibility path. The
migration session continues to use its separately trusted grouped writer, so the public fallback
does not establish migration performance.

Read the existing `native-profile.log`, `nested-pinning.log` and static-bound
`const-batch.log` receipts. Source review does not establish an IC performance
gate. In the currently completed `smoke-profile/comparison/summary.json`, the
retained population100 kind5 duplicate64 control still costs 12,893 more
instructions (3.038%). The static inline policy cannot dismiss a measured
increase in another profile. The Hash lane owns the exact kind mapping,
attribution, further measurements and selection; this review does not recommend
normalizing any measured cost away.
