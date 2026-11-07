# Ashroot rebuild through owning stable carriers — batch 14 H

Baseline factory `68f2bca22`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`; production source and the
runtime-fix counter **2** are unchanged. This extends
[stable row ownership](ashroot-stable-rows-batch13.md) and
[schema integrity](ashroot-schema-integrity-batch13.md) with a bounded
owning-carrier handoff to actual rebuild and deferred validation. It imports no
contract from the open batch-14 consuming migration join.

## Actual source and resource handoff

The selected caller publishes a fresh row into a private stable carrier, then
uses actual default `edit_with`, stable `get`/`put` and actual public Map insert
to replace it with a separate actual Owned. Fallible preparation borrows an
independent decoded old snapshot while the incoming owner is live. Actual
structural transfer installs the incoming descriptor, retires the displaced
actual owner once and releases the real input token.

Complete actual `rebuild` uses actual stable `len`/`visit_rows`, index
prepare/commit and Cons/Nil/List folds to derive three indexes: unique score,
country foreign at position 1 targeting table 2, and an absent organization
foreign at position 2. Complete actual `validate_table` then traverses that
owning carrier and invokes actual foreign-reference dispatch against the
supplied complete parent set. The missing-parent result retains its exact
cause and frames the privately held target and indexes within this client.
This does not establish safe continuation after a complete migration failure;
the later fatal migration-build/publication wrapper is outside the cut.

Both row payloads are fresh non-Copy actual initialized Box bytes allocated
inside actual pending `Owners::__produce`. The independent exterior owner is
another actual Box with an arbitrary initial byte. Rebuild/validation preserve
the exact installed target descriptor, payload, indexes and exterior; explicit
actual stable `retire_rows` retires the target once. Natural brand/frame/TLS
cleanup leaves no token outstanding. Descriptors and loan counters do not grant
permission: authority comes from allocation, actual pending production and
structural transfer into the private carrier.

## Explicit lower laws and open frontiers

The primary Map uses the earlier exclusive two-key Option owner-map law. Its
finite range produces complete ascending distinct inert decoded snapshots;
the actual public Map wrapper runs above exact lower moves. Three-identity
ordered pair storage, pure scalar projections, immutable backend read and
parent lookup are explicit executable lower instances. The fixture row's
one-edge codec/retirement is authored; actual Block and scalar byte codecs and
actual Hylix Owners/Owned/ContextLoan/provider/WorkingFrame/TLS bodies remain.
The whole-carrier codec is unselected. The unused Block policy constant and
Target TypeId are explicit identity/representation leaves from the earlier
cuts. Source pins, exact item selection and checked reversible namespace/type
specializations bind all 132 selected fragments and their generated ledger.
This is source correspondence, not a compiler-erasure theorem.

This finite resource/callback join does not refine physical packed Map/Arena,
allocator/Store ownership, arbitrary row counts, custom projections/Definitions,
whole DB/planner, Wasm or IC rollback. The live carrier is established by actual
owning publication in the client; its history is not derived from Recode or a
consuming owned-field migration. Borrowed recoding creates fresh target ownership,
and is distinct from moving a nested owner.

A larger actual borrowed `Recode::run`/`Sink::store` → `Reindex::run`/rebuild →
validation client passed its finite native cases but capped at the unchanged
90-second formal budget. Supported terse stdout did not resolve that cap; no
check or bound was weakened. Its complete caller remains **native-only**, with
no formal contract exported. The formal cut was reduced once to the owning
handoff and complete rebuild/validation above. The open batch-14 consuming
migration join is not used as a verified dependency.

Migration remains one synchronous DTS upgrade: no journals, continuation
messages or denial mode. Native caught unwinds never prove IC rollback.

## Admission, controls and reproduction

Every authored assertion/cover and called helper is independently inventoried,
with common precise admission of unchecked constructs. The semantic negative
calls the same resource helper and falsely denies displaced-owner retirement;
only that exact assertion may fail. A separately resealed mutation removes
actual stable displaced retirement and must fail canonical-source admission.
Ordinary Kani safety and unwinding checks remain enabled at unwind 4 and 90
seconds per harness. Terse human output preserves the complete JSON report,
all implicit safety checks and the independent semantic inventory.

A separate pinned-product-compiler witness runs six input scenarios (three target
bytes × present/missing parent), each through both the reduced resource caller
and the complete native-only recode client: twelve client executions. These use
the same explicit lower instances and are finite native evidence. Existing
complete-SDK Hylix row ownership/range/clear tests are a separate complement;
they do not supply the missing formal packed-Map bridge.

```sh
python3 -B verification/tools/ashroot_rebuild_owner.py all
python3 -B verification/tools/ashroot_rebuild_owner.py audit --output ORIGINAL --seal-sha256 SHA
PYTHONPATH=verification/tools python3 -B -m unittest test_ashroot_rebuild_owner
```

Eight focused admission tests pass. Original results, producer identity and
reviewed seals are recorded after the clean final cohort and independent audit.
Generated source copies, logs, reports and binaries stay ignored in
`verification/tmp/` and are removed after integration review.
