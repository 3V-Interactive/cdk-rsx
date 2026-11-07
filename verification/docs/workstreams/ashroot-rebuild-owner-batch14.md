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

Every authored assertion/cover in assertion-bearing helpers is independently
inventoried,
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


## Reviewed original cohort

Clean producer `56ccd13bcf850830cefb5d22799130a16f763747`, SDK unchanged at
the pin above. All five original CLI audits pass. Root independently reconsumed all five
originals: source/tool/environment/process declarations, complete authored
obligations, actual exits, exact staged source and native dependencies/binaries.
Root source/caller/lower-law review found no blocker. Audits were read-only and
performed no new proof/native execution.

| Original suffix | Result | Seal SHA-256 |
| --- | --- | --- |
| `201005Z-join-f6842d09` | 2,627 checks: no failure, 10 valid implicit unreachable, reached cover; 46.871 s | `e8c05bc1b12837354bef3593296f557884fb44dd921444204e267663442e7bb5` |
| `201105Z-negative-7d8ab2cb` | 2,624 checks: only the designated displaced-retirement claim fails; 18.910 s | `62f3606b0186f32414727c550fe807bf250c01d6ef2f347170b6f675b2f22089` |
| `201134Z-body-control-315ece48` | Resealed actual displaced-retirement mutation rejected | `c3fc88a4106aeda423d7a185495d115c96728ff6e41ad528a1bfc63e38433bb8` |
| `201135Z-native-48883610` | Six scenarios/twelve source-selected client executions pass | `f61284368f783e370a3573166989985bc17871ec56ae5b27299231bb5c3686e9` |
| `ashroot-stable-rows-native-5834701a` | Three full-SDK Hylix integrations, five selected ownership histories and existing fatal-boundary witness pass | `7518c81694546cdfe6192f5958e3cc55e4acbf3fb5d2d82f1bd3a78ae82ba228` |

The first four names have prefix `verification/tmp/ashroot-rebuild-owner-20261107T`
in `playground/verification-20261107-14/h-rebuild/`; the final one is directly
under that producer's `verification/tmp/`. The five-original map
`verification/tmp/ashroot-rebuild-owner-originals.json` has SHA-256
`58fdba9db99687cb85fd96b56b0fa0d366da808f1418cd14b15c691fe420d54e`.
The positive source inventory has 15 obligations including one reached cover;
the negative has 14, with exactly its designated failure. Eight admission tests,
2,235 documentation links and current research indexes pass. Earlier complete
Recode formal attempts remain unqualified and export no contract; the source
history is not relabeled by the successful smaller handoff proof. Reviewed
generated output is removed during cleanup; authored source and these original
identities remain.
