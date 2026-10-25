# Payload-derived ownership and bounded trace plans

This research proposes removing the duplicated outgoing ownership index for
selected ranked native resources while keeping exact eager inbound counts.
It is not implemented, benchmarked or qualified. It is independent of the
message-finalization proposal. The next frozen combined RRT build remains the
measurement priority.

## What exists today

Native slots already enumerate their owning identities through
`Retained::visit_references`. `ReferenceChanges` collects old/new occurrences,
sorts by identity, cancels equal occurrences, then retains additions before
releasing removals. `same_references` already avoids this work when it can prove
that the multiset is unchanged. `Native::lower` allocates dynamic payloads;
`Native::lift` reconstructs application values. A reclaimer should not call
`lift` merely to discover references.

Store nevertheless duplicates those references in an outgoing Patricia trie
per source resource. It is **one leaf per distinct source→target pair with a
multiplicity count**, not one leaf per alias. The leaf also carried reverse
links for cycle checks; candidate `4f255682` omits those links for ranked targets,
but retains the outgoing trie and exact inbound counts. Ranked sources must
reference strictly lower ranked targets, so their outgoing payload cannot form
a cycle. Unrestricted graphs retain their separate exact cycle-check needs.

Sources: [native slots and reference changes](../../ver1/crates/cdk-rsx-store/src/retained.rs),
[native Cell](../../ver1/crates/cdk-rsx-store/src/retained/cell.rs),
[immutable native slices](../../ver1/crates/cdk-rsx-store/src/retained/dynamic.rs),
and [outgoing graph machinery](../../ver1/crates/cdk-rsx-store/src/storage/graph.rs).

The trie lets Store reclaim any retired resource without knowing its payload
layout: remove one counted edge, optionally dispose its child, then free its
private allocations, and finally recycle its descriptor. This includes resources
whose old application type is no longer reachable from the active root. That
layout independence is a substantial property, not incidental duplication.

## Concrete costs and limits of the evidence

A leaf requests 64 bytes, and an internal branch requests 48 bytes. Both have a
64-byte allocation header and round up to the current 256-byte minimum block.
A nonempty binary trie with `n` distinct targets therefore reserves
`256 × (2n − 1)` bytes for its leaves and branches, excluding descriptor and arena
metadata. One target costs 256 bytes, two cost 768, and three cost 1,280.
Multiple aliases of one child still share one leaf. Removing that index can
reduce metadata reads/writes, allocator links, allocation authority traffic and
Wasm memory-tracking charges. It does not remove the native payload or target
identity/inbound-count updates. The ranked-edge candidate currently does not
shrink these 64-byte leaves.

The corrected eight-cell fine profile attributes the following globally
exclusive work in the **older prepared-priority** runtime:

| Category | Invocations | Instructions | Share |
| --- | ---: | ---: | ---: |
| Ownership release | 1,544,400 | 137,187,511,826 | 8.280% |
| Ownership retain | 2,258,400 | 104,200,824,645 | 6.289% |
| Reclamation | 1,538,099 | 114,400,729,672 | 6.904% |
| Allocation | 5,836,171 | 97,216,873,027 | 5.867% |

Those categories total 27.340% of that diagnostic total. This is a broad area of
interest, not an achievable saving: target counts remain necessary, allocation
includes real data, and reclamation includes freeing real payload. The fine
probe itself adds 8.287% instructions and perturbs scheduling. It predates the
latest inline and ranked candidates and does not separate edge allocations from
payload allocations or report per-source ownership. Removing the trie therefore
has a plausible large memory benefit and a measurable instruction hypothesis,
but the evidence does not establish a speedup or close the remaining 7.359×
whole-heavy instruction gap to Motoko.
[Profile evidence](instruction-profile/2026-10-18/detail-8-receipt.json).

## Preserve the ownership contract

Keep exact target inbound counts and target identity/owner/rank checks on every
published delta. A copied Rust handle still does not pin an object. Shared
children die only after the final owning occurrence disappears. Moving a slot
inside a collection must produce no ownership delta. Removing one alias must
remove exactly one count; replacement still attaches before detaching.

Only a checked typed publication may adjust counts without an outgoing pair
index. The current generic `release(from, to)` verifies that the source actually
owns that target through its trie. Deleting that proof while leaving the safe
raw API unchanged would allow subtraction of another source's counts. A new
trusted collection publication capability must derive the exact old/new slots
from admitted source storage, or otherwise carry a checked ownership-change
proof. Opaque/private slot fields and unsafe collection-author contracts matter;
they do not excuse exposing an unchecked decrement to ordinary application code.
Source revisions must still invalidate stale views when a real publication
changes the payload or ownership graph. Raw resources with explicit arbitrary
retaining edges still need explicit edge evidence. This is a valid current resource kind, not a legacy-format adapter.

Retirement must seal the payload against application mutation until tracing is
complete. A bounded step reads a bounded part of that payload, releases exact
counts, persists progress and queues newly unreferenced children. It does not
recursively trace a descendant in the same step. Do not free a block needed by a
later cursor step, read inactive union storage, scan obsolete copies in free
slots, or recreate ownership by replaying already consumed slots after restart.
IC rollback must publish payload/cursor/count changes together. No local journal
is required.

## Two ways to know the old payload layout

A closed compiled trace catalog can dispatch a static generated handler by an
exact resource-layout identity. Collections keep their private traversal code;
Store calls a generic infrastructure interface and never depends on Collections.
There must be no unchecked dynamic plugin registration and no persisted Rust
function pointer. Contract hashes are evidence of equality, not executable
layout descriptions. Kind plus a truncated schema key needs a compiled collision
proof or a stronger exact identity.

This catalog has a closure problem: a temporary `Cell<T>` or `NativeSlice<T>` may
be constructed and retired during an update even though `T` is absent from the
active root's reachable type graph. Future binaries may also no longer reference
that type. Root-schema reachability alone does not enumerate every legal retired
layout. Explicitly compile every still-needed old trace plan, or require a
bounded pre-upgrade drain before removing one. Keeping all historical Rust
application definitions forever is not an acceptable substitute.

A persisted **bounded trace plan** avoids that source-retention requirement.
The constructor emits an immutable plan from static checked layout metadata;
the resource retains its plan identity until both its outgoing references and
payload allocations have been consumed. A small versioned Store interpreter
reads old payloads using the saved plan, not new Rust `T` or a new collection
implementation. Plans and their use counts belong to Store metadata, with no
independent application root or second persistence system.

Deduplicate plans once per representation. Copying a full program into every
resource could consume the index savings. A new resource can use an admitted
immutable plan ID; the descriptor need not carry a native function address.
Creation of a previously unused plan can validate/store it once, while subsequent
constructors reuse a bounded cached admission. Plan identity must cover slot
size, alignment, tags, offsets, reference identity ABI, segment/header geometry,
and interpretation version. Private plan bytes cannot be changed through an
application collection view.

## A deliberately small initial instruction set

Start with fixed native Cells and immutable native Slices; mutable collection
pools are a later design. Useful plan operations are:

- A reference at a fixed byte offset: load its full resource identity and emit
  one occurrence, without following the target's payload.
- A tagged choice: inspect only the active Option/enum case, then enter its
  frozen subplan. Inactive payload bytes are never interpreted.
- A fixed array or length/stride range: resume at a saved element/field index,
  charging each inspected slot/tag/reference to the work budget.
- The current immutable slice's inline or segmented range: bounds-check the
  saved directory geometry and resume by segment and element. Reference-free
  byte/text payloads skip tracing entirely and proceed to ordinary bounded free.

The interpreter needs no application calls, timers, clock, network, Candid decode,
heap-value reconstruction, type discovery or schema graph scan. Generated plans
must establish maximum stack/cursor requirements and instruction validity before
normal use. Dynamic length/address checks remain necessary where persisted
state can be corrupt or stale. Cursor indices and plan-relative offsets survive
KEEP; host pointers and compiler function addresses do not.

A generic arbitrary-loop bytecode engine would be too broad for this first
experiment. Make iteration structurally bounded by checked payload lengths and
explicit per-step work. Reusing existing allocation admission/range authority is
preferable to introducing a second memory validator. Programs are emitted by
trusted compiled constructors, not supplied by peers or application messages.

## Why collection live-slot rules are harder

A native B-tree stores entries only in the first `count` slots of each live node.
Splits, rotations and free lists leave old bytes outside that logical range.
Its physical allocation groups also contain directory, pool and unused nodes.
Scanning every allocation would double-release stale copied values.
`Map::clear` explicitly visits current entries for owning types before resetting
its root/used/free metadata; physical content is not the live reference set.
[Native map layout, writer and clear](../../ver1/crates/cdk-rsx-collections/src/retained/map.rs).

Deque and ring plans similarly need head/tail/wrap and live-length rules; hash
plans need occupied-entry rules; vectors/logs need initialized-length and segment
rules. These are collection representation contracts. Either a frozen plan must
express the private live traversal or the collection provides a separately
frozen bounded reclaim machine. Adding general pointer arithmetic, branches,
backtracking and arbitrary mutation to support all containers greatly increases
interpreter complexity. Do not claim the simple Cell/Slice plan already solves
pooled collections.

Current counted tries also aggregate reclamation: a million aliases from one
source to one target can be released by removing one counted edge. A payload
scanner may need a million element visits. Aggregate a bounded chunk with
checked counts where useful, but do not construct an unbounded full-resource
BTreeMap during one reclaim call. Read-only scalar slots can be skipped by static
proof; live owning slots cannot. Preserve bounded latency, cleanup progress and
unchanged admission/memory limits under high multiplicity. If the work-unit
meaning changes, native maintenance tests and the scheduler's automatic reclaim
budget need explicit evidence, not a relabelled unit count.

## KEEP and layout evolution

A saved plan must remain available for active **and retired** resources. Deleting
an application field, converting a module, changing a collection layout, or
changing the current root contract does not finish an older resource's cursor.
Changing the plan before its old bytes are consumed would reinterpret its layout.
A new representation receives a new plan; old resources finish under their saved
one. Track plan uses in Store metadata so an unused plan can retire only after
all active/retired users are gone. This avoids an ever-growing table of obsolete
programs, but adds metadata/count work that must be measured.

The interpreter's supported instruction versions are part of the checked Store
format. Reject an unsupported required reader version before interpreting
payloads; do not silently substitute the current layout. An aggregate required
version or validated manifest can support constant-time startup validation;
there is no reason to scan the entire ownership graph at startup. Abandoned
prototype layouts should use a clean format rejection, as with the ranked
candidate, not adapters. Future intentional versioned KEEP scenarios require an
explicit stable plan/interpreter contract.

The current actor install/open/upgrade path drains the retirement queue
synchronously. A scanner could make that drain much more expensive than the
current counted-edge drain, especially for repeated aliases. It cannot rely on
a future timer during an installation. Qualify the install instruction bound or
complete bounded cleanup before upgrading; preserving only successful small
KEEP cases is insufficient.
[Actor installation and drain](../../ver1/crates/cdk-rsx-store/src/module/actor.rs).

## What Motoko does and does not demonstrate

The reviewed Motoko RTS walks tagged heap objects and pointer-valued fields;
its array visitor supports suffix slicing. Those uniform tagged representations
are why a common runtime visitor can inspect them. Arbitrary native Rust slots
are not uniform tagged `Value` arrays, so their exact trace metadata is still
needed. This is structural evidence from the read-only compiler checkout
`b93f048c`, not proof of identical code in the measured `9f6ebeedc` compiler.
[Official RTS visitor](https://raw.githubusercontent.com/dfinity/motoko/master/rts/motoko-rts/src/visitor/enhanced.rs).

Motoko's persisted `TypeDescriptor` contains Candid type blobs and relative
offsets for upgrade compatibility. It is not the GC pointer-visitor program.
Its relocatable representation is useful inspiration for a saved plan, but does
not prove a new RSX interpreter's correctness or cost.
[Official type compatibility descriptor](https://raw.githubusercontent.com/dfinity/motoko/master/rts/motoko-rts/src/persistence/compatibility.rs).

The relevant IC cost is the complete metered instruction total, including
memory tracking over metadata and scanned payload pages. A plan can save dirty
metadata traffic but also touch cold payload pages during reclamation. Do not
infer round allowance from cycles, count data shifted after a timer as free, or
trade away callback/rollback/KEEP behavior. Use the pinned PocketIC16 counter
scope already qualified in the instruction report.

## Next experiment after the current combined candidate

Measure constructor/change/reclaim counts and metadata bytes for fixed-slot
Cells and immutable Slices, distinguishing reference-free, distinct references,
and many aliases of the same child. Compare eager inbound counts plus saved
plans against the current ranked-edge implementation, with existing count/size
limits unchanged. Include a large cold payload to expose tracing page charges.
The profile needs separate outgoing-edge lookup/allocation/free work and target
count updates before assigning a projected saving.

Qualify partial reclaim interrupted by KEEP and traps, shared aliases across
root modules and both arenas, stale identities, inactive union cases, multiple
slice segments, high alias multiplicity, an ephemeral type absent from the root
schema, conversion with a still-retired old layout, malformed/unsupported plans,
and post-rejection writes. Then use the existing short exact-work screen and
unchanged full RRT and broad SDK gates. Keep this proposal separate from the
already frozen inline/ranked/parity integration; there is no need to build a
second expensive Fourcans artifact before that integration is measured.

The [smaller counted-index allocation review](graph-allocation-2026-10-18.md)
compares a global 128-byte minimum, private/shared graph pools and a descriptor
inline first edge. Those are simpler independent candidates to measure before
selecting a new persisted trace interpreter.
