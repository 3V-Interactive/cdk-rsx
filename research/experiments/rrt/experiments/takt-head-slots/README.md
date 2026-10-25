# Internal Takt head storage screen

This research-only package starts from exact integrated source
`3a2c1606ce0dbcf23fadbaeb92777dd63c060ead`. It changes no production code.
The direct-map candidate is **rejected**: fewer resource lookups do not justify
its allocation slack and creation regression. No app or IC build was nominated.

Takt currently keeps `Map<u64, Cell<Execution>>` and
`Map<u32, Cell<Node>>`. Their opaque native slots are 968 and 1,632 bytes.
Workflow addresses name execution, node and visit keys rather than these private
Cell resources. This makes eliminating a resource per head plausible, but does
not establish that any particular collection representation is faster or safe.

The executable compares rooted `Map<u32, Cell<Head>>` with rooted
`Map<u32, Head>`, using synthetic Copy heads at those exact widths. Each head has
three owning aliases to the same empty or 304-byte ByteSlot. Both models create
1, 16 or 128 heads, run 100 query commands, 100 scalar replacement commands and
12 payload replacement commands, then remove every entry and finish bounded
reclamation. Module ownership, per-command finalization, the reclaim budget of
eight and payload construction are identical. Full final bodies, counters,
padding, checksums and the final three live resources are checked. This is a
kernel mechanism model, not a workflow behavior test or a Motoko comparison.

Five alternating pairs ran as separate model processes using one pinned native
release executable. The median paired time ratios below are direct map / Cell
map; absolute allocated bytes are the Store's current allocation statistic.

| Slot / heads / body | Create | Query | Scalar | Payload replacement | Allocated after creation, Cell → direct |
|---|---:|---:|---:|---:|---:|
| 1632 / 1 / 0 | 0.938 | 0.492 | 0.888 | 0.897 | 23,296 → 52,224 |
| 1632 / 16 / 304 | 3.386 | 0.097 | 0.377 | 0.917 | 77,568 → 167,168 |
| 1632 / 128 / 304 | 0.761 | 0.089 | 0.309 | 0.975 | 547,840 → 871,936 |
| 968 / 1 / 0 | 0.921 | 0.442 | 0.836 | 0.850 | 23,296 → 35,840 |
| 968 / 16 / 304 | 0.781 | 0.094 | 0.406 | 0.880 | 77,568 → 101,632 |
| 968 / 128 / 304 | 0.761 | 0.081 | 0.331 | 0.964 | 547,840 → 560,640 |

The native B-tree reserves 15 full values in each leaf and branch node. Removing
per-head resources therefore trades descriptor work for large underfilled nodes.
All 60 cases, raw five-pair rows, allocation/traffic/resource counters, exact
fingerprints and source hashes are in [the evidence directory](evidence/plain-map/).
Wall time is not IC instructions. This first screen counts backend read/write
bytes, immutable region loans and Rust allocations; direct native slot-copy
bytes and mutable arena traffic are not yet measured. Thus its low lookup time
does not prove low total copying cost.

The first multi-case process also has an initialization timing limitation:
later fresh-case controls expose strong allocator-order effects during first
backing-arena growth. Preserve those observed create ratios, but do not attribute
their full variation to map geometry. The allocation-slack finding is stable.

The archive also preserves two failed harness attempts. The first used a raw
Store without a module root and incorrectly expected automatic retirement; the
second omitted the Memory wrapper's `with_retained_pair` forwarding and failed
when the map grew. Neither is included in the five successful paired samples.
The immutable executable remains under the ignored raw artifact directory named
in `evidence/plain-map/receipt.json`; its hash and content-mode Cargo dependency
fingerprints are committed. Both freshness settings were enabled, and the
exclusive target used 16 jobs. No SDK or Takt runtime source differs from the
pinned baseline.

The follow-up below keeps compact key/index entries and puts wide values in
collection-private fixed slots. It must account the complete old/new reference
multiset under the owning collection, retain new edges before releasing old
ones, remove every obsolete structural link before slot reuse, and admit the
actual value's compiled graph/rank/schema rather than the address scalar's graph.
Private addresses must never become workflow identities or escape as user
handles. Each lookup must derive its slot from the current admitted live index;
no backing borrow may cross mutation or await. Outer collection retirement must
continue to use bounded Store graph/block reclamation. Large Data/Error payloads
must retain their existing immutable fallback identities and maximum bounds.

This differs from a general typed arena with externally retained local keys:
these private values have no public alias or independent finalizer. A real Takt
candidate still needs ordered iteration, dynamic node IDs, skipped execution
publication, stale-handle/upgrade/rollback tests, all behavior tests, and actual
IC qualification before promotion. Motoko's ordinary shared records inspire
reducing per-record machinery; their compiler-managed ownership is not evidence
that Rust may omit its ownership accounting.

Reproduce from the repository root:

```sh
export CARGO_TARGET_DIR=/srv/shared/code/icrustmem/rrt/tmp/perf-round1/targets/reactor-read
source ver1/tools/env.sh
cargo build --manifest-path rrt/research/experiments/takt-head-slots/Cargo.toml --release --locked -j16
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/takt-head-slot-screen" map-cell
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/takt-head-slot-screen" map-slot
```
