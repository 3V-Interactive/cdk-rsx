# Uniform framed payload slab capacity

The first topology128 policy (`ae4c0b2`) passes the scalar ordinary-operation gate
but is rejected by the additional payload-growth gate. Follow-up `e506a8a`
preserves growth headroom but also fails the repeated operation gate. Current
`788e7ba` removes that builder and uses ordinary target insertion; its matched
gates are in progress. No ordinary Map algorithm or descriptor changes.

## Exact encoding and allocation mechanism

The changed payload map has key `u64` and target value `(u64, [u8; 2048])`.
Its canonical encoding is **2064 bytes**: four bytes framing the `u64`, eight
integer bytes, four bytes framing the array, and 2048 array bytes. Its object
representation has 2056 bytes, but that is not the Map's canonical payload.
The tuple codec does not declare `FIXED_SIZE`; consequently `Profile::SLOT_SIZE`
and `SLAB_RESERVE` are `None`, and this fixture uses the generic gather/repack
path, not fixed-slot updates. The targeted unit test asserts these properties.

Its leaf index capacity is 32. Ordinary insertion splits 33 entries into 16 left
and 17 right entries. At 49,152 entries, both target paths have 3070 completed
16-entry left leaves and one final 32-entry right leaf. Branch partitions match.
Map payload slabs are ordinary resource-owned buddy allocations in the payload
allocation group, not the private structural slot pool. `allocation_capacity`
includes the allocator's 64-byte header and rounds to a power of two:

| Entries | Canonical bytes | Buddy block | Usable payload capacity |
|---:|---:|---:|---:|
| 16 | 33,024 | 65,536 | 65,472 |
| 31 | 63,984 | 65,536 | 65,472 |
| 32 | 66,048 | 131,072 | 131,008 |

Ordinary sorted insertion reaches 32 entries before splitting on entry 33.
`insert_entry` passes the former slab to `save_with_slab`; its capacity already
fits the left half and is reused without shrinking. Each later completed left
leaf has the same history. The original topology builder planned final left
leaves directly, so each contained only 16 records during construction and
received the smaller slab. The final 32-entry right leaf had the same capacity
on both paths.

The measured 128 MiB fixture's live allocation difference is exactly:

```
541,102,848 baseline - 339,907,328 compact candidate = 201,195,520
3070 completed left leaves * 65,536 saved buddy bytes = 201,195,520
```

Resource/block counts are equal. The unchanged adopted map keeps its exact old
identity, contents and allocation history. Backing extents also include group
placement and prior copy overlap, so their delta need not equal the live delta.
These measurements establish neither replica/node peak RAM nor disk savings.

## Rejected compact growth policy

The research-only native `slab-probe` reads admitted Map node headers through
public `StoreRead` diagnostics. It does not modify SDK source. At 64 even keys,
both paths have leaf counts `[16, 16, 32]`. `evidence/slab-probe.log` records:

```
ordinary initial: [(16, 131008), (16, 131008), (32, 131008)]
compact initial:  [(16,  65472), (16,  65472), (32, 131008)]
ordinary after 15 gap inserts: [(31, 131008), (16, 131008), (32, 131008)]
compact after 15 gap inserts:  [(31,  65472), (16,  65472), (32, 131008)]
ordinary after 16 gap inserts: [(32, 131008), (16, 131008), (32, 131008)]
compact after 16 gap inserts:  [(32, 131008), (16,  65472), (32, 131008)]
```

The first insert fits 17 records in either slab, but the compact builder defers
a real allocation/gather to the 31-to-32 transition that ordinary migration
already paid. The additional actual IC payload gate rejects it: all six growth
probes regress by 49.4–96.8%; retained49,152 rises from 1,666,547 to 3,280,452
instructions (+96.84%). At retained100/4096, complete 16-gap fill totals rise
9.87%/18.01%. Of 60 samples, 15 cost more, 42 less and three are equal. Every
prepared growth probe increases compact live allocation by 65,536 bytes while
baseline increases zero. `comparison-payload-topology128.{csv,json}` preserves
the complete rejected result; the fixture verifies every transformed payload.

## Revised private-builder reserve

On a completed left-leaf flush, codecs lacking the existing whole-leaf small
fixed reserve now get minimum payload capacity
`ceil(actual encoded value-plus-reference-ledger bytes * leaf_cap / left_count)`.
For the 32-entry/16-left uniform fixture this is twice actual half bytes. For an
odd seven-entry/four-left profile it represents seven uniform records rather
than doubling to eight, avoiding an unnecessary buddy-class crossing.

Partial staged prefixes and the final right leaf retain ordinary demand sizing.
An existing larger slab is retained. When capacity must grow, the builder
allocates the larger slab explicitly, invokes the unchanged `save_with_slab`
gather/write helper, then frees the original slab. Stored payloads keep their
old allocation alive until all source bytes have been read. There is one gather,
no new ordinary-operation branch or persisted field, and no allocation for an
empty session. `finish` publishes the leaf before Store saves its continuation.

The reservation counts actual reference ledger bytes, so it applies to variable
and reference-bearing values as well as fixed codecs. For heterogeneous values,
this is **growth headroom based on the completed half**, not proof of equality
to a historical full leaf containing as-yet unconverted values. No such universal
capacity/cost guarantee is claimed. Native tests cover odd/even capacities,
actual reopens, variable/reference ledgers, mutation and clear/disposal.

`reserved128-build-tests.log` passes six builder tests and
`reserved128-replay-tests.log` passes 31 nested/replay/alias/abort suites.
`reserved128-slab-probe.log` confirms the uniform64-key fixture now has exactly
the ordinary payload capacities throughout the 16-gap fill. The repeated IC gate fixes growth/fill but still rejects four other operation
rows by 3.09–8.01%; see the adjacent upgrade report. The whole builder is removed
from production in `788e7ba`. The earlier fixed-slot-only draft failed its
new tuple assertion (`reserved128-build-first.log` and
`reserved128-payload-debug.log`) and was replaced before any artifact build;
no debug probes remain in the frozen SDK.

Probe reproduction with the pinned native environment:

```sh
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
CARGO_TARGET_DIR="$PWD/ver1/target/codec-contracts" CARGO_BUILD_JOBS=6 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo run --manifest-path research/experiments/2026-10-17-store-next/upgrade/slab-probe/Cargo.toml --target x86_64-unknown-linux-gnu --offline --locked
```

## Future ordinary allocation opportunity

Ordinary splits retain earlier full-leaf payload capacity even after occupancy
halves. A future split-only shrink or revised payload geometry could trade that
reserve for live memory. It moves a growth boundary and must be measured across
split cost and subsequent fills; the rejected IC result demonstrates why the
allocation reduction alone is insufficient. No ordinary allocator change is
included here.
