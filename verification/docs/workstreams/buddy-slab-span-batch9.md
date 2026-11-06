# Small-order owned buddy spans — batch 9

B9-2 qualifies the researched **small-order owning-span fallback**. Factory
`2d7fa9a7079a9d8b2b84508e42a54e2ae8e904ec`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Actual-source acquisition, exact
split state and absolute alignment are checked; conversion into an initialized
Slab header remains a separate frontend/resource frontier. No SDK or runtime
algorithm changed and the runtime-fix counter remains **2**.

## Checked scope

The new [checked module](../../proofs/buddy-slab-span/owned.rs) uses the same
real 64-KiB-aligned PageImage parent and field projection as B8. Header and
MaybeUninit payload permissions derive from one raw parent; no later broad
image reborrow occurs while subloans remain live. The constructor, raw offset
and singleton order-6 link are the same three completely attributed, pinned
physical/import leaves. These are explicit layout/provenance/cross-verifier
assumptions, not new allocator axioms or a proof of general Rust aliasing.

The [runner](../../tools/buddy_slab_span.py) stages the complete unchanged
[existing-bin search and acquire suffix](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-platform/src/transient.rs#L321)
through B8's exact source selector. Strict erasure checks the new shadow against
that selected path. A constructed singleton order-7 bin makes fresh provisioning
unreachable; the six preexisting live spans and physical page origin remain
supplied fixture premises. This is ordinary Heap, band 0, native64 little-endian,
not general PageSource construction, HintedHeap or populated page-bin histories.

Orders 0/1 now execute seven/six actual splits, respectively, with a new exact invariant at
every intermediate level. The final state is:

| Field | Order 0 | Order 1 |
| --- | --- | --- |
| Selected page offset / extent | 32768 / 256 bytes | 32768 / 512 bytes |
| Absolute alignment proved | 256 bytes | 512 bytes |
| `live_spans` | 7, from 6 | 7, from 6 |
| `available` / `nonempty_words` | 127 / 228 | 126 / 224 |
| Free bitmap word 2 | 2 | 0 |
| Free bitmap word 5 | 2 | 2 |
| Free bitmap word 6 | `0x0000000200000000` | same |
| Free bitmap word 7 | `0x0820020000020000` | same |

Every other free word is zero. The actual code rebins only once after all
splits; the final largest order stays 6. It therefore consumes the unchanged
order-6 link contract and its full native producer family, not an assumed new
intermediate-bin transition.

The caller splits the same payload permission at page offset 32768 and at the
exact requested extent, forms one real MaybeUninit slice, writes its first byte,
and proves the entire old prefix and free complement unchanged. It ends all
subloans, rejoins current and ultimate owners, and observes the same PageImage
payload and header afterward. A separately checked bitwise lemma first derives
the no-overflow address bound from 64-KiB base alignment, then proves offset and
smaller alignment; there is no new pointer axiom.

## Qualification

The default `all` driver completes with actual outer exit 0 from that clean
source freeze. Counts are reports / main-and-imported goals / closed leaves /
open leaves, without summing overlapping components:

| Action | Ignored output ID | Accepted result |
| --- | --- | --- |
| Positive | `buddy-slab-span-20261106T135842Z-positive-2074931f` | 16 / 100 / 253 / 0 |
| Guarded order 0 origin | `buddy-slab-span-20261106T140209Z-order0-origin-fce4c017` | 16 / 100 / 361 / 1, only designated main leaf open |
| Guarded order 1 origin | `buddy-slab-span-20261106T140601Z-order1-origin-1ad53cda` | 16 / 100 / 361 / 1, only designated main leaf open |
| Complement | `buddy-slab-span-20261106T140953Z-wrong-complement-d74680f0` | 16 / 100 / 361 / 1, only designated main leaf open |
| Live-count body mutation | `buddy-slab-span-20261106T141345Z-erasure-b239dab1` | Child exit 1, exact strict-erasure rejection |
| Complete allocator-source native | `buddy-slab-span-native-20261106T141347Z-0bc798e4` | Four cases pass with exact native compiler/source/artifact/sentinel bindings |
| Exact header frontend | `buddy-slab-header-frontend-20261106T141457Z-8256be35` | Separate child exit 1, unsupported Repeat; not a qualified handoff |

All four positive/semantic runs retain 61 source inputs, nine staged inputs and
all 16 complete raw theories. The three semantic controls keep the true claims
and valid references, adding only a false origin/complement assertion after the
owning operation. The order guards independently test each admitted case;
all other main/imported goals close. The erasure control changes only the
actual live-count increment in the checked acquire body. The final 16 focused
admission/old-owner regression tests pass in 1.792 seconds.

Each formal positive/control freshly qualifies divisor 64 positive/negative,
bitmap positive/negative and all three native bin suites. Complete source,
compiler/tool/configuration, original receipt, staged input, raw theory and
main/imported goal inventories are checked before and after consumption. The
three bin tickets are additionally serialized unchanged in `bin-imports.json`
for independent review. No proof reports are copied from a successful subset of
another run. The checker rejects ignored/external checked code and changed
complete trusted declarations. The focused admission tests cover actual staging,
per-order controls, body mutation and exact header-expression selection.

The complete SDK [native complement](../../proofs/buddy-slab-span/native.rs)
executes four cases: actual span acquisition at orders 0/1 and actual full
`Heap::allocate` at classes 0/15. NoPages rejects any fresh allocation/return.
Checks include exact pointer/bitmap/bin/count, header state, reserved zeros,
class 0's outer complement and class 15's retained 96-byte tail. This finite
execution is separate evidence, not a formal typed-header theorem.

## Header frontier and earlier attempts

The [header frontend probe](../../proofs/buddy-slab-span/header_frontend.rs)
selects the exact `slab.write(Slab { ... })` expression from the SDK's real
allocate path. It has no fabricated typed permission. Strict frontend checking
rejects `reserved: [0; SLAB_RESERVED]` with the exact unsupported `Repeat`
expression (native count 9). Thus no initialized Slab reference or new header
permission is created from the acquired bytes by this proof.

Class 0 would require exactly header 32 + payload 224 in its 256-byte span; bytes
[base+256,base+512) belong to the buddy complement. The old 512-byte SlabImage
projection cannot cover this. Class 15 owns header 32 + three 128-byte cells + tail 96.
A future typed handoff must initialize before typed access and transfer those
same byte permissions without duplicating the PageImage owner. B9-3 keeps its
supplied typed-span premise until that new bridge is actually qualified.

The first scoped candidate `b2b87138` closes 15 reports/97 goals/246 leaves in
`buddy-slab-span-20261106T134457Z-positive-9564e0d9`. It lacks the later explicit
alignment lemma and retains that narrower identity. Its header probe
`buddy-slab-header-frontend-20261106T134919Z-21fee0b5` exits1 at Repeat. The next
`7d54b25a` attempt `buddy-slab-span-20261106T135146Z-positive-aef67878` refuses
one open alignment conjunct; its existing 15 reports close, but that attempt
is not qualified or counted as a sixteen-report result. Candidate `2d7fa9a7`
adds checked arithmetic cutpoints and then replays the complete scope. A selected
alignment-only debugging query was not accepted as final qualification.

Reproduce with already provisioned immutable tools and private caches/targets:

```sh
python3 verification/tools/buddy_slab_span.py all
python3 verification/tools/buddy_slab_span.py header-frontend
PYTHONPATH=verification/tools python3 -m unittest test_buddy_slab_span test_buddy_owner
```

The header command is a separately failing frontend attempt, not an ALL gate or
proof pass. Creusot, the corrected Kani/backend, source erasure, the normal
five-second/depth-six solver policy and native compiler pins are unchanged.
All covers, exact failure diagnostics and normal prover limits stay in force. No tool installation/update, runtime allocation/scan/registry/journal,
new upgrade policy or performance measurement is part of this lane. Owning
capabilities across arbitrary calls, typed slab origin, free-cell tickets and
final buddy/provider return remain later contracts. Generated output remains
ignored for integration-owner review; only authored source and notes are committed.
