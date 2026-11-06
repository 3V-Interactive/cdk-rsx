# Counted migration shape — batch 11

Root independently reviewed the original cohort at factory
`0ac32a533d38d9b8dba945647316923e29fab20f`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, before this notes-only closure.
The implementation began at `c95e4ec5`. No SDK/runtime code changed; the
confirmed runtime-fix counter remains **2**.

## Two separate checked exports

The [runner](../../tools/migration_shape.py) selects the complete actual
`bounds`, `height` and `child_sizes` items from
[map_build.rs](https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-collections/src/hylix/map_build.rs).
Full product/Map source and selected-fragment pins bind the source-derived
production fanout set: every even value from 4 through 32.

1. **Actual bounds and height.** Fifteen Kani harnesses retain arbitrary u64
   counts, exact production bodies and the actual standard power calls. They
   check bounded/minimal height, root capacity and agreement with independently
   written repeated multiplication. Every harness reaches both count zero and
   u64::MAX. Native64, unwind40, all default safety/unwinding checks and the
   normal 90-second per-harness cap remain. There is no assumed power law or
   experimental function-contract dispatch.
2. **Actual child distribution under compatible bounds.** Creusot checks the
   full scalar/map/collect/Vec body after exposing only its initial child-bound
   tuple as `min_child/max_child` parameters. The signature substitution and
   removal of that one bounds call are exactly reversible. Strict erasure
   targets this explicit specialization, rather than the complete original
   function. The result has at least two children, at most the fanout, and at
   least fanout/2 for nonroot nodes. Every child fits its supplied subtree
   bounds and has the exact quotient/remainder value in original order. A
   checked caller sums the actual returned vector plus its separators to the
   original count. Unconditional owning callers construct an uneven root,
   maximum-width root and fanout32 nonroot with its distinct minimum16.

The compatible-bound premises require even fanout4–32, child bounds within
u64 range, `2*(minimum+1) <= maximum+1`, the complete parent upper bound,
and the appropriate root/nonroot lower bound. No Kani result is silently
imported to discharge these Creusot premises. Connecting the actual call to
`bounds` and recursive builder/Drain remains downstream work. Complete row,
key/value, codec, allocator, engine ownership and installed-upgrade preservation
are outside this component.

The explicit pinned `u128::div_ceil` arithmetic declaration and the pinned
standard iterator/Vec/numeric contracts remain library leaves. Native Rust,
compiler/verifier/SMT semantics and standard allocation are trusted. There is
no finite replacement Vec, arbitrary-converter theorem, Wasm/IC refinement or
new runtime registry/scan.

## Reviewed original cohort

The complete driver and subsequent complete reconsumption both exited **0**.
Root then independently reconsumed all nine originals without rerunning proof
search. The original ignored map is
`verification/tmp/migration-shape-final-cohort.json`, SHA-256
`7e08ed070068fa3ee4f1528e18fb3618fd13a84dd5f4608ffed0186c3ea5c548`, beneath
`/srv/shared/code/newstack/playground/verification-20261106-11/migration-shape`.
Its receipts bind 222 source inputs, complete canonical staging, tools,
commands/environment and actual process exits. Numeric/semantic inventories
are source-known or printed independently before proof search, never learned
from successful reports.

| Suite | Original ignored basename | Outcome | Original seal SHA-256 |
| --- | --- | --- | --- |
| height | `migration-shape-20261106T220926Z-height-d29e1dcb` | 15 pass; 60 semantic assertions / 30 covers | `07a550b03087746db31ec5ea6ef1d5d4a4789dd5c7654946e32ebe76d524dbee` |
| wrong-height | `migration-shape-20261106T221159Z-wrong-height-3abb6370` | Child 1; exactly its designated assertion fails | `7eeb3fbea03c0724af0637a45d709eaf6b56758ee1c920999382103002d7a373` |
| height-body | `migration-shape-20261106T221210Z-height-body-3eddb61a` | Child 1; exactly its designated assertion fails | `504d5aeeee6f68081db4a3fc74ba227269b01c82ffdb15748ab28f419ec094a2` |
| distribution | `migration-shape-20261106T221221Z-distribution-25e2df5f` | Child 0; 3 files / 18 goals / 18 closed leaves | `a6abbc6cc5d8e66b3d1a79cc59e8cd646dd5bacf7ab093f1ec27e26e220a7cdd` |
| remainder | `migration-shape-20261106T221240Z-remainder-c29e43a8` | Child 1; 3 files / 18 goals / 40 closed leaves / one designated open goal | `3c5538af4d31d8d72879c85ca41045ba470d81d6ab47e8a43f0ff8fdc0e7198c` |
| occupancy | `migration-shape-20261106T221338Z-occupancy-a2a186a3` | Child 1; 3 files / 18 goals / 40 closed leaves / one designated open goal | `0a3550d6762be3315b2a1184c7ecac4acbeb094fcd317bf86066c6a580943b92` |
| separators | `migration-shape-20261106T221440Z-separators-57419a94` | Child 1; 3 files / 18 goals / 35 closed leaves / one designated open goal | `1c46861ef4db82a5f37ad70db472ea23a5dbc9036165a4294f84a8892bfac781` |
| erasure | `migration-shape-20261106T221539Z-erasure-0a20318a` | Exact strict-erasure rejection of checked remainder change | `457c24fd82a629175918fce8f9d5f74237a027706325c47685488eae88fd13e5` |
| body-binding | `migration-shape-20261106T221541Z-body-binding-162001c8` | Resealed changed original target refused by canonical reconstruction | `94612c1452bfc414e6340a531cdaae151d4eab6ff367968756cc3c25ba3933bf` |

The three deductive controls retain the original executable body and add a
false remainder, occupancy or separator claim at a reachable concrete input.
The height-body control changes the actual selected increment and fails only
its advertised semantic assertion. The strict-erasure and resealed canonical
body controls are separate source-correspondence checks, not substitute logical
proofs. All required assertions/covers and complete generated/imported goals
remain mandatory.

## Preparation, reader repair and reproduction

Preliminary intact full-count Kani Vec composition and the high-fanout scalar
bitvector division attempt reached the ordinary 90-second cap. Remaining
same-method children were stopped only by verified ownership/ancestry, with
actual exits/reasons retained ignored. The source-preserving deductive route
then checked the real standard Vec body. These pilots are not qualified exports.

The `b07531ce` frozen run stopped before verification at an include-incompatible
inner doc comment. `24bf14ae` completed an earlier narrower cohort, but its
reader correctly failed when asked to enumerate a tree already containing
reports. `7c4c7b43` repairs this by printing byte-identical raw Coma copies in a
fresh temporary tree, preserving originals, and captures the entire imported
verification-tool source closure. Its pending cohort was intentionally stopped
to export explicit nonroot arity and add the distinct nonroot witness at the
final producer above. Earlier identities are not relabelled as that producer.

All **14 admission tests pass**, including support-closure capture, exact
report-free re-enumeration copies, source/stage drift and staged symlink refusal, complete
fanout coverage, unchecked-helper/leaf rejection, and missing/unreachable
assertion/cover refusal. Reproduce from a clean checkout with preprovisioned
immutable tools and a private mutable installation/cache:

```sh
python3 -B verification/tools/migration_shape.py all
python3 -B verification/tools/migration_shape.py audit --output ORIGINAL --seal-sha256 ORIGINAL_SHA
PYTHONPATH=verification/tools python3 -B -m unittest test_migration_shape
```

The audit checks the recorded invocation environment; use the producer's
environment without ambient overrides. Original evidence stays ignored for
integration cleanup. Historical hashes retain provenance after removal and do
not qualify a new checkout. Jobs ended and the component lease was free before
closure. No source, report, tool cap or SDK implementation changed during
independent review; documentation/index/whitespace checks accompany this closure.
