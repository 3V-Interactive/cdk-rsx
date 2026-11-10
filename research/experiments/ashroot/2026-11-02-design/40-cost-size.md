# IC execution cost and Wasm size review — 2 November 2026

Status: design research and tool discovery only. No Ashroot runtime, benchmark
canister, or server was built or run during this review. The immutable selected
PocketIC executable was hashed and queried with `--version` and `explain`.

## Recommendation

Use small typed schema/projection adapters around direct collection operations.
Keep the primary and index algorithms generic only over their actual stored
key/value/backend types; do not thread a table/schema marker through large
storage algorithms. Use static tuples or a small Rust declaration macro for the
closed schema. Keep no runtime schema registry, JSON parser, boxed hook list,
dynamic discovery or persistent callback pointer.

The ordinary single-row path should allocate no separate mutation-plan buffer:
borrow the old row, derive bounded old/new keys, check expected rejection, and
apply only changed projections. A schema with no indexes should reduce to its
primary operations. Relationship cascades require an explicit bounded worklist;
that extra cost should be paid only by the relationship operation.

These are hypotheses to test, not a zero-overhead claim. Generic specialization
can improve inlining while duplicating machine code for distinct concrete types.
The [Rust compiler guide](https://rustc-dev-guide.rust-lang.org/backend/monomorph.html)
describes that tradeoff. A thin projection shell plus shared storage kernel is
the first candidate; runtime-erased storage is a measured fallback, not the
starting architecture.

## Source and executable identities

| Item | Observed identity |
| --- | --- |
| Harness source | `b2cb4b9fb01073a3cd55131362fc226355b65853` |
| SDK source | `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b` |
| Local IC source HEAD | `49a94778d9aff90139cadc4f9c14b98b2aae42a4` |
| Local IC branch | `pocketic-memory-access-tracing` |
| Selected executable | `pocket-ic-server 16.1.0` |
| Executable SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Executable catalog SHA-256 | `593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8` |

The executable is available at
`playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic`.
It is a read-only executable (mode 0555); do not patch or chmod it. The present
IC working tree is a source reference, not evidence that this executable was
built from its current HEAD. In particular, `instrumentation.rs` has an
uncommitted local edit. No neighboring source was modified by this review.

Source files examined in the local IC tree:

| File beneath `/srv/shared/ic/` | SHA-256 of inspected working bytes |
| --- | --- |
| `rs/memory_tracker/src/deterministic.rs` | `e9377f7f1585506be3bf76d33aaa38815b4fd2b0b9165249cec6cf2c096a546c` |
| `rs/config/src/subnet_config.rs` | `e168eb929b47908879c25267334fb7105be7239f18590875760f3e27508ac4d6` |
| `rs/embedders/src/wasm_utils/instrumentation.rs` | `a3cffc8f1069cf1a62f77a12c768e476f54eed6ac39f523ecfcf53d4381a347f` |
| `rs/embedders/src/wasm_utils/system_api_replacements.rs` | `bcd14591d712e72cdb38a0813b5e72c3007efc43e9a18dbf36c376c464c38a42` |

## What actually dominates an operation

The selected executable's own `explain --compact` catalog reports 4-KiB logical
OS pages, 64-KiB native charged regions and application `page_overhead=5000`.
Its source-derived default example is 80,000 execution instructions for the
first native access to a region and another 80,000 for first dirtying. DTS
continuations preserve that execution epoch. These are configured/source-derived
rules printed by the selected binary, not newly measured Ashroot costs.

An extra temporary allocation can open another charged region. Removing one
allocation need not eliminate a region if other live objects still occupy it.
Consequently neither allocation counts nor Rust layout sizes alone establish
IC instruction gains. Index storage, update-key scratch and cascade worklists
must all be included in whole-call measurements.

The local source also shows separate weighted Wasm and dynamic-length charges:
bulk memory copy/fill has a static cost, then length-dependent work. Stable API
replacement paths charge transfer work and may also touch both stable and heap
regions. The first wholly untouched stable range can take a direct PageMap
copy path, while overlap can select native mapped copying. A repeated stable
read therefore need not have the same marginal cost as the first read.

The [IC System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#performance-counter)
defines the current-execution and call-context performance counters. Counters
inside the table body are useful attribution; they exclude earlier argument
handling and later reply/destruction work. The SDK's
[benchmark rules](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/benchmarks.md) and
[profiling rules](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/docs/profiling.md) require complete execution
totals with page/API work included, alongside the body interval.

## Keep the mutation kernel small

1. Read the primary row once for ordinary replacement. Compute each old/new key
   once. Do not copy a whole row merely to discover its indexed fields.
2. Skip an index mutation when its projected key is unchanged. Equality must
   agree with that index's stored interpretation; comparing an unrelated hash
   is insufficient.
3. A nonunique ordered index stores `(projected_key, primary_id)`. A unique
   index uses direct key ownership lookup. Avoid a second row read when an
   index can directly establish the conflicting owner, but retain any checks
   required by the declared ID/reuse contract.
4. Run primary/existence/unique/FK validation before mutation. Once commit
   starts, unexpected storage/invariant failures trap. Returned errors do not
   undo preceding Store mutations. The
   [IC security model](https://docs.internetcomputer.org/concepts/security/#callback-traps-and-partial-rollback)
   explains why rollback applies to the current execution, with prior async
   segments remaining committed.
5. Keep expected errors compact and typed. Do not allocate formatted strings
   on every successful operation or pull formatting/serialization into the
   core table crate merely to name a schema or constraint.
6. Preserve backend-specific read capabilities. An ordered range should stay
   an iterator/callback over the real B-tree; do not materialize every match
   before yielding top 100. A spatial adapter must keep its spatial algorithm.
7. Keep checked batches and their error semantics explicit. A batch performs
   the same successful logical operations in both arms; stopping at a failure
   cannot be compared to a control that completed the suffix.

The current Hylix B-tree reads only searched keys and selected values, moves
encoded live planes during structural edits, and transfers returned owners.
An integrity wrapper should use those paths rather than reconstructing nodes
or cloning decoded offset handles. See
[Hylix map](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/map.rs) and
[temporary owners](https://github.com/Neutrinomic/cdk-rsx/blob/d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b/ver1/crates/cdk-rsx-collections/src/hylix/ownership.rs).
Reuse one Store frame across involved modules; existing frame-local record
caching should serve repeated field accesses.

## Minima and mixed-engine operations

The user explicitly requires Nyxus, Hylix and Minima, including a mixed database.
The existing Minima collections include mutable fixed slots and bitmaps, but no
general mutable ordered map. Building another B-tree just to make the initial
adapter look uniform would add a large algorithm, proof and Wasm surface.

A practical first Minima row adapter is `SlotArena<Row>` for actual stable row
payloads plus a native retained `Map<Id, SlotAddress>` primary-key directory.
Its ordered/unique/foreign indexes can reuse admitted native B-tree sets. This
is an explicitly **hybrid Minima backend**: payload is Minima stable storage;
primary-key directory and secondary indexes are native retained storage. It
must not be described as a fully stable B-tree. A bounded exact bitmap adapter
is another available Minima capability, but is not a general composite-key or
spatial index and should not be forced into that role.

Keep the directory payload compact. Every row in a SlotArena shares one
collection identity, so store only `(slot_index, generation)` in the directory
and reconstruct `SlotId::new(slots.identity(), index, generation)` at access.
This uses 16 payload bytes rather than repeating the complete CollectionId for
every row. Both generation and owner checks remain intact. The SlotArena API
already supports that reconstruction. This is a source-level representation
choice requiring measurement, not a proven IC gain.

`SlotArena::get` fetches header and complete fixed row in one provider read.
`set` checks its header then writes the payload; fresh allocation needs no old
payload read, while reused slots validate their free header. Ordinary replacement
should keep the existing slot identity and use `set`, avoiding remove/allocate
traffic. Actual removal retires that slot generation before directory removal.
Rows follow Minima `Fixed`'s resource-free stable encoding contract and width
bound; no general native owning Row clone/adoption is inferred.

One operation can reuse one lazily initialized 4-KiB NodeBuffer across every
Minima row access. End provider/workspace borrows before calling a projection
or another table. Check `storage.same_root(&saved_root)` before operations;
do not repeatedly clone Root merely to test identity, since Root clone updates
a retained reference count. A Context containing inline `Option<NodeBuffer>`
still enlarges stack frames when the Minima feature is built, even for an
operation that never initializes it. Compare that candidate against lazy boxed
workspace or an explicitly borrowed transient provider workspace; report any
Nyxus/Hylix effect rather than promising unused-engine overhead away.

The implementation selection now keeps the NodeBuffer behind a transient
provider-owned `Rc<RefCell<NodeBuffer>>`, with only an optional `RefMut` in the
operation Context. This avoids embedding the full buffer in every frame. The
provider initializes it once at binding; the operation acquires it lazily and
reuses it. Actual measurement must still include its backing allocation and
first-touch costs.

Minima owns the sole physical stable capability when sharing with Hylix.
Hylix receives `Arena::hylix_memory()` from that authority; it must not independently
acquire physical StableMemory. Keep the Root descriptor admitted in private
root-attached memory and recreate only the transient provider on restoration.
The executable reference is the
[engine composition fixture](../../../../tests/canisters/engine-composition-probe/src/root/mod.rs).

For mixed operations, preflight all participating modules under one Actor frame
and one database operation gate, release each data/provider guard before opening
the next, and commit under the same IC rollback boundary. The Minima and Hylix
logical stores remain separate even though they share physical authority. Measure
mixed parent/child directions separately: stable parent existence checks and
stable dependent deletion need different I/O.

The selected architecture now privately owns the complete closed tuple of table
attachments. If all strong references are internal to that database, retiring
the entire database can retire all participating rows together without per-row
FK checks or nonempty Drop fences. Individual table extraction/removal must
remain unavailable. Strong references outside that closed domain would invalidate
this simplification. Per-row removal and clear still use their declared policies.

## Cascades and reverse lookups

Every FK needs complete reverse lookup. Reuse an already-declared exact or
compatible ordered-prefix index when possible. Otherwise declare the extra
reverse storage and include its updates and size in all measurements. A scan
over all primary rows is not an acceptable hidden implementation of restrict.

For restrict, test existence of one dependent rather than counting all of them
when the error contract does not require a count. For cascade, collect bounded
typed row identities, deduplicate diamond paths, and validate restrictions
under precisely documented semantics. Avoid recursive calls that duplicate
work or overflow with depth. A fixed number of rows staged at a time does not
bound total traversal work.

Bound visited rows, edges, index deltas and scratch bytes, not only deleted rows.
A dense graph may require large discovery work even when its final deleted set
is small. Boundary rejection must happen before mutation. Keeping an atomic
cascade across messages is a different protocol; do not silently add await or
change ordinary reads to hide incomplete deletion.

The bounded plan is read/intent data, not an undo journal. Let it borrow caller
scratch or use one ordinary transient allocation with explicit capacity. Do not
make every indexed insert pay for a generic graph-operation context.

## Wasm size strategy

Separate the optional crate from the SDK facade and current collections. Existing
apps must acquire no automatic registry, lifecycle hook or linked feature. Add
no Serde, Candid, query-language parser or dynamic schema dependency to core.

Use small static adapters for projection and capability selection. Keep sizable
search, mutation and cascade algorithms free of redundant schema parameters.
Two indexes with the same stored key/ID/backend may then reuse the same kernel
instantiation even when their projection types differ. Compile-time schema
closure and constant validation belong outside the per-write path.

Avoid blanket `#[inline(always)]`, large generated per-table CRUD bodies and
one generic closure-heavy query pipeline per endpoint. Inline tiny projections
when useful; let LLVM choose for larger helpers, then inspect actual outputs.
Do not introduce a trait-object dispatch layer purely on the assumption that
monomorphization will bloat: measure both size and execution before selecting
that tradeoff. Function pointers and vtables may exist transiently but must not
enter admitted memory.

Keep the workspace's normal canonical release flags (`opt-level=3`, thin LTO,
one codegen unit, aborting Wasm panics) fixed across ordinary controls. The
[Cargo profile reference](https://doc.rust-lang.org/cargo/reference/profiles.html#lto)
describes LTO/codegen choices. An `opt-level="s"` or `"z"` challenger is a
separate profile experiment and must earn any instruction regression; it is
not a substitute for keeping the architecture lean.

Measure raw bytes, prepared installed bytes, code-section bytes and deterministic
gzip transport bytes separately. A dependency's source size is not linked Wasm
size, and gzip savings do not reduce the executable's memory-access charges.
Preserve interface and contract differences that explain custom/data sections.

## Exact control matrix

Use one fixture workload and independent complete-state oracle, with separate
artifacts for equivalent handwritten storage and Ashroot storage. They must
maintain the same indexes, foreign keys, validations and failure semantics.
Comparing an indexed/checked table to an unchecked map measures added features,
not wrapper overhead. Keep such a bare-map row as separately labelled context.

| Dimension | Required populations |
| --- | --- |
| Optionality | Existing direct-collection image; unused optional dependency; used table with zero indexes |
| Schema scale | 1, 4 and 8 table types; equal and distinct stored key shapes; reject unsupported 16-table declaration at compilation |
| Index count | 0, 1, 4 and 8 indexes, including ordered and unique |
| Rows | 1,000, 10,000 and 100,000 committed rows; report capacity admission limits |
| Keys | Numeric scalar, composite numeric and bounded text; tie-heavy score distribution |
| Operations | Get hit/miss, insert, replace with 0/1/all changed projections, remove, clear |
| Queries | Top 100 IDs, top 100 full rows, bounded range/pagination; distinguish row lookup cost |
| Expected failures | Duplicate PK, duplicate unique key, missing FK target and restricted delete |
| Relationships | Parent with 0/1/100/1,000 dependents; two levels, diamond, bound and cycle rejection |
| Bulk | Actual N1/N100 checked batches; identical prefix/atomicity policy per arm |
| Engines | Nyxus, Hylix and hybrid Minima separately; homogeneous and mixed three-engine databases |
| Mixed relationships | Each parent/source engine direction, one physical stable authority, row/index exactness after traps and KEEP |
| Migration | Add/change/drop index, populated rebuild, duplicate-new-unique rejection, post-KEEP writes |

For each measured row, record actual successful operations, rejected operations,
full-state/index/relation verification, body instructions, complete replicated
instructions, included heap/stable page costs with coverage flags, cycles,
latency scope, grown Wasm/stable capacity and installed module hash. Preserve
individual samples and failed attempts. Use at least two independent fresh-state
samples for deterministic instruction comparisons; separate >=30-sample timing
cohorts if reporting host latency distributions. Host time is diagnostic and
does not establish mainnet throughput.

The matrix can be staged: representative normal-path screen first; full relevant
families and adversarial/lifecycle gates for the selected implementation. Do not
claim unrun cells. The initial size acceptance condition is no unexpected
optional-path code and modest explained overhead over the equivalent manual
fixture; select a numeric budget after the first faithful baseline exists.

This optional library does not itself change existing RRT/RRts/SDK execution.
If implementation touches shared runtime, Store, allocator or existing workload
code, matched complete Heavy16 qualification becomes required. Otherwise a fresh
Ashroot complete application/control matrix and lifecycle gates directly answer
the new library's question; historical Heavy16 totals are not its evidence.

## Available build and measurement path

Root owns all manifests, lockfile changes and Cargo targets. A suitable new target
is `ashroot/tmp/target-qualification`; it must have one active owner. Source
`tools/env.sh` after setting the task target, use locked offline metadata with
dependencies, and retain checksum/content freshness. Do not borrow another
process's target or remove any existing locks. The canonical builder's advisory
locks coordinate its cooperating writers, not unrelated bare Cargo processes.

Build real fixtures with
`cdk-rsx/ver1/tools/build-app.py --manifest-path ... --package ... --out-dir NEW_DIRECTORY --offline --locked`.
The builder creates native Wire descriptors, actual wasm64 code and prepared
checked startup. Raw Cargo Wasm is not a lifecycle-qualified artifact. Both
control and candidate need the same compiler/profile/target/source-path policy;
KEEP candidates additionally need compatible exact admission inputs.

For actual costs, reuse
[the owned-session measurement helper](../../../../benches/minima-graph/measurement.mjs)
and its `traceCall` export. It hashes the selected executable, creates its own
auto-port server/instance, records catalog/settings and exports exact per-call
traces. Use a fresh output directory and `expectedCalls` so cached/absent Wasm
execution is visible. It shuts down only its own server and temporary state.
Do not attach to, clear or delete somebody else's server/viewer/capture.

The committed host package is `tests/pocketic`; its `node_modules` was absent
during this review. Root may install its committed lock with
`npm ci --ignore-scripts --prefix tests/pocketic`. Node v24.22.1 and Bun are
available. Record actual dependency/package hashes in run receipts.

The inherited loader environment initially made even `--version` fail by mixing
the executable's glibc 2.40 interpreter with a glibc 2.42 `libpthread`. The exact
unchanged executable succeeds with `LD_LIBRARY_PATH` and `LD_PRELOAD` removed
from the spawned process environment. Use that sanitized environment for the
measurement runner and record the choice; never rewrite the frozen binary.

Capture exact source receipts including both harness and SDK identities, dirty
source closure hashes, lockfiles, compiler/build commands, interfaces, raw and
prepared Wasm hashes/sizes, server catalog and complete trace/audit coverage.
Keep fresh outputs and preserve failed builds/runs. No old absolute-path receipt
qualifies a new checkout or artifact.

## Review decision

The small static design is suitable to implement once the integrity/API review
closes authority and lifecycle rules. The decisive optimization opportunities
are changed-key deltas, one primary decode, direct unique ownership lookup,
reverse-index seeks, avoiding per-write graph plans and avoiding large schema-
specialized kernels. Each preserves useful work; none requires weakened
integrity, heap-only persistence or a local rollback mechanism.

## Implementation source review follow-up

The selected Minima adapter follows the compact hybrid representation above.
Replacement keeps the existing slot and uses `SlotArena::set`; Minima removal
must perform a second row decode inside the existing SDK `SlotArena::remove`
after deriving its old index keys. The SDK has no checked discard-only removal,
so avoiding that decode would require an SDK API change and is outside this
optional library's scope. Hylix `contains_key` delegates to `get`, so switching
the adapter to that spelling alone would not remove stable row decoding either.

The fixture at `tests/canisters/ashroot-probe` now supplies separate native,
mixed and equivalent native handwritten-control feature images. Its runner
checks every row and every secondary/reverse index against a host oracle,
expected rejection without mutation, bounded diamond deletion, complete clear,
update traps and populated KEEP. Separate V2 images exercise populated index
rebuilds, three engine changes, duplicate-new-unique conversion failure and
post-conversion rollback. These sources and runner support qualification;
their existence does not establish that any build or execution passed. The
larger scale/query/timing matrix above remains explicit work beyond the first
representative screen, and no unrun cell should be inferred from source review.
