# Static native Cell old-value read elision

This independent SDK candidate starts directly at proven `218c0136`; source
commit `6234b5d9` contains no `26504194` cross-command cache reuse and no retained
root-admission cache. It changes native Cell replacement and one shared Store
mutation primitive. The rejected 218 cache experiment and all five-pair evidence
remain committed separately at `5d5cd400`. Qualified owed-output Reactor source
and artifacts are unchanged.

## Behavior and the smaller implementation

`retained::Cell<T>::set` formerly loaded its old slot through the typed retained
root reader, even when `T::Slot::REFERENCE_DEPTH == Some(0)` proved that neither
old nor new slot could own a resource edge. `ReferenceChanges::replace` already
used that same compiled proof to skip reference reconciliation. The new branch
omits the old load and empty reconciliation only for this exact proof. Unknown
and reference-bearing contracts keep their old-slot load and reference visitor.
Lowering and the native slot's compile-time validation remain in place.

Simply removing `self.slot` would also remove its kind/schema/root admission.
The shared `StoreWrite::with_retained_root_mut` instead admits the fresh active
resource descriptor, expected kind/schema and retained storage together, resolves
its exact current root, and admits that block's owner/incarnation/non-control
flags/actual allocation length. The Cell callback checks the actual slot extent
before writing it. No callback or mutation intervenes between fresh descriptor
admission and block admission. No new unchecked capability is persisted.

The shared mutation tail performs the same exclusive backing borrow, coherent
control-copy refresh and one revision publication as `with_retained_block_mut`.
It does not move work across commands, omit reclamation or change Store write
finalization. BirthWrite checks its existing created-resource authority before
forwarding the operation; MigrationWrite forwards its current authority. No
borrow crosses callback return or await. Store/entry/slot layouts, cache limits,
persisted bytes, edge counts and disposal timing are unchanged.

Encoded Object/Cell whole-value and field setters already skip old-value decoding
for a zero-depth codec. Native Vec/Deque setters and Map/HashMap replacement
methods return the old value, so that value still needs to be read. Those paths
were inspected but are outside this narrow candidate.

## Motoko/Rust comparison

Read-only Reactor source `be86e32e6638a2eee7439dfd4a889b654ac651ee`,
`src/Scheduler.mo` (SHA-256
`0b8023aabf52eb2e905b92bb0390105f78e903d83e1e752347070da2d32f91ed`)
keeps mutable Entry records. Its `unqueue`, `mark` and `publish` assign scalar
fields directly; they do not materialize an old complete record to reconcile
edges that the scalar fields cannot contain. Motoko's compiler/runtime supplies
its native record and garbage-collection invariants. RSX still supplies its own
resource identity, current-root, ownership, stale-allocation and revision checks.
The comparable simplification here is a compiled proof that eliminates an unused
old value while preserving those RSX guarantees. This comparison motivates the
candidate; it is not evidence of equal whole-pipeline performance.

## Native screen

The identical [raw-Store probe](probes/native-cell-set/README.md), lockfile,
compiler and flags were built twice against SDK218, with and without the three
production source changes. Every case runs 1,000 commands. Its 48 cases cover
1/16/64/128 native 320-byte heads, one/eight reads per head, query/update/read-and-
write commands, and optional fixed module/map reads. Both update variants retain
the same `reclaim_step(8)`. Warmup and complete final-value validation stay
outside the timed/traffic interval in both binaries.

All five sequential alternating pairs match checksums, every final head counter
and payload word, all map entries and the fixed header. Transient allocations,
backend read counts/bytes and persistent write counts/bytes match exactly in
all 48 cases. Read-and-write cases remove exactly one immutable region loan per
replaced head per command; other cases retain their original loan counts.

Median paired native wall-time ratios, candidate/baseline:

| Heads | Pure one-pass read/write | Mixed one-pass read/write | Mixed eight-pass read/write |
|---:|---:|---:|---:|
| 1 | 0.791 | 0.938 | 0.953 |
| 16 | 0.906 | 0.924 | 0.963 |
| 64 | 0.898 | 0.912 | 0.979 |
| 128 | 0.918 | 0.917 | 0.977 |

All sixteen write cases improve (0.791–0.979). Query-only ratios range
0.899–1.015; update-only read ratios range 0.987–1.043. The worst ratio is the
one-head, one-pass pure update, whose access path is unchanged. This is a native
mechanism screen, not a no-regression guarantee, metered IC instruction result
or whole-app/Motoko speed claim. The complete executable grows from 806,264 to
806,616 bytes; no admission entry/cache field grows or allocation count rises.

The three focused native tests check proof-based old-load omission, conservative
custom unknown-contract behavior, exact revision/root/value persistence, and
rollback for kind/schema/owner/store/retired/stale-allocation/control/storage/
missing-root/short-extent failures. The baseline negative test observes two old
slot reads where the candidate observes zero. The constructor unit test also
checks that the new operation cannot mutate a pre-existing resource.
The exact source passed `cargo test --manifest-path ver1/Cargo.toml --workspace
--locked`: 1,006 tests/doctests across 169 result groups, zero failures and three
ignored documentation examples (two SDK README examples and one upgrade-plan
example). See the [audit](qualification/native-cell-set-audit.json) and compressed
full native log. Actual IC/application qualification remains a separate gate;
this report does not claim it.

Evidence: [all native case summaries](qualification/native-cell-set-summary.json),
[baseline source and binary](qualification/native-cell-set-baseline-source.json),
[candidate source and binary](qualification/native-cell-set-candidate-source.json),
and compressed pair samples, build logs and baseline-negative log with the
`native-cell-set-` prefix. Source guards include all three changed production
files and the identical probe inputs. Actual IC evaluation must compare SDK218
with and without this candidate; no frozen integrated or rejected-cache source
may enter either arm implicitly.


## Build-cache provenance followup

A separate integrated build exposed stale dependency reuse under Cargo's default
mtime fingerprinting. No new build was run during this read-only audit. The
[provenance receipt](qualification/native-cell-set-provenance.json) records the
unique target path, all three derive artifact hashes, DWARF compilation origins
for debug artifacts, and dep-info plus embedded source paths for the release
artifact (which has no DWARF). All originate in this worktree; no foreign
worktree source origin was found.

The target originally served the 265-based experiment, so a unique target name
alone cannot establish absence of SDK 265. Derive and Collections source trees are
identical across every worktree head from initial SDK 265 through selected SDK 218 and
this candidate. The only production difference between SDK 265 and SDK 218 is Store's
storage.rs; its pool.rs delta is confined to a cfg(test) reopen. Every current
Store/Collections/derive source file is checked against SDK 218 in the receipt; only
the three deliberate candidate production files differ. Both benchmark arms
explicitly rewrote all three files before rustc and both logs show fresh Store,
Collections and probe compilation. The baseline/candidate executable hashes and
source receipts still match the archived copies. Runtime checks independently
observe two old-slot reads becoming zero and preserve the expected SDK 218 traffic.

This bounded audit found no contaminated SDK 265 production or foreign derive
artifact in the native screen. It does not make mtime fingerprinting reliable
for later source switches. Subsequent builds require the SDK content fingerprint
fix; integrated IC qualification is still pending.
