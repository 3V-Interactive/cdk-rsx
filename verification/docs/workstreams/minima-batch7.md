# Minima owner and mapping pilot

N8 began at factory `497337b1`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The useful result is a narrowly
tested SDK correction and source-authenticated native/Wasm32 witnesses. The
general owner/page/mapping formal theorem remains open.

## Runtime correction

SDK candidate `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` checks the complete
owner index against the owner table before conversion to the target index type.
Foreign-domain rejection retains its precedence. Private canonical identities
keep their existing representation and ownership paths. A crate-local regression
covers valid, out-of-range, foreign and retired identities. That test also passes
on the old native64 implementation; the actual Wasm32 baseline/candidate witness
is the target-specific regression that distinguishes the correction.

The user authorized genuine runtime fixes in this unpublished prototype. This
change adds no compatibility reader, migration protocol or new runtime state.
`storage.rs` participates in `MINIMA_POLICY`, so its interpretation digest changes;
equal layout does not imply an unchanged source/interpretation contract. No
compatibility alias is installed.

At final SDK `16bbcc1`, the pinned production compiler passes **483 tests**, with
zero failures and one ignored test across 28 native/doctest cohorts for
`cdk-rsx-engine-minima`, `cdk-rsx-collections-minima` and `cdk-rsx-graph`.
Locked offline metadata includes dependencies; the private Cargo home and target
use content freshness. The changed file passes rustfmt. Whole-workspace format
checking finds four pre-existing differences in SDK facade/export files; those
unrelated files were not changed.

## Exact-source target witnesses

The target runner selects complete actual Root/Block methods and declarations
from immutable evaluated SDK Git blobs. The context models only the Nyxus
allocator parameter with Global and keeps the actual std Rc/RefCell/Vec
operations. It does **not** establish retained allocation origin, physical
stable-domain exclusivity, KEEP admission or whole-engine correctness.
The fixture constructs typed Root metadata directly, rather than provisioning
through `Arena::format`. Exact-once source checks bind the Nyxus/Vec/Rc/RefCell
imports to the declared allocator substitution; an SDK binding change rejects
staging. The separate native SDK suites exercise the actual Arena paths.

Final qualification source is harness `a1167de9`. Its checkout SDK remains the
factory-pinned baseline, while `evaluatedSdk` separately records and authenticates
the exact baseline or candidate commit, tree and complete source blobs. Before
and after execution, receipts seal checkout/source/staging identities, production
compiler, Node binary/version, PocketIC binary, host helpers and dependency tree.
Ambient Node injection/cache options are cleared. The returned useful-work
population and canonical integer counters must match exactly.

Both native64 execution and actual Wasm32 execution pass. The same compiled
Wasm32 witness runs directly in Node and in a fresh local PocketIC canister.
The final paired runs are:

| Evaluated SDK | Output ID |
| --- | --- |
| Baseline `409a7176` | `20261105T203243Z-minima-target-baseline-2f515c89` |
| Candidate `16bbcc1` | `20261105T203246Z-minima-target-fixed-c72ab89d` |

Earlier `e0385148` and `e7844557` target runs retain their preliminary identities;
they do not inherit later Node/lookup-alias gates. An initial checked-conversion implementation
at SDK `cb64c92` also passed the target regression, but its valid-path cost was
higher. The final source validates the complete table bound once and uses safe
indexing afterward.

## Scoped instruction comparison

These are **body counter intervals for the identical valid-identity loop** in
the exact paired Wasm32 artifacts, not complete application/Heavy16 totals.
Preparation and owner retirement occur outside the interval; the zero-work
sample is reported, not subtracted as a universal base. Both candidates complete
the same useful work.

| Completed validations | Baseline instructions | Final candidate | Difference |
| ---: | ---: | ---: | ---: |
| 0 | 211 | 211 | 0 |
| 1 | 285 | 286 | 1 |
| 1,024 | 71,895 | 72,919 | 1,024 |
| 4,096 | 286,935 | 291,031 | 4,096 |

The intermediate checked-conversion candidate cost seven additional instructions
per validation in its separately recorded preliminary run. The final correction
costs one additional instruction per valid Wasm32 validation. Default Wasm64
and complete Minima application performance are unmeasured here. No allocator,
Nyxus, Hylix or RRT speed claim follows from this fixture. The independent runtime
review checks the dependency/source exclusion separately from these measurements.

## Formal frontier

The actual Rc/RefCell/Vec owner-retirement/reuse probe at factory `99a30915`
reaches the unchanged 180-second Kani budget without completed property checks
(`20261105T195015Z-minima-probe-dc2b2e67`). It is explicitly unqualified. No
budget, pointer check or semantic obligation was relaxed. Native target tests do
not convert that incomplete probe into a theorem.

Still open: actual generic owner/generation histories, owned physical-page
retirement, Collection/linear virtual-page disjointness and their connection to
one exclusive physical stable domain plus live Nyxus metadata. The existing
foundation/authority/collection native suites exercise those boundaries but do
not prove the arbitrary-history property. Future formal work should split useful
method contracts rather than repeat the whole std-owner probe unchanged.

## Reproduction

```sh
python3 verification/tools/minima_targets.py baseline --sdk 409a7176
python3 verification/tools/minima_targets.py fixed --sdk 16bbcc1
PYTHONPATH=verification/tools python3 -m unittest test_minima test_run_receipt
# Historical feasibility only: no theorem claimed.
python3 verification/tools/minima_owner.py probe --timeout 180
```

The source/receipt cohort passes **14 tests** at `a1167de9`. The independent
[runtime/IC source review](../../../research/verification/reviews/minima-owner-runtime-batch7.md) authenticates
this final pair and finds no runtime blocker; it separately excludes RRT/Nyxus
from the changed dependency/interpretation paths. Generated Wasm,
receipts, server state, native output and solver files remain ignored. Only
authored proof/test/tool source and this scope note are committed.

## Artifact and source-binding follow-ups

At root `897ea1e0`/SDK16, the paired target witness is freshly replayed with
executables sealed before and after use: baseline
`20261105T205959Z-minima-target-baseline-d4497561`, fixed
`20261105T210002Z-minima-target-fixed-731d3225`. Both pass their exact expected
outcomes and retain the earlier matched body costs. They do not relabel the
original `a1167de9` runs. The later `b3634f6a` staging guard binds allocator and
metadata import substitutions exactly; its 23 focused context/artifact tests
pass. This is witness-admission precision, not an additional ownership theorem
or a new SDK runtime change.
