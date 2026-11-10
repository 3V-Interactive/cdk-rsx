# Memory integrity and migration preservation

Priority agreed on 6 November 2026: protect a running application's memory and
preserve its data through supported upgrades. Develop those two proof tracks
in parallel. Full data-structure functionality follows, then Ashroot integrity.
Unrelated protocol, workflow and cryptographic breadth remains deferred.

This is a priority and acceptance map, not a new proof result. The
[foundation map](foundation.md) and [current batch report](parallel-batch14.md) retain
the exact qualified sources, bounds, imported laws and remaining gaps. Measure
progress against the guarantees below; proof-file and tool-test counts do not
measure application correctness.
The [tenth batch](../../research/verification/qualifications/batch10.md) records eight reviewed memory and
migration components against this map, with their remaining composition gaps.
The [eleventh batch](../../research/verification/qualifications/batch11.md) extends the actual ownership
connections. Its reviewed components cover selected same-image final return,
cache/codec histories, typed child transitions, decoded-record handoffs,
packed-node byte movement and migration shape. Each retains its supplied
resources, source projections and explicit lower laws; these are components of
the guarantees below, not complete allocator, engine, Store or upgrade proofs.
It also checks parent destruction/descendant enqueue and a separate leaf drain;
the combined recursive converter remains open.

The [twelfth batch](../../research/verification/qualifications/batch12.md) adds scoped natural cleanup, metadata and
directory induction, consuming-cursor and generic split/publication contracts,
emitted ownership, allocator entry/tail and local ticket/header transitions,
and Ashroot owning/callback/grouped-deletion components. It preserves the supplied
resource, codec, comparator and backend premises. Physical provider construction,
full allocator histories and complete owning-frame/migration composition remain
priorities; the local ticket ledger alone grants no whole-page authority.

All ten [batch-13 lanes](../../research/verification/qualifications/batch13.md#integration-status) are independently
reviewed and merged; fresh combined qualification passes at factory `035cbd839`
with all 65 artifact audits admitted. They
add exact ChildMap prefix removal, populated Nyxus slab hooks/selected owning
reuse, complete projected Minima byte loops, Hylix cache-failure/coalescing joins,
actual dirty Store guards and recursive logical target construction. Ashroot
adds stable owning-adapter clients and actual bounded rebuild/validation/reverse
dispatch. These retain their supplied resources, exclusive projections and lower
laws; none supplies a complete physical allocator, engine, Store or upgrade proof.
No product implementation changed and the runtime-fix counter remains **2**.

The [fourteenth batch](parallel-batch14.md#integration-status) adds reviewed
scoped ownership/dispatch joins and stronger authoring gates. Its 64 fresh
artifacts/audits at `22fa4b1af` / SDK16 remain separate from 1,438 corrected
tooling tests and a fresh SDK-source control at `8a1959c83`. No product source
changed; the runtime-fix counter remains **2**.

Selected Store finalization checks complete pending/records cleanup and natural
Context destruction under a homogeneous carrier and supplied Storage. Class-0
final-slab return transports one initial owner partition into checked final
return. Actual FIFO selection feeds bounded load phases. Minima bulk issuance
uses point-write/growth laws with separate safe same-owner range witnesses.
Hylix cached invalidation fixes counters 7/11 and checks only its declared
predicates. Ashroot owning handoff feeds rebuild/validation under finite backend
laws. These are components, not complete allocator, engine, Store or upgrade
proofs. The consuming migration join remains explicitly unqualified.

## Required public guarantees

For valid clients using admitted state:

1. Every live object has valid, aligned storage with the required initialization
   and exclusive ownership. Reads, writes and destruction stay within that
   object's permitted storage and lifetime.
2. Allocation, reuse, growth, resize and release preserve unrelated live values
   and metadata. A failed operation preserves the existing owners and data
   promised by its contract; unused physical capacity may grow where allowed.
3. Module ownership, handles and scoped views cannot access retired or rebound
   objects. Parent/child movement preserves one owner and exact destruction.
4. An upgrade checks representation and interpretation contracts before opening
   saved application objects through typed pointers. Unsupported state is rejected.
5. Successful conversion satisfies an explicit old-to-new data relation:
   unaffected fields, keys and child identities survive; changes and removals
   occur only as specified. Moving an owner does not retire its retained data.
6. A failed installed upgrade restores the prior application state through IC
   rollback. Successful publication exposes a fully validated successor after
   required conversion, retirement, flush and transient rebinding complete.

Memory ownership and the intended meaning of converted values both need proof.
Safe allocation alone cannot establish that a converter preserved every row.
An application-specific converter needs its own relation and complete frozen
interpretation inputs; SDK admission cannot infer arbitrary business intent.

## Running-memory track

| Next connected contract | Existing evidence to reuse | Missing connection |
| --- | --- | --- |
| Actual byte owner → Pool → Runtime and retained/Nyxus PageSource adapters | Checked page authority, native byte resources and committed Runtime claim chain | Built-in provider authority, sparse payload transport, distinct owner-domain handoffs, live-byte frames and exclusive release capability |
| Growth preserves live objects | Capacity arithmetic, selected stable I/O and resize clients | Actual Wasm offset stability and Vec relocation/quiescence, with permissions transported or reconstructed correctly |
| Fresh allocation → use → final release | Existing buddy/span/ticket and populated slab ingredients plus the class-0 same-parent final-slot/final-return join | General authoritative census, all-class/public dispatch, provider/initial owner construction, global membership and owning Vec/Box refinement. The checked local sole-span client consumes an initial owner partition; counts/IDs create no permission. |
| Engine storage → durable record bytes | Seven-row Hylix coalescing kernels; actual FIFO/pin-selected phase joins through failure/retry/finish; fixed 7/11 canonical invalidation; Minima arbitrary-map byte loops and finite mixed bulk issuance under point-write/growth laws | One actual stable lease and provider refinement, cache/metadata/payload coherence, full dispatch/coalescing and arbitrary issuance histories. Minima's safe slice partition witness does not prove physical-provider byte effects or growth; Minima mutable Root/Rc/RefCell and automatic Drop refinement remain open. |
| Store ownership → scoped typed access | Typed child/record/cleanup, finite ChildMap and dirty guard callers, now complete selected pending/records finalization and natural Context destruction | Actual ChildMap/erased cache representation, provider entry, global/public and heterogeneous owning frames, then recursive retirement/conversion. Homogeneous supplied-Storage results do not establish those general premises. |

Prove initialization and invariant preservation for arbitrary admitted operation
histories where feasible. Fixed layouts, supplied owners and bounded histories
remain useful components, but their consumers must retain those limits until a
checked generalization closes them. No metadata-only proof creates payload
permission. Hylix and Minima require their own storage contracts; a Nyxus proof
does not establish stable-memory ownership.

## Upgrade-preservation track

Start these consumers alongside the lower-memory work, using only explicit
lower contracts. Do not wait for a complete allocator theorem to verify
admission, conversion ordering or the successful-or-old boundary.

| Next connected contract | Acceptance condition |
| --- | --- |
| Generated admission → actual typed restore | Reject incompatible layout/policy before opening saved typed application pointers; preserve Runtime/Store separation during startup recovery and static reset |
| Store conversion → child transfer/retirement | No live conflicting loan; preserve logical identity, invalidate old bindings and install the correct destructor; each child is adopted, converted or intentionally retired exactly once |
| Converted records → engine finish | No stale decoded owner survives record reuse; moved nested values remain singly owned; dirty payload/allocator publication and retirement complete in the correct order |
| Finish/rebind → target catalog publication | Publish the target only after successful conversion, required validation, provider completion and app installation; any fatal intermediate failure reaches the installed-upgrade abort boundary |
| Old data → specified successor data | Check preserved fields, keys, counts, nested values and child identities for field/table/relationship changes; make intentional deletion, filtering and key-collision behavior explicit |

The batch-13 recursive builder derives a target's logical in-order sequence and
stream suffix under checked shape and explicit successful Storage/Next laws.
Its source height producer, mapper allocation in that storage, unread-source
ownership/reuse and total termination remain open. The bounded Ashroot rebuild
and deferred validation producers likewise do not establish complete owning
conversion, Store completion or target publication.

Batch 14's constructed source/target reuse attempt and semantic control capped;
only its separate observer, source control and six native cases are admitted.
Do not consume unread-source/reuse obligations as proved. The Ashroot formal
caller starts from actual owning-carrier handoff before rebuild/validation;
complete borrowed Recode stays native-only. Its later fatal migration/publication
wrapper and application old-to-new relation remain open.

Ordinary returned `Err` is not an undo mechanism: Store's `execute_write`
finishes its frame before returning the callback result. Conversion failures
after ownership changes use the fatal path. The proof must connect that path
to IC upgrade rollback. Native catch/unwind or poisoning is not restoration;
a failed native Store/provider image must be restored or discarded as specified
by the [SDK upgrade contract](../../cdk-rsx/ver1/crates/cdk-rsx-store/docs/upgrades.md).

Use key-preserving value transformations for field-only migrations. A general
key-changing transformation additionally needs an injectivity or explicit
collision-resolution relation; intentional replacement/filtering is not a
proof that every old row survived. Prove this relation against the actual
transformation implementation, including ownership of replaced values.

Keep one synchronous upgrade, with DTS spanning rounds inside that operation.
Do not introduce multi-message migration, dual live schemas, partial-migration
call-denial modes or a local rollback journal. Qualify supported app migrations
within the same admitted kernel/allocator/compiler class; a general native-image
or allocator-format converter is outside the current product contract.

Complement source proofs with actual installed tests for Nyxus, Hylix and
Minima: populated reopen, specified conversion, late failure, repeated
failure/success, deferred retirement/flush and resource exhaustion. Include the
whole upgrade's temporary-space and execution requirements. The batch-9 Nyxus and batch-10 mixed-engine
installed witnesses are finite evidence, not arbitrary-converter or complete
engine theorems. IC rollback remains an explicit execution assumption.

## Data structures and Ashroot

Memory-critical container contracts needed by the engines and Store belong in
the first track: valid nodes, initialization, bounds, unique ownership, borrows,
moves and destruction. Iterator and transform preservation laws required by a
migration proceed with that migration. Complete search/order/balance/hash and
other iteration behavior then follows. Allocator correctness does not
automatically prove a container.

After those foundations, verify Ashroot's primary/index correspondence,
uniqueness, relationship policies, cascading/restricted deletion and migration
rebuilds against the actual backends. Table conversion must establish its
data relation before rebuilt indexes/relationships are validated and published.
The batch-11 scalar mutation/default-edit proof connects actual unique/FK
preparation, primary installation and index commit for three logical IDs under
explicit lawful backend effects. Physical backend and public Store refinement,
owning rows, general cardinality, cascades and rebuilds remain open. These and
the earlier conditional index-delta laws are not a complete database proof.
Batch 12 adds the actual SetNull metadata arm, finite grouped nullable preparation
and commit/refusal cases, an owning Entry-law client and public callback buffer
release. The supplied models and plans do not close physical backend ownership,
arbitrary graph planning or complete migration rebuilds.

Batch 13 adds actual stable row ownership clients under a two-key affine Map
law, plus actual rebuild, deferred FK validation and complete three-table
incoming dispatch under exact three-ID traversal/ordered/backend laws. Fresh
Box resources establish the owning fixture; metadata IDs do not grant physical
permissions. Actual packed Map/Arena/Store, arbitrary owning cardinality,
type admission, graph planning and migration publication remain open.

All work keeps source correspondence, reachable positive cases, independent
negative controls and explicit trusted leaves. Proof annotations remain outside
production builds. Fix confirmed runtime defects in the SDK and qualify relevant
instructions, completed work, latency and memory; add no runtime registry, scan,
journal or representation change solely to make a proof easier.

Authored negative controls must fail at their registered source assertion;
actual selected-SDK assertion controls also need their component's canonical
source-site check. Matching a label alone establishes neither boundary. See
the [batch-14 source qualifications](parallel-batch14.md#tooling-follow-up-and-qualification-identities).
