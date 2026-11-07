# Final slab to final page resource join — batch 14

Starts at factory `4776fd2a4` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Product source is unchanged.
The combined admission/mechanics source is now qualified and independently
audited below; earlier development identities remain historical.

## New contract and checked dependency

The existing [batch-11 return theorem](allocator-return-batch11.md) already
checks the selected final `release_span`, actual page unlink and exact
PageSource resource return. The new
[runner](../../tools/final_slab_return.py) stages those unchanged checked bodies
and adds the actual final class-zero slab prefix and its owning caller.
The complete inventory is the union, not a trusted summary of the old result.
The old runner's inventory reader gains only an optional explicit expected
population; its original default/stage population remains unchanged.

The supplied post-acquisition owner is one real 64-KiB-aligned `SlabPageImage`:
88-byte PageHeader, 424-byte reserved padding, one typed 32-byte Slab,
224-byte MaybeUninit cell payload and 64,768-byte free complement. Its first
slot is initialized and live; other cells are storage, not separately issued
allocation capabilities. A private non-Copy `SoleSlab` carries a mutable
permission for the complete parent. No additional span/cell owner is issued.
Thus the page capability is not manufactured from `live_spans == 1`.
The seed's acquisition history/global forest correspondence remains supplied.

The source-exact slab prefix recovers the class-zero origin, computes fullness,
decrements the actual live count, derives the live-zero guard and unlinks the
singleton partial header. Its branch is cut immediately before the actual
`release_span(source, slab.cast(), span_order(class))` dispatch. The selected
dispatch statement is separately bound to the product source. The owning
caller ends its typed Slab loan, changes the same parent resource into a whole
payload-byte view, and calls the existing checked final-return shadow with
exact block/order. This is a composition of selected actual prefixes and a
resource-carrying client, not strict erasure of the complete public `release`.
The nonfinal coalescing suffix and arbitrary whole-allocator histories stay open.

## Explicit representation and tool boundaries

Two new complete native representation leaves are pinned alongside the three
fixed-class geometry/address leaves. They grant neither release behavior nor
allocator ownership:

- `slab_part_proof` loans just the actual typed Slab field from the parent
  permission, retaining parent origin and the other fields' future frame.
- `slab_page_bytes_proof` starts after that loan ends, from the same parent
  permission and with null Slab link fields. It loans header/padding and all
  65,024 payload bytes. Its typed-field rejoin is **conditional**: unchanged
  complete payload view implies unchanged Slab/cells/free fields. It never
  promises an unconditional frame after arbitrary byte writes.
- Fixed class-zero `slots`, `span_order` and `span_base` imports retain exact
  production bodies. Fresh Kani positive/negative producers check their native
  geometry, every class-zero slot offset, same ultimate page origin and actual
  field layout. The old lower/upper page-base producer pair is also refreshed.

Parent and child permissions are never simultaneously available as independent
owners. Explicit ghost reborrows and natural ends of the field loans retain
current and ultimate owner identity. The final collector moves, rather than
duplicates, all three whole-page regions; ending these loans rejoins the
original typed parent. Requested bytes, arbitrary initialized/uninitialized
cell/free state, reserved padding and an unrelated mutable neighbor are framed.
Typed-layout/byte-view coherence, raw provenance and Rust alias-model soundness
remain explicit native TCB. Native pointer tests do not prove those semantics,
do not connect the Kani/Creusot kernels into one kernel, and imply no Wasm/IC
or built-in PageSource-construction theorem.

## Controls and finite complement

The positive/negative protocol captures clean factory/SDK identities, complete
source/stage/tool/import closures, exact process exits and pre-search goals.
It retains the existing 90-second Kani harness cap, all ordinary safety checks,
and existing five-second/depth-six Creusot settings. It performs no installation.

Semantic controls assert a wrong returned page origin and a changed exterior
neighbor; each must leave exactly its designated owning-caller assertion open.
Strict erasure controls alter the actual decrement or omit slab unlink.
Duplicate `SoleSlab` ownership must reject exactly at `ticket.owner` with E0382.
A resealed changed raw prefix must fail canonical stage reconstruction.
The independent input inventory binds every added authored helper/assertion
and every geometry assertion/cover before tool execution.

The native complement uses complete unmodified public SDK allocate/release.
Sixteen ordinary/hinted cases have a second live cell or a distinct live span;
the first release must not return the page and must preserve the live neighbor.
Only final release consumes the exact page resource once. Two further native
projection cases use the actual parent layout and modify one cell through the
whole-byte view, demonstrating why its typed rejoin needs a conditional frame.
These are finite native witnesses, not a formal all-class/nonfinal theorem.

## Development results

At `a60691ce6` the complete strict translation and 118-goal printed inventory
passed; proof search left one nested parent-permission ward goal open. An
explicit ghost parent-token reborrow at `e4cbb5217` closed it without a new
assumption, tool change or budget increase. The fresh diagnostic then passed
eight proof files, 118 goals and 118 leaves, including the original 60 goals.
This was a diagnostic before the final origin/controls cohort, not a qualified
export or a new runtime defect.

At `7c05d9694` both new actual-source geometry/mask producers passed, the false
origin failed exactly as designated, and the 16-case/two-projection native
complement passed. Their original ignored records remain available for review.
The narrowed null-link premise and fresh same-parent byte origin then passed
another strict eight-file/118-goal/118-leaf diagnostic at `1419d75c3`.

### Complete development cohort

At clean factory `1419d75c30b55677fc8afba9a42749b2be191411`/SDK16, the complete
development invocation passed all twelve artifacts, including both fresh
origin pairs, native 16/two projection cases, the 118-goal positive, both
one-open semantic controls, both strict erasure refusals, exact owner-move
rejection and canonical body refusal. Every artifact self-audit passed.
This used an explicit private development-owner lease before the shared
cache-lease API landed; it is not the final A/I qualification and is never
relabeled as such. Its original map is
`verification/tmp/final-slab-return-20261107T191713Z-cohort-5bebefa9/map.json`,
SHA256 `4f7eec9bf6e509d692c73d0a79ce9aeb5f108240ea8693cab23ae0f7ea8ac8b5`.


Shared mechanics source `9e004468b` was then merged without a conflict, keeping
the lower inventory union parameter. Public CLI lease/help handling and the
twenty-six focused new/old/cache/process tests pass. A final guard additionally
rejects checked callers bypassing the native/checked imports to call original
unchecked allocator targets. Nine new admission tests plus twelve original
return tests pass; all such counts are tooling regressions, separate from the
proof/finite-native evidence. The final common-source port and its fresh cohort are recorded below.

## Final common-source qualification

Clean producer `31524e8c42d451675b6c575230fa079ae2fa0a74`/SDK16 passes all twelve original artifacts after the
shared A/I merge: eight proof files, **118 independently enumerated goals and
118 closed leaves**, both semantic controls with exactly their designated one
open goal, both strict erasure controls, exact E0382 owner-move rejection,
canonical raw-body rejection, two refreshed Kani origin pairs and native
16/two-projection cases. The fixed solver settings and ordinary safety checks
are unchanged. This is the scoped supplied-owner composition described above,
not a complete allocator or provider theorem.

Integration separately reconsumed all twelve original outputs through their
public audit CLI at that frozen source. A second source reviewer found no
broader premise or missing dependency in the common port: two exact same-parent
representation permits retain conditional byte rejoin; three fixed-class
arithmetic imports grant no ownership. All ten staged populations are
byte-identical across the neutral-selector/premise-policy port. The focused
45-test tooling suite passes in 6.882 seconds; those tests are not proof goals.

Original cohort map SHA256:
`d1a8d8b4ac920762e806aa0a3a89a8929f331b9b5fed703309ce9f0a65be1db4`.

| Original artifact | Seal SHA256 |
| --- | --- |
| lower-positive | `ba3bab663cc967e7f7cbf8d7c8fe7ab57536389b3562dc6a8ec4f7cb8218ca5b` |
| lower-negative | `a3d34560f8e9c1ce83f15e8f5e18030140d926aa1d863e43fe0960a89c87e574` |
| slab-positive | `eb08e632c904e37f5ab2250a13d1cb10b54c7a1d08567e14ceec875932467933` |
| slab-negative | `479d9ad5942692593026b511bc8e13b8b08fba1ef49c902cd386c65410e622e1` |
| native | `2793bade8552af051e231f33e0d6d2870bac76a32e217432bf87bf9afac4d215` |
| positive | `40b898484f89eb55e0ea371e6ac13ca7be519a68ebb91a8482e1f7f1fbe48373` |
| wrong-return | `8c0a90a611245f53fef5edb22429686b487a48e06f19950736241ff77154910c` |
| neighbor | `b5601fa78dfb5a463d5a722296185ad8cee23036b531b298c8db1216802e92b5` |
| erasure-decrement | `42ebbdc6e6bc96d76b1e2680a9d5b0d1cc8e7c5657dd2be4ae89266b524abefb` |
| erasure-unlink | `be40f7c885989262ad26023a0d3ea592c265afe071befa3761b1ae0c78481f01` |
| double-owner | `55528f7bac58ff056edb89124f5bac4b90752764bd63ce14735dc18e26aade62` |
| body-control | `13e10ba5ca1501f4e4a9c50735c1485f36ff1f993ba6a0cdc0e81d9a315fe399` |

Generated artifacts are removed after review; these source identities, authored
proofs/controls and reproduction commands are the durable record. Product
source and the runtime-fix counter **2** are unchanged.

## Reproduction after source freeze

```sh
python3 -B verification/tools/final_slab_return.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_final_slab_return test_allocator_return
```

The cohort map names all original outputs/seals, including the separately
audited lower origin pair. Reconsume each with:

```sh
python3 -B verification/tools/final_slab_return.py audit \
  --output /absolute/original/output --seal-sha256 ORIGINAL_SEAL
```

No generated output is committed. The source tree and original artifacts remain
held for integration-owner review and cleanup. Runtime-fix counter stays **2**.
