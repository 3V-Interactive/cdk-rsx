# Hylix durable bytes and retirement: batch 10

The B10-4 source is based on factory `3ff940dde800ead055103b39dca945593dc9432e`,
SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No product source changes.
The complete cohort passed at frozen factory
`4a558fffb090abaec5d7217e7e6b255e8b557e79`. Root independently reconsumed its
original source, stage, tool, obligation, report, native dependency and artifact
inventories before this notes-only closure. The supplied-resource and
map-embedding boundaries below remain unchanged.

The [runner](../../tools/hylix_flush.py) retains complete unchanged SDK
WorkingSet/context/Memory source and actual Block/Storage declarations. Its one
selected consumer is the complete actual `WorkingSet::finish` body, with only
`state.segments.get(&offset).expect(...)` replaced by a supplied resident lookup.
The signature adds that lookup parameter. Every condition, dirty-Vec pop, provider
write, failure abort, dirty clear, statistics statement and completion branch
remains in order. Canonical reconstruction refuses altered original or selected
bodies even if the staged digest has been resealed. This supplies no proof of
the actual HashMap/cache producer or the validity of arbitrary engine states.

The formal caller constructs one exclusive initialized 1,024-byte native Memory
owner, two real Rc/Segment/Scoped 512-byte buffers and the actual dirty Vec. The
image is **zero everywhere except one arbitrary byte at an arbitrary index**;
the supplied residents initially reflect that same sparse image. Two independent
arbitrary bytes replace offsets 8 and 536. Actual Segment marks supply two
one-byte dirty intervals, with unique identities 0 and 512 and positions 0 and 1.
The selected lookup embeds those exact residents; the actual State map is unused.
A real Rc pin keeps the first buffer's immutable slice live through final flush.

Within that finite sparse population the caller checks exact physical bytes,
exact write ranges/order, the selected unchanged clean byte, Rc pointer/byte
preservation, dirty consumption/range clearing and final activity flags in the
same execution. An arbitrary queried initial byte is not an arbitrary full-image
frame theorem: all other initial bytes are zero, and no noninterference lifting
law or general stable/cache history is claimed. This is a small byte-consuming
finish component with an explicit map seam. It does not close the whole engine.

Two logical controls assert a lost dirty byte and a changed nonzero clean byte.
Each retains a true assertion and reachable cover, and must fail only its exact
authored false assertion. The independent [inventory](../../tools/hylix_flush.toml)
pins all proof/support inputs and every required assertion/cover. Normal safety
and unwinding checks stay enabled, with the pinned corrected Kani installation,
native64, unwind66 and the ordinary 90-second harness cap. Box/Rc/Vec allocation,
standard-library/raw-byte operations and compiler/verifier semantics remain
trusted; this does not prove Rust provenance or Wasm/IC refinement.

The complete-SDK [native caller](../../proofs/hylix-flush/native/main.rs) has a
different finite scope. It constructs actual Store FrameRecords/Record,
Hylix StableVec, Arena and WorkingSet over one owned VecMemory. Its observer owns
only forwarding/event metadata. At quiescent boundaries the host consumes the
sole Arena into its Memory and reopens it; the ordinary Store tree remains in
native memory, as required by Hylix's retained-kernel design.

That caller dirties a decoded source record and nested vector, consumes the
current buffered value during conversion, frees/reuses the source record's
physical offset with a new generation, publishes the successor and finishes.
It checks that no stale source-record write occurs, nested ownership moves
without retirement/reallocation, the sibling record survives, final payload
writes follow record retirement/publication, and reopen exposes the specified
scalars and vector rows. Subsequent actual Store ordinary Err commits its edit;
a separate no-eviction payload frame followed by actual Arena discard emits no
physical write and reopens old payload bytes. Final destruction must deallocate
each record/vector allocation exactly once. This is native finite evidence,
not a formal FrameRecords/cache/retirement theorem or installed-upgrade rollback.

Native source/dependency inventories cover the complete SDK Rust/manifests/lock,
private offline registry, exact staged fixture, source environment, pinned
production compiler, Cargo and final executable/output/exit records. Each run
uses its own target and temp directory. Generated evidence stays ignored.

## Reviewed qualification

The default `all` driver exited 0. Original outputs under `verification/tmp/`:

| Component | Output | Result |
| --- | --- | --- |
| Owned-byte finish | `hylix-flush-20261106T175752Z-flush-f45e4441` | Exit 0; nine authored assertions and three reachable covers; ordinary safety/unwind properties pass |
| Dirty-byte control | `hylix-flush-20261106T175814Z-effect-negative-f25ec534` | Exit 1; only the designated false assertion fails |
| Clean-byte control | `hylix-flush-20261106T175830Z-neighbor-negative-dd9c30af` | Exit 1; only the designated false assertion fails |
| Original body control | `hylix-flush-20261106T175748Z-body-control-aaf1b33b` | Exact resealed changed body refused |
| Selected body control | `hylix-flush-20261106T175749Z-selected-body-control-f0670f62` | Exact resealed changed body refused |
| Complete-SDK native | `hylix-flush-20261106T175735Z-native-43dfdcab` | Compile/run 0/0; exact sentinel and empty runtime stderr |

Root reconstructed both body changes and the unchanged selected stage, checked
the independently authored assertion/cover inventory, and reconsumed the original
positive and negative reports. Native review included 537 source bindings,
1,385 dependency entries, all thirteen sealed artifacts, compiler/Cargo and
environment identities. This audit ran no verifier or native executable.
All twelve focused tool tests and documentation/index checks passed at the
qualified source. No SDK implementation or performance claim changed.

The worker's earlier native feasibility build also passed; the table identifies
the final same-source cohort. The lane ended with no active jobs and a released
lease. Evidence remains ignored until integration-owner cleanup; the historical
output identities above do not promise its retention afterward.

Neither native discard nor caught unwind establishes rollback. A mutation/converter
failure must reach the fatal/IC rollback boundary; ordinary returned Err may
finalize the Store frame. There is no local journal. General ownership histories,
complete physical stable authority, arbitrary full-image frames, map embedding,
provider mutation failure restoration and installed synchronous migration
success-or-old behavior remain open. The confirmed runtime-fix counter remains 2.

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/hylix_flush.py all
PYTHONPATH=verification/tools python3 -m unittest test_hylix_flush
```
