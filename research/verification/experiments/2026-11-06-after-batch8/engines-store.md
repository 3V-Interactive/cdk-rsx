# Stable engines, Store and upgrade research after batch 8

Source audit: 6 November 2026, factory
`36cd38189716d40d7d3b6640d75b469ee5e8ad5c`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This audit inspected source and
recorded qualification notes. It ran no compiler, prover or tests, inspected no
retired raw evidence and changed no product code. Proposed contracts below are
research targets, not newly established guarantees. The confirmed runtime-fix
counter remains **2**; this audit identified no additional runtime defect.

The main frontier is transporting an owned resource through the actual engine
or Store operation. Batch 8 made metadata checks and admission substantially
stronger; it did not establish a complete stable-memory partition, cache
invariant, module-tree invariant or upgrade theorem.

## Status grounded in the current sources

| Area | Established checkpoint | Still missing |
| --- | --- | --- |
| Stable domain | [Scalar lease/capacity traces](../../../../verification/docs/workstreams/stable-leases-batch6.md) and [bounded native I/O effects](../../../../verification/docs/workstreams/stable-io-batch6.md); the latter retain their historical SDK409 source identities | Construction of the IC-wide exclusive authority, general VM byte semantics and integration into the current engine domain; a size cache is not a lease |
| Minima provider lifetime | [B8-7](../../../../verification/docs/workstreams/stable-authority-batch8.md): actual shared provider/view lifetime operations over a supplied 16-byte owner; complementary complete-SDK native execution | `Arena::format/open` origin, physical page map and arbitrary provider histories; the virtual lease does not duplicate the physical provider |
| Hylix frame sequencing | [Batch 7](../../../../verification/docs/workstreams/hylix-publication-batch7.md): actual update Ok/ordinary Err finish, query discard, scoped epochs and local dirty ranges under supplied Storage | Actual Store retirement and record publication, actual Arena allocator/slab publication and complete provider/cache coherence |
| Hylix dirty identities | [B8-8](../../../../verification/docs/workstreams/hylix-coherence-batch8.md): selected mark/remove bodies over two real Rc-owned Scoped buffers, including a detached victim and pinned neighbor | Actual HashMap lookup/detachment, FIFO, Pool slots, refill and formal finish; actual-map mark/finish pilots timed out and remain unqualified |
| Minima generations | [B8-9](../../../../verification/docs/workstreams/minima-generations-batch8.md): actual `Root::validate`, selected owner/physical retirement and reservation, full-width generations with two-row seeds | Actual mutation Rc/RefCell adapter, clearing, physical growth, Block/directory publication and one partition shared by collections and Hylix |
| Store bindings | [B8-10](../../../../verification/docs/workstreams/store-bindings-batch8.md): source-selected directory closures and conversion epoch expressions, six finite clients | `bind` physical ownership, actual loans and destruction, attach/detach/cycle preservation, owner-local conversion and child adoption |
| Startup/upgrades | Source-generated catalog admission, quiescence checks and tests; the [foundation map](../../../../verification/docs/foundation.md) leaves application/domain proof open | A source-to-emitted-wrapper ordering theorem, then a physical owner-preserving conversion caller; allocator proofs do not establish these |

The [final batch-8 composition check](../../../../verification/docs/workstreams/composition-review-batch8.md)
reconsumes core/claim/query/buddy/slab/resize qualifications. It does not import
the engine or Store checkpoints as a whole-domain theorem. Overlapping reports,
native witnesses and selected-body results cannot be added into a coverage
percentage.

## Why these gaps remain

The actual [Hylix WorkingSet](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/working_set.rs)
owns three different relations. Pool free/initialized bits justify Buffer
access to disjoint initialized slots; resident map/FIFO/Rc pins govern eviction
and refill; dirty identities/ranges govern publication. Existing mark/remove
proofs establish the third relation locally using supplied map embeddings. They
use `Buffer::Scoped`, so they do not establish the first relation. The actual
`finish` loop pops identities, finds residents and writes their ranges; it still
requires the map and provider relation. Repeating the unchanged HashMap/SIMD
pilot or increasing its budget is a poor first next task.

The actual [Minima storage](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-minima/src/storage.rs)
separates owner generations, physical-slot generations and the Hylix linear
directory. `Shared::claim_pages` first preflights the consumed free-list prefix,
reserves metadata, calls `grow_to` at most once for fresh pages, then clears each
reused page before `destination.push_page`. `Shared::claim` follows the same
reused-page ordering.
Reused-only claims skip growth; a `grow_to` call may already have sufficient
capacity and therefore need no physical memory increase.
The B8-9 `ReservedPage` deliberately retains potentially dirty bytes. It is not
yet the zeroed block promised by `Storage::allocate`. `Root::validate_block`
also relies on the private owning Block/borrow lifetime for physical identity;
it does not obtain that guarantee by repeating a slot lookup. A useful proof
must preserve that ownership argument.

The actual [Store bind](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/backend.rs#L406)
checks semantic/physical contracts, state, size/alignment and Nyxus containment.
Successful numeric containment does not manufacture an owned initialized
`PhysicalModule<M>`. Its representation must connect the private directory to
the allocated typed cell. Actual
[module access and guards](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/lib.rs#L145)
then dereference that cell, hold Ref/RefMut where required, and account for
frame loans. B8-10's endpoint Box witness proves none of that correspondence.

## Recommended next contracts

### E9-1: Hylix Pool slot ownership and initialization

**Ready independent component; high priority.** Check the actual `Pool::new`,
`Pool::acquire`, `Buffer::bytes/bytes_mut` and pooled `Buffer::drop` source, before
attempting the HashMap cache. Start with the 512-byte geometry and one actual
64-KiB native backing; retain the real u128 free/initialized masks. Then cover
the admitted geometry range separately rather than claiming all geometries from
one fixture.

Proposed export: an acquired Buffer owns exactly one previously free slot;
every exposed byte is initialized; simultaneously live slots are disjoint;
releasing one slot preserves another live Buffer's pointer, values and pin.
The initialized bit may persist across reuse, so reuse must not falsely promise
zero-filled bytes. `Pool::acquire` zeroes only a previously uninitialized slot;
the later provider refill is a different operation.

Construct two real Buffer owners, keep one immutable byte loan live while the
other is released/reacquired, and observe an arbitrary byte in the same actual
execution. Cover first initialization, initialized reuse with a nonzero old
byte, full-pool refusal and last live Buffer destruction. Controls should claim
the neighbor changed, a live slot became free, or an uninitialized slot was
published. Retain exact authored failure identity and a source-body binding
mutation targeting the actual initialized/free-bit update.

Use the qualified corrected Kani runner with ordinary pointer/unwind checks.
Actual Box/Rc/UnsafeCell and raw write/byte transport retain the installed
native memory-model trust boundary. If full construction is too expensive,
name a supplied owned backing + valid-mask fallback and prove acquire/drop;
do not call that fallback `Pool::new` or an allocator-origin theorem. No product
registry, runtime scan or alternative pool algorithm is needed.

This exports the missing pooled-buffer producer for later cache/refill/pin
proofs. It does not close map/FIFO coherence or stable-memory authority.

### E9-2: Minima clear-before-publication for the same physical page

**Ready conditional component; high priority.** First prove the complete actual
`Shared::clear` loop: sixteen 4-KiB writes cover exactly one 64-KiB page, every
selected byte of that page is zero and the header/neighbor pages are framed.
Use a real exclusive native image and arbitrary initial dirty bytes; the
Memory fixture must implement the actual byte effects, not return an unrelated
zero oracle. Check exact offsets and all writes in the same execution.

Then compose the actual reused-page claim path with that producer. Extend the
existing `FreePage -> ReservedPage` fixture into a clear-complete page before
the actual `push_page` publication. Check the single-request `claim_pages`
helper separately for the Collection directory and Hylix linear-directory
instantiations. A useful first bound is one reused page plus a separately owned
neighbor; a following two-page case covers mixed reused/fresh planning. A fresh
page needs an actual zeroing grow fixture or an explicitly named Memory grow
law; it cannot inherit zeroing from the reused-page proof.

Required witnesses include dirty reuse, the last admissible generation,
preflight rejection before any byte/publication effect, and a neighbor already
owned by the other destination. False controls target an uncleared byte, a
changed neighbor and premature publication; a trace or exact body control is
needed for ordering, since correct final bytes alone do not prove the sink was
never exposed early. Preserve mandatory safety/unwind checks and normal caps.

The existing exclusive Authority seam can remain as an explicit first fallback;
it must not be relabeled a proof of actual Rc/RefCell mutation borrowing.
Do not repeat the timed-out complete-Root mutation population unchanged.
The next separate bridge must retain the actual borrow guards, identify the
same Authority/provider through the operation and prevent reentrant aliases.
`CollectionAllocation`/Block construction and Drop then consume this page
producer. Arbitrary histories, complete page partition, retained Nyxus metadata
origin and the IC stable world remain later obligations.

### E9-3: One physically owned Store cell through binding and loans

**Ready supplied-cell pilot; high priority for downstream privacy.** Start with
one concrete module type and an actually owned, initialized typed cell plus an
independent neighbor. Connect its canonical directory entry to the exact cell,
then execute the complete `Store::bind` checks and actual read/write guard
construction/drop. The physical ownership premise and the actual Nyxus
containment-check connection must be recorded separately; never turn a Boolean
range check or exposed integer into dereference permission.

Proposed export: a successfully bound reference resolves to that same live cell
only at its current identity/epoch, scoped reads/writes obey the actual dynamic
borrow protocol, and every normally dropped guard restores its loan accounting.
An independent neighbor remains framed. Cover a successful write/read, competing
borrow refusal, invalid contract/alignment/range, same-address epoch invalidation
and outstanding-loan refusal before retirement/conversion. Type-level compile
rejections for escaping views, query writes and private keys complement the
formal state proof; they are not a general Rust lifetime theorem.

Use corrected Kani against small actual concrete declarations and exact selected
source, with a complete-SDK native complement. If associated-type/allocator/
Context expansion prevents the complete caller, split `bind` rejection ordering
from the supplied typed-cell loan caller and state the unjoined relation.
Do not replace the physical cell with the older metadata Box endpoints.
Controls target stale epochs, neighbor mutation and missing loan release; source
mutations must affect the exact consumed raw-access or guard code.

Only after this export, attempt a one-parent/one-child owner-local conversion:
preserve identity, advance epoch, move Data once, adopt one child once, retire an
unadopted child once and frame an unrelated module. The actual
[conversion](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/scope.rs#L215)
also uses a poisoning guard and deferred destruction; a metadata-only state
transition cannot discharge its Box reconstruction or destructor obligations.

### E9-4: Generated startup admission before typed restoration

**Independent source/artifact pilot; medium priority.** The root
[macro](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-macros/src/root.rs#L208)
emits catalog admission, `require_admission`, restore/init and target-digest
publication. The canonical
[Wasm transform](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-wasm/src/lib.rs#L538)
emits bootstrap/clean guards for KEEP, static reset/replay, `abi_admit == 1`,
then the original lifecycle export. These are two connected source artifacts,
not one pure digest function.

Prove the generated admission decision for install/current/predecessor/reject,
then inspect/verify the actual emitted wrapper's branch/call order against a
small explicitly stated operational contract. Rejected saved contracts must
reach neither typed restore nor target publication; restore failure must not
publish the target digest. Cover accepted predecessor conversion and normal
restore, not just rejection. Controls swap admission/restoration or bypass the
returned acceptance value in the consumed emission; token/string order tests
alone are insufficient. Keep Wasm32 and Wasm64 artifact identities distinct.

The installed source verifiers do not automatically prove the parser/encoder
transform or emitted Wasm semantics. A limited emitted-program interpreter/model
needs an exact translation/semantic connection before claiming a Wasm theorem.
A native generated-state check plus actual matching-target install/upgrade
tests is an honest fallback, still short of target refinement. This task is
independent of general payload ownership and can proceed while E9-3 develops.

## Later handoffs and execution policy

Hylix's concrete publication chain is Store `Context::finish` (loan checks,
pending-owner destruction, `FrameRecords::finish`), then context `using`, then
Arena `frame_finish` (slab/allocator publication), then WorkingSet flush. See
[Store finish](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-store/src/scope.rs#L185)
and [Arena finish](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-engine-hylix/src/arena.rs#L1007).
Actual record lookup/retirement and actual Arena publication are useful later
consumers; event markers in a Storage fixture do not establish those producers.
Normal returned business Err still finalizes the frame. A mutation/provider
failure must abort; discard is invalidation, not undo.

Keep one exclusive physical stable provider for the combined Hylix/Minima
domain. A leased Hylix virtual map, a Minima generation or a Store epoch does
not independently grant the same physical bytes. E9-1, E9-2, E9-3 and E9-4 can
start in separate source-owned worktrees because their first contracts state
their physical/representation premises. A complete shared partition waits for
the page producer, mapping and actual borrow bridges; it must not assume two
independently owned copies of the domain.

Preserve one synchronous upgrade with DTS and IC-owned rollback. No loan crosses
await; no local rollback journal, background conversion or partially migrated
call-denial mode is proposed. Qualify the complete installed upgrade's actual
budget, including teardown, startup, conversion, target validation, retirement,
flush and temporary coexistence. A fixed ordinary-call instruction constant is
not a universal upgrade allowance. Runtime fixes, if later found, require the
normal independent review and matched runtime/performance qualification.
