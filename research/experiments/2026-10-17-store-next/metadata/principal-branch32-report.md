# Broad fixed-key branch 32 policy: rejected

The Principal lane requested an independent ordinary-Map gate for its candidate:
declare Principal's fixed width truthfully, retain branch limit 128 for fixed
widths at most 16, and cap wider fixed keys at 32. The Map schema advances 4→5;
leaf budget 4096 and every leaf capacity stay unchanged. This gate uses the exact
runtime files supplied by that lane, over the selected E2 cache fix.

| Runtime file | SHA256 |
| --- | --- |
| Principal codec | `a231094869defb55a0a4d2cbcf3f8e32a3c3d99fcf6c45b77bc4f29d73eef24c` |
| Map | `47da0f7070af4a5465bd4b3931bc909a8d2fecd5488f076d1b9bd73eb3c49f18` |

[Exact patch](evidence/principal-branch32.patch) and
[SDK source inventory](evidence/source-principal-branch32.json) are retained.
The fixture is the source committed in `f486cab` (and unchanged in `0d1c6ed`).
The earlier leaf-clamp experiment was fully removed before this build.

The compiler, canonical wasm64 build, typed endpoints and PocketIC 16 application
subnet match the [cache screen](cache-report.md). The fresh candidate artifact is
2,753,475 bytes, SHA256
`1b95012b8a57c9adabb64dbeb0f7a05e3eac2391eabe8752e58e75c025f1adbc`.
[Build manifest](evidence/artifacts-principal-branch32/metadata.SHA256SUMS).

There are 150 freshly populated cases per artifact and 13 named operations × three
repetitions within each case, for 5,850 matched operation samples. Insert/remove
and clear/refill pairs restore entries. All seeded populations and result values
pass. The native probe also passes its two tests, including 40 Map combinations
and the descriptor controls. These results do not replace the Principal lane's
codec/auth tests or its full SDK compilation policy fixtures.

**22 samples regress, 372 improve and 5,456 are equal.** Every regression occurs
with 64-byte keys at 4,096 entries. Of the current fixed key profiles, width 64 is
the only one whose branch capacity changes: 47→32. Its branch extent falls from
3918 to 2688 bytes, while both extents still occupy 4096-byte allocations.

| 64-byte-key case at 4096 entries | Baseline instructions | Candidate | Change |
| --- | ---: | ---: | ---: |
| 1024-byte values, retained clear32, repetitions 1/2 | 2,439,781 | 2,683,061 | +9.9714% |
| u64 values, retained clear32, repetitions 1/2 | 1,497,947 | 1,581,227 | +5.5596% |
| u64 values, retained refill32, all repetitions | 2,987,266 | 3,119,655 | +4.4318% |
| u64 values, stable clear32, repetitions 1/2 | 1,710,559 | 1,782,769 | +4.2214% |
| 1024-byte values, stable clear32, repetitions 1/2 | 2,812,325 | 2,884,535 | +2.5676% |

Some stable reads improve substantially. For example, a sparse 1024-byte-value
get query improves 234,945→152,485 instructions in repetitions 1/2. Those benefits
do not satisfy the ordinary-operation gate when clears/refills regress. The
measured differences can include changed tree topology, copying and IC retained
tracking; no single mechanism is asserted to explain every increase.

All four 64-byte/4096-entry value/placement cases gain five allocated blocks and
20,480 allocated bytes before operations. u64 cases grow 1,239,808→1,260,288 bytes;
1024-byte-value cases grow 17,820,928→17,841,408. This persists in the saved later
snapshots. Backing capacities, logical extents, descriptors and resource counts
stay equal. Full memory differences contain 24 metric/phase rows.

Reject this broad branch policy and do not promote it to a 100k screen. This
rejects the general geometry adjustment; it does not dispute Principal's truthful
codec declaration or the Principal lane's narrower measurements. This matrix has
no fixed 17–32-byte key and cannot establish a replacement tier's behavior.

Original [result bytes](evidence/ic-principal-branch32/results.json.gz) are
losslessly compressed. See all [operation deltas](evidence/comparison-principal-branch32/operations.csv),
[memory deltas](evidence/comparison-principal-branch32/memory-deltas.json),
[summary](evidence/comparison-principal-branch32/summary.json),
[native probe](evidence/native-principal-branch32.txt) and
[build log](evidence/build-principal-branch32.txt).

```sh
python3 compare.py evidence/ic-cache-actor/results.json.gz \
  evidence/ic-principal-branch32/results.json.gz \
  evidence/comparison-principal-branch32 --maps-only
```

The parent requested a separate, generic 17–32-byte tier gate after this
rejection. That follow-up will use matched extended fixtures, with keys around
both boundaries and a previously fixed 30-byte control. Its result is separate
from this failed broad policy.
