# Hylix migration value relations, batch 10

B10-7 targets SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` from
factory baseline `3ff940dde800ead055103b39dca945593dc9432e`. Qualification
results are pending. Product source remains unchanged. This work follows the
[memory-integrity priority](../memory-integrity.md) and [batch assignment](../parallel-batch10.md).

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
so this is not the production representation of `Map<u8, Old/New>`. The target converter preserves the key,
unchanged field and nested-edge identity, adds a specified arbitrary `u8` field,
and explicitly drops each removed edge. The complete source Drain/build loops with the finite vector binding below,
counted shape algorithm and public values wrapper execute. The target must have
five rows in exactly the original order, invoke conversion once per row, retain
all moved edges without retirement, retire removed edges once, and release the
three exhausted source nodes. Dropping the completed target retires each moved
edge once and releases the target nodes. Empty-source conversion also reaches
success without invoking the callback.

The source-specialization boundary is explicit: the staged algorithm resolves
`std::vec::Vec` to an authored six-slot Option vector by inserting exactly one
`use crate::std;` beside the builder imports, whose push/pop/last and
borrowed/consuming iteration/collect bodies execute in the proof. Its array
capacity and live-index assertions are independently inventoried. A separate symbolic six-token carrier harness checks empty and full capacity,
push/pop/last mutation, borrowed and consuming order, collect movement without
retirement, and exact destruction of a partially consumed iterator. A seventh
push must fail only the capacity assertion. The unchanged
source algorithm's frame stack, node entries, child sizes and observer rows use
that finite sequence implementation. This is not a production standard-library
representation theorem or strict production erasure. Native tests use actual std.
The supplied lower contract is explicit: six exclusive initialized encoded
node slots with monotone allocation in this run, typed six-byte pack/unpack implementations, exact node copy/store,
node deallocation without retiring transferred values, an asserted exclusive nonreentrant access flag around the single initialized
model Image, and a valid synchronous
Store frame with valid nonconflicting loans. The fixture checks this finite
node representation, checks capacity three again on each read, and uses exactly
six monotone allocation slots for three source and three target nodes. Its observer and final retirement support height at most
one, bound their loops by the checked node capacity, and assert that every
internal child is a leaf; they do not recursively
pretend to cover arbitrary trees. It does not prove that production stable codecs, actual
allocator bytes or a general tree implement that representation. Its logical
edge ledger is a lower resource model, not a proof of runtime Shared/Blob
ownership. Exact selected owner methods run against the supplied frame contract;
actual ContextLoan creation, epoch/global loan validity, derived OwnedRecord
expansion, allocator/provider ownership and Store completion remain consumer
premises. The model has no unwind-restoration guard; it covers successful nonreentrant
callbacks and ordinary returns, while actual panic/quarantine witnesses remain
separate native tests. No unbounded count/shape/fanout, arbitrary converter, stable-memory
physical ownership, Wasm or IC rollback theorem is claimed. General map pop/insert
stubs are unreachable in these formal harnesses and explicitly excluded.

The actual full-SDK native artifact separately executes all three existing
`hylix_named.rs` tests, plus authored 2,048-row field conversion with every nested
Shared identity checked, 65-row filtering/collision last-writer behavior, and
65-row injective key conversion. It uses production derives, codecs, Map,
Owned/Owners, Arena and VecMemory. The supplied counting Storage checks exact
allocation retirement. Existing named tests include callback panic and forgotten
field-owner rejection; native whole-image restore is a test-host operation and
does not establish IC rollback. These are finite witnesses, not formal theorem
extensions. No runtime or performance change is made.

## Qualification protocol

Freeze clean committed source before running:

```sh
python3 -m unittest discover -s verification/tools -p test_migration_values.py
python3 verification/tools/migration_values.py all
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

The independent manifest inventories every authored semantic assertion and
reachability cover before solver execution. Kani runs only in its isolated
pinned environment with default memory/pointer/overflow checks, unwind 6 (carrier harnesses 7) and
90-second harness cap. The exact semantic negative rejects retiring a moved
edge. A source-body negative changes the actual builder's forwarded key and
must fail only the designated relation assertion; a separate resealed source
mutation must fail stage reconstruction. Admission tests remove or make
unreachable every inventoried assertion/cover and reject relocated negative
failures, extra failures and same-byte symlink substitutions.

Each run captures factory/SDK identities, complete source closure, staged bytes,
selected source-fragment hashes, tool identity, independent obligation inventory,
command and actual child exit. It rechecks source/stage/tool identities after
execution and seals original reports/logs/process records. Native compilation
loads `tools/env.sh`, uses the already provisioned pinned compiler, locked offline
dependencies and a fresh private target. Native metadata precedes sealing the
resolved lockfile; no installation or tool/cache retargeting is performed.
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
