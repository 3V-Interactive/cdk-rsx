# Ashroot stable row ownership: batch 13 I

Source baseline: factory `a2f73e0be31653cbd35696ab50a78641a305f41a`; SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. This lane changes verification
source only. The runtime-fix counter remains **2**.

The new conditional contract executes the actual Hylix RowStorage `get`, `put`
and `remove`, default RowStorage `edit_with`/`remove_with`, WriteMode checks,
actual Hylix public Map `insert`/`remove` wrappers, retirement, and actual
Owners/Owned/ContextLoan, provider entry, WorkingFrame and TLS cleanup. This is
a stable carrier contract, distinct from B12's Nyxus Entry and emitted-owner
cuts. Primary keys specialize to u8 and row signatures to one checked Row.
An independently implemented inverse recovers each original function's bytes.
The unused Block codec policy leaf is zero; Block encoding/decoding is actual.
No production annotations or algorithm edits are added.

Three bounded proofs check:

- Replacement reads a separate decoded old snapshot, gives fallible preparation
  the old view and real incoming Owned, installs that exact owning descriptor,
  retires its displaced payload once, frames the independent neighbor, releases
  the actual source token and completes natural brand/provider/TLS cleanup.
- Insert-mode rejection precedes the callback; callback rejection propagates its
  exact error. Both dispose only the captured uninstalled actual Owned and keep
  the old and neighboring allocations, descriptors and initialized bytes.
- Approved removal retires the actual stored owner; refused removal preserves
  it. Both frame the neighbor, end real loans and retire resources once during
  later explicit cleanup.

Incoming bytes and scalar payloads cover all u8 values; approval/refusal is
symbolic. Each of three fresh identities comes from allocation of a separate
actual initialized Box byte inside actual pending `Owners::__produce`.
Descriptors are not used as fabricated ownership permission. The fixture's Row
has one owning Block, an inert pure byte codec and explicit HylixValue retirement;
ordinary decoded Row Drop has no resource effect. Actual ContextLoan code is
unaltered; one read-only loan-counter observer is proof-side only.

The lower Map contract is an exclusive two-key Option partition with a real
encode/decode snapshot producer and exact move/return of installed/displaced
Rows. It supplies `get`, `insert_in` and `remove_entry` semantics. The actual
public Map wrappers run above it. This is **not** a proof that packed Map
algorithms satisfy that law, an induction over arbitrary map sizes, nor a
Map/Arena/allocator/Store physical ownership composition. Keys are 0 and 1,
there are at most three byte allocations, unwind is 4 and the ordinary Kani
safety checks remain enabled. The per-harness cap is 90 seconds.

A designated negative calls the byte-identical replacement helper and falsely
claims that decoded snapshot Drop retired the actual old owner. Admission
requires only that precise property to fail. Separate resealed source controls
remove actual displaced retirement and change the concrete key signature;
canonical source and the independent signature inverse must reject them.
The source-authored assertion/cover inventory includes called fixture helpers;
omission, unreachability, changed locations and resealed scope/profile/result
claims have runner unit controls. Generated logs and source copies are ignored.

Native qualification separately rebuilds three existing complete Hylix tests:
nested noncloneable owning-row refusal/replacement/removal and final destruction;
primary-key boundary/range neighbor preservation; and owning-table clear/reuse.
These use actual packed Map/Arena/Store and generated OwnedRecord code. They
are finite integration evidence, not the missing physical Map formal bridge.
A native copy of the same selected adapter source runs five finite positive
histories plus forced lower insert failure after callback approval. The actual
Map wrapper must panic with the original engine error, never return approved
output, skip normal publication and quarantine further entry. This is a caught
native fatal-boundary witness, **not rollback** or safe reuse of a partial image.

The default RowStorage callbacks exercised here are genuine library methods;
the common Hylix Database path uses separate read/preflight and commit. No
primary/index correspondence theorem, whole Database gate, projection/callback
purity certification, arbitrary owning codec/derive, backend/provider
restoration, Wasm hot TLS or installed IC theorem follows. Physical storage,
allocator and packed-map laws, pure certified codecs/projections, valid module
access and IC trap rollback remain explicit composition premises. Ordinary
returned Store errors may finish writes. Migration remains one synchronous DTS
upgrade; this work adds no journal, continuation message or denial mode.

Reproduce with `python3 verification/tools/ashroot_stable_rows.py all`; audit
an original output with `audit --output PATH --seal-sha256 SHA`. Qualification
must run from a clean committed producer with provisioned private tools and
caches. Original ignored outputs stay available for independent integration
review; their paths/digests are not committed as evidence.
