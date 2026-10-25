# Scoped stable temporary owners

Lane: `store-round2/ownership`, base `6a19090e`. This slice leaves the retained
Store directory, module anchors, fixed codec layouts and existing collection
algorithms intact. It is automatic cleanup for **wrapped temporary owners**,
not a stable carrier Drop overhaul or a heap-independent root.

## Implemented boundary

`stable::ownership::scope` lends a lexical `Owners` brand inside the active
write frame. `Owned<'scope,T>` has no Codec, StableValue, Clone, DerefMut or
generic consuming extraction. Three compile-fail examples reject encoding it,
escaping the scope and moving through mutable dereference. A sealed `Plain`
bound admits only known resource-free scalar/array/optional values.
Plain remains sealed; custom Copy records do not implicitly prove resource-free
ownership. Named records now use the separate structural OwnedRecord derive
and typed field owners described below.

Known-owning constructors, explicit `share`, mutable-field `take`, and Map/Queue
remove/pop create temporary owners. Unused normal Drop retires exactly that
edge. Collection insertion and mutable-field replacement consume the wrapper;
replacement returns a wrapper for the displaced owner, so ignoring it reclaims
the old resources. Tuple split/pair support typed field movement in small record
conversions. A fixed-record V1-to-V2 test changes a row shape and scalar while
preserving an immutable child handle and an unchanged queue's exact descriptor.

The raw carrier boundary remains explicit. A mutable field handed to `replace`
must belong to an actual owner whose enclosing record is published, moved or
retired. Raw Codec decode can manufacture inert snapshots of the same carrier
type; this layer cannot infer that distinction. It therefore offers no generic
safe adoption of `T`. Named record decomposition/building uses a typed schema
field view rather than an automatic retain/retire diff. Existing raw APIs remain the low-level
substrate and are not advertised as automatically reclaimed.

There is one transient ContextLoan per lexical scope and per live wrapper,
acquired before owning mutation. There are no new stable bytes, object entries,
root scans, per-read retains, ownership graph or local journal. Wrappers and
their tokens allocate no native heap backing. Existing carrier reads and query
snapshots take no new ownership path.

The token stays live throughout transfer/publication. A failed constructor,
optional removal or disposal cannot escape failure merely because native code
catches its panic inside the ownership scope. Empty pending wrappers are created
before mutation, and disposal has an unwind sentinel. Both retain an outstanding
foundation loan on unwind, forcing frame rejection and quarantine. The IC rolls
back bytes and TLS; native tests restore the complete provider, source carrier
and test allocation ledger before the unsafe test-host rollback reset.

## Native qualification

Target: `/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator`.
Output: `/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/ownership-native.log`.
Pinned compiler and content fingerprints come from `ver1/tools/env.sh`.

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/allocator
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/ownership
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-collections --message-format=short -- --nocapture
```

All 29 native tests and six doctests pass. Seven new native cases cover abandoned
constructors, displaced/removed owners, counted sharing and movement, eight
query-image comparisons, query construction rejection before writes, forgotten
owners, caught partial-conversion panic, injected constructor/disposal write
panic caught inside the ownership scope, full host restoration and reuse, and
owner-local fixed-record conversion. The counting Storage wraps the actual
Arena; its Memory provider counts all byte calls, including allocator traffic.
Every final allocation has exactly one retirement and live stable payload bytes
return to zero. Existing mutable-guard epoch/alias/reclamation cases still pass.

Actual Wasm install/rollback/KEEP and the selected DTS conversion now pass as
described below. Ordinary completion leaves no new static registry or heap
buffer, and the checked SDK teardown passes with the new owner operations.

## Migration screening, not a fast default

An initial optional pop-first/insert streaming transform was screened on 10,000
rows of `Map<u64,(u64,Shared<Blob>)>`, incrementing the scalar and moving each
immutable payload. The control builds a complete target with explicit shares,
then retires the source. These are native provider operations, not IC instruction
counts. Logical live payload excludes allocator headers/slack; high-water includes
the allocator's entire admitted address extent.

| Measure | Source | Pop/insert stream | Build then retire |
| --- | ---: | ---: | ---: |
| Peak live stable payload bytes | 1,408,504 | 1,408,504 | 2,417,008 |
| Stable address high-water bytes | 2,330,112 | 2,330,112 | 3,696,128 |
| Provider reads | — | 100,239 | 87,918 |
| Provider read bytes | — | 112,813,560 | 50,827,472 |
| Provider writes | — | 26,677 | 35,324 |
| Provider write bytes | — | 35,330,456 | 18,324,720 |

Initial screen log: `rrt/tmp/store-round2/ownership/native.log` (pre-hardening
sketch on this base). It establishes the space-versus-byte tradeoff, not an
exact-source IC qualification. The generic transform remains outside this first
ownership commit. Its O(n log n) repeated path/codec work is not promoted as the
migration default. Follow-up: consuming in-order drain plus a sorted builder,
using bounded tree-spine scratch and progressively freeing consumed nodes.
Known row counts permit a balanced shape whose final nodes meet minimum degree;
the proof and boundary tests must accompany that implementation.

## Counted key-preserving builder candidate

Follow-up source uses diagnostic `23a87746` and encoded Map frames from
`4fdb6f0a`. `transform::values` consumes exactly one value per existing key;
the key type, order and count remain fixed. This narrower contract permits an
in-order drain which reads each source node once, decodes only its next row and
frees each exhausted node. The target writes each new node once in postorder.
All traversal frames and partially built nodes disappear when the operation
ends; their memory is bounded by source/target heights and compiled fanouts.
Unchanged payloads move without a refcount write. No stable node format changes.

For maximum fanout f and minimum t=f/2, a nonroot height-h subtree has between
t^(h+1)-1 and f^(h+1)-1 keys. The builder chooses the least height that fits the
known row count. At an internal node it chooses a child count c satisfying
c*(minimumChild+1) <= n+1 <= c*(maximumChild+1), with c>=t (root c>=2), then
distributes n-(c-1) keys evenly among those children. Thus each child is within
its legal range before construction. The last leaf cannot become underfull;
there is no tail repair or mutable right-spine redistribution. The tree-spine
workspace holds at most one encoded source node and one partial target node per
level, plus the single callback input/output. User callback allocations are
additional and must obey the application's limits.

The same 10,000-row native screen now compares all three paths on that exact
encoded-Map candidate. Provider counts include allocator headers/free lists.

| Measure | Counted builder | Pop/insert stream | Build then retire |
| --- | ---: | ---: | ---: |
| Peak live stable payload bytes | 1,408,504 | 1,408,504 | 2,417,008 |
| Final target live payload bytes | 900,472 | 1,408,504 | 1,408,504 |
| Stable address high-water bytes | 2,330,112 | 2,330,112 | 3,696,128 |
| Provider reads | 3,325 | 121,500 | 109,179 |
| Provider read bytes | 1,051,072 | 145,300,368 | 83,314,280 |
| Provider writes | 2,658 | 26,677 | 35,324 |
| Provider write bytes | 527,072 | 35,330,456 | 18,324,720 |

The denser target has 331 nodes versus 667 from repeated sorted insertion;
immutable payload allocations are unchanged. This is a native byte/call screen,
not an IC instruction or DTS acceptance claim. The general `transform::map`
remains an explicit O(n log n) option when filtering or changing keys is needed.

Logs are `rrt/tmp/store-round2/ownership/bulk-native.log` and
`bulk-focused.log`, with the same absolute target/environment above. The full
collections suite passes 35 native tests and six doctests. New shape tests cover
counts 0..4095 at fanouts 4/6/8/16/32 plus u32/u64 count limits without giant
allocation. Actual builds cover counts 0..159 and boundaries through 1025,
changing fanout from 32 to 4 with a 1KiB row field, carrier reopen, reads,
rotations/merges and deletion to empty. Callback panic and a write failure after
partial target publication, caught inside the scope, both force complete frame
rejection and host image/source-carrier restoration. All payloads remain live
once and final retirement balances every allocation. The new source files are
explicitly included in the Collections policy hash.

## Actual IC qualification

The selected fixture is `ver1/canisters/stable-probe`, source commit
`3c0c41de7f1c9a3592e9198d2585a63933688856`. It includes the owner declarations
from `be197097`; it is independent of the later `read_with` performance change.
The four canonical artifacts are in
`/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts`, stems
`ownership-v1`, `ownership-v2`, `ownership-bulk-upgrade`, and
`ownership-bulk-trap`. Every manifest records unchanged source throughout the
build and 308 checked inputs. The physical build target was exclusively leased
at `/srv/shared/code/icrustmem/ver1/target` and explicitly returned after the
four pipelines exited; no artifacts were copied from another source build.

The ordinary v1-to-v2 path retains the exact 80-byte Map/Queue/Shared<Cell>
carrier. The separate `bulk-upgrade` feature compacts only on the first v1-to-v2
restore; it does not alter frozen memory declarations or repeat on v2 KEEP.
Its counter is a qualification-only transient scalar, reset at teardown. A
bounded summary query permits large-population checks without serializing the
whole map into one reply. No query owns a new persisted edge.

The 10,000-row receipt is
`/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/ic-10000-short/result.json`.
Its five gates pass: construction/sharing/replacement/removal/pop with exact
small-record values and refcounts; identity compaction; eight read-only query
image comparisons; forgotten temporary-owner rejection plus late retirement
trap with complete stable-image rollback; exact v1 KEEP, ordinary owner-local
conversion with exact carriers, and exact v2 KEEP; and post-compaction upgrade
trap with complete source image/code restoration followed by successful retry.
The exact forgotten-owner failure is `stable context has live collection
guards` with `CanisterCalledTrap`. The checked old-code teardown admits no
remaining Global allocation from the new wrappers.

| Population | Transform counter delta | Finished post_upgrade instructions | Install rounds | Stable high-water before/after |
| --- | ---: | ---: | ---: | ---: |
| 10,000 | 25,375,289 | 46,286,646 | 1 | 3,696,832 |
| 1,000,000 | 2,443,920,042 | 2,464,831,399 | 2 | 331,643,072 |

The observed small-run slope suggested that 500,000 rows would remain below a
slice. The one-million-row gate was selected to cross that threshold without
changing replica limits. Its passing receipt is
`/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/ic-1000000-final/result.json`.
The subnet uses `enableDeterministicTimeSlicing=true` and
`enableBenchmarkingInstructionLimits=false`. Bounded 512-row seed calls build
the population. Counts, selected payload keys and the exact queue/watch carrier
are preserved. Source/target arena high-water does not grow; physical stable
memory is 331,677,696 bytes. The finished post-upgrade trace and the transform's
cumulative counter both exceed the normal 2B slice. This establishes actual
post-upgrade continuation, rather than inferring it from total install rounds.
Both trace rows report 257 Wasm memory pages; this is physical Wasm memory,
not a measurement of peak live native allocations.

After 16 ordinary empty scheduler rounds at the same clock, exact bulk-v2 KEEP
passes with the identical complete stable image and a zero diagnostic counter,
confirming that conversion does not repeat. The first large run's conversion
succeeded but its immediate KEEP hit `CanisterInstallCodeRateLimited`; its
failure receipt remains at `ownership/ic-1000000/failure.json`. The follow-up
run only adds the idle-round cooldown; it does not advance time or relax limits.
Whole-image downloads occur at phase boundaries, not on intermediate DTS
rounds. The earlier deep-worktree temporary path stalled before creating an IC
instance; the selected runs use a short state directory.

The server binary is
`/srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic`,
SHA-256 `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Source review uses `/srv/shared/ic` at `ee8086a9`: application defaults in
`rs/config/src/subnet_config.rs:69,80,316-322` are 300B per install and 2B per
install slice. `wasmtime_embedder/system_api.rs:2077,3416` accumulates prior
slices in performance_counter(0), while scheduler `round_schedule.rs:740-745`
refills install debit each round. These source findings explain the pinned
binary behavior; they do not assert binary-build provenance. Raw trace JSON is
archived before JS timestamp rounding in each receipt's `trace-*.json.gz`.

Reproduce builds from the frozen fixture with the canonical builder (logs
`ownership/build-{v1,v2,bulk-upgrade,bulk-trap}.log`):

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/ver1/target
export TMPDIR=/srv/shared/code/icrustmem/rrt/tmp/store-round2/tmp/ownership
source ver1/tools/env.sh
python3 ver1/tools/build-app.py --manifest-path ver1/canisters/stable-probe/Cargo.toml --out-dir /srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts --name ownership-v1 --offline --locked
# Repeat for v2, bulk-upgrade, bulk-trap, adding --features <variant>.
```

The runner is `rrt/tools/stable-ownership.mjs`. From the ownership worktree,
where ignored `rrt/tmp` links to the shared experiment output directory:

```sh
export RRT_PIC_STATE_DIR=/srv/shared/code/icrustmem/rrt/tmp/pic-own
export NODE_OPTIONS=--max-old-space-size=6144
node rrt/tools/stable-ownership.mjs \
  --source-root=/srv/shared/code/icrustmem/rrt/tmp/store-round2/worktrees/ownership \
  --output=/srv/shared/code/icrustmem/rrt/tmp/store-round2/worktrees/ownership/rrt/tmp/store-round2/ownership/<new-receipt> \
  --pocket-ic=/srv/shared/code/icrustmem/rrt/tmp/perf-round9/servers/1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c/pocket-ic \
  --v1=/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts/ownership-v1 \
  --v2=/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts/ownership-v2 \
  --bulk=/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts/ownership-bulk-upgrade \
  --bulk-trap=/srv/shared/code/icrustmem/rrt/tmp/store-round2/ownership/artifacts/ownership-bulk-trap \
  --rows=1000000 --skip-small --skip-rollback --require-sliced
# Use --rows=10000 without the three final flags for the complete small gate.
```

Conversion scratch is bounded by compiled tree fanout and source/target height; this
does not imply a universal stable-space bound. These measurements establish
reuse for a key-preserving identity transform. Wider target rows, larger
payloads or callback-created children can require unavoidable additional live
stable space. Arena high-water is an address extent; the native allocation
ledger supplies the separate peak-live and final-retirement counts above.

## Named field owners

A read-only UX audit found that the first temporary-owner API could move tuple
fields but could not reconstruct arbitrary named owning records. It accepted
named identity transforms, while named `.split()`, moving through dereference,
and constructing a named value through sealed Plain were rejected. The narrow
raw-Default scratch workaround was not retained as the authoring recommendation.
Its compile-only audit receipts remain under `ownership/ux-audit/`.

`#[derive(cdk_rsx_collections::stable::OwnedRecord)]` now generates
`NameFields<'scope, ...>`, `Name::split_owned`, and `Name::from_owned_fields` for
named structs. Every field becomes `Owned<'scope, FieldType>` with its original
visibility; the record's visibility, generic type/const parameters, defaults and
where clauses are preserved. Bounds follow each actual StableValue field, not a
transient type parameter. Self in the generated view's bounds/types continues to
name the original record. Empty named records use a private lifetime brand and
provide an empty field-view Default. Tuple structs and enums are deliberately
outside this named-record increment.

```rust,ignore
#[derive(Codec, StableValue, cdk_rsx_collections::stable::OwnedRecord)]
struct Old { count: u64, child: Shared<Blob>, obsolete: Blob }
#[derive(Codec, StableValue, cdk_rsx_collections::stable::OwnedRecord)]
struct New { count: u64, child: Shared<Blob>, added: bool }

transform::values(owners, owners.take(&mut source), |row| {
    let OldFields { count, child, obsolete } = Old::split_owned(row);
    drop(obsolete);
    New::from_owned_fields(owners, NewFields {
        count: owners.plain(count.into_plain() + 1),
        child,
        added: owners.plain(true),
    })
}).replace(&mut target);
```

Field views have no Codec, StableValue or Clone and cannot escape the lexical
owner scope. Dropped fields retire their real edge. Source transfer remains live
through creation of every field token; reconstruction creates a pending target
before nested consumption of its input field owners. There is no safe raw
adoption or consuming extraction: the only new raw hooks are doc-hidden unsafe
helpers for generated code. A zero-runtime unsafe FieldwiseValue marker now
certifies that the record's complete ownership is exactly its fields'
StableValue edges. Derived StableValue emits it for structs; OwnedRecord's
safe methods require it. Manual aliasing or external-edge retirement contracts
are rejected unless they deliberately add that unsafe structural certificate.

The macro is in the existing stable-derive crate and exposed through Collections.
STABLE_POLICY already hashes the derive implementation and manifest; the
Collections policy hashes the owner hooks. The existing syn dependency enables
visit-mut for correct Self rewriting; no new crate or workspace/lockfile delta
was introduced. Normal split/rebuild performs O(field count) transient token and
move work, with zero provider reads/writes, new stable allocations, or shared
retain/release. Disposal and user-requested field creation retain their normal
costs.

Native receipts are `ownership/named-full.log`, `named-doc.log`,
`named-probe-all.log`, and `named-probe-v1.log`, using the allocator target and
environment above. Collections passes 38 native tests and 11 doctests; Stable
passes 20 native tests. The new three native cases cover named v1-to-v2 changes
with an added scalar, exact shared child identity and unchanged queue descriptor,
dropped Blob disposal, final allocation/retirement balance, read-only image
comparisons, caught partial conversion and forgotten fields forcing frame
rejection/quarantine, complete host restoration, generic defaults/consts/Self
bounds with a non-StableValue transient parameter, and empty records. Direct
split/rebuild of a shared-child record measures zero provider I/O. Compile checks
reject field privacy violations with E0616, encoding with E0277, scope escape,
and safe raw-hook use with E0133.

The stable probe now owns a named frozen `Row { value: Shared<Blob> }` in its
records v1 contract; v2 imports that unchanged row. Its encoded width/order stays
the same 16 bytes, and the Map/Queue/watch carrier stays exactly 80 bytes. Seed,
replace, movement and compact use the generated constructors/splits. The default
and all-feature native probe each pass their existing payload/refcount/carrier
test. No new migration logic or business root forwarding was added.

The lane's named-field source freeze initially had native/compile qualification
only. Final combined source `f294d1a5` now also passes actual IC gates on the named
probe: five 10,000-row ownership/conversion groups and the million-row sliced
conversion, with exact subsequent KEEP. Bracketed costs are 33,037,632 and
3,210,318,319 instructions, respectively; allocation frontiers remain unchanged.
The final named path costs more than the historical raw-owner experiment above.
See [combined qualification](integrated.md) for artifact hashes, limits, rollback
coverage and the full comparison. This lane itself performed no extra Wasm builds.

The final marker-proof follow-up is checked separately in
`ownership/fieldwise-native.log` (three named tests, including positive generic
bounds), `fieldwise-derive.log` (four existing codec/ownership derive tests),
and `fieldwise-doc.log` (three positive and ten negative doctests). A manual
nonstructural StableValue plus OwnedRecord fails specifically with
`Aliased: FieldwiseValue` / E0277. A genuinely fieldwise manual implementation
with an explicit unsafe marker compiles. The marker introduces no runtime
methods, storage bytes, or ownership traffic; its existing source files remain
covered by STABLE_POLICY.
