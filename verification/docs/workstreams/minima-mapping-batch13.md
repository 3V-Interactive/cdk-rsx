# Minima virtual byte mapping, batch 13

Work begins at factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This is a new conditional
source component for Minima's actual HylixMemory byte loops. No SDK/product code
changes; runtime-fix counter remains **2**. The final qualified producer and
original artifacts are recorded after independent integration review.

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
