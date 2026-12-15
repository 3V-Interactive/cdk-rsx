# Hylix migration value relations, batch 10

B10-7 targets SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` from
factory baseline `3ff940dde800ead055103b39dca945593dc9432e`. Root independently
approved the formal/control producer at
`2605cc3c0c461b5f5d71980c2f79ab1ba7290520` and the repaired native producer at
`d5bc9a9762d21d3027918c7d4f016197f988cb68`. These are separate source identities;
the later native run does not refresh the earlier formal cohort. Product source
remains unchanged. This work follows the
[memory-integrity priority](../memory-integrity.md) and [batch assignment](../../../research/verification/qualifications/batch10.md).

The source research selected the complete `hylix/map_build.rs` and
`hylix/transform.rs`, with exact selected `Owned`/`Owners` transfer, production,
and drop bodies. The map declares the builder by `#[path = "map_build.rs"]`.
The public value wrapper holds source and pending target loans across callbacks;
the builder takes the saved count, drains source nodes in order, consumes exactly
that count through a balanced target build, and checks source exhaustion.
General `map` instead pops ascending source keys, accepts `None` deletion and
inserts changed keys. A later colliding output replaces and retires its prior
value. Preservation of every row therefore requires total emission and an
injective key relation. This behavior is intentional.

## Contract and scope

The formal contract is a finite conditional value-preservation theorem. Its
reachable source has five distinct ascending symbolic `u8` keys, five arbitrary
`u8` unchanged fields, five distinct logical nested edges and five distinct
removed edges. The source is an internal node with two two-row leaves. Both
source and target have capacity three. That fixed capacity is a conditional
algorithm instance; production Map capacity is derived from concrete codec sizes,
so this is not the production representation of `Map<u8, Old/New>`. The target
converter preserves the key,
unchanged field and nested-edge identity, adds a specified arbitrary `u8` field,
and explicitly drops each removed edge. The complete source Drain/build loops
with the finite vector binding below,
counted shape algorithm and public values wrapper execute. The target must have
five rows in exactly the original order, invoke conversion once per row, retain
all moved edges without retirement, retire removed edges once, and release the
three exhausted source nodes. Dropping the completed target retires each moved
edge once and releases the target nodes. Empty-source conversion also reaches
success without invoking the callback.

The source-specialization boundary is explicit: the staged algorithm resolves
`std::vec::Vec` to an authored six-slot Option vector by inserting exactly one
`use crate::std;` beside the builder imports. Its push/pop/last and
borrowed/consuming iteration/collect bodies execute in the proof. Its array
capacity and live-index assertions are independently inventoried. A separate
symbolic six-token carrier harness checks empty and full capacity,
push/pop/last mutation, borrowed and consuming order, collect movement without
retirement, and exact destruction of a partially consumed iterator. A seventh
push must fail only the capacity assertion. The unchanged
source algorithm's frame stack, node entries, child sizes and observer rows use
that finite sequence implementation. This is not a production standard-library
representation theorem or strict production erasure. Native tests use actual std.
The supplied lower contract is explicit: six exclusive initialized encoded
node slots with monotone allocation in this run, typed six-byte pack/unpack
implementations, exact node copy/store, node deallocation without retiring
transferred values, an asserted exclusive nonreentrant access flag around the
single initialized model Image, and a valid synchronous Store frame with valid
nonconflicting loans. The fixture checks this finite
node representation, checks capacity three again on each read, and uses exactly
six monotone allocation slots for three source and three target nodes. Its
observer and final retirement support height at most
one, bound their loops by the checked node capacity, and assert that every
internal child is a leaf. It does not prove that production stable codecs, actual
allocator bytes or a general tree implement that representation. Its logical
edge ledger is a lower resource model, not a proof of runtime Shared/Blob
ownership. Exact selected owner methods run against the supplied frame contract;
actual ContextLoan creation, epoch/global loan validity, derived OwnedRecord
expansion, allocator/provider ownership and Store completion remain consumer
premises. The model has no unwind-restoration guard; it covers successful
nonreentrant
callbacks and ordinary returns, while actual panic/quarantine witnesses remain
separate native tests. No unbounded count/shape/fanout, arbitrary converter,
stable-memory
physical ownership, Wasm or IC rollback theorem is claimed. General map pop/insert
stubs are unreachable in these formal harnesses and explicitly excluded.

The current full-SDK native runner executes all four `hylix_named.rs` tests
(including recursive record retirement, added after batch 10), plus
authored 2,048-row field conversion with every nested
Shared identity checked, 65-row filtering/collision last-writer behavior, and
65-row injective key conversion. It uses production derives, codecs, Map,
Owned/Owners, Arena and VecMemory. The supplied counting Storage checks exact
allocation retirement. Existing named tests include callback panic and forgotten
field-owner rejection; native whole-image restore is a test-host operation and
does not establish IC rollback. These are finite witnesses, not formal theorem
extensions. No runtime or performance change is made.

## Qualification protocol

Freeze clean committed source before running. The commands that produced the
approved records were:

```sh
# Factory 2605cc3c: 11 admission tests; full original cohort.
python3 -B tests/verification/run.py discover -p test_migration_values.py
python3 verification/tools/migration_values.py all

# Factory d5bc9a97: 13 admission tests; fresh native qualification only.
python3 -B tests/verification/run.py discover -p test_migration_values.py
python3 verification/tools/migration_values.py native
```

The independent manifest inventories every authored semantic assertion and
reachability cover before solver execution. Kani runs only in its isolated
pinned environment with default memory/pointer/overflow checks, unwind 6
(carrier harnesses 7) and a 90-second harness cap. The exact semantic negative rejects retiring a moved
edge. A source-body negative changes the actual builder's forwarded key and
must fail only the designated relation assertion; a separate resealed source
mutation must fail stage reconstruction. Admission tests remove or make
unreachable every inventoried assertion/cover and reject relocated negative
failures, extra failures and same-byte symlink substitutions.

Each run captures factory/SDK identities, complete source closure, staged bytes,
selected source-fragment hashes, tool identity, independent obligation inventory,
command and actual child exit. It rechecks source/stage/tool identities after
execution and seals original reports/logs/process records. Native compilation
uses the existing `stable_authority.native_environment` helper to source the
canonical environment, select the already provisioned pinned compiler and private
cache/target, and bind Bash plus both environment scripts. A separately recorded
offline bootstrap resolves the standalone package addition to the copied SDK
lockfile. The resolved registry closure is captured with
`stable_authority.dependency_snapshot` before qualified locked metadata, build,
listing and every test; environment sources/settings, compiler/Cargo, dependencies
and earlier outputs are checked before and after those phases. The native audit
reconstructs and rechecks those inputs. No installation or tool/cache retargeting
is performed.
Generated outputs stay ignored under `verification/tmp/` for independent root
review. Cross-engine Store conversion and installed-upgrade publication remain
separate B10-6/B10-8 consumers.

Independent artifact reconsumption uses the original output path and seal hash
from the printed cohort map, before any notes-only closure changes the checkout:

```sh
python3 verification/tools/migration_values.py audit \
  --output /absolute/original/run --seal-sha256 ORIGINAL_SEAL_SHA256
```

The consumer reconstructs the staged source and obligation inventory, checks
complete artifact/source/tool identities, and revalidates the report against the
separately recorded actual child exit. Native consumption additionally checks
the compiler/Cargo/binary identities and every inventoried test child and log.
The cohort map itself has a separately printed SHA-256 identity.

## Approved results and original identities

Root independently reconsumed the six formal/control artifacts at factory
`2605cc3c0c461b5f5d71980c2f79ab1ba7290520`, including complete source/stage,
independent obligation inventory, pinned tool and actual child-exit checks.
Independent source review approved the finite tree/carrier correspondence and
its explicit ownership premises. All results below use SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`.

The original ignored output root was
`/srv/shared/code/newstack/playground/verification-20261106-10/migration-values/verification/tmp/`.
Its formal cohort map is
`migration-values-20261106T184819Z-cohort-0054c0ca/cohort.json`, SHA-256
`c65a8256962d4c53005c6d9f1a45ecd43d31bf3d64ac1b26e644aeeaf588dd13`.
That map records all original paths and seals. Its original native entry is
superseded by the separate native producer below; the map itself is unchanged.

| Approved formal/control artifact | Actual child exit | Outcome |
| --- | --- | --- |
| `184535Z-body-control-4fcbbc84` | No verifier child | Resealed changed key-forwarding body rejected by exact source reconstruction |
| `184538Z-vector-a6ebd734` | 0 | Six-slot carrier order/length/move/partial-iterator destruction laws; 2,962 ms |
| `184550Z-vector-capacity-negative-8a17163d` | 1 | Only the designated seventh-slot capacity assertion fails; 110 ms |
| `184556Z-values-23b94698` | 0 | Internal five-row relation and empty-source harnesses pass; 58,630 ms total |
| `184708Z-owner-negative-38023237` | 1 | Only the designated moved-edge retirement claim fails; 859 ms |
| `184717Z-key-body-negative-bb2adc24` | 1 | Only the designated value relation fails after mutating actual key forwarding; both covers remain reached; 54,725 ms |

Each abbreviated artifact name above has prefix `migration-values-20261106T`.
The manifest requires 51 semantic assertion occurrences and seven cover
occurrences across the six verifier-harness runs. The controls require their
exact failing source assertion; a timeout, unreachable obligation, unrelated
failure or missing report is rejected. These inventories describe the finite
contracts above, not a general SDK correctness measure.

Root separately audited fresh native output
`migration-values-20261106T190046Z-native-b706ef1d` from factory
`d5bc9a9762d21d3027918c7d4f016197f988cb68`. Its result seal SHA-256 is
`f4a71c529c70997179ee5e8f2c46267ffa4055dff9c985673f990cd67227130c`.
The recorded offline resolution, locked metadata, build, test listing and all six
exact test children exited 0. The six tests preserve the original populations
and default native test profile. Their finite work covers the three existing
named-row tests, 2,048-row field/Shared-identity conversion, 65-row filtering and
last-collision replacement, and 65-row injective key conversion.

The repaired native receipt binds 539 source files, 1,353 registry source files
from the resolved 37-package graph, 36 artifacts, compiler/Cargo, Bash, both
environment scripts, invocation settings and every actual process exit. Root
independently rechecked the dependencies/environment boundary and every exact
test. The native handoff map is `migration-values-native-repair-map.json`, SHA-256
`d337f47ef7cea13c326410a4d25d285fec2704f00af519a76f5031d8b1e25a04`.

No formal solver or control was rerun after the native provenance repair.
`migration-values-native-repair-correspondence.json`, SHA-256
`99d64f9c36af9cc507758535dd2915e105e35094e599acf7887bff02db0f5eff`, records
unchanged proof/fixture/manifest bytes, formal function ASTs, commands, target,
harnesses and all six staged Rust maps. Root independently confirmed the staged
maps and that the only changed pre-existing runner functions were `native` and
its native `audit` branch. This is source correspondence, not a fresh formal
producer or new standard-library/codec refinement theorem.

The earlier native entry
`migration-values-20261106T184504Z-native-e475014a`, seal SHA-256
`861d88d475355f45686a0a3e1d7941986bce818377382d4ce60a8316e659fefb`, had passing
finite tests but did not bind the resolved registry source closure and canonical
environment executables. It is superseded for the native provenance claim. The
new native result must not be labeled as a fresh result from the old cohort.

The audits completed while each producer checkout was still clean at its
recorded identity, before this notes-only closure. The current reader may refuse
an older receipt after HEAD changes; no compatibility reader or reuse gate was
added. Ignored evidence remains preserved for integration cleanup. Its recorded
paths and hashes retain historical provenance after that cleanup and do not
qualify another checkout.

## Preparatory limits and repairs

All earlier attempts retained their original SDK identity and ignored logs.
They were proof/fixture/runner qualification work, with no SDK runtime change.

| Factory | Finding |
| --- | --- |
| `f7d0878d5bc5387d7e24ae7629751fd2e0328caa` | Supplied frame error enum lacked the actual owner check's `InvalidInput` variant; compilation stopped before semantic checking |
| `e8252fd5dfa58bffb63a43a64c8fba0a7f3f5e43` | Empty case passed; complete std allocation/TLS internal-tree symbolic execution reached the 90-second cap with no tree checks |
| `33308ce75fb98562a9b2ab32406baffc37acde6a` | Native fixture correctly hit private row fields; replaced those accesses with owner-local authored schemas. The early runner did not preserve that failed build child's exit code |
| `5fb211f77caf4386cab0508a6d8186bcf5766ab1`, `7a11d8694df18c607dc2cc56f4b65ccf4cdb4c75`, `0b0aa22422fb441c454cd7e33ac035e8e5994185` | Unwind 6 exposed the ten-byte comparison's builtin `memcmp` unwind; internal-tree attempts still capped at 90 seconds while sequence binding and storage embedding were being narrowed |
| `0d582f67f9a40fe4aa8238b65adc43c3354a3827` | Empty case passed; unnecessary arbitrary-depth model observer/retirement recursion still exceeded the cap |
| `6575304e58f8d27443d68ad0c275ecdc29f21d72` | After repairing the audit consumer, the unchanged five-row relation again reached the normal cap; unused model arena capacity was subsequently reduced from twelve to six, and observer loops were bounded by checked node capacity |

The ten-counter relation now uses five paired scalar comparisons. The explicit
finite carrier, successful exclusive Image and height-one observer replace
unneeded model expansion without changing the five-row conversion population or
production Drain/build/owner bodies. No pointer/overflow/unwind check was disabled
and no verifier cap was raised.

A passing values rehearsal at
`75d5095f90dfb9cf147c6b8b4549af22e289442e` preceded the complete passing
rehearsal at `a675ef7375049a9f223bcb3f272d470b51532e67`. The latter exposed a
Python local-name shadow in the independent audit consumer;
`6575304e58f8d27443d68ad0c275ecdc29f21d72` repaired it and added a synthetic
reader/exit test.
Those rehearsals do not replace the approved producer identities above. Root's
later review found the native environment/registry provenance gap, repaired at
`d5bc9a9762d21d3027918c7d4f016197f988cb68` using the existing shared helpers.
The repaired native producer passed its first fresh qualification and audit.
These are verification-tool repairs; the runtime-defect counter remains **2**.

The 11-test formal-producer admission suite and 13-test native-repair admission
suite passed at their respective source identities. Notes-only closure runs:

```sh
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

No raw results, copied SDK snapshots or binaries are committed. No external
application was deployed or upgraded, no evidence was deleted, and no unrelated
server, viewer, live state or lease was touched.
