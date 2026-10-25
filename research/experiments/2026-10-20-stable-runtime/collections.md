# Stable collections, initial implementation

Source lane: `stable-round1/collections`, base `fc8ea8ef`. Foundation APIs are
from `60d809a7` plus hardening `bc5df291`; fixed-record derives and workspace
registration are from `66d081fb`. This replaces no native collection algorithm.

## Implemented representation

`cdk_rsx_collections::stable` contains:

- `Map<K,V>`: ordered B-tree, fixed initialized nodes, inline fixed codecs,
  root generation-bearing Block plus count in its owner's stable record.
  Node capacity is an odd 3..31 keys, selected against a 4080-byte payload target
  so the allocator's 16-byte header fits in a combined 4KiB read;
  oversized fixed rows use the minimum 3-key node. There is no per-entry Store
  object, allocation identity or generic ownership directory.
- `Set<T>`: owning keys in the same B-tree.
- `Queue<T>`: stable ring buffer, scalar head/count/capacity in the owner;
  random/push/pop touches a fixed element. Geometric growth transfers encoded
  live bytes, preserving child ownership. `Vec<T>` is its contiguous subset.
- `Blob`/`String`: immutable stable allocation with length in its carrier;
  bytes are loaded in one operation without a payload-header reread.
- `Cell<T>`: unique fixed stable record, decoded read/edit guards and transient
  allocation-identity loans scoped to the active Storage epoch to reject
  concurrent aliased writes or reads.
- `Shared<T>`: immutable fixed record with explicit durable refcount. A
  clonable borrowed SharedSnapshot has no Codec/StableValue, so cannot be
  persisted. Owning Shared has no Clone; `share` creates another durable edge.

Every reference returned through `Read<T>`/`Edit<T>` refers to a decoded Rust
buffer. An edit writes only its fixed row; nested container buffers remain
stable. A read guard cannot be consumed into its decoded carrier. Map traversal
streams with at most one decoded node per tree level. Dynamic stable keys use
`Key<Q>::compare(...,&dyn Storage)` rather than reentering TLS while a mutation
already owns the provider.

Ownership follows the explicit transfer model agreed by all lanes. Normal Drop
is inert; insert consumes/transfers, remove/pop returns/transfers, and clear or
`StableValue::retire` recursively reclaims actual owned edges. `stable::replace`
retires an owned field displaced inside a mutable record. Persisting an inert
Shared snapshot requires explicit `share` first. No generic old/new diff,
journal, schema registry or collection cache is present.

## Verification

Command (isolated target lease):

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/stable-round1/targets/collections
source ver1/tools/env.sh
cargo test --manifest-path ver1/Cargo.toml --offline -p cdk-rsx-collections --test stable
```

Ten tests pass: 18,000 randomized map operations against BTreeMap with carrier
and arena reopen; map split/rotation/merge/delete-to-empty; ordered ranges and
dynamic borrowed keys; 5,000 ring operations against VecDeque with wrap/growth
and reopen; nested collection ownership transfer and stale-read rejection;
shared snapshot/query/retirement counts; vector/cell/set/ZST behavior; aliased
Cell read/write exclusion; counting-provider checks that a root split makes no
child reread and a five-entry range near key 3990 needs at most eight node reads;
collecting duplicate map keys retires the displaced owning value; an escaped
map edit traps the first context and cannot later publish into a distinct Arena
whose Block offsets and generations happen to match. All ten preexisting native
collection/shared tests also pass.
Both compile-fail doctests pass, including rejection of a SharedSnapshot where
an owning Shared map value is required. This is native screening, not IC lifecycle
or Heavy16 performance qualification.

## Limits and follow-up

Ranges seek their lower bound along one root-to-leaf path. Splits retain both
decoded child buffers for the insertion continuation, without reading either
new node again. Minimum-degree nodes with very large inline codecs may exceed
the 4KiB combined-read fast path; `Map::node_bytes/node_keys` expose their
compiled geometry for workload receipts. The IC review
establishes that repeated reads/writes always pay per API byte and that a split
header/payload read can provoke an 80k region access charge. The foundation's
combined-header read addresses that mechanism, but source-page history and
record packing determine actual Heavy16 savings.

Raw Codec/Block use is trusted collection/lifecycle infrastructure. It can form
inert aliases and must not retire a borrowed alias. The public guard surface
prevents moving unique nested handles from a borrowed read. Constructors create
an actual owning carrier which must be attached, moved or explicitly retired;
abandoning it with ordinary inert Drop leaks that owner. Cell loans now include a
transient context epoch; the final guard frees the entire transient registry
buffer. Every mutable collection guard holds a foundation ContextLoan. Scope
completion with an outstanding guard traps before returning its result, and
expired guards cannot publish writes. Native failed contexts remain quarantined
until a test host restores the complete provider image and explicitly resets
the rollback context. Ordinary Drop during an existing panic skips publication.

The actual Wasm Cell qualification reported by the integration lane uses source
`179ba0a0`, receipt
`rrt/tmp/stable-round1/lifecycle-cell-1/result.json`. Repeated Shared<Cell>
query reads, normal edits, forgotten-edit whole-image rollback, fresh reuse and
both V1/V2 KEEP gates pass; the 80-byte root carrier remains exact and SDK
teardown sees no retained registry capacity. This is separate evidence from the
native escaped-Map-edit regression. The complete matched Heavy16 run remains the
parent lane's workload qualification. Collection source is included in the
compiled `COLLECTIONS_POLICY` certificate.

## RRts native behavior and reclamation

The test-port commits are `8f283f6e`, `9194b971` and `d044af22`, following the
production DTO API in `365ed03f`. The pinned toolchain environment enables content
fingerprints and uses only this lane's exclusive native target; no artifacts were
copied between worktrees.

Reactor's 34 tests, Rechain's 19 tests and Takt's full 63 tests pass. Takt includes
all external coordination, admission, inline-start and engine behavior tests.
Fourcans' 12 native tests pass, covering all seven JSON graphs, exact admission
boundaries, reducer replay, saved retry evidence and composed root rebind. The
standalone state-contract package has 14 passing tests; its query-write and
guard-escape examples fail for the intended capability and lifetime errors.

The engine fixtures use the real Arena<VecMemory> through a counting Storage
wrapper. New tests run 128 inline-completion/forget cycles, 64 tracing enable/
disable pairs and 64 remote-parallel reply/join/forget cycles. Live allocation
counts and payload bytes return to baseline; every new allocation has a matching
retirement, and the stable high-water stops growing after the first cycle. The
forgotten-guard standalone test verifies trap and quarantine, then discards its
failed native actor without running persisted destructors. It makes no native
rollback/recovery claim; complete image restoration and actual IC rollback have
their own focused gates.

Native-pointer assertions were replaced with actual stable carrier identity,
generation/liveness and exact-byte checks. Immutable workflow payloads remain
transient serde DTOs encoded into stable payload carriers; they are not ordinary
durable native vectors. Copied handwritten generator fixture DTOs now derive
serde Serialize/Deserialize rather than the removed retained-data facade or
unused fixed record traits. Generated output and compiler rejection snapshots
remain byte-for-byte unchanged.

The final complete native command passes with no ignored or filtered tests:

```sh
cargo test --manifest-path rrts/Cargo.toml --locked --offline --workspace --message-format=short
```

It runs 163 native tests: DCID 5, Reactor 34, Rechain 19, Takt 63, generator 30
and Fourcans 12. Five compile-fail doctests also pass. The generator suite checks
the positive compiler fixture and all four expected rejection diagnostics,
participant safety, typed operation ports, handler lifetimes, source maps,
reproducible generated outputs, seeded control oracles and all registered source
workflows. No copied native test is disabled to pass. The standalone package
remains separately invoked because its two examples intentionally fail
compilation; its native tests are screening, not additional actual-Wasm claims.
