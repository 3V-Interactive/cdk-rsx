# Minima virtual byte mapping, batch 13

Work begins at factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is a new conditional
source component for Minima's actual HylixMemory byte loops. No SDK/product code
changes; runtime-fix counter remains **2**. The reviewed original producer and
artifacts are recorded below; later integration does not replace that identity.

## Contract and source seam

The [runner](../../tools/minima_mapping.py) selects the complete actual SDK
HylixMemory `len/read/write` bodies. Only the receiver changes: actual Rc/RefCell
acquisitions become references to an explicit exclusive Authority/Image pair.
Page descriptors, map order and production 65,536-byte pages are retained;
Global represents the native allocator origin. This is not a proof of mutable
Rc/RefCell dispatch, shared physical authority or retained allocation origin.

The source bounds guard uses `checked_add/is_none_or`. A separate Kani producer
executes that exact source expression against its normalized subtraction/short-
circuit guard over all native64 at/length/total inputs. It checks both read and
write guards, with reached empty-end, beyond-end, overflow and nonempty exact-end
covers. Every Creusot consumer reconsumes that original positive producer and
binds its complete sealed artifacts; the normalization is not an external bool
axiom. A separate semantic negative wrongly rejects the empty endpoint.

The [model](../../proofs/minima-mapping/creusot/model.rs) requires an arbitrary
injective linear-page map whose complete physical pages fit one initialized
exclusive byte slice. It relates each logical byte to its physical origin.
The selected loops then require no particular map length or contiguous physical
page ordering. Their invariants prove progress, exact success/refusal, exact
read origins, exact written destinations and every physical byte outside the
mapped destination frame. The ultimate mutable image loan rejoins its owner.
Numeric Page fields do not themselves supply physical ownership capabilities.

The concrete [Image](../../proofs/minima-mapping/creusot/image.rs) checks full
bounds before copying and has no injected IO failures. Its complete slice read
and write bodies are proved using the pinned standard `copy_from_slice` law.
The selected write's aborting extraction is replaced only by unwrap after the
successful writer result is established. Strict erasure compares annotated
loops with this explicitly reconstructed specialization; raw source shadows
are trusted only as erasure targets and are not checked proof callees.

Formal `Err` claims concern outer bounds refusal and this successful byte
adapter. They do **not** generalize to a failing underlying Memory that changes
an output prefix. Nor does successful-write normalization prove generic abort
or rollback semantics. Exact symbolic lower contracts, native64/std/compiler/
verifier laws and the source-to-receiver projection remain explicit premises.

## Controls and runtime complement

A reachable owning caller uses reversed physical pages, crosses their logical
boundary and rejoins the complete image. It checks nonuniform physical origins
independently of readback plus every unmodified header/neighbor position.
Semantic negatives change exactly an origin or exterior-frame assertion.
A separate changed checked body must fail strict erasure; a resealed modified
raw source must fail canonical reconstruction before any verifier runs. All
generated/imported goals and every authored assertion remain inventoried.

The complete-SDK native fixture exercises actual mutable wrappers and provider
code with noncontiguous maps, then mixed reused/fresh growth to `[1,3,4,6]`, full
physical byte comparison, bounds before provider entry and reopen. Separate
cases keep a copied prefix after a read error and require a failed physical
write to abort. The failure case inspects only a previously captured independent
byte copy and discards the failed arena; it does not continue or claim rollback.
These are finite native cases, separate from the conditional formal theorem.

Reproduce with `python3 -B verification/tools/minima_mapping.py all`.
The runner owns private caches/targets and fresh ignored outputs, captures full
process environments/commands/exits and offers `audit --output ...
--seal-sha256 ...` to reconsume original artifacts without proof search.

## Remaining frontier

Arbitrary mixed bulk issuance must still establish the supplied map's actual
physical partition and generation authority. Actual Rc/RefCell/Drop refinement,
automatic resource retirement, allocation origin, fallible-read induction,
general abort effects, stable/Wasm/IC interpretation and rollback remain open.
Existing PageDirectory sequence and B10/B11 page-resource proofs retain their
original scopes. No continuation messages, journals, runtime proof metadata or
compatibility system is introduced.

## Reviewed original cohort

Qualified producer `87cc0b663aec7625c78ca99536ab8791b3035cf9`, SDK at the
unchanged pin above. Root independently reconsumed all eight original artifacts:
canonical sources/staging, exact profiles/environments/commands/exits, complete
fresh goal inventories, all proof trees and the guard/native tool and executable
closures. The audit performed no new proof search or native execution.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `125713Z-guard-da891b34` | Two all-input guard assertions and four reached covers | `0c795b97957da0d63cefb35aa2199ff424b3f614a110f3d8f4e91f1c8dc733ec` |
| `125720Z-guard-negative-81452cc2` | Exactly the false endpoint assertion fails | `5110b442a91a80a488a34d9d2d96f6db7ad012b256d607715b7fdf93e06a88ca` |
| `125724Z-body-control-62e48c42` | Resealed changed raw body rejected | `9b3b127b390cd9985117c30fdfe3506bc315ed0664f18f6e8d8b19c7108275bd` |
| `125725Z-native-355f4823` | Three complete-SDK cases pass | `cb7f1c3b4a9651929298ee6bdbf0c1e7eca99bdfeafff16e8002667c18b102d4` |
| `125736Z-positive-8b5c3979` | Thirteen files, 48 goals, 119 discharged leaves | `6f5bd03b07b61b5f191ef5c25549a3397da1dda353b9390c82779f9d0444cc25` |
| `125839Z-origin-5897e676` | Complete inventory; exactly one false origin leaf open | `62f5654c89a167e2fa1b0034e0cf04467d33969a3ceee8b5067cc72792d93ee6` |
| `130010Z-frame-44c1309e` | Complete inventory; exactly one false frame leaf open | `78938a60b93e4991f89e807cd4ae7fea79c3dce2ae283f50f256de7e38619c23` |
| `130140Z-erasure-d59a3a82` | Designated write-body erasure rejection | `9b885b019323f8b73ea5d60395ff4cc90a190589a0d654f2eb55d7b246887b47` |

Original directories have prefix `verification/tmp/minima-mapping-20261107T`
under `playground/verification-20261107-13/c-minima/`. Original map log
`verification/tmp/minima-mapping-final-all.log` has SHA-256
`2571db9f1192b2311c5693db4b075ddca08187db6dcc636945dc649be0a22211`.
All 101 focused/shared admission tests passed. Earlier development runs left
sequence/quantifier frame goals open; checked pointwise separation and explicit
source-level triggers closed them under unchanged solver budgets. The final
erasure admission uses the compiler's exact lifetime-qualified method label.
These were proof/tooling repairs, not runtime findings. Only authored source,
configuration, locks and notes are committed; original generated output is
removed after review. All physical-authority/provider/representation frontiers
above remain open.
